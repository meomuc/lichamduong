//! Biểu mẫu nhắc nhở: kiểm tra, chuẩn hóa giờ, kiểu lặp, mức báo trước. Viết lại từ `src/reminder/form.ts`
//! (cùng bộ test), để app native dùng chung một nguồn sự thật với phần kiểm tra ở `reminders.rs`.

use crate::reminders::{Occurrence, ReminderInput, Repeat};
use chrono::NaiveDate;

/// Nhắc nhở đang được sửa: nhớ ngày gốc của chuỗi và lần đang xem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editing {
    pub id: String,
    /// Ngày đầu của chuỗi.
    pub date: NaiveDate,
    /// Lần xảy ra đang sửa.
    pub occurs: NaiveDate,
    pub repeat: Repeat,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// `None` khi đang thêm mới.
    pub editing: Option<Editing>,
    pub title: String,
    pub time: String,
    pub repeat: Repeat,
    pub note: String,
    /// Các mức báo, tính bằng phút trước giờ hẹn.
    pub warnings: Vec<u32>,
}

impl Default for Draft {
    fn default() -> Self {
        Self {
            editing: None,
            title: String::new(),
            time: "08:00".into(),
            repeat: Repeat::None,
            note: String::new(),
            warnings: vec![0],
        }
    }
}

const MINUTES_PER_DAY: u32 = 1440;

pub const WARNINGS: [(u32, &str); 7] = [
    (0, "Đúng giờ"),
    (5, "5 phút"),
    (10, "10 phút"),
    (30, "30 phút"),
    (60, "1 giờ"),
    (1440, "1 ngày"),
    (2880, "2 ngày"),
];

/// 5 phút là mức cũ: chỉ hiện ở nhắc nhở đang dùng nó. Việc hằng ngày không báo trước cả ngày.
pub fn warning_choices(selected: &[u32], repeat: Repeat) -> Vec<(u32, &'static str)> {
    WARNINGS
        .iter()
        .copied()
        .filter(|(value, _)| *value != 5 || selected.contains(&5))
        .filter(|(value, _)| repeat != Repeat::Daily || *value < MINUTES_PER_DAY)
        .collect()
}

/// Các mức dùng được với kiểu lặp này.
pub fn warnings_for(repeat: Repeat, selected: &[u32]) -> Vec<u32> {
    if repeat != Repeat::Daily {
        return selected.to_vec();
    }
    let kept: Vec<u32> = selected
        .iter()
        .copied()
        .filter(|v| *v < MINUTES_PER_DAY)
        .collect();
    if kept.is_empty() {
        vec![0]
    } else {
        kept
    }
}

/// Bật hoặc tắt một mức; luôn còn ít nhất một mức.
pub fn toggle_warning(selected: &[u32], value: u32) -> Vec<u32> {
    let mut next: Vec<u32> = if selected.contains(&value) {
        selected.iter().copied().filter(|v| *v != value).collect()
    } else {
        let mut with = selected.to_vec();
        with.push(value);
        with
    };
    next.sort_unstable();
    if next.is_empty() {
        selected.to_vec()
    } else {
        next
    }
}

/// `None` khi chỉ báo đúng giờ, vì đó là mặc định.
pub fn warning_summary(warnings: &[u32]) -> Option<String> {
    if warnings.iter().all(|w| *w == 0) {
        return None;
    }
    Some(
        WARNINGS
            .iter()
            .filter(|(value, _)| warnings.contains(value))
            .map(|(_, label)| label.to_lowercase())
            .collect::<Vec<_>>()
            .join(", "),
    )
}

pub fn repeat_label(repeat: Repeat) -> &'static str {
    match repeat {
        Repeat::None => "Không lặp",
        Repeat::Daily => "Hằng ngày",
        Repeat::Weekly => "Hằng tuần",
        Repeat::SolarMonthly => "Hằng tháng (dương lịch)",
        Repeat::LunarMonthly => "Hằng tháng (âm lịch)",
        Repeat::SolarYearly => "Hằng năm (dương lịch)",
        Repeat::LunarYearly => "Hằng năm (âm lịch)",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cycle {
    None,
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarKind {
    Solar,
    Lunar,
}

pub const CYCLES: [(Cycle, &str, &str); 5] = [
    (Cycle::None, "Không lặp", ""),
    (Cycle::Daily, "Hằng ngày", "ngày"),
    (Cycle::Weekly, "Hằng tuần", "tuần"),
    (Cycle::Monthly, "Hằng tháng", "tháng"),
    (Cycle::Yearly, "Hằng năm", "năm"),
];

/// Chỉ tháng và năm khác nhau giữa lịch dương và lịch âm.
pub fn has_calendar_choice(cycle: Cycle) -> bool {
    matches!(cycle, Cycle::Monthly | Cycle::Yearly)
}

pub fn repeat_of(cycle: Cycle, calendar: CalendarKind) -> Repeat {
    match (cycle, calendar) {
        (Cycle::None, _) => Repeat::None,
        (Cycle::Daily, _) => Repeat::Daily,
        (Cycle::Weekly, _) => Repeat::Weekly,
        (Cycle::Monthly, CalendarKind::Solar) => Repeat::SolarMonthly,
        (Cycle::Monthly, CalendarKind::Lunar) => Repeat::LunarMonthly,
        (Cycle::Yearly, CalendarKind::Solar) => Repeat::SolarYearly,
        (Cycle::Yearly, CalendarKind::Lunar) => Repeat::LunarYearly,
    }
}

pub fn repeat_parts(repeat: Repeat) -> (Cycle, CalendarKind) {
    match repeat {
        Repeat::None => (Cycle::None, CalendarKind::Solar),
        Repeat::Daily => (Cycle::Daily, CalendarKind::Solar),
        Repeat::Weekly => (Cycle::Weekly, CalendarKind::Solar),
        Repeat::SolarMonthly => (Cycle::Monthly, CalendarKind::Solar),
        Repeat::LunarMonthly => (Cycle::Monthly, CalendarKind::Lunar),
        Repeat::SolarYearly => (Cycle::Yearly, CalendarKind::Solar),
        Repeat::LunarYearly => (Cycle::Yearly, CalendarKind::Lunar),
    }
}

/// Khoảng cách tới một ngày sau hôm nay.
pub fn due_label(today: NaiveDate, date: NaiveDate) -> String {
    let days = (date - today).num_days();
    if days == 1 {
        "Ngày mai".to_string()
    } else {
        format!("Còn {days} ngày")
    }
}

fn digits(text: &str, max: usize) -> Option<u32> {
    let ok = !text.is_empty() && text.len() <= max && text.chars().all(|c| c.is_ascii_digit());
    ok.then(|| text.parse().ok()).flatten()
}

/// Nhận "9:5", "930", "7"... và trả `HH:MM`, hoặc `None` nếu không hợp lệ.
pub fn normalize_time(text: &str) -> Option<String> {
    let text = text.trim();
    let (hour, minute) = match text.split_once(':') {
        Some((h, m)) => (digits(h, 2)?, digits(m, 2)?),
        None if text.len() > 2 => {
            let split = text.len().checked_sub(2)?;
            let (h, m) = text.split_at_checked(split)?;
            (digits(h, 2)?, digits(m, 2)?)
        }
        None => (digits(text, 2)?, 0),
    };
    (hour <= 23 && minute <= 59).then(|| format!("{hour:02}:{minute:02}"))
}

/// Lỗi của biểu mẫu, hoặc `None` nếu hợp lệ.
pub fn validate(draft: &Draft) -> Option<&'static str> {
    if draft.title.trim().is_empty() {
        return Some("Hãy nhập tiêu đề sự kiện");
    }
    if normalize_time(&draft.time).is_none() {
        return Some("Giờ nhắc phải có dạng HH:MM (00:00 - 23:59)");
    }
    None
}

pub fn draft_for(item: &Occurrence) -> Draft {
    Draft {
        editing: Some(Editing {
            id: item.reminder.id.clone(),
            date: item.reminder.date,
            occurs: item.occurs,
            repeat: item.reminder.repeat,
        }),
        title: item.reminder.title.clone(),
        time: item.reminder.time.clone(),
        repeat: item.reminder.repeat,
        note: item.reminder.note.clone(),
        warnings: item.reminder.warnings.clone(),
    }
}

/// Đổi ngày thì bỏ chế độ sửa; nội dung đang gõ cho mục mới được giữ.
pub fn after_date_change(draft: Draft) -> Draft {
    if draft.editing.is_some() {
        Draft::default()
    } else {
        draft
    }
}

/// Giữ ngày đầu của chuỗi; đổi kiểu lặp thì tính lại từ lần đang sửa, để mục không rơi vào quá khứ.
fn anchor_of(editing: &Editing, repeat: Repeat) -> NaiveDate {
    if repeat == editing.repeat {
        editing.date
    } else {
        editing.occurs
    }
}

pub fn to_input(draft: &Draft, selected: NaiveDate) -> ReminderInput {
    let date = draft
        .editing
        .as_ref()
        .map_or(selected, |editing| anchor_of(editing, draft.repeat));
    ReminderInput {
        title: draft.title.trim().to_string(),
        date: date.format("%Y-%m-%d").to_string(),
        time: normalize_time(&draft.time).unwrap_or_else(|| draft.time.clone()),
        repeat: draft.repeat,
        note: draft.note.trim().to_string(),
        warnings: warnings_for(draft.repeat, &draft.warnings),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reminders::Reminder;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn saved(repeat: Repeat, date: NaiveDate, occurs: NaiveDate, warnings: Vec<u32>) -> Occurrence {
        Occurrence {
            reminder: Reminder {
                id: "a".into(),
                title: "Giỗ ông".into(),
                date,
                time: "08:00".into(),
                repeat,
                note: String::new(),
                done_dates: Vec::new(),
                warnings,
                notified: Vec::new(),
                updated_at: d(2025, 4, 7).and_hms_opt(0, 0, 0).unwrap(),
            },
            occurs,
            done: false,
        }
    }

    fn giỗ() -> Occurrence {
        saved(
            Repeat::LunarYearly,
            d(2025, 4, 7),
            d(2026, 4, 26),
            vec![10, 1440],
        )
    }

    #[test]
    fn normalizes_loosely_typed_times_to_hh_mm() {
        assert_eq!(normalize_time("9:5").as_deref(), Some("09:05"));
        assert_eq!(normalize_time("930").as_deref(), Some("09:30"));
        assert_eq!(normalize_time("2359").as_deref(), Some("23:59"));
        assert_eq!(normalize_time("7").as_deref(), Some("07:00"));
        assert_eq!(normalize_time("24:00"), None);
        assert_eq!(normalize_time("sáng"), None);
        assert_eq!(normalize_time(""), None);
        // Chuỗi có ký tự nhiều byte không được làm hỏng việc cắt chuỗi.
        assert_eq!(normalize_time("ếếế"), None);
    }

    #[test]
    fn requires_a_title_and_a_valid_time() {
        let blank = Draft {
            title: "  ".into(),
            ..Draft::default()
        };
        assert!(validate(&blank).unwrap().contains("tiêu đề"));
        let bad_time = Draft {
            title: "Họp".into(),
            time: "99".into(),
            ..Draft::default()
        };
        assert!(validate(&bad_time).unwrap().contains("HH:MM"));
        assert_eq!(
            validate(&Draft {
                title: "Họp".into(),
                ..Draft::default()
            }),
            None
        );
    }

    #[test]
    fn a_new_reminder_is_anchored_to_the_selected_date() {
        let draft = Draft {
            title: " Họp ".into(),
            ..Draft::default()
        };
        let input = to_input(&draft, d(2026, 12, 10));
        assert_eq!(input.date, "2026-12-10");
        assert_eq!(input.title, "Họp");
    }

    #[test]
    fn changing_the_date_cancels_an_edit_but_keeps_a_half_typed_new_reminder() {
        assert_eq!(after_date_change(draft_for(&giỗ())), Draft::default());
        let typing = Draft {
            title: "Đang gõ".into(),
            ..Draft::default()
        };
        assert_eq!(after_date_change(typing.clone()), typing);
    }

    #[test]
    fn keeps_the_early_warnings_through_an_edit() {
        assert_eq!(
            to_input(&draft_for(&giỗ()), d(2027, 4, 16)).warnings,
            vec![10, 1440]
        );
        let fresh = Draft {
            title: "Họp".into(),
            ..Draft::default()
        };
        assert_eq!(to_input(&fresh, d(2026, 12, 10)).warnings, vec![0]);
    }

    #[test]
    fn picks_several_warning_levels_but_never_none() {
        assert_eq!(toggle_warning(&[0], 1440), vec![0, 1440]);
        assert_eq!(toggle_warning(&[0, 1440], 30), vec![0, 30, 1440]);
        assert_eq!(toggle_warning(&[0, 30], 0), vec![30]);
        assert_eq!(toggle_warning(&[30], 30), vec![30]);
    }

    #[test]
    fn offers_five_minutes_only_to_appointments_that_already_use_it() {
        let values = |selected: &[u32], repeat| -> Vec<u32> {
            warning_choices(selected, repeat)
                .iter()
                .map(|c| c.0)
                .collect()
        };
        assert_eq!(values(&[0], Repeat::None), vec![0, 10, 30, 60, 1440, 2880]);
        assert_eq!(
            values(&[5], Repeat::None),
            vec![0, 5, 10, 30, 60, 1440, 2880]
        );
    }

    #[test]
    fn summarises_the_warnings_unless_it_is_only_on_time() {
        assert_eq!(warning_summary(&[0]), None);
        assert_eq!(warning_summary(&[30]).as_deref(), Some("30 phút"));
        assert_eq!(
            warning_summary(&[0, 60, 2880]).as_deref(),
            Some("đúng giờ, 1 giờ, 2 ngày")
        );
    }

    #[test]
    fn editing_keeps_the_original_anchor_date_of_a_repeating_reminder() {
        assert_eq!(
            to_input(&draft_for(&giỗ()), d(2027, 4, 16)).date,
            "2025-04-07"
        );
    }

    #[test]
    fn says_how_far_away_a_date_is_across_month_and_year_ends() {
        assert_eq!(due_label(d(2026, 12, 10), d(2026, 12, 11)), "Ngày mai");
        assert_eq!(due_label(d(2026, 12, 30), d(2027, 1, 2)), "Còn 3 ngày");
        assert_eq!(due_label(d(2026, 12, 10), d(2027, 12, 10)), "Còn 365 ngày");
    }

    #[test]
    fn splits_a_stored_repeat_into_how_often_and_which_calendar() {
        use CalendarKind::{Lunar, Solar};
        let all = [
            Repeat::None,
            Repeat::Daily,
            Repeat::Weekly,
            Repeat::SolarMonthly,
            Repeat::LunarMonthly,
            Repeat::SolarYearly,
            Repeat::LunarYearly,
        ];
        let parts: Vec<_> = all.iter().map(|r| repeat_parts(*r)).collect();
        assert_eq!(
            parts,
            vec![
                (Cycle::None, Solar),
                (Cycle::Daily, Solar),
                (Cycle::Weekly, Solar),
                (Cycle::Monthly, Solar),
                (Cycle::Monthly, Lunar),
                (Cycle::Yearly, Solar),
                (Cycle::Yearly, Lunar),
            ]
        );
        for repeat in all {
            let (cycle, calendar) = repeat_parts(repeat);
            assert_eq!(repeat_of(cycle, calendar), repeat);
        }
    }

    #[test]
    fn only_months_and_years_follow_the_lunar_calendar() {
        assert_eq!(
            repeat_of(Cycle::Monthly, CalendarKind::Lunar),
            Repeat::LunarMonthly
        );
        assert_eq!(
            repeat_of(Cycle::Yearly, CalendarKind::Solar),
            Repeat::SolarYearly
        );
        assert_eq!(repeat_of(Cycle::Daily, CalendarKind::Lunar), Repeat::Daily);
        assert!(!has_calendar_choice(Cycle::Weekly));
    }

    #[test]
    fn a_daily_reminder_drops_the_warnings_measured_in_days() {
        let values: Vec<u32> = warning_choices(&[0], Repeat::Daily)
            .iter()
            .map(|c| c.0)
            .collect();
        assert_eq!(values, vec![0, 10, 30, 60]);
        assert_eq!(warnings_for(Repeat::Daily, &[0, 60, 1440]), vec![0, 60]);
        assert_eq!(warnings_for(Repeat::Daily, &[2880]), vec![0]);
        assert_eq!(warnings_for(Repeat::Weekly, &[2880]), vec![2880]);
        let draft = Draft {
            title: "Thuốc".into(),
            repeat: Repeat::Daily,
            warnings: vec![1440],
            ..Draft::default()
        };
        assert_eq!(to_input(&draft, d(2026, 12, 11)).warnings, vec![0]);
    }

    #[test]
    fn changing_how_it_repeats_starts_from_the_day_being_edited() {
        let daily = saved(Repeat::Daily, d(2026, 12, 1), d(2026, 12, 11), vec![0]);
        let none = Draft {
            repeat: Repeat::None,
            ..draft_for(&daily)
        };
        let weekly = Draft {
            repeat: Repeat::Weekly,
            ..draft_for(&daily)
        };
        assert_eq!(to_input(&none, d(2026, 12, 20)).date, "2026-12-11");
        assert_eq!(to_input(&weekly, d(2026, 12, 20)).date, "2026-12-11");
    }

    #[test]
    fn other_edits_keep_the_first_day_of_the_series() {
        let daily = saved(Repeat::Daily, d(2026, 12, 1), d(2026, 12, 11), vec![0]);
        let renamed = Draft {
            title: "Đổi tên".into(),
            ..draft_for(&daily)
        };
        assert_eq!(to_input(&renamed, d(2026, 12, 20)).date, "2026-12-01");
    }
}
