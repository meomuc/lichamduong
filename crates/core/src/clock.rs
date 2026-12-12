//! Đồng hồ kim: góc kim, giờ chữ, mặt nào được vẽ và nhịp vẽ (ADR 0004: ẩn hoặc bị che thì ngừng vẽ).

use chrono::{NaiveTime, Timelike};
use std::time::Duration;

/// Mặt đồng hồ bản native vẽ được. Mặt khác trong `settings.json` hiện Tối giản,
/// còn lựa chọn đã lưu giữ nguyên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Minimal,
}

impl Face {
    pub fn resolve(_saved: &str) -> Self {
        Face::Minimal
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
        for saved in ["theme", "ink", "luopan", "dharma", "không có mặt này"] {
            assert_eq!(Face::resolve(saved), Face::Minimal);
        }
    }

    #[test]
    fn a_hidden_or_covered_clock_draws_nothing() {
        assert_eq!(beat(true, true), None);
        assert_eq!(beat(true, false), None);
        assert!(beat(false, true).unwrap() < Duration::from_millis(20));
        assert_eq!(beat(false, false), Some(Duration::from_secs(1)));
    }
}
