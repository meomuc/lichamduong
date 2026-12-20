//! Công việc: danh sách việc có ngày hạn, giờ, việc con, thẻ, lặp lại và nhắc giờ. Lưu ở `tasks.json`.

use crate::reminders::Notice;
use crate::storage::write_atomic;
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_TITLE_CHARS: usize = 120;
pub const MAX_NOTE_CHARS: usize = 1000;
pub const MAX_TASKS: usize = 2000;
pub const MAX_SUBTASKS: usize = 50;
pub const MAX_TAGS: usize = 10;
pub const MAX_TAG_CHARS: usize = 30;
/// Danh sách mặc định của việc mới.
pub const DEFAULT_LIST: &str = "Công việc";
/// Giờ dùng để nhắc khi việc có ngày nhưng không có giờ.
pub const DEFAULT_ALARM_TIME: &str = "09:00";
/// Mức nhắc trước giờ hẹn, tính bằng phút.
pub const REMIND_MINUTES: [u32; 5] = [0, 10, 30, 60, 1440];
/// Số mức nhắc đã đổ giữ lại cho mỗi việc.
const MAX_NOTIFIED: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskRepeat {
    #[default]
    None,
    Daily,
    Weekly,
    Monthly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Subtask {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub note: String,
    #[serde(default = "default_list")]
    pub list: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Ngày hạn; với việc lặp lại là ngày của lần đầu tiên.
    #[serde(default)]
    pub due: Option<NaiveDate>,
    /// `HH:MM`, không có thì dùng `DEFAULT_ALARM_TIME` khi nhắc.
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default)]
    pub repeat: TaskRepeat,
    /// Nhắc trước giờ hẹn, theo phút.
    #[serde(default)]
    pub warnings: Vec<u32>,
    /// Việc không lặp lại đã xong.
    #[serde(default)]
    pub done: bool,
    /// Các lần lặp lại đã xong.
    #[serde(default)]
    pub done_dates: Vec<NaiveDate>,
    #[serde(default)]
    pub subtasks: Vec<Subtask>,
    /// Mức nhắc đã đổ chuông cho từng lần.
    #[serde(default)]
    pub notified: Vec<Notice>,
    pub updated_at: NaiveDateTime,
}

/// Mã mới, duy nhất qua các lần chạy: thời gian, nano giây và bộ đếm.
fn new_id(now: NaiveDateTime) -> String {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!(
        "{:x}-{nanos:x}-{}",
        now.and_utc().timestamp(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    )
}

fn default_list() -> String {
    DEFAULT_LIST.into()
}

/// Dữ liệu người dùng nhập, còn chữ thô.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskInput {
    pub title: String,
    pub note: String,
    pub list: String,
    /// Thẻ cách nhau bằng dấu phẩy hoặc khoảng trắng; có thể có `#`.
    pub tags: String,
    /// `YYYY-MM-DD`, rỗng là không có ngày.
    pub due: String,
    /// `HH:MM`, rỗng là không có giờ.
    pub time: String,
    pub repeat: TaskRepeat,
    pub warnings: Vec<u32>,
    pub subtasks: Vec<String>,
}

/// Việc đã kiểm tra, sẵn sàng lưu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskFields {
    pub title: String,
    pub note: String,
    pub list: String,
    pub tags: Vec<String>,
    pub due: Option<NaiveDate>,
    pub time: Option<String>,
    pub repeat: TaskRepeat,
    pub warnings: Vec<u32>,
    pub subtasks: Vec<String>,
}

/// Kiểm tra và làm sạch dữ liệu người dùng nhập.
pub fn validate(input: TaskInput) -> Result<TaskFields, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Tên việc không được để trống".into());
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(format!("Tên việc tối đa {MAX_TITLE_CHARS} ký tự"));
    }
    let note = input.note.trim().to_string();
    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(format!("Ghi chú tối đa {MAX_NOTE_CHARS} ký tự"));
    }
    let list = match input.list.trim() {
        "" => DEFAULT_LIST.to_string(),
        name if name.chars().count() > MAX_TITLE_CHARS => {
            return Err(format!("Tên danh sách tối đa {MAX_TITLE_CHARS} ký tự"));
        }
        name => name.to_string(),
    };
    let tags = normalize_tags(&input.tags)?;
    let due = match input.due.trim() {
        "" => None,
        text => Some(
            NaiveDate::parse_from_str(text, "%Y-%m-%d")
                .map_err(|_| "Ngày hạn phải có dạng YYYY-MM-DD và là ngày có thật".to_string())?,
        ),
    };
    let time = match input.time.trim() {
        "" => None,
        text => {
            let parsed = NaiveTime::parse_from_str(text, "%H:%M")
                .map_err(|_| "Giờ phải có dạng HH:MM".to_string())?;
            Some(parsed.format("%H:%M").to_string())
        }
    };
    if due.is_none() && (input.repeat != TaskRepeat::None || !input.warnings.is_empty()) {
        return Err("Việc lặp lại hoặc có nhắc giờ cần có ngày hạn".into());
    }
    let mut warnings = input.warnings;
    warnings.sort_unstable();
    warnings.dedup();
    if warnings
        .iter()
        .any(|minutes| !REMIND_MINUTES.contains(minutes))
    {
        return Err("Mức nhắc không hợp lệ".into());
    }
    let subtasks: Vec<String> = input
        .subtasks
        .iter()
        .map(|text| text.trim())
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .collect();
    if subtasks.len() > MAX_SUBTASKS {
        return Err(format!("Mỗi việc tối đa {MAX_SUBTASKS} việc con"));
    }
    if subtasks
        .iter()
        .any(|text| text.chars().count() > MAX_TITLE_CHARS)
    {
        return Err(format!("Việc con tối đa {MAX_TITLE_CHARS} ký tự"));
    }
    Ok(TaskFields {
        title: title.to_string(),
        note,
        list,
        tags,
        due,
        time,
        repeat: input.repeat,
        warnings,
        subtasks,
    })
}

/// Tách và chuẩn hóa thẻ: bỏ `#`, chữ thường, khoảng trắng thành `-`, bỏ trùng.
pub fn normalize_tags(text: &str) -> Result<Vec<String>, String> {
    let mut tags: Vec<String> = Vec::new();
    for piece in text.split(['#', ',']) {
        let tag = piece
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-")
            .to_lowercase();
        if tag.is_empty() || tags.contains(&tag) {
            continue;
        }
        if tag.chars().count() > MAX_TAG_CHARS {
            return Err(format!("Thẻ tối đa {MAX_TAG_CHARS} ký tự"));
        }
        tags.push(tag);
    }
    if tags.len() > MAX_TAGS {
        return Err(format!("Tối đa {MAX_TAGS} thẻ cho mỗi việc"));
    }
    Ok(tags)
}

impl Task {
    /// Việc có lần xảy ra vào `day` không (không tính đã xong).
    pub fn occurs_on(&self, day: NaiveDate) -> bool {
        let Some(due) = self.due else {
            return false;
        };
        if day < due {
            return false;
        }
        match self.repeat {
            TaskRepeat::None => day == due,
            TaskRepeat::Daily => true,
            TaskRepeat::Weekly => day.weekday() == due.weekday(),
            TaskRepeat::Monthly => day.day() == due.day(),
        }
    }

    /// Đã xong ở lần `day` chưa.
    pub fn done_on(&self, day: NaiveDate) -> bool {
        match self.repeat {
            TaskRepeat::None => self.done,
            _ => self.done_dates.contains(&day),
        }
    }

    /// Giờ dùng để nhắc.
    pub fn alarm_time(&self) -> NaiveTime {
        let fallback = NaiveTime::parse_from_str(DEFAULT_ALARM_TIME, "%H:%M")
            .expect("giờ mặc định luôn hợp lệ");
        self.time
            .as_deref()
            .and_then(|text| NaiveTime::parse_from_str(text, "%H:%M").ok())
            .unwrap_or(fallback)
    }

    /// Các mức nhắc phải đổ chuông lúc `now` cho lần `date` và chưa đổ.
    pub fn alarms_due(&self, now: NaiveDateTime) -> Vec<(NaiveDate, u32)> {
        if self.due.is_none() || self.warnings.is_empty() {
            return Vec::new();
        }
        let today = now.date();
        let alarm = self.alarm_time();
        // Mức nhắc trước một ngày có thể rơi vào hôm nay cho việc của ngày mai.
        let candidates = [today, today.succ_opt().unwrap_or(today)];
        let mut ringing = Vec::new();
        for date in candidates {
            if !self.occurs_on(date) || self.done_on(date) {
                continue;
            }
            for &offset in &self.warnings {
                let fire_at = date.and_time(alarm) - chrono::Duration::minutes(i64::from(offset));
                let notified = self
                    .notified
                    .iter()
                    .any(|n| n.date == date && n.offset == offset);
                if now >= fire_at && !notified {
                    ringing.push((date, offset));
                }
            }
        }
        ringing
    }
}

/// Kho việc, ghi xuống đĩa trước rồi mới cập nhật bộ nhớ.
pub struct TaskStore {
    path: PathBuf,
    items: Vec<Task>,
    /// Không đọc được file: không ghi đè.
    blocked: Option<String>,
}

impl TaskStore {
    pub fn load(path: PathBuf) -> Self {
        let (items, blocked) = match std::fs::read(&path) {
            Ok(bytes) => {
                // Notepad thêm BOM khi người dùng sửa tay: không phải file hỏng.
                let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
                match serde_json::from_slice::<Vec<Task>>(text) {
                    Ok(items) => (items, None),
                    Err(_) => (
                        Vec::new(),
                        Some("tasks.json bị lỗi định dạng nên không được ghi đè. Sửa hoặc đổi tên file rồi mở lại.".to_string()),
                    ),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Vec::new(), None),
            Err(e) => (Vec::new(), Some(format!("Không đọc được tasks.json: {e}"))),
        };
        Self {
            path,
            items,
            blocked,
        }
    }

    /// Ghi xuống đĩa trước, chỉ cập nhật bộ nhớ khi ghi thành công.
    fn commit(&mut self, items: Vec<Task>) -> Result<(), String> {
        if let Some(reason) = &self.blocked {
            return Err(reason.clone());
        }
        if items.len() > MAX_TASKS {
            return Err(format!("Tối đa {MAX_TASKS} việc"));
        }
        let bytes = serde_json::to_vec_pretty(&items).map_err(|e| e.to_string())?;
        write_atomic(&self.path, &bytes).map_err(|e| format!("Không lưu được công việc: {e}"))?;
        self.items = items;
        Ok(())
    }

    pub fn items(&self) -> &[Task] {
        &self.items
    }

    pub fn blocked(&self) -> Option<&str> {
        self.blocked.as_deref()
    }

    pub fn add(&mut self, input: TaskInput, now: NaiveDateTime) -> Result<Task, String> {
        let fields = validate(input)?;
        let task = Task {
            id: new_id(now),
            title: fields.title,
            note: fields.note,
            list: fields.list,
            tags: fields.tags,
            due: fields.due,
            time: fields.time,
            repeat: fields.repeat,
            warnings: fields.warnings,
            done: false,
            done_dates: Vec::new(),
            subtasks: fields
                .subtasks
                .into_iter()
                .map(|title| Subtask {
                    id: new_id(now),
                    title,
                    done: false,
                })
                .collect(),
            notified: Vec::new(),
            updated_at: now,
        };
        let mut items = self.items.clone();
        items.push(task.clone());
        self.commit(items)?;
        Ok(task)
    }

    pub fn update(&mut self, id: &str, input: TaskInput, now: NaiveDateTime) -> Result<(), String> {
        let fields = validate(input)?;
        let mut items = self.items.clone();
        let task = items
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("Không tìm thấy việc")?;
        let schedule_changed = task.due != fields.due
            || task.time != fields.time
            || task.repeat != fields.repeat
            || task.warnings != fields.warnings;
        // Việc con giữ trạng thái xong theo vị trí; việc con mới có mã mới.
        let previous = std::mem::take(&mut task.subtasks);
        task.subtasks = fields
            .subtasks
            .into_iter()
            .enumerate()
            .map(|(index, title)| match previous.get(index) {
                Some(old) => Subtask {
                    id: old.id.clone(),
                    title,
                    done: old.done,
                },
                None => Subtask {
                    id: new_id(now),
                    title,
                    done: false,
                },
            })
            .collect();
        if schedule_changed {
            task.notified.clear();
        }
        task.title = fields.title;
        task.note = fields.note;
        task.list = fields.list;
        task.tags = fields.tags;
        task.due = fields.due;
        task.time = fields.time;
        task.repeat = fields.repeat;
        task.warnings = fields.warnings;
        task.updated_at = now;
        self.commit(items)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        let mut items = self.items.clone();
        let before = items.len();
        items.retain(|t| t.id != id);
        if items.len() == before {
            return Err("Không tìm thấy việc".into());
        }
        self.commit(items)
    }

    /// Đổi trạng thái xong: việc không lặp đổi cờ, việc lặp đổi lần `day`.
    pub fn set_done(
        &mut self,
        id: &str,
        day: NaiveDate,
        done: bool,
        now: NaiveDateTime,
    ) -> Result<(), String> {
        let mut items = self.items.clone();
        let task = items
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("Không tìm thấy việc")?;
        match task.repeat {
            TaskRepeat::None => task.done = done,
            _ => {
                task.done_dates.retain(|d| *d != day);
                if done {
                    task.done_dates.push(day);
                }
            }
        }
        task.updated_at = now;
        self.commit(items)
    }

    pub fn set_subtask(
        &mut self,
        id: &str,
        subtask: &str,
        done: bool,
        now: NaiveDateTime,
    ) -> Result<(), String> {
        let mut items = self.items.clone();
        let task = items
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("Không tìm thấy việc")?;
        let item = task
            .subtasks
            .iter_mut()
            .find(|s| s.id == subtask)
            .ok_or("Không tìm thấy việc con")?;
        item.done = done;
        task.updated_at = now;
        self.commit(items)
    }

    /// Ghi nhận đã đổ chuông cho mức `offset` của lần `date`.
    pub fn mark_notified(&mut self, id: &str, date: NaiveDate, offset: u32) -> Result<(), String> {
        let mut items = self.items.clone();
        let task = items
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or("Không tìm thấy việc")?;
        if !task
            .notified
            .iter()
            .any(|n| n.date == date && n.offset == offset)
        {
            task.notified.push(Notice { date, offset });
            if task.notified.len() > MAX_NOTIFIED {
                task.notified.remove(0);
            }
        }
        self.commit(items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    fn at(d: NaiveDate, h: u32, m: u32) -> NaiveDateTime {
        d.and_hms_opt(h, m, 0).unwrap()
    }
    fn input(title: &str) -> TaskInput {
        TaskInput {
            title: title.into(),
            list: DEFAULT_LIST.into(),
            ..TaskInput::default()
        }
    }
    fn store() -> (tempfile::TempDir, TaskStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = TaskStore::load(dir.path().join("tasks.json"));
        (dir, store)
    }

    #[test]
    fn a_title_is_required_and_trimmed_and_has_a_limit() {
        assert!(validate(input("   ")).is_err());
        assert_eq!(validate(input("  Gọi mẹ  ")).unwrap().title, "Gọi mẹ");
        assert!(validate(input(&"a".repeat(MAX_TITLE_CHARS + 1))).is_err());
    }

    #[test]
    fn dates_and_times_are_checked() {
        let mut bad = input("Việc");
        bad.due = "2026-02-30".into();
        assert!(validate(bad).is_err());
        let mut no_day = input("Việc");
        no_day.time = "18:30".into();
        assert_eq!(validate(no_day).unwrap().time.as_deref(), Some("18:30"));
        let mut bad_time = input("Việc");
        bad_time.due = "2026-12-18".into();
        bad_time.time = "6h30".into();
        assert!(validate(bad_time).is_err());
    }

    #[test]
    fn repeat_and_reminders_need_a_day() {
        let mut repeat = input("Việc");
        repeat.repeat = TaskRepeat::Weekly;
        assert!(validate(repeat).is_err());
        let mut remind = input("Việc");
        remind.warnings = vec![30];
        assert!(validate(remind).is_err());
        let mut odd = input("Việc");
        odd.due = "2026-12-18".into();
        odd.warnings = vec![17];
        assert!(validate(odd).is_err());
    }

    #[test]
    fn tags_are_cleaned_and_deduplicated() {
        assert_eq!(
            normalize_tags("#Mua sắm, gấp  #GẤP").unwrap(),
            vec!["mua-sắm".to_string(), "gấp".to_string()]
        );
        let many = (0..=MAX_TAGS)
            .map(|i| format!("t{i}"))
            .collect::<Vec<_>>()
            .join(",");
        assert!(normalize_tags(&many).is_err());
    }

    #[test]
    fn subtasks_are_limited_and_blank_ones_dropped() {
        let mut task = input("Việc");
        task.subtasks = vec!["Mua trứng".into(), "  ".into(), "Mua gạo".into()];
        assert_eq!(
            validate(task.clone()).unwrap().subtasks,
            ["Mua trứng", "Mua gạo"]
        );
        task.subtasks = (0..=MAX_SUBTASKS).map(|i| format!("v{i}")).collect();
        assert!(validate(task).is_err());
    }

    #[test]
    fn a_daily_task_is_due_every_day_from_its_first_day() {
        let mut t = input("Uống thuốc");
        t.due = "2026-12-18".into();
        t.repeat = TaskRepeat::Daily;
        let (_d, mut s) = store();
        let task = s.add(t, at(day(2026, 12, 1), 8, 0)).unwrap();
        assert!(!task.occurs_on(day(2026, 12, 17)));
        assert!(task.occurs_on(day(2026, 12, 18)));
        assert!(task.occurs_on(day(2027, 1, 3)));
    }

    #[test]
    fn a_weekly_task_keeps_its_weekday_and_a_monthly_one_its_day() {
        let (_d, mut s) = store();
        let mut weekly = input("Họp");
        weekly.due = "2026-12-14".into(); // Thứ Hai
        weekly.repeat = TaskRepeat::Weekly;
        let w = s.add(weekly, at(day(2026, 12, 1), 8, 0)).unwrap();
        assert!(w.occurs_on(day(2026, 12, 21)));
        assert!(!w.occurs_on(day(2026, 12, 22)));
        let mut monthly = input("Đóng tiền");
        monthly.due = "2026-01-31".into();
        monthly.repeat = TaskRepeat::Monthly;
        let m = s.add(monthly, at(day(2026, 12, 1), 8, 0)).unwrap();
        assert!(m.occurs_on(day(2026, 12, 31)));
        assert!(
            !m.occurs_on(day(2026, 2, 28)),
            "ngày 31 không có trong tháng 2"
        );
    }

    #[test]
    fn finishing_a_repeat_marks_only_that_day() {
        let (_d, mut s) = store();
        let mut t = input("Uống thuốc");
        t.due = "2026-12-18".into();
        t.repeat = TaskRepeat::Daily;
        let task = s.add(t, at(day(2026, 12, 1), 8, 0)).unwrap();
        s.set_done(
            &task.id,
            day(2026, 12, 18),
            true,
            at(day(2026, 12, 18), 8, 0),
        )
        .unwrap();
        let after = &s.items()[0];
        assert!(after.done_on(day(2026, 12, 18)));
        assert!(!after.done_on(day(2026, 12, 19)));
        assert!(!after.done, "việc lặp không đổi cờ xong chung");
    }

    #[test]
    fn data_survives_a_restart_and_a_broken_file_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tasks.json");
        let mut s = TaskStore::load(path.clone());
        s.add(input("Gọi mẹ"), at(day(2026, 12, 18), 8, 0)).unwrap();
        assert_eq!(TaskStore::load(path.clone()).items()[0].title, "Gọi mẹ");
        std::fs::write(&path, "{ hỏng").unwrap();
        let mut broken = TaskStore::load(path.clone());
        assert!(broken.blocked().is_some());
        assert!(broken.add(input("x"), at(day(2026, 12, 18), 8, 0)).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ hỏng");
    }

    #[test]
    fn a_reminder_rings_once_before_the_time_and_not_after_done() {
        let (_d, mut s) = store();
        let mut t = input("Đi chợ");
        t.due = "2026-12-18".into();
        t.time = "18:30".into();
        t.warnings = vec![30];
        let task = s.add(t, at(day(2026, 12, 18), 8, 0)).unwrap();
        assert!(task.alarms_due(at(day(2026, 12, 18), 17, 59)).is_empty());
        assert_eq!(
            task.alarms_due(at(day(2026, 12, 18), 18, 0)),
            vec![(day(2026, 12, 18), 30)]
        );
        s.mark_notified(&task.id, day(2026, 12, 18), 30).unwrap();
        let after = s.items()[0].clone();
        assert!(after.alarms_due(at(day(2026, 12, 18), 18, 5)).is_empty());
        s.set_done(
            &task.id,
            day(2026, 12, 18),
            true,
            at(day(2026, 12, 18), 18, 6),
        )
        .unwrap();
        let done = s.items()[0].clone();
        assert!(done.alarms_due(at(day(2026, 12, 18), 18, 10)).is_empty());
    }

    #[test]
    fn a_task_without_a_time_reminds_at_nine() {
        let mut t = input("Nộp hồ sơ");
        t.due = "2026-12-18".into();
        t.warnings = vec![60];
        let (_d, mut s) = store();
        let task = s.add(t, at(day(2026, 12, 18), 6, 0)).unwrap();
        assert_eq!(task.alarm_time(), NaiveTime::from_hms_opt(9, 0, 0).unwrap());
        assert_eq!(
            task.alarms_due(at(day(2026, 12, 18), 8, 0)),
            vec![(day(2026, 12, 18), 60)]
        );
    }

    #[test]
    fn an_update_keeps_the_done_state_of_subtasks_at_the_same_place() {
        let (_d, mut s) = store();
        let mut t = input("Đi chợ");
        t.subtasks = vec!["Mua trứng".into(), "Mua gạo".into()];
        let task = s.add(t, at(day(2026, 12, 18), 8, 0)).unwrap();
        s.set_subtask(
            &task.id,
            &task.subtasks[0].id,
            true,
            at(day(2026, 12, 18), 8, 1),
        )
        .unwrap();
        let mut edit = input("Đi chợ sáng");
        edit.subtasks = vec!["Mua trứng vịt".into(), "Mua gạo".into(), "Mua muối".into()];
        s.update(&task.id, edit, at(day(2026, 12, 18), 8, 2))
            .unwrap();
        let after = &s.items()[0];
        assert_eq!(after.title, "Đi chợ sáng");
        assert!(after.subtasks[0].done && !after.subtasks[1].done && !after.subtasks[2].done);
        assert_eq!(after.subtasks[0].title, "Mua trứng vịt");
    }
}
