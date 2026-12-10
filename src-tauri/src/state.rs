//! Ngày đang chọn, dùng chung cho cả 3 widget.

use chrono::{Datelike, NaiveDate};

pub const MIN_YEAR: i32 = 1900;
pub const MAX_YEAR: i32 = 2199;

#[derive(Debug)]
pub struct AppState {
    pub selected_date: NaiveDate,
    /// Tăng mỗi lần chọn ngày, để bỏ kết quả đến muộn.
    pub revision: u64,
}

/// Đầu vào từ webview: chỉ nhận `YYYY-MM-DD` trong khoảng hỗ trợ.
pub fn parse_date(text: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .ok()
        .filter(|d| (MIN_YEAR..=MAX_YEAR).contains(&d.year()))
        .ok_or_else(|| format!("Ngày không hợp lệ (cần {MIN_YEAR}-{MAX_YEAR}, dạng YYYY-MM-DD)"))
}

impl AppState {
    pub fn new(today: NaiveDate) -> Self {
        Self {
            selected_date: today,
            revision: 0,
        }
    }

    pub fn select(&mut self, date: NaiveDate) -> u64 {
        self.selected_date = date;
        self.revision += 1;
        self.revision
    }

    pub fn is_current(&self, revision: u64) -> bool {
        self.revision == revision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn accepts_iso_dates_in_range() {
        assert_eq!(parse_date("2026-12-10"), Ok(date(2026, 12, 10)));
    }

    #[test]
    fn rejects_bad_or_out_of_range_dates() {
        for text in [
            "",
            "10/12/2026",
            "2026-13-01",
            "2026-02-30",
            "1899-12-31",
            "2200-01-01",
        ] {
            assert!(parse_date(text).is_err(), "{text}");
        }
    }

    #[test]
    fn an_older_selection_is_no_longer_current() {
        let mut state = AppState::new(date(2026, 12, 10));
        let first = state.select(date(2026, 12, 11));
        let second = state.select(date(2026, 12, 12));
        assert!(!state.is_current(first));
        assert!(state.is_current(second));
        assert_eq!(state.selected_date, date(2026, 12, 12));
    }
}
