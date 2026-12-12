//! Dữ liệu phong thủy cho widget Đồng hồ, tính offline từ giờ máy.

pub mod hexagram;

use crate::lunar::{can_chi, day_info, is_lucky_hour, julian_day, sun_longitude_at, LunarDate};
use chrono::{NaiveDateTime, Timelike};
use hexagram::{cast, Hexagram};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Element {
    Wood,
    Fire,
    Earth,
    Metal,
    Water,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hour {
    pub can_chi: String,
    /// 0 = Tý … 11 = Hợi.
    pub branch: usize,
    /// Hoàng Đạo (ngược lại là Hắc Đạo).
    pub lucky: bool,
    pub element: Element,
}

#[derive(Debug, Clone, Serialize)]
pub struct Moon {
    /// Số ngày kể từ đầu tháng âm.
    pub age: f64,
    pub name: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockInfo {
    pub lunar: LunarDate,
    pub year_can_chi: String,
    pub day_can_chi: String,
    pub day_nap_am: &'static str,
    pub day_element: Element,
    pub hour: Hour,
    pub solar_term: &'static str,
    /// 0 = Xuân Phân, mỗi tiết 15° hoàng kinh.
    pub term_index: usize,
    pub sun_degrees: f64,
    pub moon: Moon,
    pub hexagram: Hexagram,
    /// Số giây tới lần đổi canh giờ hoặc đổi ngày.
    pub refresh_in_seconds: u64,
}

const NAP_AM: [&str; 30] = [
    "Hải Trung Kim",
    "Lư Trung Hỏa",
    "Đại Lâm Mộc",
    "Lộ Bàng Thổ",
    "Kiếm Phong Kim",
    "Sơn Đầu Hỏa",
    "Giản Hạ Thủy",
    "Thành Đầu Thổ",
    "Bạch Lạp Kim",
    "Dương Liễu Mộc",
    "Tuyền Trung Thủy",
    "Ốc Thượng Thổ",
    "Tích Lịch Hỏa",
    "Tùng Bách Mộc",
    "Trường Lưu Thủy",
    "Sa Trung Kim",
    "Sơn Hạ Hỏa",
    "Bình Địa Mộc",
    "Bích Thượng Thổ",
    "Kim Bạch Kim",
    "Phú Đăng Hỏa",
    "Thiên Hà Thủy",
    "Đại Trạch Thổ",
    "Thoa Xuyến Kim",
    "Tang Đố Mộc",
    "Đại Khê Thủy",
    "Sa Trung Thổ",
    "Thiên Thượng Hỏa",
    "Thạch Lựu Mộc",
    "Đại Hải Thủy",
];

fn branch_element(branch: usize) -> Element {
    match branch % 12 {
        0 | 11 => Element::Water,
        2 | 3 => Element::Wood,
        5 | 6 => Element::Fire,
        8 | 9 => Element::Metal,
        _ => Element::Earth,
    }
}

/// Nạp âm của cặp Can (0 = Giáp), Chi (0 = Tý).
fn nap_am(can: usize, chi: usize) -> (&'static str, Element) {
    // Vị trí trong vòng 60 hoa giáp; mỗi nạp âm giữ hai vị trí liền nhau.
    let cycle = (6 * can as i64 - 5 * chi as i64).rem_euclid(60) as usize;
    let name = NAP_AM[cycle / 2];
    let element = match name.rsplit(' ').next() {
        Some("Kim") => Element::Metal,
        Some("Mộc") => Element::Wood,
        Some("Thủy") => Element::Water,
        Some("Hỏa") => Element::Fire,
        _ => Element::Earth,
    };
    (name, element)
}

fn hour_of(jdn: i64, clock_hour: u32) -> Hour {
    let branch = (clock_hour.div_ceil(2) % 12) as usize;
    // Từ 23h là giờ Tý của ngày hôm sau.
    let day = if clock_hour == 23 { jdn + 1 } else { jdn };
    let day_can = (day + 9).rem_euclid(10);
    Hour {
        can_chi: can_chi(day_can % 5 * 2 + branch as i64, branch as i64),
        branch,
        lucky: is_lucky_hour(day, branch),
        element: branch_element(branch),
    }
}

fn moon_name(lunar_day: u32) -> &'static str {
    match lunar_day {
        2..=6 => "Trăng lưỡi liềm",
        7..=8 => "Thượng huyền",
        9..=13 => "Trăng gần tròn",
        14..=16 => "Trăng tròn",
        17..=21 => "Trăng khuyết dần",
        22..=23 => "Hạ huyền",
        24..=29 => "Trăng tàn",
        _ => "Trăng non",
    }
}

/// Canh giờ đổi vào các giờ lẻ; ngày đổi lúc nửa đêm.
fn seconds_to_next_change(seconds_today: u32) -> u64 {
    let next = (1..24)
        .step_by(2)
        .map(|hour| hour * 3600)
        .chain([24 * 3600])
        .find(|boundary| *boundary > seconds_today)
        .unwrap_or(24 * 3600);
    u64::from(next - seconds_today)
}

pub fn clock_info(now: NaiveDateTime) -> ClockInfo {
    let date = now.date();
    let jdn = julian_day(date);
    let day = day_info(date);
    let seconds_today = now.time().num_seconds_from_midnight();
    let day_fraction = f64::from(seconds_today) / 86_400.0;
    let sun_degrees = sun_longitude_at(jdn as f64 + day_fraction).to_degrees();
    let hour = hour_of(jdn, now.hour());
    let (day_nap_am, day_element) = nap_am(
        (jdn + 9).rem_euclid(10) as usize,
        (jdn + 1).rem_euclid(12) as usize,
    );
    let year_number = (day.lunar.year + 8).rem_euclid(12) as u32 + 1;
    ClockInfo {
        hexagram: cast(
            year_number,
            day.lunar.month,
            day.lunar.day,
            hour.branch as u32 + 1,
        ),
        lunar: day.lunar,
        year_can_chi: day.year_can_chi,
        day_can_chi: day.day_can_chi,
        day_nap_am,
        day_element,
        hour,
        solar_term: day.solar_term,
        // Cùng quy ước với lịch: tiết khí của ngày tính lúc kết thúc ngày.
        term_index: (sun_longitude_at(jdn as f64 + 1.0).to_degrees() / 15.0) as usize % 24,
        sun_degrees,
        moon: Moon {
            age: f64::from(day.lunar.day - 1) + day_fraction,
            name: moon_name(day.lunar.day),
        },
        refresh_in_seconds: seconds_to_next_change(seconds_today),
    }
}

#[cfg(test)]
mod tests;
