use super::hexagram::{cast, hexagram, trigram_lines, HEXAGRAMS};
use super::*;
use chrono::{NaiveDate, NaiveDateTime};
use std::collections::HashSet;

fn at(y: i32, m: u32, d: u32, h: u32, min: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, min, 0)
        .unwrap()
}

#[test]
fn describes_the_sample_moment() {
    let info = clock_info(at(2026, 12, 11, 10, 10));
    assert_eq!(
        (info.lunar.day, info.lunar.month, info.lunar.year),
        (3, 11, 2026)
    );
    assert_eq!(info.year_can_chi, "Bính Ngọ");
    assert_eq!(info.day_can_chi, "Kỷ Mùi");
    assert_eq!(info.day_nap_am, "Thiên Thượng Hỏa");
    assert_eq!(info.day_element, Element::Fire);
    assert_eq!(info.hour.can_chi, "Kỷ Tỵ");
    assert_eq!(info.hour.branch, 5);
    assert_eq!(info.hour.element, Element::Fire);
    assert!(info.hour.lucky);
    assert_eq!(info.solar_term, "Đại Tuyết");
    assert_eq!(info.hexagram.number, 37);
    assert_eq!(info.hexagram.name, "Phong Hỏa Gia Nhân");
    assert_eq!(info.hexagram.moving_line, 3);
    assert_eq!(info.hexagram.lines, [true, false, true, false, true, true]);
}

#[test]
fn changes_hour_branch_on_odd_hours() {
    let branch = |h, m| clock_info(at(2026, 12, 11, h, m)).hour.branch;
    assert_eq!(branch(0, 0), 0);
    assert_eq!(branch(0, 59), 0);
    assert_eq!(branch(1, 0), 1);
    assert_eq!(branch(22, 59), 11);
    assert_eq!(branch(23, 0), 0);
}

#[test]
fn takes_the_late_rat_hour_from_the_next_day() {
    let late = clock_info(at(2026, 12, 11, 23, 30));
    let early = clock_info(at(2026, 12, 12, 0, 30));
    assert_eq!(late.day_can_chi, "Kỷ Mùi");
    assert_eq!(late.hour.can_chi, early.hour.can_chi);
    assert_eq!(late.hour.lucky, early.hour.lucky);
}

#[test]
fn marks_six_lucky_hours_a_day() {
    let lucky: Vec<usize> = (0..12)
        .map(|branch| clock_info(at(2026, 12, 11, branch * 2, 0)).hour)
        .filter(|hour| hour.lucky)
        .map(|hour| hour.branch)
        .collect();
    // Ngày Mùi: Dần, Mão, Tỵ, Thân, Tuất, Hợi.
    assert_eq!(lucky, [2, 3, 5, 8, 10, 11]);
}

#[test]
fn names_the_nap_am_of_the_sixty_cycle() {
    assert_eq!(nap_am(0, 0), ("Hải Trung Kim", Element::Metal));
    assert_eq!(nap_am(1, 1), ("Hải Trung Kim", Element::Metal));
    assert_eq!(nap_am(5, 7), ("Thiên Thượng Hỏa", Element::Fire));
    assert_eq!(nap_am(9, 11), ("Đại Hải Thủy", Element::Water));
}

#[test]
fn gives_each_branch_its_element() {
    use Element::{Earth, Fire, Metal, Water, Wood};
    let elements: Vec<Element> = (0..12).map(branch_element).collect();
    assert_eq!(
        elements,
        [Water, Earth, Wood, Wood, Earth, Fire, Fire, Earth, Metal, Metal, Earth, Water]
    );
}

#[test]
fn holds_sixty_four_distinct_hexagrams_with_short_meanings() {
    let pairs: HashSet<(u8, u8)> = HEXAGRAMS.iter().map(|h| (h.0, h.1)).collect();
    assert_eq!(pairs.len(), 64);
    for (_, _, name, meaning) in HEXAGRAMS {
        let words = meaning.split_whitespace().count();
        assert!((3..=5).contains(&words), "{name}: {meaning}");
    }
}

#[test]
fn matches_each_name_with_its_two_trigrams() {
    const IMAGES: [&str; 8] = [
        "Thiên", "Trạch", "Hỏa", "Lôi", "Phong", "Thủy", "Sơn", "Địa",
    ];
    const PURE: [&str; 8] = ["Càn", "Đoài", "Ly", "Chấn", "Tốn", "Khảm", "Cấn", "Khôn"];
    for (upper, lower, name, _) in HEXAGRAMS {
        let (upper, lower) = (usize::from(upper) - 1, usize::from(lower) - 1);
        let expected = if upper == lower {
            format!("Bát Thuần {}", PURE[upper])
        } else {
            format!("{} {} ", IMAGES[upper], IMAGES[lower])
        };
        assert!(name.starts_with(&expected), "{name}");
    }
}

#[test]
fn draws_lines_from_the_bottom_up() {
    assert_eq!(trigram_lines(4), [true, false, false]); // Chấn
    assert_eq!(trigram_lines(7), [false, false, true]); // Cấn
    let peace = hexagram(8, 1, 1); // Địa Thiên Thái
    assert_eq!(peace.number, 11);
    assert_eq!(peace.lines, [true, true, true, false, false, false]);
}

#[test]
fn treats_a_zero_remainder_as_the_last_number() {
    // 1 + 3 + 4 = 8 → trên là Khôn; thêm giờ 4 thành 12 → dưới Chấn, hào 6.
    let result = cast(1, 3, 4, 4);
    assert_eq!(result.name, "Địa Lôi Phục");
    assert_eq!(result.moving_line, 6);
}

#[test]
fn tracks_the_moon_and_the_sun() {
    let new = clock_info(at(2026, 12, 9, 12, 0));
    assert_eq!(new.moon.name, "Trăng non");
    assert!((new.moon.age - 0.5).abs() < 1e-9);
    // Đại Tuyết ứng với hoàng kinh 255°..270°.
    let sun = clock_info(at(2026, 12, 11, 10, 10)).sun_degrees;
    assert!((255.0..270.0).contains(&sun), "{sun}");
    assert_eq!(clock_info(at(2026, 12, 11, 10, 10)).term_index, 17);
}

#[test]
fn asks_to_refresh_at_the_next_hour_boundary_or_midnight() {
    let wait = |h, m| clock_info(at(2026, 12, 11, h, m)).refresh_in_seconds;
    assert_eq!(wait(10, 10), 50 * 60);
    assert_eq!(wait(11, 0), 2 * 3600);
    assert_eq!(wait(23, 30), 30 * 60);
    assert_eq!(wait(0, 0), 3600);
}
