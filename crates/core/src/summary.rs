//! Tóm tắt nhắc nhở cho khay hệ thống (chữ trong menu và tooltip).

use crate::reminders::{Agenda, Occurrence};
use chrono::NaiveTime;

const APP_NAME: &str = "Lịch Âm Dương";
const TITLE_CHARS: usize = 40;
const TODAY_SHOWN: usize = 10;

/// Phần nhắc nhở hiển thị ở khay.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Summary {
    pub next: Option<String>,
    pub today: Vec<String>,
    /// Số lịch hôm nay, kể cả phần không liệt kê trong menu.
    pub today_total: usize,
}

pub fn short(title: &str) -> String {
    if title.chars().count() <= TITLE_CHARS {
        return title.to_string();
    }
    let cut: String = title.chars().take(TITLE_CHARS - 1).collect();
    format!("{cut}…")
}

/// Menu Windows hiểu `&` là phím tắt nên phải nhân đôi.
pub fn menu_text(text: &str) -> String {
    text.replace('&', "&&")
}

pub fn line(o: &Occurrence) -> String {
    format!("{} {}", o.reminder.time, short(&o.reminder.title))
}

pub fn summarize(agenda: &Agenda, now: NaiveTime) -> Summary {
    let now = now.format("%H:%M").to_string();
    let later_today = agenda
        .today
        .iter()
        .find(|o| !o.done && o.reminder.time >= now)
        .map(line);
    let next = later_today.or_else(|| {
        let ahead = agenda.upcoming.iter().find(|o| !o.done)?;
        Some(format!("{} {}", ahead.occurs.format("%d/%m"), line(ahead)))
    });
    let today = agenda
        .today
        .iter()
        .take(TODAY_SHOWN)
        .map(|o| {
            let mark = if o.done { " ✓" } else { "" };
            format!("{}{mark}", line(o))
        })
        .collect();
    Summary {
        next,
        today,
        today_total: agenda.today.len(),
    }
}

pub fn tooltip(summary: &Summary) -> String {
    match &summary.next {
        Some(next) => format!("{APP_NAME}\nNhắc kế tiếp: {next}"),
        None => APP_NAME.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reminders::{agenda, Reminder, Repeat};
    use chrono::{NaiveDate, NaiveTime};

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn item(title: &str, d: u32, time: &str, done: bool) -> Reminder {
        Reminder {
            id: title.into(),
            title: title.into(),
            date: day(d),
            time: time.into(),
            repeat: Repeat::None,
            note: String::new(),
            done_dates: if done { vec![day(d)] } else { vec![] },
            warnings: vec![0],
            notified: vec![],
            updated_at: day(1).and_hms_opt(0, 0, 0).unwrap(),
        }
    }

    fn at(items: &[Reminder], hour: u32) -> Summary {
        let now = NaiveTime::from_hms_opt(hour, 0, 0).unwrap();
        summarize(&agenda(items, day(10)), now)
    }

    #[test]
    fn next_appointment_is_the_first_one_still_ahead() {
        let items = [
            item("Họp", 10, "09:00", false),
            item("Khám", 10, "14:00", false),
            item("Đã xong", 10, "15:00", true),
            item("Giỗ", 12, "08:00", false),
        ];
        assert_eq!(at(&items, 8).next.as_deref(), Some("09:00 Họp"));
        assert_eq!(at(&items, 10).next.as_deref(), Some("14:00 Khám"));
        assert_eq!(at(&items, 16).next.as_deref(), Some("12/12 08:00 Giỗ"));
        assert_eq!(
            at(&items, 8).today,
            ["09:00 Họp", "14:00 Khám", "15:00 Đã xong ✓"]
        );
        assert_eq!(at(&[], 8).next, None);
    }

    #[test]
    fn counts_every_appointment_today_even_beyond_the_menu_limit() {
        let items: Vec<_> = (0..12)
            .map(|i| item(&format!("Họp {i}"), 10, "09:00", false))
            .collect();
        let summary = at(&items, 8);
        assert_eq!((summary.today.len(), summary.today_total), (10, 12));
    }

    #[test]
    fn long_or_special_titles_are_safe_for_a_menu() {
        let long = "R&D ".repeat(30);
        let summary = at(&[item(&long, 10, "09:00", false)], 8);
        let shown = &summary.today[0];
        assert!(shown.ends_with('…') && shown.chars().count() <= 48);
        assert_eq!(menu_text("R&D"), "R&&D");
        // Windows cắt chú thích khay ở 127 ký tự.
        assert!(tooltip(&summary).chars().count() <= 127);
    }
}
