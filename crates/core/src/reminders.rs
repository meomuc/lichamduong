//! Nhắc nhở: kiểm tra đầu vào, quy tắc lặp và lưu `reminders.json`.

use crate::lunar::{solar_to_lunar, LunarDate};
use crate::state::parse_date;
use crate::storage::write_atomic;
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Repeat {
    None,
    Daily,
    Weekly,
    SolarMonthly,
    LunarMonthly,
    SolarYearly,
    LunarYearly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: String,
    pub title: String,
    /// Ngày dương của lần đầu tiên.
    pub date: NaiveDate,
    /// `HH:MM`.
    pub time: String,
    pub repeat: Repeat,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub done_dates: Vec<NaiveDate>,
    /// Các mức báo, tính bằng phút trước giờ hẹn.
    #[serde(default)]
    pub warnings: Vec<u32>,
    #[serde(default)]
    pub notified: Vec<Notice>,
    pub updated_at: NaiveDateTime,
}

/// Mức gần giờ hẹn nhất đã báo cho lần xảy ra ngày `date`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub date: NaiveDate,
    pub offset: u32,
}

/// Bản ghi trên đĩa, gồm cả hai trường của thời chỉ có một mức báo.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    #[serde(flatten)]
    reminder: Reminder,
    #[serde(default)]
    remind_before: u32,
    #[serde(default)]
    notified_on: Option<NaiveDate>,
}

impl From<Stored> for Reminder {
    fn from(stored: Stored) -> Self {
        let mut reminder = stored.reminder;
        if reminder.warnings.is_empty() {
            reminder.warnings = vec![stored.remind_before];
        }
        if let (true, Some(date)) = (reminder.notified.is_empty(), stored.notified_on) {
            reminder.notified = vec![Notice { date, offset: 0 }];
        }
        reminder
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReminderInput {
    pub title: String,
    pub date: String,
    pub time: String,
    pub repeat: Repeat,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub warnings: Vec<u32>,
}

/// 5 phút không còn trong danh sách chọn nhưng nhắc nhở cũ vẫn giữ được.
const WARNING_MINUTES: [u32; 7] = [0, 5, 10, 30, 60, 1440, 2880];
/// Lần xảy ra xa nhất cần xét: mức báo lớn nhất, tính bằng ngày.
pub const WARNING_DAYS_AHEAD: u64 = 2;
/// Ghi chú "đã báo" cũ hơn từng này ngày thì bỏ.
const NOTICE_KEEP_DAYS: i64 = 7;
const MINUTES_PER_DAY: u32 = 1440;
const MAX_TITLE_CHARS: usize = 120;
const MAX_NOTE_CHARS: usize = 1000;
const MAX_REMINDERS: usize = 2000;

pub fn parse_time(text: &str) -> Result<NaiveTime, String> {
    Some(text)
        .filter(|t| t.len() == 5 && t.as_bytes()[2] == b':')
        .and_then(|t| NaiveTime::parse_from_str(t, "%H:%M").ok())
        .ok_or_else(|| "Giờ nhắc phải có dạng HH:MM".to_string())
}

/// Nhớ ngày âm đã đổi: một lượt tính chung cho mọi nhắc nhở thì mỗi ngày chỉ đổi một lần.
#[derive(Default)]
pub struct LunarMemo(HashMap<NaiveDate, LunarDate>);

impl LunarMemo {
    fn of(&mut self, date: NaiveDate) -> LunarDate {
        *self.0.entry(date).or_insert_with(|| solar_to_lunar(date))
    }
}

impl Reminder {
    /// Lần đầu tiên sau ngày `day`.
    pub fn next_occurrence(&self, day: NaiveDate) -> Option<NaiveDate> {
        self.next_with(day, &mut LunarMemo::default())
    }

    fn next_with(&self, day: NaiveDate, memo: &mut LunarMemo) -> Option<NaiveDate> {
        let start = day.succ_opt()?.max(self.date);
        // Kiểu thưa nhất (hằng năm âm lịch) cách nhau tối đa 13 tháng âm.
        start
            .iter_days()
            .take(400)
            .find(|date| self.occurs_with(*date, memo))
    }

    pub fn occurs_on(&self, date: NaiveDate) -> bool {
        self.occurs_with(date, &mut LunarMemo::default())
    }

    fn occurs_with(&self, date: NaiveDate, memo: &mut LunarMemo) -> bool {
        if date == self.date {
            return true;
        }
        if date < self.date {
            return false;
        }
        match self.repeat {
            Repeat::None => false,
            Repeat::Daily => true,
            Repeat::Weekly => date.weekday() == self.date.weekday(),
            // Tháng không có ngày đó thì báo vào ngày cuối tháng.
            Repeat::SolarMonthly => {
                let anchor = self.date.day();
                date.day() == anchor
                    || (anchor > date.day() && date.succ_opt().is_some_and(|n| n.day() == 1))
            }
            // Mùng 1, ngày rằm… có cả ở tháng nhuận.
            Repeat::LunarMonthly => same_lunar_day(memo.of(self.date).day, date, memo),
            Repeat::SolarYearly => {
                let anchor = (self.date.month(), self.date.day());
                let current = (date.month(), date.day());
                // 29/02 rơi vào 28/02 ở năm không nhuận.
                current == anchor || (anchor == (2, 29) && current == (2, 28) && !date.leap_year())
            }
            Repeat::LunarYearly => {
                let anchor = memo.of(self.date);
                let current = memo.of(date);
                !current.leap
                    && current.month == anchor.month
                    && same_lunar_day(anchor.day, date, memo)
            }
        }
    }

    /// Có đánh dấu lên ô ngày không: việc hằng ngày thì ngày nào cũng có, nên bỏ.
    pub fn marks(&self, date: NaiveDate, memo: &mut LunarMemo) -> bool {
        self.repeat != Repeat::Daily && self.occurs_with(date, memo)
    }
}

/// Ngày âm của `date` có ứng với ngày `anchor` không; ngày 30 rơi vào 29 ở tháng thiếu.
fn same_lunar_day(anchor: u32, date: NaiveDate, memo: &mut LunarMemo) -> bool {
    let day = memo.of(date).day;
    day == anchor
        || (anchor == 30 && day == 29 && date.succ_opt().is_some_and(|next| memo.of(next).day == 1))
}

/// Một lần xảy ra cụ thể của nhắc nhở.
#[derive(Debug, Clone, Serialize)]
pub struct Occurrence {
    #[serde(flatten)]
    pub reminder: Reminder,
    pub occurs: NaiveDate,
    pub done: bool,
}

#[derive(Debug, Serialize)]
pub struct Agenda {
    pub today: Vec<Occurrence>,
    /// Lần kế tiếp của mỗi nhắc nhở sau hôm nay.
    pub upcoming: Vec<Occurrence>,
}

pub fn agenda(items: &[Reminder], today: NaiveDate) -> Agenda {
    let occurrence = |reminder: &Reminder, occurs: NaiveDate| Occurrence {
        reminder: reminder.clone(),
        occurs,
        done: reminder.done_dates.contains(&occurs),
    };
    let order = |o: &Occurrence| (o.occurs, o.reminder.time.clone());
    let mut memo = LunarMemo::default();
    let mut now: Vec<Occurrence> = items
        .iter()
        .filter(|r| r.occurs_with(today, &mut memo))
        .map(|r| occurrence(r, today))
        .collect();
    let mut upcoming: Vec<Occurrence> = items
        .iter()
        .filter_map(|r| r.next_with(today, &mut memo).map(|day| occurrence(r, day)))
        .collect();
    now.sort_by_key(order);
    upcoming.sort_by_key(order);
    Agenda {
        today: now,
        upcoming,
    }
}

/// Dữ liệu đã kiểm tra từ form.
struct ValidInput {
    title: String,
    date: NaiveDate,
    time: String,
    repeat: Repeat,
    note: String,
    warnings: Vec<u32>,
}

/// Sắp xếp, bỏ trùng; không chọn gì thì báo đúng giờ.
fn valid_warnings(mut warnings: Vec<u32>) -> Result<Vec<u32>, String> {
    if warnings.iter().any(|w| !WARNING_MINUTES.contains(w)) {
        return Err("Thời gian báo trước không hợp lệ".into());
    }
    warnings.sort_unstable();
    warnings.dedup();
    if warnings.is_empty() {
        warnings.push(0);
    }
    Ok(warnings)
}

fn validate(input: ReminderInput) -> Result<ValidInput, String> {
    let title = input.title.trim().to_string();
    if title.is_empty() || title.chars().count() > MAX_TITLE_CHARS {
        return Err(format!("Tiêu đề cần từ 1 đến {MAX_TITLE_CHARS} ký tự"));
    }
    let note = input.note.trim().to_string();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("Ghi chú tối đa {MAX_NOTE_CHARS} ký tự"));
    }
    parse_time(&input.time)?;
    let warnings = valid_warnings(input.warnings)?;
    if input.repeat == Repeat::Daily && warnings.iter().any(|w| *w >= MINUTES_PER_DAY) {
        return Err("Nhắc hằng ngày chỉ báo trước tối đa 1 giờ".into());
    }
    Ok(ValidInput {
        title,
        date: parse_date(&input.date)?,
        time: input.time,
        repeat: input.repeat,
        note,
        warnings,
    })
}

fn new_id(now: NaiveDateTime) -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "{:x}-{nanos:x}-{}",
        now.and_utc().timestamp(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    )
}

pub struct ReminderStore {
    path: PathBuf,
    items: Vec<Reminder>,
    /// Có lỗi đọc file: không được ghi đè dữ liệu cũ.
    blocked: Option<String>,
    /// File cũ hỏng đã được cất đi: phải báo, vì danh sách đang trống.
    notice: Option<String>,
}

impl ReminderStore {
    pub fn load(path: PathBuf) -> Self {
        // Đọc dạng byte: file sai mã hóa cũng là file hỏng, không phải lỗi đọc.
        let mut notice = None;
        let (items, blocked) = match std::fs::read(&path) {
            Ok(bytes) => {
                // Notepad thêm BOM khi người dùng sửa tay: không phải file hỏng.
                let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                match serde_json::from_slice::<Vec<Stored>>(text) {
                    Ok(items) => (items.into_iter().map(Reminder::from).collect(), None),
                    Err(_) => match set_aside(&path) {
                        Ok(backup) => {
                            notice = Some(format!(
                                "reminders.json bị hỏng nên đã được cất thành {backup}. Danh sách đang trống."
                            ));
                            (Vec::new(), None)
                        }
                        Err(reason) => (Vec::new(), Some(reason)),
                    },
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), None),
            Err(e) => (
                Vec::new(),
                Some(format!("Không đọc được reminders.json: {e}")),
            ),
        };
        Self {
            path,
            items,
            blocked,
            notice,
        }
    }

    /// Ghi xuống đĩa trước, chỉ cập nhật bộ nhớ khi ghi thành công.
    fn commit(&mut self, items: Vec<Reminder>) -> Result<(), String> {
        if let Some(reason) = &self.blocked {
            return Err(reason.clone());
        }
        let bytes = serde_json::to_vec_pretty(&items).map_err(|e| e.to_string())?;
        write_atomic(&self.path, &bytes).map_err(|e| format!("Không lưu được nhắc nhở: {e}"))?;
        self.items = items;
        Ok(())
    }

    fn modify(
        &mut self,
        id: &str,
        change: impl FnOnce(Reminder) -> Reminder,
    ) -> Result<Reminder, String> {
        let index = self
            .items
            .iter()
            .position(|r| r.id == id)
            .ok_or("Không tìm thấy nhắc nhở")?;
        let updated = change(self.items[index].clone());
        let mut items = self.items.clone();
        items[index] = updated.clone();
        self.commit(items)?;
        Ok(updated)
    }

    /// Lỗi khi không đọc được file: giao diện phải báo thay vì hiện danh sách rỗng.
    pub fn health(&self) -> Result<(), String> {
        self.blocked.clone().map_or(Ok(()), Err)
    }

    /// Lời báo khi mở app đã phải cất file hỏng đi.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    pub fn items(&self) -> &[Reminder] {
        &self.items
    }

    pub fn add(&mut self, input: ReminderInput, now: NaiveDateTime) -> Result<Reminder, String> {
        let valid = validate(input)?;
        if self.items.len() >= MAX_REMINDERS {
            return Err(format!("Đã đạt tối đa {MAX_REMINDERS} nhắc nhở"));
        }
        let reminder = Reminder {
            id: new_id(now),
            title: valid.title,
            date: valid.date,
            time: valid.time,
            repeat: valid.repeat,
            note: valid.note,
            done_dates: Vec::new(),
            warnings: valid.warnings,
            notified: Vec::new(),
            updated_at: now,
        };
        let mut items = self.items.clone();
        items.push(reminder.clone());
        self.commit(items)?;
        Ok(reminder)
    }

    pub fn update(
        &mut self,
        id: &str,
        input: ReminderInput,
        now: NaiveDateTime,
    ) -> Result<Reminder, String> {
        let valid = validate(input)?;
        self.modify(id, |old| {
            // Chỉ sửa chữ thì mức đã báo vẫn tính là đã báo.
            let same_schedule =
                old.date == valid.date && old.time == valid.time && old.repeat == valid.repeat;
            let notified = if same_schedule {
                old.notified.clone()
            } else {
                Vec::new()
            };
            Reminder {
                title: valid.title,
                date: valid.date,
                time: valid.time,
                repeat: valid.repeat,
                note: valid.note,
                warnings: valid.warnings,
                notified,
                updated_at: now,
                ..old
            }
        })
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        let items: Vec<Reminder> = self.items.iter().filter(|r| r.id != id).cloned().collect();
        if items.len() == self.items.len() {
            return Err("Không tìm thấy nhắc nhở".into());
        }
        self.commit(items)
    }

    /// Đánh dấu hoàn thành cho đúng một lần xảy ra.
    pub fn set_done(&mut self, id: &str, date: NaiveDate, done: bool) -> Result<(), String> {
        self.modify(id, |old| {
            let mut done_dates: Vec<NaiveDate> = old
                .done_dates
                .iter()
                .copied()
                .filter(|d| *d != date)
                .collect();
            if done {
                done_dates.push(date);
            }
            Reminder { done_dates, ..old }
        })
        .map(drop)
    }

    /// Thông báo đã hiện rồi, nên bộ nhớ phải ghi nhận kể cả khi ghi đĩa lỗi,
    /// nếu không nó sẽ báo lại mỗi 30 giây.
    pub fn mark_notified(&mut self, id: &str, date: NaiveDate, offset: u32) -> Result<(), String> {
        let items: Vec<Reminder> = self
            .items
            .iter()
            .map(|r| Reminder {
                notified: if r.id == id {
                    delivered(&r.notified, date, offset)
                } else {
                    r.notified.clone()
                },
                ..r.clone()
            })
            .collect();
        let saved = self.commit(items.clone());
        self.items = items;
        saved
    }
}

fn delivered(notices: &[Notice], date: NaiveDate, offset: u32) -> Vec<Notice> {
    let nearest = notices
        .iter()
        .filter(|n| n.date == date)
        .fold(offset, |least, n| least.min(n.offset));
    let mut kept: Vec<Notice> = notices
        .iter()
        .filter(|n| n.date != date && (date - n.date).num_days() <= NOTICE_KEEP_DAYS)
        .cloned()
        .collect();
    kept.push(Notice {
        date,
        offset: nearest,
    });
    kept
}

/// Giữ lại file hỏng với tên khác trước khi cho phép ghi file mới.
/// Trả tên file đã cất.
fn set_aside(path: &Path) -> Result<String, String> {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let name = format!("reminders.corrupt-{stamp}.json");
    std::fs::rename(path, path.with_file_name(&name))
        .map_err(|e| format!("reminders.json bị hỏng: {e}"))?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lunar::{lunar_to_solar, LunarDate};

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn lunar(day: u32, month: u32, year: i32, leap: bool) -> NaiveDate {
        lunar_to_solar(LunarDate {
            day,
            month,
            year,
            leap,
        })
        .unwrap()
    }

    fn now() -> NaiveDateTime {
        date(2026, 12, 10).and_hms_opt(8, 0, 0).unwrap()
    }

    fn input(title: &str, day: &str, repeat: Repeat) -> ReminderInput {
        ReminderInput {
            title: title.into(),
            date: day.into(),
            time: "09:30".into(),
            repeat,
            note: String::new(),
            warnings: vec![0],
        }
    }

    fn reminder(anchor: NaiveDate, repeat: Repeat) -> Reminder {
        Reminder {
            id: "1".into(),
            title: "Giỗ".into(),
            date: anchor,
            time: "09:00".into(),
            repeat,
            note: String::new(),
            done_dates: vec![],
            warnings: vec![0],
            notified: vec![],
            updated_at: now(),
        }
    }

    fn store() -> (tempfile::TempDir, ReminderStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = ReminderStore::load(dir.path().join("reminders.json"));
        (dir, store)
    }

    #[test]
    fn next_occurrence_is_the_first_one_after_a_day() {
        let today = date(2026, 12, 10);
        let once = reminder(date(2027, 3, 1), Repeat::None);
        assert_eq!(once.next_occurrence(today), Some(date(2027, 3, 1)));
        assert_eq!(reminder(today, Repeat::None).next_occurrence(today), None);
        let solar = reminder(date(2020, 12, 12), Repeat::SolarYearly);
        assert_eq!(solar.next_occurrence(today), Some(date(2026, 12, 12)));
        assert_eq!(
            solar.next_occurrence(date(2026, 12, 12)),
            Some(date(2027, 12, 12))
        );
        let moon = reminder(lunar(10, 3, 2026, false), Repeat::LunarYearly);
        assert_eq!(moon.next_occurrence(today), Some(lunar(10, 3, 2027, false)));
        // Mốc còn xa hơn một năm.
        let far = reminder(date(2030, 1, 5), Repeat::SolarYearly);
        assert_eq!(far.next_occurrence(today), Some(date(2030, 1, 5)));
    }

    #[test]
    fn agenda_splits_today_from_upcoming_in_time_order() {
        let today = date(2026, 12, 10);
        let named = |title: &str, day: NaiveDate, time: &str| Reminder {
            id: title.into(),
            title: title.into(),
            time: time.into(),
            ..reminder(day, Repeat::None)
        };
        let items = [
            named("mai muộn", date(2026, 12, 11), "15:00"),
            Reminder {
                done_dates: vec![today],
                ..named("chiều", today, "14:00")
            },
            named("đã qua", date(2026, 12, 1), "08:00"),
            named("mai sớm", date(2026, 12, 11), "07:00"),
            named("sáng", today, "09:00"),
        ];
        let agenda = agenda(&items, today);
        let titles = |list: &[Occurrence]| -> Vec<String> {
            list.iter().map(|o| o.reminder.title.clone()).collect()
        };
        assert_eq!(titles(&agenda.today), ["sáng", "chiều"]);
        assert!(agenda.today[1].done && !agenda.today[0].done);
        assert_eq!(titles(&agenda.upcoming), ["mai sớm", "mai muộn"]);
        assert_eq!(agenda.upcoming[0].occurs, date(2026, 12, 11));
    }

    #[test]
    fn warning_levels_are_checked_and_tidied() {
        let (_dir, mut store) = store();
        let asked = |warnings: &[u32]| ReminderInput {
            warnings: warnings.to_vec(),
            ..input("Họp", "2026-12-11", Repeat::None)
        };
        assert!(store.add(asked(&[0, 7]), now()).is_err());
        let saved = store.add(asked(&[2880, 0, 30, 30]), now()).unwrap();
        assert_eq!(saved.warnings, [0, 30, 2880]);
        // Không chọn mức nào thì báo đúng giờ.
        assert_eq!(store.add(asked(&[]), now()).unwrap().warnings, [0]);
    }

    #[test]
    fn files_saved_by_the_single_warning_version_keep_their_meaning() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reminders.json");
        let base = r#""date":"2026-12-11","time":"08:00","repeat":"none","updatedAt":"2026-12-01T08:00:00""#;
        let old = format!(
            r#"[{{"id":"1","title":"Cũ nhất",{base}}},{{"id":"2","title":"Báo trước",{base},"remindBefore":30,"notifiedOn":"2026-12-11"}}]"#
        );
        std::fs::write(&path, old).unwrap();
        let store = ReminderStore::load(path);
        assert_eq!(store.items()[0].warnings, [0]);
        assert!(store.items()[0].notified.is_empty());
        assert_eq!(store.items()[1].warnings, [30]);
        // Đã báo theo kiểu cũ nghĩa là không còn gì để báo cho ngày đó.
        let delivered = Notice {
            date: date(2026, 12, 11),
            offset: 0,
        };
        assert_eq!(store.items()[1].notified, [delivered]);
    }

    #[test]
    fn delivery_keeps_the_nearest_level_and_forgets_old_dates() {
        let (_dir, mut s) = store();
        let r = s
            .add(input("Họp", "2026-12-10", Repeat::SolarYearly), now())
            .unwrap();
        s.mark_notified(&r.id, date(2026, 12, 10), 1440).unwrap();
        s.mark_notified(&r.id, date(2026, 12, 10), 30).unwrap();
        s.mark_notified(&r.id, date(2026, 12, 10), 60).unwrap();
        assert_eq!(s.items()[0].notified.len(), 1);
        assert_eq!(s.items()[0].notified[0].offset, 30);
        s.mark_notified(&r.id, date(2027, 12, 10), 0).unwrap();
        assert_eq!(s.items()[0].notified.len(), 1);
        assert_eq!(s.items()[0].notified[0].date, date(2027, 12, 10));
    }

    #[test]
    fn editing_the_text_does_not_ring_a_delivered_level_again() {
        let (_dir, mut s) = store();
        let r = s
            .add(input("Họp", "2026-12-12", Repeat::None), now())
            .unwrap();
        s.mark_notified(&r.id, date(2026, 12, 12), 1440).unwrap();

        let renamed = input("Họp tổ", "2026-12-12", Repeat::None);
        assert_eq!(s.update(&r.id, renamed, now()).unwrap().notified.len(), 1);

        let moved = input("Họp tổ", "2026-12-13", Repeat::None);
        assert!(s.update(&r.id, moved, now()).unwrap().notified.is_empty());
    }

    #[test]
    fn an_agenda_full_of_lunar_reminders_converts_each_day_once() {
        let items: Vec<Reminder> = (0..200u32)
            .map(|i| {
                let mut r: Reminder = serde_json::from_value(serde_json::json!({
                    "id": i.to_string(), "title": "Giỗ", "date": "2026-01-01", "time": "08:00",
                    "repeat": "lunarYearly", "updatedAt": "2026-01-01T08:00:00"
                }))
                .unwrap();
                r.date += chrono::TimeDelta::days(i64::from(i));
                r
            })
            .collect();
        crate::lunar::CONVERSIONS.with(|n| n.set(0));
        let list = agenda(&items, date(2026, 12, 13));
        assert!(!list.upcoming.is_empty());
        let conversions = crate::lunar::CONVERSIONS.with(std::cell::Cell::get);
        // 200 ngày gốc cộng tối đa 400 ngày quét, không nhân với số nhắc nhở.
        assert!(conversions <= 700, "{conversions} lần đổi lịch");
    }

    #[test]
    fn one_off_occurs_only_on_its_date() {
        let r = reminder(date(2026, 12, 10), Repeat::None);
        assert!(r.occurs_on(date(2026, 12, 10)));
        assert!(!r.occurs_on(date(2027, 12, 10)));
    }

    #[test]
    fn solar_yearly_repeats_forward_only_and_handles_leap_day() {
        let r = reminder(date(2028, 2, 29), Repeat::SolarYearly);
        assert!(r.occurs_on(date(2029, 2, 28)));
        assert!(r.occurs_on(date(2032, 2, 29)));
        assert!(!r.occurs_on(date(2032, 2, 28)));
        assert!(!r.occurs_on(date(2027, 2, 28)));
    }

    #[test]
    fn lunar_yearly_follows_the_lunar_date() {
        let r = reminder(lunar(10, 3, 2026, false), Repeat::LunarYearly);
        assert!(r.occurs_on(lunar(10, 3, 2027, false)));
        assert!(!r.occurs_on(date(2027, 4, 26)));
    }

    #[test]
    fn lunar_leap_month_anchor_repeats_in_the_regular_month() {
        let anchor = lunar(5, 6, 2025, true);
        let r = reminder(anchor, Repeat::LunarYearly);
        assert!(r.occurs_on(anchor));
        assert!(r.occurs_on(lunar(5, 6, 2026, false)));
    }

    #[test]
    fn lunar_day_30_falls_back_to_29_in_short_months() {
        // Tìm một năm tháng 1 âm đủ làm mốc và một năm sau tháng đó thiếu.
        let has_30 = |year| {
            lunar_to_solar(LunarDate {
                day: 30,
                month: 1,
                year,
                leap: false,
            })
            .is_some()
        };
        let full = (2020..2060).find(|y| has_30(*y)).unwrap();
        let short = (full + 1..2070).find(|y| !has_30(*y)).unwrap();
        let r = reminder(lunar(30, 1, full, false), Repeat::LunarYearly);
        assert!(r.occurs_on(lunar(29, 1, short, false)));
        let next_full = (short + 1..2090).find(|y| has_30(*y)).unwrap();
        assert!(!r.occurs_on(lunar(29, 1, next_full, false)));
    }

    #[test]
    fn daily_and_weekly_repeat_forward_from_the_first_day() {
        let start = date(2026, 12, 11);
        let daily = reminder(start, Repeat::Daily);
        assert!(daily.occurs_on(start) && daily.occurs_on(date(2027, 3, 4)));
        assert!(!daily.occurs_on(date(2026, 12, 10)));
        let weekly = reminder(start, Repeat::Weekly);
        assert!(weekly.occurs_on(date(2026, 12, 18)));
        assert!(!weekly.occurs_on(date(2026, 12, 17)));
        assert!(!weekly.occurs_on(date(2026, 12, 4)));
        assert_eq!(weekly.next_occurrence(start), Some(date(2026, 12, 18)));
    }

    #[test]
    fn solar_monthly_uses_the_last_day_of_a_shorter_month() {
        let r = reminder(date(2027, 1, 31), Repeat::SolarMonthly);
        assert!(r.occurs_on(date(2027, 2, 28)));
        assert!(r.occurs_on(date(2027, 3, 31)));
        assert!(r.occurs_on(date(2027, 4, 30)));
        assert!(!r.occurs_on(date(2027, 3, 28)));
        assert!(!r.occurs_on(date(2027, 3, 30)));
        assert!(r.occurs_on(date(2028, 2, 29)));
        assert!(!r.occurs_on(date(2028, 2, 28)));
    }

    #[test]
    fn lunar_monthly_includes_the_leap_month() {
        let r = reminder(lunar(15, 5, 2025, false), Repeat::LunarMonthly);
        assert!(r.occurs_on(lunar(15, 6, 2025, false)));
        assert!(r.occurs_on(lunar(15, 6, 2025, true)));
        assert!(r.occurs_on(lunar(15, 7, 2025, false)));
        assert!(!r.occurs_on(lunar(14, 7, 2025, false)));
    }

    #[test]
    fn lunar_monthly_on_day_30_rings_once_in_every_month() {
        let anchor = date(2026, 12, 1)
            .iter_days()
            .find(|d| solar_to_lunar(*d).day == 30)
            .unwrap();
        let r = reminder(anchor, Repeat::LunarMonthly);
        let mut months = 0;
        let mut rings = 0;
        for day in anchor.succ_opt().unwrap().iter_days().take(400) {
            let ends_month = solar_to_lunar(day.succ_opt().unwrap()).day == 1;
            months += u32::from(ends_month);
            if r.occurs_on(day) {
                rings += 1;
                assert!(ends_month, "chỉ báo vào ngày cuối tháng: {day}");
            }
        }
        assert_eq!(rings, months);
    }

    #[test]
    fn a_daily_reminder_leaves_the_calendar_unmarked() {
        let start = date(2026, 12, 11);
        assert!(!reminder(start, Repeat::Daily).marks(start, &mut LunarMemo::default()));
        assert!(reminder(start, Repeat::Weekly).marks(start, &mut LunarMemo::default()));
        assert!(
            !reminder(start, Repeat::Weekly).marks(date(2026, 12, 12), &mut LunarMemo::default())
        );
    }

    #[test]
    fn a_daily_reminder_cannot_warn_days_ahead() {
        let daily = |warnings: Vec<u32>| ReminderInput {
            warnings,
            ..input("Thuốc", "2026-12-11", Repeat::Daily)
        };
        assert!(validate(daily(vec![0, 60])).is_ok());
        assert!(validate(daily(vec![1440])).is_err());
        assert!(validate(daily(vec![0, 2880])).is_err());
    }

    #[test]
    fn repeat_names_match_what_the_widget_sends() {
        let names = ["daily", "weekly", "solarMonthly", "lunarMonthly"];
        let parsed: Vec<Repeat> = names
            .iter()
            .map(|n| serde_json::from_str(&format!("\"{n}\"")).unwrap())
            .collect();
        assert_eq!(
            parsed,
            [
                Repeat::Daily,
                Repeat::Weekly,
                Repeat::SolarMonthly,
                Repeat::LunarMonthly
            ]
        );
    }

    #[test]
    fn rejects_invalid_input() {
        let (_dir, mut s) = store();
        assert!(s
            .add(input("  ", "2026-12-10", Repeat::None), now())
            .is_err());
        assert!(s
            .add(input("Họp", "10-12-2026", Repeat::None), now())
            .is_err());
        let mut bad_time = input("Họp", "2026-12-10", Repeat::None);
        for time in ["9:30", "24:00", "09:60", "sáng"] {
            bad_time.time = time.into();
            assert!(s.add(bad_time.clone(), now()).is_err(), "{time}");
        }
        let long = "a".repeat(121);
        assert!(s
            .add(input(&long, "2026-12-10", Repeat::None), now())
            .is_err());
        assert!(s.items().is_empty());
    }

    #[test]
    fn crud_survives_reload() {
        let (dir, mut s) = store();
        let a = s
            .add(input(" Họp ", "2026-12-10", Repeat::None), now())
            .unwrap();
        let b = s
            .add(input("Giỗ", "2026-12-11", Repeat::LunarYearly), now())
            .unwrap();
        assert_ne!(a.id, b.id);
        assert_eq!(a.title, "Họp");
        s.update(&a.id, input("Họp nhóm", "2026-12-10", Repeat::None), now())
            .unwrap();
        s.set_done(&a.id, date(2026, 12, 10), true).unwrap();
        s.delete(&b.id).unwrap();

        let reloaded = ReminderStore::load(dir.path().join("reminders.json"));
        assert_eq!(reloaded.items().len(), 1);
        assert_eq!(reloaded.items()[0].title, "Họp nhóm");
        assert_eq!(reloaded.items()[0].done_dates, [date(2026, 12, 10)]);
    }

    #[test]
    fn unknown_id_is_an_error() {
        let (_dir, mut s) = store();
        assert!(s.delete("x").is_err());
        assert!(s.set_done("x", date(2026, 12, 10), true).is_err());
    }

    #[test]
    fn non_utf8_file_does_not_lock_the_store_forever() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reminders.json");
        std::fs::write(&path, [0xff, 0xfe, 0x5b, 0x00]).unwrap();
        let mut s = ReminderStore::load(path);
        assert!(s.health().is_ok());
        assert!(s
            .add(input("Mới", "2026-12-10", Repeat::None), now())
            .is_ok());
    }

    #[test]
    fn a_damaged_file_is_set_aside_and_the_user_is_told_where_it_went() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reminders.json");
        std::fs::write(&path, "[{ hỏng").unwrap();
        let s = ReminderStore::load(path);
        assert!(s.health().is_ok());
        let notice = s.notice().expect("phải báo cho người dùng");
        assert!(notice.contains("reminders.corrupt-"), "{notice}");
    }

    #[test]
    fn a_byte_order_mark_from_notepad_does_not_count_as_damage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reminders.json");
        std::fs::write(&path, "\u{feff}[]").unwrap();
        let s = ReminderStore::load(path.clone());
        assert!(s.notice().is_none());
        assert!(path.exists());
    }

    #[test]
    fn unreadable_file_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        // Đường dẫn là thư mục: đọc lỗi nhưng không phải "chưa có file".
        let s = ReminderStore::load(dir.path().to_path_buf());
        assert!(s.health().is_err());
    }

    #[test]
    fn notified_flag_is_kept_in_memory_when_the_disk_write_fails() {
        let (dir, mut s) = store();
        let r = s
            .add(input("Họp", "2026-12-10", Repeat::None), now())
            .unwrap();
        let path = dir.path().join("reminders.json");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(s.mark_notified(&r.id, date(2026, 12, 10), 0).is_err());
        assert_eq!(s.items()[0].notified[0].date, date(2026, 12, 10));
    }

    #[test]
    fn corrupt_file_is_kept_aside_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("reminders.json");
        std::fs::write(&path, "{ hỏng").unwrap();
        let mut s = ReminderStore::load(path.clone());
        s.add(input("Mới", "2026-12-10", Repeat::None), now())
            .unwrap();
        let backup = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .find(|e| e.file_name().to_string_lossy().contains("corrupt"))
            .expect("phải giữ bản sao file hỏng");
        assert_eq!(std::fs::read_to_string(backup.path()).unwrap(), "{ hỏng");
    }
}
