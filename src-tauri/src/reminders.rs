//! Nhắc nhở: kiểm tra đầu vào, quy tắc lặp và lưu `reminders.json`.

use crate::lunar::solar_to_lunar;
use crate::state::parse_date;
use crate::storage::write_atomic;
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Repeat {
    None,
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
    #[serde(default)]
    pub notified_on: Option<NaiveDate>,
    /// Số phút báo trước giờ hẹn.
    #[serde(default)]
    pub remind_before: u32,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReminderInput {
    pub title: String,
    pub date: String,
    pub time: String,
    pub repeat: Repeat,
    #[serde(default)]
    pub note: String,
    #[serde(default, rename = "remindBefore")]
    pub remind_before: u32,
}

const WARNING_MINUTES: [u32; 5] = [0, 5, 10, 30, 60];
const MAX_TITLE_CHARS: usize = 120;
const MAX_NOTE_CHARS: usize = 1000;
const MAX_REMINDERS: usize = 2000;

pub fn parse_time(text: &str) -> Result<NaiveTime, String> {
    Some(text)
        .filter(|t| t.len() == 5 && t.as_bytes()[2] == b':')
        .and_then(|t| NaiveTime::parse_from_str(t, "%H:%M").ok())
        .ok_or_else(|| "Giờ nhắc phải có dạng HH:MM".to_string())
}

impl Reminder {
    /// Lần đầu tiên sau ngày `day`.
    pub fn next_occurrence(&self, day: NaiveDate) -> Option<NaiveDate> {
        let start = day.succ_opt()?.max(self.date);
        // Lịch lặp hàng năm âm lịch cách nhau tối đa 13 tháng âm.
        start
            .iter_days()
            .take(400)
            .find(|date| self.occurs_on(*date))
    }

    pub fn occurs_on(&self, date: NaiveDate) -> bool {
        if date == self.date {
            return true;
        }
        if date < self.date {
            return false;
        }
        match self.repeat {
            Repeat::None => false,
            Repeat::SolarYearly => {
                let anchor = (self.date.month(), self.date.day());
                let current = (date.month(), date.day());
                // 29/02 rơi vào 28/02 ở năm không nhuận.
                current == anchor || (anchor == (2, 29) && current == (2, 28) && !date.leap_year())
            }
            Repeat::LunarYearly => {
                let anchor = solar_to_lunar(self.date);
                let current = solar_to_lunar(date);
                if current.leap || current.month != anchor.month {
                    return false;
                }
                // Ngày 30 rơi vào 29 ở tháng thiếu.
                current.day == anchor.day
                    || (anchor.day == 30
                        && current.day == 29
                        && date
                            .succ_opt()
                            .is_some_and(|next| solar_to_lunar(next).day == 1))
            }
        }
    }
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
    let mut now: Vec<Occurrence> = items
        .iter()
        .filter(|r| r.occurs_on(today))
        .map(|r| occurrence(r, today))
        .collect();
    let mut upcoming: Vec<Occurrence> = items
        .iter()
        .filter_map(|r| r.next_occurrence(today).map(|day| occurrence(r, day)))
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
    remind_before: u32,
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
    if !WARNING_MINUTES.contains(&input.remind_before) {
        return Err("Thời gian báo trước không hợp lệ".into());
    }
    Ok(ValidInput {
        title,
        date: parse_date(&input.date)?,
        time: input.time,
        repeat: input.repeat,
        note,
        remind_before: input.remind_before,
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
}

impl ReminderStore {
    pub fn load(path: PathBuf) -> Self {
        // Đọc dạng byte: file sai mã hóa cũng là file hỏng, không phải lỗi đọc.
        let (items, blocked) = match std::fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(items) => (items, None),
                Err(_) => (Vec::new(), set_aside(&path).err()),
            },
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
            notified_on: None,
            remind_before: valid.remind_before,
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
        self.modify(id, |old| Reminder {
            title: valid.title,
            date: valid.date,
            time: valid.time,
            repeat: valid.repeat,
            note: valid.note,
            notified_on: None,
            remind_before: valid.remind_before,
            updated_at: now,
            ..old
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
    pub fn mark_notified(&mut self, id: &str, date: NaiveDate) -> Result<(), String> {
        let items: Vec<Reminder> = self
            .items
            .iter()
            .map(|r| Reminder {
                notified_on: if r.id == id {
                    Some(date)
                } else {
                    r.notified_on
                },
                ..r.clone()
            })
            .collect();
        let saved = self.commit(items.clone());
        self.items = items;
        saved
    }
}

/// Giữ lại file hỏng với tên khác trước khi cho phép ghi file mới.
fn set_aside(path: &Path) -> Result<(), String> {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let backup = path.with_file_name(format!("reminders.corrupt-{stamp}.json"));
    std::fs::rename(path, backup).map_err(|e| format!("reminders.json bị hỏng: {e}"))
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
            remind_before: 0,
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
            notified_on: None,
            remind_before: 0,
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
    fn warning_time_must_be_one_of_the_offered_choices() {
        let (_dir, mut store) = store();
        let asked = |minutes| ReminderInput {
            remind_before: minutes,
            ..input("Họp", "2026-12-11", Repeat::None)
        };
        assert!(store.add(asked(7), now()).is_err());
        assert_eq!(store.add(asked(30), now()).unwrap().remind_before, 30);
    }

    #[test]
    fn files_saved_before_the_warning_existed_still_load() {
        let old = r#"[{"id":"1","title":"Cũ","date":"2026-12-11","time":"08:00","repeat":"none","updatedAt":"2026-12-01T08:00:00"}]"#;
        let items: Vec<Reminder> = serde_json::from_str(old).unwrap();
        assert_eq!(items[0].remind_before, 0);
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
        assert!(s.mark_notified(&r.id, date(2026, 12, 10)).is_err());
        assert_eq!(s.items()[0].notified_on, Some(date(2026, 12, 10)));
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
