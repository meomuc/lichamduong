//! Kho Ngày tốt theo tháng (từ xemngay.com), dựng trên `Loader`.

use crate::loader::Loader;
use crate::xemngay::month::GoodDay;
use chrono::{Datelike, NaiveDate};
use std::ops::{Deref, DerefMut};

/// Tháng cần xem: (năm, tháng).
pub type MonthKey = (i32, u32);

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
pub struct GoodDays(Loader<MonthKey, Vec<GoodDay>>);

impl Deref for GoodDays {
    type Target = Loader<MonthKey, Vec<GoodDay>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for GoodDays {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl GoodDays {
    /// Ngày tốt của một ngày, nếu tháng của nó đã tải xong và ngày đó có trong danh sách.
    pub fn day(&self, date: NaiveDate) -> Option<&GoodDay> {
        self.get(&(date.year(), date.month()))?
            .iter()
            .find(|d| d.date == date)
    }

    /// Cả tháng, tốt nhất đứng đầu.
    pub fn month(&self, key: MonthKey) -> &[GoodDay] {
        self.get(&key).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loader::Status;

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
    fn a_delivered_month_marks_its_days_and_is_not_asked_again() {
        let mut store = GoodDays::default();
        let request = store.request(&[(2026, 12)], false).remove(0);
        assert!(store.deliver(&request, Ok(vec![day("2026-12-14", "Hoàn hảo")])));
        let date: NaiveDate = "2026-12-14".parse().unwrap();
        assert_eq!(store.day(date).unwrap().rating, "Hoàn hảo");
        assert_eq!(store.month((2026, 12)).len(), 1);
        assert_eq!(store.status(&[(2026, 12)]), Status::Ready);
        assert!(store.request(&[(2026, 12)], false).is_empty());
    }

    #[test]
    fn a_late_answer_for_a_replaced_request_never_shows() {
        let mut store = GoodDays::default();
        let old = store.request(&[(2026, 12)], false).remove(0);
        store.deliver(&old, Err("mất mạng".into()));
        let newer = store.retry(&[(2026, 12)]).remove(0);
        assert!(!store.deliver(&old, Ok(vec![day("2026-12-14", "Tuyệt vời")])));
        assert!(store.deliver(&newer, Ok(vec![day("2026-12-20", "Rất tốt")])));
        assert!(store.day("2026-12-14".parse().unwrap()).is_none());
    }

    #[test]
    fn the_three_best_ratings_are_solid_the_rest_hollow() {
        assert_eq!(tier_of("Hoàn hảo"), Tier::Top);
        assert_eq!(tier_of("Tuyệt vời"), Tier::Top);
        assert_eq!(tier_of("Rất tốt"), Tier::Good);
    }
}
