//! Lịch tổng quan: lưới Tuần, Tháng, Năm và dữ liệu từng ô ngày. Thuần dữ liệu, không biết gì về cửa sổ.

use crate::good_days::{tier_of, GoodDays, MonthKey, Tier};
use crate::loader::Status;
use crate::lunar::day_info;
use crate::reminders::{LunarMemo, Reminder};
use crate::sheet::{is_sunday, weekday_name};
use crate::state::{MAX_YEAR, MIN_YEAR};
use chrono::{Datelike, Duration, Months, NaiveDate};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    Week,
    #[default]
    Month,
    Year,
}

pub fn min_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(MIN_YEAR, 1, 1).expect("ngày đầu hợp lệ")
}

pub fn max_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(MAX_YEAR, 12, 31).expect("ngày cuối hợp lệ")
}

pub fn clamp(date: NaiveDate) -> NaiveDate {
    date.clamp(min_date(), max_date())
}

const WEEKDAY_SHORT: [&str; 7] = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];

pub fn weekday_short(date: NaiveDate) -> &'static str {
    WEEKDAY_SHORT[date.weekday().num_days_from_monday() as usize]
}

fn monday_of(date: NaiveDate) -> NaiveDate {
    date - Duration::days(i64::from(date.weekday().num_days_from_monday()))
}

/// Bảy ngày của tuần chứa `anchor`, từ thứ Hai.
pub fn week_days(anchor: NaiveDate) -> Vec<NaiveDate> {
    let monday = monday_of(anchor);
    (0..7).map(|i| monday + Duration::days(i)).collect()
}

/// 42 ô (6 tuần) của tháng chứa `anchor`, từ thứ Hai.
pub fn month_grid(anchor: NaiveDate) -> Vec<NaiveDate> {
    let first = anchor.with_day(1).expect("ngày 1 luôn có");
    let monday = monday_of(first);
    (0..42).map(|i| monday + Duration::days(i)).collect()
}

/// Lùi hay tiến `step` đơn vị của chế độ xem; không vượt khoảng ngày app hỗ trợ.
pub fn shift_view(mode: Mode, anchor: NaiveDate, step: i32) -> NaiveDate {
    let months = |n: i32| {
        let by = Months::new(n.unsigned_abs());
        if n >= 0 {
            anchor.checked_add_months(by)
        } else {
            anchor.checked_sub_months(by)
        }
    };
    let next = match mode {
        Mode::Week => anchor.checked_add_signed(Duration::days(7 * i64::from(step))),
        Mode::Month => months(step),
        Mode::Year => months(12 * step),
    };
    match next {
        Some(date) => clamp(date),
        None if step < 0 => min_date(),
        None => max_date(),
    }
}

/// Khoảng ngày đang hiện, đã cắt theo khoảng hỗ trợ.
pub fn range_for(mode: Mode, anchor: NaiveDate) -> (NaiveDate, NaiveDate) {
    let (first, last) = match mode {
        Mode::Year => (
            NaiveDate::from_ymd_opt(anchor.year(), 1, 1),
            NaiveDate::from_ymd_opt(anchor.year(), 12, 31),
        ),
        Mode::Week => {
            let days = week_days(anchor);
            (days.first().copied(), days.last().copied())
        }
        Mode::Month => {
            let days = month_grid(anchor);
            (days.first().copied(), days.last().copied())
        }
    };
    (
        clamp(first.unwrap_or(anchor)),
        clamp(last.unwrap_or(anchor)),
    )
}

pub fn title_for(mode: Mode, anchor: NaiveDate) -> String {
    match mode {
        Mode::Year => format!("Năm {}", anchor.year()),
        Mode::Month => format!("Tháng {}, {}", anchor.month(), anchor.year()),
        Mode::Week => {
            let days = week_days(anchor);
            format!(
                "{} – {}",
                days[0].format("%d/%m"),
                days[6].format("%d/%m/%Y")
            )
        }
    }
}

const TAM_NUONG: [u32; 6] = [3, 7, 13, 18, 22, 27];
const NGUYET_KY: [u32; 3] = [5, 14, 23];

/// Ngày xấu theo kiêng kỵ dân gian, tính từ ngày âm nên không cần mạng.
pub fn bad_day_of(lunar_day: u32) -> Option<&'static str> {
    if TAM_NUONG.contains(&lunar_day) {
        Some("Tam Nương")
    } else if NGUYET_KY.contains(&lunar_day) {
        Some("Nguyệt Kỵ")
    } else {
        None
    }
}

/// Những tháng có Ngày tốt cần tải cho chế độ xem này (chế độ Năm không đánh dấu).
/// Tháng của ngày đang chọn cần cho phần tóm tắt dưới lịch.
pub fn months_needed(mode: Mode, anchor: NaiveDate, selected: NaiveDate) -> Vec<MonthKey> {
    let mut months: Vec<MonthKey> = match mode {
        Mode::Year => return Vec::new(),
        Mode::Month => vec![(anchor.year(), anchor.month())],
        Mode::Week => week_days(anchor)
            .iter()
            .map(|d| (d.year(), d.month()))
            .collect(),
    };
    months.push((selected.year(), selected.month()));
    months.retain(|(year, _)| (MIN_YEAR..=MAX_YEAR).contains(year));
    months.sort_unstable();
    months.dedup();
    months
}

/// Một ô ngày (Tháng) hoặc một hàng ngày (Tuần).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DayCell {
    /// `YYYY-MM-DD`; rỗng nếu ô nằm ngoài khoảng hỗ trợ.
    pub iso: String,
    pub blank: bool,
    pub weekday: String,
    pub solar: String,
    /// Mùng 1 ghi "ngày/tháng", ngày khác chỉ ghi ngày âm.
    pub lunar: String,
    /// Dạng đầy đủ cho hàng ngày ở chế độ Tuần: "13/11 âm".
    pub lunar_long: String,
    pub outside: bool,
    pub selected: bool,
    pub today: bool,
    /// Chủ Nhật hoặc ngày lễ: số ngày màu đỏ.
    pub red: bool,
    /// Mùng 1 và rằm: ngày âm tô đỏ.
    pub marked: bool,
    pub term: String,
    pub holiday: String,
    pub bad: String,
    pub rating: String,
    pub tier: Tier,
    pub reminder: bool,
    /// Nhãn đọc to, kèm các dấu của ô.
    pub label: String,
    /// Chú thích khi rê chuột.
    pub tip: String,
}

/// Một ngày trong lưới nhỏ của chế độ Năm.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct YearDay {
    pub text: String,
    pub blank: bool,
    pub red: bool,
    pub today: bool,
    pub reminder: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearMonth {
    /// `YYYY-MM-DD` của ngày 1 (đưa vào `open_month`).
    pub first: String,
    pub title: String,
    pub label: String,
    pub days: Vec<YearDay>,
}

/// Phần tóm tắt ngày đang chọn dưới lịch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub headline: String,
    pub good_line: String,
    pub can_chi_line: String,
    pub hours_line: String,
    pub red: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarView {
    pub mode: Mode,
    pub title: String,
    pub can_back: bool,
    pub can_forward: bool,
    pub cells: Vec<DayCell>,
    pub months: Vec<YearMonth>,
    pub summary: Option<Summary>,
    pub good: Status,
}

/// Những gì cần biết ngoài chính chế độ xem.
pub struct Context<'a> {
    pub selected: NaiveDate,
    pub today: NaiveDate,
    pub reminders: &'a [Reminder],
    pub good: &'a GoodDays,
}

fn supported(date: NaiveDate) -> bool {
    (min_date()..=max_date()).contains(&date)
}

fn has_reminder(reminders: &[Reminder], date: NaiveDate) -> bool {
    let mut memo = LunarMemo::default();
    reminders.iter().any(|r| r.marks(date, &mut memo))
}

fn cell(date: NaiveDate, in_month: Option<u32>, ctx: &Context) -> DayCell {
    if !supported(date) {
        return DayCell {
            blank: true,
            ..DayCell::default()
        };
    }
    let info = day_info(date);
    let lunar = info.lunar;
    let leap = if lunar.leap { " nhuận" } else { "" };
    let outside = in_month.is_some_and(|m| date.month() != m);
    // Chỉ đánh dấu ngày thuộc tháng đang xem.
    let shown = !outside;
    let bad = bad_day_of(lunar.day).filter(|_| shown);
    let term = info.starts_solar_term.then_some(info.solar_term);
    let good = ctx.good.day(date).filter(|_| shown);
    let rating = good.map(|g| g.rating.as_str());
    let reminder = has_reminder(ctx.reminders, date);
    let holiday = info.holiday;

    let mut label = vec![
        format!("{}, {}", weekday_name(date), date.format("%d/%m/%Y")),
        format!("âm lịch {} tháng {}{leap}", lunar.day, lunar.month),
    ];
    label.extend(holiday.map(str::to_string));
    label.extend(term.map(|t| format!("tiết {t}")));
    label.extend(bad.map(|b| format!("ngày {b}")));
    label.extend(rating.map(str::to_string));
    if reminder {
        label.push("có nhắc nhở".into());
    }
    if date == ctx.today {
        label.push("hôm nay".into());
    }
    let tip: Vec<String> = [
        holiday.map(str::to_string),
        term.map(|t| format!("Tiết {t}")),
        bad.map(|b| format!("Ngày {b}")),
        rating.map(str::to_string),
    ]
    .into_iter()
    .flatten()
    .collect();

    DayCell {
        iso: date.format("%Y-%m-%d").to_string(),
        blank: false,
        weekday: weekday_short(date).to_string(),
        solar: date.day().to_string(),
        lunar: if lunar.day == 1 {
            format!(
                "{}/{}{}",
                lunar.day,
                lunar.month,
                if lunar.leap { "N" } else { "" }
            )
        } else {
            lunar.day.to_string()
        },
        lunar_long: format!("{}/{}{leap} âm", lunar.day, lunar.month),
        outside,
        selected: date == ctx.selected,
        today: date == ctx.today,
        red: is_sunday(date) || holiday.is_some(),
        marked: lunar.day == 1 || lunar.day == 15,
        term: term.map(str::to_string).unwrap_or_default(),
        holiday: holiday.map(str::to_string).unwrap_or_default(),
        bad: bad.map(str::to_string).unwrap_or_default(),
        rating: rating.map(str::to_string).unwrap_or_default(),
        tier: rating.map_or(Tier::None, tier_of),
        reminder,
        label: label.join(", "),
        tip: tip.join(" · "),
    }
}

fn year_months(anchor: NaiveDate, ctx: &Context) -> Vec<YearMonth> {
    let year = anchor.year();
    (1..=12)
        .filter_map(|month| NaiveDate::from_ymd_opt(year, month, 1))
        .map(|first| {
            let days = month_grid(first)
                .into_iter()
                .map(|date| {
                    if date.month() != first.month() || !supported(date) {
                        return YearDay {
                            blank: true,
                            ..YearDay::default()
                        };
                    }
                    let holiday = day_info(date).holiday.is_some();
                    YearDay {
                        text: date.day().to_string(),
                        blank: false,
                        red: is_sunday(date) || holiday,
                        today: date == ctx.today,
                        reminder: has_reminder(ctx.reminders, date),
                    }
                })
                .collect();
            YearMonth {
                first: first.format("%Y-%m-%d").to_string(),
                title: format!("Tháng {}", first.month()),
                label: format!("Xem tháng {} năm {year}", first.month()),
                days,
            }
        })
        .collect()
}

fn summary(ctx: &Context) -> Summary {
    let info = day_info(ctx.selected);
    let lunar = info.lunar;
    let leap = if lunar.leap { " (nhuận)" } else { "" };
    let mut headline = format!(
        "{} · Âm {}/{}{leap} {}",
        ctx.selected.format("%d/%m/%Y"),
        lunar.day,
        lunar.month,
        info.year_can_chi
    );
    if let Some(holiday) = info.holiday {
        headline.push_str(&format!(" · {holiday}"));
    }
    if let Some(bad) = bad_day_of(lunar.day) {
        headline.push_str(&format!(" · Ngày {bad}"));
    }
    let good_line = ctx.good.day(ctx.selected).map_or_else(String::new, |g| {
        format!("{} · Trực {} · {}", g.rating, g.duty, g.kind)
    });
    let hours: Vec<&str> = info
        .lucky_hours
        .iter()
        .filter_map(|h| h.split(' ').next())
        .collect();
    Summary {
        headline,
        good_line,
        can_chi_line: format!(
            "Ngày {} · Tháng {} · Tiết {}",
            info.day_can_chi, info.month_can_chi, info.solar_term
        ),
        hours_line: format!("Giờ hoàng đạo: {}", hours.join(", ")),
        red: info.holiday.is_some() || bad_day_of(lunar.day).is_some(),
    }
}

/// Dựng toàn bộ dữ liệu một lần vẽ lịch.
pub fn build(mode: Mode, anchor: NaiveDate, ctx: &Context) -> CalendarView {
    let (start, end) = range_for(mode, anchor);
    let cells = match mode {
        Mode::Year => Vec::new(),
        Mode::Week => week_days(anchor)
            .into_iter()
            .map(|d| cell(d, None, ctx))
            .collect(),
        Mode::Month => month_grid(anchor)
            .into_iter()
            .map(|d| cell(d, Some(anchor.month()), ctx))
            .collect(),
    };
    CalendarView {
        mode,
        title: title_for(mode, anchor),
        can_back: start > min_date(),
        can_forward: end < max_date(),
        cells,
        months: if mode == Mode::Year {
            year_months(anchor, ctx)
        } else {
            Vec::new()
        },
        summary: (mode != Mode::Year).then(|| summary(ctx)),
        good: ctx.good.status(&months_needed(mode, anchor, ctx.selected)),
    }
}

/// Chế độ xem đang đứng ở đâu và đã theo ngày chọn tới lần nào.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub mode: Mode,
    pub anchor: NaiveDate,
    followed: u64,
}

impl View {
    pub fn new(anchor: NaiveDate) -> Self {
        Self {
            mode: Mode::Month,
            anchor,
            followed: 0,
        }
    }

    /// Ngày chọn đổi (kể cả từ widget khác) thì lịch lật tới đó.
    pub fn follow(&mut self, revision: u64, selected: NaiveDate) {
        if revision != self.followed {
            self.followed = revision;
            self.anchor = selected;
        }
    }

    pub fn go_to(&mut self, date: NaiveDate) {
        self.anchor = clamp(date);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn empty_ctx<'a>(good: &'a GoodDays, selected: NaiveDate) -> Context<'a> {
        Context {
            selected,
            today: d(2026, 12, 12),
            reminders: &[],
            good,
        }
    }

    #[test]
    fn a_week_runs_monday_to_sunday() {
        // 12/12/2026 là thứ Bảy.
        let days = week_days(d(2026, 12, 12));
        assert_eq!((days[0], days[6]), (d(2026, 12, 7), d(2026, 12, 13)));
    }

    #[test]
    fn a_month_grid_has_six_weeks_starting_on_a_monday() {
        let grid = month_grid(d(2026, 12, 12));
        assert_eq!(grid.len(), 42);
        // 1/12/2026 là thứ Ba, nên lưới bắt đầu 30/11.
        assert_eq!(grid[0], d(2026, 11, 30));
        assert_eq!(grid[41], d(2027, 1, 10));
    }

    #[test]
    fn views_shift_by_their_own_unit_and_stop_at_the_supported_range() {
        let day = d(2026, 1, 31);
        assert_eq!(shift_view(Mode::Week, day, 1), d(2026, 2, 7));
        // Tháng ngắn hơn: về ngày cuối tháng.
        assert_eq!(shift_view(Mode::Month, day, 1), d(2026, 2, 28));
        assert_eq!(shift_view(Mode::Year, day, -1), d(2025, 1, 31));
        assert_eq!(shift_view(Mode::Year, d(2199, 6, 1), 1), max_date());
        assert_eq!(shift_view(Mode::Month, d(1900, 1, 15), -1), min_date());
    }

    #[test]
    fn the_range_of_a_view_is_clamped_and_gates_the_arrows() {
        assert_eq!(
            range_for(Mode::Year, d(2026, 5, 5)),
            (d(2026, 1, 1), d(2026, 12, 31))
        );
        let good = GoodDays::default();
        let first = build(
            Mode::Month,
            d(1900, 1, 10),
            &empty_ctx(&good, d(1900, 1, 10)),
        );
        assert!(!first.can_back && first.can_forward);
        // 1/1/1900 là thứ Hai: ô đầu là ngày đầu tiên, không trống.
        assert!(!first.cells[0].blank);
        // Lưới tháng 12/2199 kéo sang 2200: các ô đó để trống, không vẽ.
        let end = build(
            Mode::Month,
            d(2199, 12, 10),
            &empty_ctx(&good, d(2199, 12, 10)),
        );
        assert!(end.cells[41].blank && !end.can_forward);
        let last = build(
            Mode::Week,
            d(2199, 12, 31),
            &empty_ctx(&good, d(2199, 12, 31)),
        );
        assert!(last.can_back && !last.can_forward);
    }

    #[test]
    fn titles_follow_the_mode() {
        assert_eq!(title_for(Mode::Year, d(2026, 12, 12)), "Năm 2026");
        assert_eq!(title_for(Mode::Month, d(2026, 12, 12)), "Tháng 12, 2026");
        assert_eq!(title_for(Mode::Week, d(2026, 12, 12)), "07/12 – 13/12/2026");
    }

    #[test]
    fn bad_days_come_from_the_lunar_day_alone() {
        assert_eq!(bad_day_of(3), Some("Tam Nương"));
        assert_eq!(bad_day_of(14), Some("Nguyệt Kỵ"));
        assert_eq!(bad_day_of(15), None);
    }

    #[test]
    fn only_the_shown_months_need_good_days() {
        assert!(months_needed(Mode::Year, d(2026, 12, 1), d(2026, 12, 12)).is_empty());
        assert_eq!(
            months_needed(Mode::Month, d(2026, 12, 1), d(2026, 11, 3)),
            vec![(2026, 11), (2026, 12)]
        );
        // Tuần vắt qua hai tháng.
        assert_eq!(
            months_needed(Mode::Week, d(2026, 12, 30), d(2026, 12, 30)),
            vec![(2026, 12), (2027, 1)]
        );
    }

    #[test]
    fn cells_carry_distinct_marks_and_a_full_label() {
        let good = GoodDays::default();
        let view = build(
            Mode::Month,
            d(2026, 12, 12),
            &empty_ctx(&good, d(2026, 12, 12)),
        );
        let today = view.cells.iter().find(|c| c.iso == "2026-12-12").unwrap();
        assert!(today.today && today.selected && !today.outside);
        assert!(today.label.contains("Thứ Bảy, 12/12/2026"));
        assert!(today.label.contains("hôm nay"));
        // Ô của tháng trước (30/11) mờ và không mang dấu ngày xấu.
        let outside = &view.cells[0];
        assert!(outside.outside && outside.bad.is_empty());
        // Chủ Nhật đỏ.
        let sunday = view.cells.iter().find(|c| c.iso == "2026-12-13").unwrap();
        assert!(sunday.red);
    }

    #[test]
    fn the_first_of_a_lunar_month_shows_day_and_month() {
        let good = GoodDays::default();
        let view = build(
            Mode::Month,
            d(2026, 12, 12),
            &empty_ctx(&good, d(2026, 12, 12)),
        );
        let first = view.cells.iter().find(|c| c.lunar.contains('/')).unwrap();
        let lunar = day_info(first.iso.parse().unwrap()).lunar;
        assert_eq!(lunar.day, 1);
        assert_eq!(first.lunar, format!("1/{}", lunar.month));
        assert!(first.marked);
    }

    #[test]
    fn a_rating_marks_only_days_of_the_shown_month() {
        let mut good = GoodDays::default();
        let request = good.request(&[(2026, 12)], false).remove(0);
        let rated = |date: &str| crate::xemngay::month::GoodDay {
            date: date.parse().unwrap(),
            lunar: String::new(),
            rating: "Hoàn hảo".into(),
            can_chi: String::new(),
            duty: "Kiến".into(),
            kind: "Hoàng Đạo".into(),
            good_stars: String::new(),
            bad_stars: String::new(),
        };
        good.deliver(&request, Ok(vec![rated("2026-12-14")]));
        let view = build(
            Mode::Month,
            d(2026, 12, 12),
            &empty_ctx(&good, d(2026, 12, 12)),
        );
        let marked = view.cells.iter().find(|c| c.iso == "2026-12-14").unwrap();
        assert_eq!(marked.tier, Tier::Top);
        assert!(marked.label.contains("Hoàn hảo"));
    }

    #[test]
    fn the_year_view_has_twelve_months_and_no_summary() {
        let good = GoodDays::default();
        let view = build(
            Mode::Year,
            d(2026, 12, 12),
            &empty_ctx(&good, d(2026, 12, 12)),
        );
        assert_eq!(view.months.len(), 12);
        assert!(view.summary.is_none() && view.cells.is_empty());
        let december = &view.months[11];
        assert_eq!(december.first, "2026-12-01");
        assert_eq!(december.days.iter().filter(|d| !d.blank).count(), 31);
        assert!(december.days.iter().any(|d| d.today));
    }

    #[test]
    fn the_view_follows_a_new_selection_once() {
        let mut view = View::new(d(2026, 12, 12));
        view.follow(1, d(2027, 3, 3));
        assert_eq!(view.anchor, d(2027, 3, 3));
        // Người dùng lật sang tháng khác; cùng lần chọn thì không kéo lại.
        view.go_to(d(2027, 5, 1));
        view.follow(1, d(2027, 3, 3));
        assert_eq!(view.anchor, d(2027, 5, 1));
        view.follow(2, d(2027, 3, 4));
        assert_eq!(view.anchor, d(2027, 3, 4));
    }
}
