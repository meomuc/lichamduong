//! Âm lịch Việt Nam offline (thuật toán Hồ Ngọc Đức, múi giờ UTC+7).

use crate::observances;
use chrono::{Datelike, NaiveDate};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LunarDate {
    pub day: u32,
    pub month: u32,
    pub year: i32,
    pub leap: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayInfo {
    pub date: NaiveDate,
    pub lunar: LunarDate,
    pub day_can_chi: String,
    pub month_can_chi: String,
    pub year_can_chi: String,
    pub solar_term: &'static str,
    /// Ngày đầu tiên của tiết khí này.
    pub starts_solar_term: bool,
    pub lucky_hours: Vec<String>,
    pub holiday: Option<&'static str>,
    /// Ngày lễ và kỷ niệm rơi vào ngày này, kể cả ngày không nghỉ.
    pub observances: Vec<observances::Observance>,
    /// 30 (tháng đủ) hoặc 29 (tháng thiếu).
    pub lunar_month_days: u32,
}

const TIMEZONE: f64 = 7.0;
const SYNODIC_MONTH: f64 = 29.530588853;
/// Julian Day Number của ngày 0001-01-01 trừ 1 (khớp `num_days_from_ce`).
const JDN_OFFSET: i64 = 1_721_425;
/// Julian Day của kỳ sóc gốc (01/01/1900).
const EPOCH_NEW_MOON: f64 = 2_415_021.076_998_695;

const CAN: [&str; 10] = [
    "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ", "Canh", "Tân", "Nhâm", "Quý",
];
const CHI: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];
const CAN_HAN: [char; 10] = ['甲', '乙', '丙', '丁', '戊', '己', '庚', '辛', '壬', '癸'];
const CHI_HAN: [char; 12] = [
    '子', '丑', '寅', '卯', '辰', '巳', '午', '未', '申', '酉', '戌', '亥',
];

/// "Tân Dậu" → "辛酉". Tên không nhận ra cho chuỗi rỗng.
pub fn han_can_chi(name: &str) -> String {
    let Some((can, chi)) = name.split_once(' ') else {
        return String::new();
    };
    let can = CAN.iter().position(|c| *c == can);
    let chi = CHI.iter().position(|c| *c == chi);
    match (can, chi) {
        (Some(can), Some(chi)) => [CAN_HAN[can], CHI_HAN[chi]].iter().collect(),
        _ => String::new(),
    }
}

/// Bắt đầu từ kinh độ mặt trời 0° (Xuân Phân), mỗi tiết 15°.
const SOLAR_TERMS: [&str; 24] = [
    "Xuân Phân",
    "Thanh Minh",
    "Cốc Vũ",
    "Lập Hạ",
    "Tiểu Mãn",
    "Mang Chủng",
    "Hạ Chí",
    "Tiểu Thử",
    "Đại Thử",
    "Lập Thu",
    "Xử Thử",
    "Bạch Lộ",
    "Thu Phân",
    "Hàn Lộ",
    "Sương Giáng",
    "Lập Đông",
    "Tiểu Tuyết",
    "Đại Tuyết",
    "Đông Chí",
    "Tiểu Hàn",
    "Đại Hàn",
    "Lập Xuân",
    "Vũ Thủy",
    "Kinh Trập",
];
/// Giờ hoàng đạo theo chi của ngày (chỉ số chi % 6), mỗi ký tự là một canh giờ từ Tý.
const LUCKY_HOUR_MASKS: [&str; 6] = [
    "110100101100",
    "001101001011",
    "110011010010",
    "101100110100",
    "001011001101",
    "010010110011",
];

pub fn julian_day(date: NaiveDate) -> i64 {
    i64::from(date.num_days_from_ce()) + JDN_OFFSET
}

fn date_from_julian(jdn: i64) -> Option<NaiveDate> {
    NaiveDate::from_num_days_from_ce_opt(i32::try_from(jdn - JDN_OFFSET).ok()?)
}

/// Julian Day Number (giờ Việt Nam) của kỳ sóc thứ `k` tính từ 01/01/1900.
fn new_moon_day(k: i64) -> i64 {
    let k = k as f64;
    let t = k / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = std::f64::consts::PI / 180.0;
    let mut jd1 = 2_415_020.759_33 + 29.530_588_68 * k + 0.000_117_8 * t2 - 0.000_000_155 * t3;
    jd1 += 0.000_33 * ((166.56 + 132.87 * t - 0.009_173 * t2) * dr).sin();
    let m = 359.2242 + 29.105_356_08 * k - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let mpr = 306.0253 + 385.816_918_06 * k + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.2964 + 390.670_506_46 * k - 0.001_652_8 * t2 - 0.000_002_39 * t3;
    let sin = |degrees: f64| (degrees * dr).sin();
    let mut c1 = (0.1734 - 0.000_393 * t) * sin(m) + 0.0021 * sin(2.0 * m);
    c1 = c1 - 0.4068 * sin(mpr) + 0.0161 * sin(2.0 * mpr);
    c1 -= 0.0004 * sin(3.0 * mpr);
    c1 = c1 + 0.0104 * sin(2.0 * f) - 0.0051 * sin(m + mpr);
    c1 = c1 - 0.0074 * sin(m - mpr) + 0.0004 * sin(2.0 * f + m);
    c1 = c1 - 0.0004 * sin(2.0 * f - m) - 0.0006 * sin(2.0 * f + mpr);
    c1 = c1 + 0.0010 * sin(2.0 * f - mpr) + 0.0005 * sin(2.0 * mpr + m);
    let delta_t = if t < -11.0 {
        0.001 + 0.000_839 * t + 0.000_226_1 * t2 - 0.000_008_45 * t3 - 0.000_000_081 * t * t3
    } else {
        -0.000_278 + 0.000_265 * t + 0.000_262 * t2
    };
    (jd1 + c1 - delta_t + 0.5 + TIMEZONE / 24.0).floor() as i64
}

/// Kinh độ mặt trời (radian, 0..2π) lúc 0h giờ Việt Nam của ngày `jdn`.
fn sun_longitude(jdn: i64) -> f64 {
    sun_longitude_at(jdn as f64)
}

/// Như `sun_longitude`, phần lẻ của `jdn` là giờ trong ngày (0.5 = giữa trưa).
pub fn sun_longitude_at(jdn: f64) -> f64 {
    let t = (jdn - 2_451_545.5 - TIMEZONE / 24.0) / 36_525.0;
    let t2 = t * t;
    let dr = std::f64::consts::PI / 180.0;
    let m = 357.529_10 + 35_999.050_30 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l0 = 280.466_45 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let mut dl = (1.914_600 - 0.004_817 * t - 0.000_014 * t2) * (dr * m).sin();
    dl += (0.019_993 - 0.000_101 * t) * (dr * 2.0 * m).sin() + 0.000_290 * (dr * 3.0 * m).sin();
    ((l0 + dl) * dr).rem_euclid(std::f64::consts::TAU)
}

/// Cung hoàng đạo 30° (0..11) tại đầu ngày.
fn major_term(jdn: i64) -> i64 {
    (sun_longitude(jdn) / std::f64::consts::PI * 6.0).floor() as i64
}

/// Ngày bắt đầu tháng 11 âm (tháng chứa Đông Chí) của năm dương `year`.
fn lunar_month_11(year: i32) -> i64 {
    let end_of_year = NaiveDate::from_ymd_opt(year, 12, 31).map_or(0, julian_day);
    let k = ((end_of_year - 2_415_021) as f64 / SYNODIC_MONTH).floor() as i64;
    let new_moon = new_moon_day(k);
    if major_term(new_moon) >= 9 {
        new_moon_day(k - 1)
    } else {
        new_moon
    }
}

fn new_moon_index(month_start: i64) -> i64 {
    ((month_start as f64 - EPOCH_NEW_MOON) / SYNODIC_MONTH + 0.5).floor() as i64
}

/// Vị trí tháng nhuận tính từ tháng 11 âm bắt đầu tại `a11`.
fn leap_month_offset(a11: i64) -> i64 {
    let k = new_moon_index(a11);
    let mut index = 1;
    let mut arc = major_term(new_moon_day(k + index));
    loop {
        let last = arc;
        index += 1;
        arc = major_term(new_moon_day(k + index));
        if arc == last || index >= 14 {
            return index - 1;
        }
    }
}

#[cfg(test)]
thread_local! {
    /// Đếm số lần đổi dương sang âm, để test bắt việc đổi lặp lại.
    pub(crate) static CONVERSIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub fn solar_to_lunar(date: NaiveDate) -> LunarDate {
    #[cfg(test)]
    CONVERSIONS.with(|n| n.set(n.get() + 1));
    let day_number = julian_day(date);
    let k = ((day_number as f64 - EPOCH_NEW_MOON) / SYNODIC_MONTH).floor() as i64;
    let mut month_start = new_moon_day(k + 1);
    if month_start > day_number {
        month_start = new_moon_day(k);
    }
    let year = date.year();
    let mut a11 = lunar_month_11(year);
    let mut b11 = a11;
    let mut lunar_year = year;
    if a11 >= month_start {
        a11 = lunar_month_11(year - 1);
    } else {
        lunar_year = year + 1;
        b11 = lunar_month_11(year + 1);
    }
    let diff = (month_start - a11) / 29;
    let mut month = diff + 11;
    let mut leap = false;
    if b11 - a11 > 365 {
        let offset = leap_month_offset(a11);
        if diff >= offset {
            month = diff + 10;
            leap = diff == offset;
        }
    }
    if month > 12 {
        month -= 12;
    }
    if month >= 11 && diff < 4 {
        lunar_year -= 1;
    }
    LunarDate {
        day: (day_number - month_start + 1) as u32,
        month: month as u32,
        year: lunar_year,
        leap,
    }
}

/// Trả `None` khi ngày âm không tồn tại (sai tháng nhuận, tháng thiếu không có ngày 30...).
pub fn lunar_to_solar(lunar: LunarDate) -> Option<NaiveDate> {
    if !(1..=12).contains(&lunar.month) || !(1..=30).contains(&lunar.day) {
        return None;
    }
    let month = i64::from(lunar.month);
    let (a11, b11) = if month < 11 {
        (lunar_month_11(lunar.year - 1), lunar_month_11(lunar.year))
    } else {
        (lunar_month_11(lunar.year), lunar_month_11(lunar.year + 1))
    };
    let mut offset = (month - 11).rem_euclid(12);
    if b11 - a11 > 365 {
        let leap_offset = leap_month_offset(a11);
        let leap_month = (leap_offset - 2).rem_euclid(12);
        if lunar.leap && month != leap_month {
            return None;
        }
        if lunar.leap || offset >= leap_offset {
            offset += 1;
        }
    } else if lunar.leap {
        return None;
    }
    let month_start = new_moon_day(new_moon_index(a11) + offset);
    let date = date_from_julian(month_start + i64::from(lunar.day) - 1)?;
    (solar_to_lunar(date) == lunar).then_some(date)
}

pub fn can_chi(can: i64, chi: i64) -> String {
    format!(
        "{} {}",
        CAN[can.rem_euclid(10) as usize],
        CHI[chi.rem_euclid(12) as usize]
    )
}

/// Canh giờ `branch` (0 = Tý) của ngày `jdn` có phải Hoàng Đạo không.
pub fn is_lucky_hour(jdn: i64, branch: usize) -> bool {
    let day_chi = (jdn + 1).rem_euclid(12) as usize;
    LUCKY_HOUR_MASKS[day_chi % 6].as_bytes()[branch % 12] == b'1'
}

fn lucky_hours(jdn: i64) -> Vec<String> {
    let day_chi = (jdn + 1).rem_euclid(12) as usize;
    LUCKY_HOUR_MASKS[day_chi % 6]
        .chars()
        .enumerate()
        .filter(|(_, flag)| *flag == '1')
        .map(|(i, _)| format!("{} ({}-{})", CHI[i], (23 + 2 * i) % 24, (1 + 2 * i) % 24))
        .collect()
}

/// Tháng đủ khi ngày thứ 30 tính từ mùng 1 vẫn thuộc tháng đó.
fn month_days(date: NaiveDate, lunar: LunarDate) -> u32 {
    let thirtieth = date + chrono::Duration::days(30 - i64::from(lunar.day));
    let end = solar_to_lunar(thirtieth);
    if end.day == 30 && end.month == lunar.month && end.leap == lunar.leap {
        30
    } else {
        29
    }
}

pub fn day_info(date: NaiveDate) -> DayInfo {
    let jdn = julian_day(date);
    let lunar = solar_to_lunar(date);
    let year = i64::from(lunar.year);
    let month = i64::from(lunar.month);
    // Tiết khí của ngày lấy theo kinh độ mặt trời lúc kết thúc ngày.
    let term_at = |day| (sun_longitude(day) / std::f64::consts::PI * 12.0).floor() as usize;
    let term = term_at(jdn + 1);
    let observances = observances::on(
        date,
        lunar,
        (term != term_at(jdn)).then_some(SOLAR_TERMS[term % 24]),
        solar_to_lunar(date + chrono::Duration::days(1)),
    );
    DayInfo {
        date,
        lunar,
        day_can_chi: can_chi(jdn + 9, jdn + 1),
        month_can_chi: can_chi(year * 12 + month + 3, month + 1),
        year_can_chi: can_chi(year + 6, year + 8),
        solar_term: SOLAR_TERMS[term % 24],
        starts_solar_term: term != term_at(jdn),
        lucky_hours: lucky_hours(jdn),
        // Số đỏ chỉ dành cho ngày nghỉ hưởng lương.
        holiday: observances.iter().find(|o| o.day_off).map(|o| o.short),
        observances,
        lunar_month_days: month_days(date, lunar),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn lunar(day: u32, month: u32, year: i32, leap: bool) -> LunarDate {
        LunarDate {
            day,
            month,
            year,
            leap,
        }
    }

    #[test]
    fn marks_only_the_first_day_of_a_solar_term() {
        // Đông Chí 2026 rơi vào ngày 22/12 giờ Việt Nam.
        let starts = |day| day_info(date(2026, 12, day)).starts_solar_term;
        assert_eq!([starts(21), starts(22), starts(23)], [false, true, false]);
        assert_eq!(day_info(date(2026, 12, 22)).solar_term, "Đông Chí");
    }

    #[test]
    fn day_info_says_whether_the_lunar_month_is_full() {
        // Trên tờ lịch mẫu ngày 8/8/2004: tháng Sáu âm đủ (30 ngày).
        let sample = day_info(NaiveDate::from_ymd_opt(2004, 8, 8).unwrap());
        assert_eq!((sample.lunar.day, sample.lunar.month), (23, 6));
        assert_eq!(sample.lunar_month_days, 30);
        assert_eq!(sample.day_can_chi, "Kỷ Mùi");
        // Tháng Mười Một âm 2026 bắt đầu ngày 9/12.
        let first = day_info(NaiveDate::from_ymd_opt(2026, 12, 9).unwrap());
        let next = day_info(NaiveDate::from_ymd_opt(2027, 1, 7).unwrap());
        assert_eq!(
            first.lunar_month_days,
            if next.lunar.day == 30 { 30 } else { 29 }
        );
    }

    #[test]
    fn matches_values_published_for_10_12_2026() {
        let info = day_info(date(2026, 12, 10));
        assert_eq!(info.lunar, lunar(2, 11, 2026, false));
        assert_eq!(info.day_can_chi, "Mậu Ngọ");
        assert_eq!(info.month_can_chi, "Canh Tý");
        assert_eq!(info.year_can_chi, "Bính Ngọ");
        assert_eq!(info.solar_term, "Đại Tuyết");
        assert_eq!(
            info.lucky_hours,
            [
                "Tý (23-1)",
                "Sửu (1-3)",
                "Mão (5-7)",
                "Ngọ (11-13)",
                "Thân (15-17)",
                "Dậu (17-19)"
            ]
        );
    }

    #[test]
    fn converts_lunar_new_years() {
        for (y, m, d) in [(2024, 2, 10), (2025, 1, 29), (2026, 2, 17), (2027, 2, 6)] {
            assert_eq!(solar_to_lunar(date(y, m, d)), lunar(1, 1, y, false), "{y}");
        }
        assert_eq!(solar_to_lunar(date(2026, 2, 16)).month, 12);
    }

    #[test]
    fn detects_leap_months() {
        assert_eq!(solar_to_lunar(date(2023, 3, 22)), lunar(1, 2, 2023, true));
        assert_eq!(solar_to_lunar(date(2025, 7, 25)), lunar(1, 6, 2025, true));
        assert_eq!(solar_to_lunar(date(2025, 6, 25)), lunar(1, 6, 2025, false));
    }

    #[test]
    fn round_trips_every_day_over_ten_years() {
        let mut day = date(2020, 1, 1);
        while day.year() < 2030 {
            assert_eq!(lunar_to_solar(solar_to_lunar(day)), Some(day), "{day}");
            day = day.succ_opt().unwrap();
        }
    }

    #[test]
    fn rejects_lunar_dates_that_do_not_exist() {
        assert_eq!(lunar_to_solar(lunar(1, 5, 2026, true)), None);
        assert_eq!(lunar_to_solar(lunar(31, 1, 2026, false)), None);
        assert_eq!(lunar_to_solar(lunar(1, 13, 2026, false)), None);
    }

    #[test]
    fn names_vietnamese_holidays() {
        assert_eq!(day_info(date(2026, 9, 2)).holiday, Some("Quốc khánh"));
        assert_eq!(day_info(date(2026, 2, 17)).holiday, Some("Tết Nguyên Đán"));
        assert_eq!(
            day_info(date(2026, 4, 26)).holiday,
            Some("Giỗ Tổ Hùng Vương")
        );
        assert_eq!(day_info(date(2026, 12, 10)).holiday, None);
    }
}
