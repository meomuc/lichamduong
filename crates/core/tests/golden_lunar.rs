//! So mọi ngày 1900–2199 với bản chuẩn ghi từ mã âm lịch trước khi tách `lunar-core`.
//! Mỗi dòng của bản chuẩn là một năm và mã băm FNV-1a của mọi trường âm lịch trong `day_info`.
//! Lệch một dòng nghĩa là có ngày trong năm đó đổi kết quả.

use chrono::{Datelike, NaiveDate};
use lunar_core::lunar::{day_info, lunar_to_solar, solar_to_lunar};

const GOLDEN: &str = include_str!("golden/lunar-1900-2199.txt");

fn fingerprint(year: i32) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut day = NaiveDate::from_ymd_opt(year, 1, 1).unwrap();
    while day.year() == year {
        let info = day_info(day);
        let line = format!(
            "{}|{}/{}/{}/{}|{}|{}|{}|{}|{}|{}|{}\n",
            day,
            info.lunar.day,
            info.lunar.month,
            info.lunar.year,
            u8::from(info.lunar.leap),
            info.day_can_chi,
            info.month_can_chi,
            info.year_can_chi,
            info.solar_term,
            info.starts_solar_term,
            info.lucky_hours.join(","),
            info.lunar_month_days
        );
        for byte in line.bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
        day = day.succ_opt().unwrap();
    }
    hash
}

#[test]
fn every_day_from_1900_to_2199_matches_the_recorded_values() {
    let mismatched: Vec<i32> = GOLDEN
        .lines()
        .map(|line| {
            let (year, hash) = line.split_once(' ').unwrap();
            (
                year.parse::<i32>().unwrap(),
                u64::from_str_radix(hash, 16).unwrap(),
            )
        })
        .filter(|&(year, hash)| fingerprint(year) != hash)
        .map(|(year, _)| year)
        .collect();
    assert!(mismatched.is_empty(), "năm lệch bản chuẩn: {mismatched:?}");
    assert_eq!(GOLDEN.lines().count(), 300, "bản chuẩn phải đủ 300 năm");
}

/// Hai ngày thuật toán hiện tại trả về ngày âm 0 (không hợp lệ). Lỗi có từ trước khi tách lõi,
/// bản chuẩn vẫn ghi đúng giá trị đó; bỏ khỏi danh sách này khi sửa thuật toán.
const KNOWN_DAY_ZERO: [(i32, u32, u32); 2] = [(2054, 5, 7), (2062, 4, 9)];

#[test]
fn converting_to_lunar_and_back_returns_the_same_day() {
    let known: Vec<NaiveDate> = KNOWN_DAY_ZERO
        .iter()
        .map(|&(y, m, d)| NaiveDate::from_ymd_opt(y, m, d).unwrap())
        .collect();
    let mut day = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
    let last = NaiveDate::from_ymd_opt(2199, 12, 31).unwrap();
    while day <= last {
        if known.contains(&day) {
            assert_eq!(solar_to_lunar(day).day, 0, "{day}");
        } else {
            assert_eq!(lunar_to_solar(solar_to_lunar(day)), Some(day), "{day}");
        }
        day = day.succ_opt().unwrap();
    }
}
