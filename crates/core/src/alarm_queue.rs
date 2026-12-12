//! Hàng đợi lịch đang báo và đang hoãn của Cửa sổ báo (không đụng tới cửa sổ).

use crate::reminders::parse_time;
use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

const SNOOZE_MINUTES: i64 = 5;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlarmItem {
    pub id: String,
    pub date: NaiveDate,
    /// Mức báo: số phút trước giờ hẹn.
    pub offset: u32,
    /// "còn 1 ngày", "còn 30 phút"; rỗng khi đã đến giờ.
    pub lead: String,
    pub title: String,
    pub time: String,
    pub note: String,
    pub lunar_day: u32,
    pub lunar_month: u32,
    pub lunar_leap: bool,
}

impl AlarmItem {
    fn same(&self, other: &AlarmItem) -> bool {
        self.id == other.id && self.date == other.date
    }

    /// Cùng lần hẹn và gần giờ hẹn ít nhất bằng `other`.
    fn covers(&self, other: &AlarmItem) -> bool {
        self.same(other) && self.offset <= other.offset
    }
}

/// Thời gian còn lại tới giờ hẹn, làm tròn lên theo phút.
pub fn lead(date: NaiveDate, time: &str, now: NaiveDateTime) -> String {
    let Ok(time) = parse_time(time) else {
        return String::new();
    };
    let seconds = (date.and_time(time) - now).num_seconds();
    if seconds <= 0 {
        return String::new();
    }
    let minutes = (seconds + 59) / 60;
    let (days, hours, rest) = (minutes / 1440, minutes % 1440 / 60, minutes % 60);
    match (days, hours, rest) {
        (0, 0, m) => format!("còn {m} phút"),
        (0, h, 0) => format!("còn {h} giờ"),
        (0, h, m) => format!("còn {h} giờ {m} phút"),
        (d, 0, _) => format!("còn {d} ngày"),
        (d, h, _) => format!("còn {d} ngày {h} giờ"),
    }
}

/// Các lịch đang báo và đang hoãn.
#[derive(Default)]
pub struct Queue {
    active: Vec<AlarmItem>,
    snoozed: Vec<(NaiveDateTime, AlarmItem)>,
}

impl Queue {
    pub fn active(&self) -> &[AlarmItem] {
        &self.active
    }

    /// `false` khi lịch này đang được báo hoặc đang hoãn ở mức bằng hay gần hơn.
    /// Giờ hẹn đã đổi hoặc tới mức gần hơn thì báo lại.
    pub fn push(&mut self, item: AlarmItem) -> bool {
        let is_waiting = self
            .snoozed
            .iter()
            .any(|(_, s)| s.covers(&item) && s.time == item.time);
        // Lần nhắc mới hơn của cùng một chuỗi lặp thay lần cũ còn bỏ ngỏ.
        let is_outdated = self
            .active
            .iter()
            .any(|a| a.id == item.id && a.date > item.date);
        if is_waiting || is_outdated || self.active.iter().any(|a| a.covers(&item)) {
            return false;
        }
        self.snoozed
            .retain(|(_, s)| !(s.id == item.id && s.date <= item.date));
        self.active.retain(|a| a.id != item.id);
        self.active.push(item);
        true
    }

    /// `None` tắt tất cả; trả về những lịch vừa tắt.
    pub fn dismiss(&mut self, id: Option<&str>) -> Vec<AlarmItem> {
        let (kept, gone) = self
            .active
            .drain(..)
            .partition(|a| id.is_some_and(|id| a.id != id));
        self.active = kept;
        gone
    }

    pub fn snooze(&mut self, now: NaiveDateTime) {
        let until = now + chrono::Duration::minutes(SNOOZE_MINUTES);
        self.snoozed
            .extend(self.active.drain(..).map(|item| (until, item)));
    }

    /// Đưa lịch hết hạn hoãn trở lại với nội dung mới nhất; `None` thì bỏ.
    pub fn wake(
        &mut self,
        now: NaiveDateTime,
        current: impl Fn(&AlarmItem) -> Option<AlarmItem>,
    ) -> bool {
        let (due, waiting): (Vec<_>, Vec<_>) =
            self.snoozed.drain(..).partition(|(until, _)| *until <= now);
        self.snoozed = waiting;
        let mut woke = false;
        for item in due.iter().filter_map(|(_, item)| current(item)) {
            woke |= self.push(item);
        }
        woke
    }

    /// Tính lại thời gian còn lại của các lịch đang báo; `true` khi có chữ đổi.
    pub fn refresh(&mut self, now: NaiveDateTime) -> bool {
        let mut changed = false;
        for item in &mut self.active {
            let left = lead(item.date, &item.time, now);
            changed |= left != item.lead;
            item.lead = left;
        }
        changed
    }

    pub fn take_active(&mut self) -> Vec<AlarmItem> {
        std::mem::take(&mut self.active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str) -> AlarmItem {
        AlarmItem {
            id: id.into(),
            date: NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            offset: 0,
            lead: String::new(),
            title: id.into(),
            time: "09:00".into(),
            note: String::new(),
            lunar_day: 2,
            lunar_month: 11,
            lunar_leap: false,
        }
    }

    fn at(minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 10)
            .unwrap()
            .and_hms_opt(9, minute, 0)
            .unwrap()
    }

    fn ids(queue: &Queue) -> Vec<&str> {
        queue.active().iter().map(|a| a.id.as_str()).collect()
    }

    fn keep(item: &AlarmItem) -> Option<AlarmItem> {
        Some(item.clone())
    }

    #[test]
    fn the_same_appointment_is_queued_once() {
        let mut queue = Queue::default();
        assert!(queue.push(item("a")));
        assert!(!queue.push(item("a")));
        assert!(queue.push(item("b")));
        assert_eq!(ids(&queue), ["a", "b"]);
    }

    #[test]
    fn a_new_day_of_a_repeating_reminder_replaces_the_unanswered_one() {
        let on = |day: u32| AlarmItem {
            date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            ..item("a")
        };
        let mut queue = Queue::default();
        queue.push(on(10));
        assert!(queue.push(on(11)));
        assert_eq!(queue.active().len(), 1);
        assert_eq!(queue.active()[0].date, on(11).date);
        assert!(!queue.push(on(10)), "ngày cũ không quay lại");
        queue.snooze(at(0));
        assert!(queue.push(on(12)));
        assert!(!queue.wake(at(6), keep), "bản hoãn của ngày cũ đã bỏ");
        assert_eq!(queue.active().len(), 1);
    }

    #[test]
    fn dismissing_removes_one_or_all() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        queue.dismiss(Some("a"));
        assert_eq!(ids(&queue), ["b"]);
        queue.dismiss(Some("không có"));
        assert_eq!(ids(&queue), ["b"]);
        queue.dismiss(None);
        assert!(queue.active().is_empty());
    }

    #[test]
    fn snoozed_appointments_come_back_after_five_minutes() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.snooze(at(0));
        assert!(queue.active().is_empty());
        assert!(!queue.wake(at(4), keep));
        assert!(queue.wake(at(5), keep));
        assert_eq!(ids(&queue), ["a"]);
        assert!(!queue.wake(at(30), keep));
    }

    #[test]
    fn a_snoozed_appointment_that_is_gone_does_not_return() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        queue.snooze(at(0));
        assert!(queue.wake(at(6), |item| (item.id == "b").then(|| item.clone())));
        assert_eq!(ids(&queue), ["b"]);
    }

    #[test]
    fn dismissing_hands_back_what_was_dismissed() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        assert_eq!(queue.dismiss(Some("b")), [item("b")]);
        assert_eq!(queue.dismiss(None), [item("a")]);
    }

    #[test]
    fn a_snoozed_appointment_waits_unless_its_time_changes() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.snooze(at(0));
        // Luồng nền vẫn thấy lịch đến hạn vì chưa được tắt.
        assert!(!queue.push(item("a")));
        let moved = AlarmItem {
            time: "09:02".into(),
            ..item("a")
        };
        assert!(queue.push(moved));
        assert!(!queue.wake(at(30), keep));
    }

    #[test]
    fn waking_shows_the_latest_text() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.snooze(at(0));
        let renamed = |old: &AlarmItem| {
            Some(AlarmItem {
                title: "mới".into(),
                ..old.clone()
            })
        };
        assert!(queue.wake(at(5), renamed));
        assert_eq!(queue.active()[0].title, "mới");
    }

    fn level(offset: u32) -> AlarmItem {
        AlarmItem {
            offset,
            ..item("a")
        }
    }

    #[test]
    fn a_nearer_warning_replaces_the_one_still_waiting() {
        let mut queue = Queue::default();
        queue.push(level(1440));
        assert!(queue.push(level(30)));
        assert_eq!(queue.active(), [level(30)]);
        // Mức xa hơn đến sau thì bỏ qua.
        assert!(!queue.push(level(1440)));
        queue.snooze(at(0));
        assert!(!queue.push(level(30)));
        assert!(queue.push(level(0)));
        assert_eq!(queue.active(), [level(0)]);
        assert!(!queue.wake(at(30), keep));
    }

    #[test]
    fn the_time_left_keeps_counting_while_the_alarm_is_up() {
        let mut queue = Queue::default();
        queue.push(AlarmItem {
            time: "09:30".into(),
            lead: "còn 30 phút".into(),
            ..item("a")
        });
        assert!(queue.refresh(at(10)));
        assert_eq!(queue.active()[0].lead, "còn 20 phút");
        assert!(!queue.refresh(at(10)));
        assert!(queue.refresh(at(40)));
        assert_eq!(queue.active()[0].lead, "");
    }

    #[test]
    fn the_lead_says_how_long_is_left() {
        let appointment = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        let from = |day: u32, hour: u32, minute: u32| {
            let now = NaiveDate::from_ymd_opt(2026, 12, day)
                .unwrap()
                .and_hms_opt(hour, minute, 20)
                .unwrap();
            lead(appointment, "09:00", now)
        };
        assert_eq!(from(10, 9, 0), "còn 2 ngày");
        assert_eq!(from(11, 9, 0), "còn 1 ngày");
        assert_eq!(from(11, 6, 0), "còn 1 ngày 3 giờ");
        assert_eq!(from(12, 8, 0), "còn 1 giờ");
        assert_eq!(from(12, 7, 45), "còn 1 giờ 15 phút");
        assert_eq!(from(12, 8, 30), "còn 30 phút");
        assert_eq!(from(12, 9, 0), "");
        assert_eq!(from(12, 11, 0), "");
    }
}
