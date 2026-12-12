//! Kho Ngày tốt theo tháng (từ xemngay.com). Lõi chỉ giữ trạng thái: việc tải chạy ở luồng nền của app
//! rồi trả kết quả về qua `deliver`. Mỗi lần xin tải có một số phiếu; kết quả mang phiếu cũ thì bỏ.

use crate::xemngay::month::GoodDay;
use chrono::{Datelike, NaiveDate};
use std::collections::HashMap;

/// Tháng cần xem: (năm, tháng).
pub type MonthKey = (i32, u32);

/// Một lần xin tải. App tải rồi gọi `deliver` với đúng bản này.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub year: i32,
    pub month: u32,
    pub ticket: u64,
    /// Bỏ qua cache trên đĩa.
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Loading,
    Error(String),
    Ready,
}

/// Ba hạng cao nhất hiện dấu đặc, các hạng còn lại dấu rỗng.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tier {
    #[default]
    None,
    Top,
    Good,
}

const TOP: [&str; 3] = ["Hoàn hảo", "Gần như hoàn hảo", "Tuyệt vời"];

pub fn tier_of(rating: &str) -> Tier {
    if TOP.contains(&rating) {
        Tier::Top
    } else {
        Tier::Good
    }
}

#[derive(Debug, Default)]
struct Slot {
    days: Option<Vec<GoodDay>>,
    error: Option<String>,
    /// Phiếu của lần tải đang chạy.
    pending: Option<u64>,
}

#[derive(Debug, Default)]
pub struct GoodDays {
    months: HashMap<MonthKey, Slot>,
    last_ticket: u64,
}

impl GoodDays {
    /// Các tháng chưa có dữ liệu và chưa đang tải; đánh dấu đang tải rồi trả để app đi tải.
    /// Tháng đã lỗi không tự tải lại: người dùng bấm thử lại (`retry`).
    pub fn request(&mut self, months: &[MonthKey], force: bool) -> Vec<Request> {
        let mut requests = Vec::new();
        for &(year, month) in months {
            let slot = self.months.entry((year, month)).or_default();
            let settled = slot.days.is_some() || slot.error.is_some();
            if slot.pending.is_some() || (settled && !force) {
                continue;
            }
            self.last_ticket += 1;
            slot.pending = Some(self.last_ticket);
            requests.push(Request {
                year,
                month,
                ticket: self.last_ticket,
                force,
            });
        }
        requests
    }

    /// Thử lại các tháng đang lỗi trong `months`.
    pub fn retry(&mut self, months: &[MonthKey]) -> Vec<Request> {
        for key in months {
            if let Some(slot) = self.months.get_mut(key) {
                if slot.pending.is_none() {
                    slot.error = None;
                }
            }
        }
        self.request(months, false)
    }

    /// Nhận kết quả. `false` nếu phiếu đã cũ (đã có lần tải mới hơn): kết quả bị bỏ.
    pub fn deliver(&mut self, request: &Request, result: Result<Vec<GoodDay>, String>) -> bool {
        let Some(slot) = self.months.get_mut(&(request.year, request.month)) else {
            return false;
        };
        if slot.pending != Some(request.ticket) {
            return false;
        }
        slot.pending = None;
        match result {
            Ok(days) => {
                slot.days = Some(days);
                slot.error = None;
            }
            // Giữ dữ liệu cũ nếu có, chỉ ghi lỗi.
            Err(error) => slot.error = Some(error),
        }
        true
    }

    pub fn day(&self, date: NaiveDate) -> Option<&GoodDay> {
        self.months
            .get(&(date.year(), date.month()))?
            .days
            .as_ref()?
            .iter()
            .find(|d| d.date == date)
    }

    pub fn status(&self, months: &[MonthKey]) -> Status {
        let slot = |key: &MonthKey| self.months.get(key);
        if months
            .iter()
            .any(|k| slot(k).is_none_or(|s| s.days.is_none() && s.error.is_none()))
        {
            return Status::Loading;
        }
        months
            .iter()
            .find_map(|k| slot(k).and_then(|s| s.error.clone()))
            .map_or(Status::Ready, Status::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(date: &str, rating: &str) -> GoodDay {
        GoodDay {
            date: date.parse().unwrap(),
            lunar: "1/1".into(),
            rating: rating.into(),
            can_chi: String::new(),
            duty: "Kiến".into(),
            kind: "Hoàng Đạo".into(),
            good_stars: String::new(),
            bad_stars: String::new(),
        }
    }

    #[test]
    fn a_month_is_requested_once_until_it_answers() {
        let mut store = GoodDays::default();
        assert_eq!(store.request(&[(2026, 12)], false).len(), 1);
        assert!(store.request(&[(2026, 12)], false).is_empty());
        assert_eq!(store.status(&[(2026, 12)]), Status::Loading);
    }

    #[test]
    fn a_delivered_month_marks_its_days_and_is_not_asked_again() {
        let mut store = GoodDays::default();
        let request = store.request(&[(2026, 12)], false).remove(0);
        assert!(store.deliver(&request, Ok(vec![day("2026-12-14", "Hoàn hảo")])));
        let date: NaiveDate = "2026-12-14".parse().unwrap();
        assert_eq!(store.day(date).unwrap().rating, "Hoàn hảo");
        assert_eq!(store.status(&[(2026, 12)]), Status::Ready);
        assert!(store.request(&[(2026, 12)], false).is_empty());
    }

    #[test]
    fn a_late_answer_from_an_older_ticket_is_dropped() {
        let mut store = GoodDays::default();
        let old = store.request(&[(2026, 12)], false).remove(0);
        // Lỗi, người dùng thử lại: phiếu mới thay phiếu cũ.
        store.deliver(&old, Err("mất mạng".into()));
        let newer = store.retry(&[(2026, 12)]).remove(0);
        assert!(newer.ticket > old.ticket);
        // Phiếu cũ đến muộn lần nữa: bỏ, không đè lên lần tải đang chạy.
        assert!(!store.deliver(&old, Ok(vec![day("2026-12-14", "Tuyệt vời")])));
        assert_eq!(store.status(&[(2026, 12)]), Status::Loading);
        assert!(store.deliver(&newer, Ok(vec![day("2026-12-20", "Rất tốt")])));
        assert!(store.day("2026-12-14".parse().unwrap()).is_none());
    }

    #[test]
    fn an_error_waits_for_retry_and_keeps_the_message() {
        let mut store = GoodDays::default();
        let request = store.request(&[(2026, 12)], false).remove(0);
        store.deliver(&request, Err("Không tải được xemngay.com".into()));
        assert_eq!(
            store.status(&[(2026, 12)]),
            Status::Error("Không tải được xemngay.com".into())
        );
        assert!(store.request(&[(2026, 12)], false).is_empty());
        assert_eq!(store.retry(&[(2026, 12)]).len(), 1);
        assert_eq!(store.status(&[(2026, 12)]), Status::Loading);
    }

    #[test]
    fn the_three_best_ratings_are_solid_the_rest_hollow() {
        assert_eq!(tier_of("Hoàn hảo"), Tier::Top);
        assert_eq!(tier_of("Tuyệt vời"), Tier::Top);
        assert_eq!(tier_of("Rất tốt"), Tier::Good);
    }
}
