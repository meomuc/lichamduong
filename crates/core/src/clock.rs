//! Đồng hồ kim: góc kim, giờ chữ, mặt nào được vẽ và nhịp vẽ (ADR 0004: ẩn hoặc bị che thì ngừng vẽ).

use crate::fengshui::{clock_info, Element};
use crate::sheet::weekday_name;
use chrono::{Datelike, NaiveDateTime, NaiveTime, Timelike};
use std::time::Duration;

/// Mặt đồng hồ bản native vẽ được. Mặt khác trong `settings.json` hiện Tối giản,
/// còn lựa chọn đã lưu giữ nguyên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Minimal,
    LuoPan,
    Dharma,
}

/// Các mặt người dùng chọn được: (mã lưu trong `settings.json`, tên hiện ra).
pub const FACE_CHOICES: [(&str, &str); 3] = [
    ("theme", "Theo theme"),
    ("luopan", "La Kinh"),
    ("dharma", "Pháp luân"),
];

impl Face {
    pub fn resolve(saved: &str) -> Self {
        match saved {
            "luopan" => Face::LuoPan,
            "dharma" => Face::Dharma,
            _ => Face::Minimal,
        }
    }

    /// Mã trong `FACE_CHOICES` đang được chọn.
    pub fn choice(self) -> &'static str {
        match self {
            Face::Minimal => "theme",
            Face::LuoPan => "luopan",
            Face::Dharma => "dharma",
        }
    }
}

/// Pháp luân quay một nấc 3° mỗi giây, hết một vòng sau 120 giây; đứng yên khi `moving` tắt
/// (kim giây tắt, ngủ, hoặc Windows tắt hiệu ứng).
pub fn wheel_angle(unix_seconds: i64, moving: bool) -> f32 {
    if moving {
        (unix_seconds.rem_euclid(120) * 3) as f32
    } else {
        0.0
    }
}

/// Góc quay vòng 12 chi: một vòng mỗi 24 giờ, Tý ở đỉnh lúc nửa đêm.
pub fn branch_turn(time: NaiveTime) -> f32 {
    -(time.hour() as f32 + time.minute() as f32 / 60.0) * 15.0
}

pub const ELEMENT_NAMES: [(Element, &str); 5] = [
    (Element::Wood, "Mộc"),
    (Element::Fire, "Hỏa"),
    (Element::Earth, "Thổ"),
    (Element::Metal, "Kim"),
    (Element::Water, "Thủy"),
];

fn element_name(element: Element) -> &'static str {
    ELEMENT_NAMES
        .iter()
        .find(|(e, _)| *e == element)
        .map_or("", |(_, name)| name)
}

/// Chữ trên bảng thông tin phong thủy dưới mặt đồng hồ.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoPlate {
    /// "Giờ Giáp Tý · Hoàng Đạo".
    pub hour: String,
    /// Hành của giờ.
    pub element: &'static str,
    pub element_tip: String,
    pub hexagram: &'static str,
    pub meaning: &'static str,
    pub hexagram_tip: String,
    /// Từ hào 1 (dưới cùng) tới hào 6; `true` là hào dương.
    pub lines: [bool; 6],
    pub moving_line: u8,
    pub footer: String,
}

pub fn info_plate(now: NaiveDateTime) -> InfoPlate {
    let info = clock_info(now);
    let leap = if info.lunar.leap { " nhuận" } else { "" };
    InfoPlate {
        hour: format!(
            "Giờ {} · {}",
            info.hour.can_chi,
            if info.hour.lucky {
                "Hoàng Đạo"
            } else {
                "Hắc Đạo"
            }
        ),
        element: element_name(info.hour.element),
        element_tip: format!("Hành của giờ. Ngày: {}", info.day_nap_am),
        hexagram: info.hexagram.name,
        meaning: info.hexagram.meaning,
        hexagram_tip: format!("Quẻ {}, lập theo Mai Hoa Dịch Số", info.hexagram.number),
        lines: info.hexagram.lines,
        moving_line: info.hexagram.moving_line,
        footer: format!(
            "{} {}/{} · Âm {}/{}{leap} {} · Ngày {} · {} · {}",
            weekday_name(now.date()),
            now.day(),
            now.month(),
            info.lunar.day,
            info.lunar.month,
            info.year_can_chi,
            info.day_can_chi,
            info.solar_term,
            info.moon.name
        ),
    }
}

/// Góc ba kim, tính theo độ từ 12 giờ theo chiều kim đồng hồ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandAngles {
    pub hour: f32,
    pub minute: f32,
    pub second: f32,
}

const SECOND_STEPS_PER_SECOND: f64 = 60.0;

/// Góc kim lúc `time`. Kim giờ và phút làm tròn xuống nửa độ để chỉ vẽ lại khi mắt thấy kim dời;
/// kim giây đi 60 nhịp mỗi giây, hoặc nhảy từng giây khi `smooth` tắt.
pub fn hand_angles(time: NaiveTime, smooth: bool) -> HandAngles {
    // Số nguyên để các mốc tròn (đúng 10:10:30) không lệch nửa độ vì sai số số thực.
    let millis = u64::from(time.num_seconds_from_midnight()) * 1000
        + u64::from(time.nanosecond() / 1_000_000);
    let half_degrees = |period: u64| (millis % period * 720 / period) as f64 / 2.0;
    let seconds = millis as f64 / 1000.0;
    let second = if smooth {
        (seconds * SECOND_STEPS_PER_SECOND).floor() / SECOND_STEPS_PER_SECOND % 60.0 * 6.0
    } else {
        seconds.floor() % 60.0 * 6.0
    };
    HandAngles {
        hour: half_degrees(43_200_000) as f32,
        minute: half_degrees(3_600_000) as f32,
        second: second as f32,
    }
}

pub fn time_text(time: NaiveTime) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        time.hour(),
        time.minute(),
        time.second()
    )
}

/// Pháp luân chỉ quay khi kim giây bật, widget đang được thấy và Windows không tắt hiệu ứng.
pub fn wheel_moves(second_hand: bool, asleep: bool, animations: bool) -> bool {
    second_hand && !asleep && animations
}

/// Bao lâu vẽ lại một lần; `None` là không vẽ gì (ẩn hoặc bị che hết).
pub fn beat(asleep: bool, second_hand: bool) -> Option<Duration> {
    if asleep {
        None
    } else if second_hand {
        Some(Duration::from_micros(16_667))
    } else {
        Some(Duration::from_secs(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(h: u32, m: u32, s: u32, ms: u32) -> NaiveTime {
        NaiveTime::from_hms_milli_opt(h, m, s, ms).unwrap()
    }

    #[test]
    fn the_hands_point_at_known_times() {
        let three = hand_angles(at(3, 0, 0, 0), true);
        assert_eq!((three.hour, three.minute, three.second), (90.0, 0.0, 0.0));
        let ten_ten = hand_angles(at(10, 10, 30, 0), true);
        assert_eq!(ten_ten.hour, 305.0);
        assert_eq!(ten_ten.minute, 63.0);
        assert_eq!(ten_ten.second, 180.0);
        // Chiều và nửa đêm đều về 12 giờ.
        assert_eq!(hand_angles(at(12, 0, 0, 0), true).hour, 0.0);
        assert_eq!(hand_angles(at(0, 0, 0, 0), true).hour, 0.0);
        assert_eq!(hand_angles(at(15, 0, 0, 0), true).hour, 90.0);
    }

    #[test]
    fn the_hour_and_minute_hands_move_in_half_degree_steps() {
        // Kim phút đi 0,1° mỗi giây: 4 giây đầu vẫn ở nửa độ cũ.
        assert_eq!(hand_angles(at(1, 0, 4, 0), true).minute, 0.0);
        assert_eq!(hand_angles(at(1, 0, 5, 0), true).minute, 0.5);
        // Kim giờ đi 1/120° mỗi giây: 60 giây mới dời nửa độ.
        assert_eq!(hand_angles(at(1, 0, 59, 0), true).hour, 30.0);
        assert_eq!(hand_angles(at(1, 1, 0, 0), true).hour, 30.5);
    }

    #[test]
    fn the_second_hand_takes_sixty_beats_a_second_or_ticks_whole_seconds() {
        let smooth = hand_angles(at(0, 0, 1, 500), true).second;
        assert_eq!(smooth, 9.0);
        let beat_before = hand_angles(at(0, 0, 1, 508), true).second;
        let beat_after = hand_angles(at(0, 0, 1, 517), true).second;
        assert!(beat_before < beat_after && (beat_after - beat_before - 0.1).abs() < 1e-3);
        assert_eq!(hand_angles(at(0, 0, 1, 999), false).second, 6.0);
        // Hết phút thì về 0, không chạy tới 360.
        assert!(hand_angles(at(0, 0, 59, 999), true).second < 360.0);
        assert_eq!(hand_angles(at(0, 1, 0, 0), true).second, 0.0);
    }

    #[test]
    fn the_time_text_has_two_digits_per_part() {
        assert_eq!(time_text(at(9, 5, 7, 0)), "09:05:07");
    }

    #[test]
    fn faces_the_native_app_cannot_draw_show_minimal() {
        for saved in ["theme", "ink", "bagua", "mandala", "không có mặt này"] {
            assert_eq!(Face::resolve(saved), Face::Minimal);
        }
        assert_eq!(Face::resolve("luopan"), Face::LuoPan);
        assert_eq!(Face::resolve("dharma"), Face::Dharma);
        for (id, _) in FACE_CHOICES {
            assert_eq!(Face::resolve(id).choice(), id);
        }
    }

    #[test]
    fn the_wheel_turns_three_degrees_a_second_and_stands_still_when_asked() {
        assert_eq!(wheel_angle(0, true), 0.0);
        assert_eq!(wheel_angle(1, true), 3.0);
        assert_eq!(wheel_angle(119, true), 357.0);
        assert_eq!(wheel_angle(120, true), 0.0);
        assert_eq!(
            wheel_angle(1_700_000_001, true),
            (1_700_000_001 % 120 * 3) as f32
        );
        assert_eq!(wheel_angle(57, false), 0.0);
    }

    #[test]
    fn the_wheel_stands_still_when_windows_turns_animations_off() {
        assert!(wheel_moves(true, false, true));
        assert!(!wheel_moves(true, false, false));
        assert!(!wheel_moves(true, true, true));
        assert!(!wheel_moves(false, false, true));
    }

    #[test]
    fn the_branch_ring_makes_one_turn_a_day() {
        assert_eq!(branch_turn(at(0, 0, 0, 0)), 0.0);
        assert_eq!(branch_turn(at(6, 0, 0, 0)), -90.0);
        assert_eq!(branch_turn(at(12, 30, 0, 0)), -187.5);
    }

    #[test]
    fn the_info_plate_describes_the_given_moment() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 12)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let plate = info_plate(now);
        assert!(
            plate.hour.starts_with("Giờ ") && plate.hour.contains("Tỵ"),
            "{}",
            plate.hour
        );
        assert!(plate.hour.ends_with("Hoàng Đạo") || plate.hour.ends_with("Hắc Đạo"));
        assert!(
            plate.footer.starts_with("Thứ Bảy 12/12 · Âm 4/11 "),
            "{}",
            plate.footer
        );
        assert!(["Mộc", "Hỏa", "Thổ", "Kim", "Thủy"].contains(&plate.element));
        assert!((1..=6).contains(&plate.moving_line));
        // Giờ khác thì quẻ và giờ đổi theo, ngày giữ nguyên.
        let evening = info_plate(now + chrono::Duration::hours(11));
        assert_ne!(plate.hour, evening.hour);
        assert_eq!(
            plate.footer.split(" · ").nth(1),
            evening.footer.split(" · ").nth(1)
        );
    }

    #[test]
    fn a_hidden_or_covered_clock_draws_nothing() {
        assert_eq!(beat(true, true), None);
        assert_eq!(beat(true, false), None);
        assert!(beat(false, true).unwrap() < Duration::from_millis(20));
        assert_eq!(beat(false, false), Some(Duration::from_secs(1)));
    }
}
