//! Ngày lễ truyền thống và ngày kỷ niệm của Việt Nam.
//! Danh mục ở `data/holidays.json`, đóng kèm app; không tải mạng lúc chạy.

use crate::lunar::LunarDate;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

const CATALOGUE: &str = include_str!("../data/holidays.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Group {
    Traditional,
    Modern,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    group: Group,
    name: String,
    short: String,
    calendar: Calendar,
    #[serde(default)]
    day: u32,
    #[serde(default)]
    month: u32,
    /// Số ngày liên tiếp (Tết Nguyên Đán).
    #[serde(default = "one")]
    days: u32,
    /// Tên tiết khí, khi `calendar` là `term`.
    #[serde(default)]
    term: String,
    /// Nghỉ hưởng lương từ năm này; bỏ trống là không nghỉ.
    off_since: Option<i32>,
    description: String,
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Calendar {
    Solar,
    Lunar,
    /// Ngày bắt đầu một tiết khí.
    Term,
    /// Ngày cuối cùng của năm âm lịch.
    LunarYearEnd,
}

/// Một ngày lễ rơi vào một ngày cụ thể.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Observance {
    pub id: &'static str,
    pub group: Group,
    pub name: &'static str,
    pub short: &'static str,
    pub description: &'static str,
    /// Nghỉ hưởng lương vào năm đó.
    pub day_off: bool,
}

fn catalogue() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    // Danh mục nằm trong file chạy; test `the_catalogue_is_complete` bảo đảm đọc được.
    ENTRIES.get_or_init(|| serde_json::from_str(CATALOGUE).unwrap_or_default())
}

/// Các ngày lễ của một ngày; ngày nghỉ đứng trước.
/// `term_start` là tên tiết khí nếu hôm đó bắt đầu tiết, `next` là âm lịch ngày hôm sau.
pub fn on(
    date: NaiveDate,
    lunar: LunarDate,
    term_start: Option<&str>,
    next: LunarDate,
) -> Vec<Observance> {
    let falls = |entry: &Entry| match entry.calendar {
        Calendar::Solar => date.day() == entry.day && date.month() == entry.month,
        // Tháng nhuận không lặp lại lễ.
        Calendar::Lunar => {
            !lunar.leap
                && lunar.month == entry.month
                && (entry.day..entry.day + entry.days).contains(&lunar.day)
        }
        Calendar::Term => term_start == Some(entry.term.as_str()),
        Calendar::LunarYearEnd => next.day == 1 && next.month == 1 && !next.leap,
    };
    let mut found: Vec<Observance> = catalogue()
        .iter()
        .filter(|entry| falls(entry))
        .map(|entry| Observance {
            id: &entry.id,
            group: entry.group,
            name: &entry.name,
            short: &entry.short,
            description: &entry.description,
            day_off: entry.off_since.is_some_and(|year| date.year() >= year),
        })
        .collect();
    found.sort_by_key(|o| !o.day_off);
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lunar::day_info;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn ids(year: i32, month: u32, day: u32) -> Vec<&'static str> {
        day_info(date(year, month, day))
            .observances
            .iter()
            .map(|o| o.id)
            .collect()
    }

    #[test]
    fn the_catalogue_is_complete() {
        let count = |group| catalogue().iter().filter(|e| e.group == group).count();
        assert_eq!((count(Group::Traditional), count(Group::Modern)), (11, 23));
        let mut seen = std::collections::HashSet::new();
        for entry in catalogue() {
            assert!(seen.insert(&entry.id), "trùng mã {}", entry.id);
            assert!(entry.short.chars().count() <= 24, "{}", entry.short);
            assert!(!entry.name.is_empty() && !entry.description.is_empty());
        }
    }

    #[test]
    fn finds_solar_and_lunar_days() {
        assert_eq!(ids(2026, 11, 20), ["nha_giao_vn"]);
        assert_eq!(ids(2026, 9, 25), ["tet_trung_thu"]);
        // Tết kéo ba ngày, mùng 4 thì hết.
        assert_eq!(ids(2026, 2, 19), ["tet_nguyen_dan"]);
        assert!(ids(2026, 2, 20).is_empty());
    }

    #[test]
    fn finds_the_days_that_move_with_the_sun_or_the_year_end() {
        assert_eq!(ids(2026, 4, 5), ["tet_thanh_minh"]);
        // Tháng Chạp năm Ất Tỵ thiếu: Tất Niên rơi vào ngày 29.
        assert_eq!(ids(2026, 2, 16), ["tat_nien"]);
    }

    #[test]
    fn a_leap_month_repeats_no_festival() {
        // 2025 nhuận tháng 6: rằm tháng nhuận không phải lễ nào.
        let day = day_info(date(2025, 8, 8));
        assert!(day.lunar.leap && day.lunar.day == 15);
        assert!(day.observances.is_empty());
    }

    #[test]
    fn culture_day_is_a_paid_day_off_from_2026() {
        let before = day_info(date(2025, 11, 24));
        let after = day_info(date(2026, 11, 24));
        assert!(!before.observances.iter().any(|o| o.day_off));
        assert!(after.observances.iter().any(|o| o.day_off));
        assert_eq!(before.holiday, None);
        assert_eq!(after.holiday, Some("Ngày Văn hóa"));
    }
}
