//! Dữ liệu hiển thị của các mục dưới Tờ lịch: Phong thủy (Chi tiết ngày), Ngày tốt nhất, Xem ngày theo tuổi.
//! Chỉ là chữ đã dựng sẵn; việc tải do `Loader` và `data` lo.

use crate::good_days::{tier_of, Tier};
use crate::lunar::DayInfo;
use crate::sheet::weekday_name;
use crate::xemngay::{age::AgeMonth, month::GoodDay, DayDetail, Star};
use chrono::{Datelike, NaiveDate};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    pub name: String,
    /// Số sao trên thang 5, có thể lẻ nửa sao.
    pub stars: f32,
    pub good: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DetailView {
    /// "Bảo Quang Hoàng Đạo": Hoàng Đạo hiện màu vàng.
    pub kind: String,
    pub hoang_dao: bool,
    pub verdict: String,
    pub should_do: String,
    pub avoid: String,
    pub rows: Vec<Row>,
    pub scores: Vec<Score>,
    pub good_stars: Vec<Row>,
    pub bad_stars: Vec<Row>,
}

fn join_or_none(items: &[String]) -> String {
    if items.is_empty() {
        "Không có".to_string()
    } else {
        items.join(" · ")
    }
}

fn stars(list: &[Star]) -> Vec<Row> {
    list.iter()
        .map(|s| Row {
            label: s.name.clone(),
            value: s.note.clone(),
        })
        .collect()
}

/// Thứ tự theo nhu cầu liếc nhanh: đánh giá ngày, việc nên làm và tránh, giờ tốt, rồi chi tiết.
pub fn detail_view(detail: &DayDetail) -> DetailView {
    let row = |label: &str, value: String| Row {
        label: label.to_string(),
        value,
    };
    let avoid: Vec<String> = detail
        .avoid
        .iter()
        .chain(detail.limit.iter())
        .cloned()
        .collect();
    DetailView {
        kind: detail.day_kind.clone(),
        hoang_dao: detail.day_kind.contains("Hoàng Đạo"),
        verdict: detail.verdict.clone(),
        should_do: join_or_none(&detail.should_do),
        avoid: join_or_none(&avoid),
        rows: vec![
            row("Giờ tốt", detail.lucky_hours.clone()),
            row(
                "Xuất hành",
                format!(
                    "Tài lộc {} · Hỷ thần (nhân duyên) {} · Tránh {}",
                    detail.wealth_direction, detail.love_direction, detail.bad_direction
                ),
            ),
            row("Xung ngày", detail.day_conflicts.clone()),
            row("Xung tháng", detail.month_conflicts.clone()),
            row("Trực", detail.duty.clone()),
            row("Nạp âm", detail.nap_am.clone()),
            row(
                "Tiết khí",
                format!("{} ({})", detail.solar_term, detail.season),
            ),
            row(
                "Sao",
                format!(
                    "{} · hành {} · {}",
                    detail.mansion, detail.mansion_element, detail.mansion_animal
                ),
            ),
        ],
        scores: detail
            .activities
            .iter()
            .map(|a| Score {
                name: a.name.clone(),
                stars: a.score.clamp(0.0, 5.0),
                good: a.score >= 2.5,
            })
            .collect(),
        good_stars: stars(&detail.good_stars),
        bad_stars: stars(&detail.bad_stars),
    }
}

/// Mất mạng và chưa có dữ liệu lưu: vẫn hiện phần tính được ngay trên máy.
pub fn offline_text(info: &DayInfo) -> String {
    format!(
        "Tiết khí: {}\nGiờ hoàng đạo: {}",
        info.solar_term,
        info.lucky_hours.join(", ")
    )
}

/// Một dòng trong danh sách Ngày tốt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoodRow {
    pub iso: String,
    pub day: String,
    pub rating: String,
    pub sub: String,
    pub tier: Tier,
    pub selected: bool,
    pub stars: String,
    pub label: String,
}

pub fn good_row(day: &GoodDay, selected: NaiveDate, today: NaiveDate) -> GoodRow {
    let weekday = weekday_name(day.date);
    let past = if day.date < today { " · đã qua" } else { "" };
    GoodRow {
        iso: day.date.format("%Y-%m-%d").to_string(),
        day: day.date.day().to_string(),
        rating: day.rating.clone(),
        sub: format!("{weekday} · âm {} · Trực {}{past}", day.lunar, day.duty),
        tier: tier_of(&day.rating),
        selected: day.date == selected,
        stars: format!("Sao tốt: {}\nSao xấu: {}", day.good_stars, day.bad_stars),
        label: format!(
            "{}, {}, âm {}, Trực {}{past}",
            day.date.format("%d/%m/%Y"),
            day.rating,
            day.lunar,
            day.duty
        ),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClashChip {
    pub iso: String,
    pub text: String,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgeView {
    pub birth: String,
    pub can_chi: String,
    pub clash: Vec<ClashChip>,
    pub days: Vec<GoodRow>,
    pub clash_months: String,
    pub clash_years: String,
}

pub fn age_view(age: &AgeMonth, selected: NaiveDate, today: NaiveDate) -> AgeView {
    AgeView {
        birth: format!("Sinh {} âm lịch", age.birth_lunar),
        can_chi: age.birth_can_chi.replace(':', " "),
        clash: age
            .clash_days
            .iter()
            .map(|d| ClashChip {
                iso: d.date.format("%Y-%m-%d").to_string(),
                text: format!("{}/{} · {}", d.date.day(), d.date.month(), d.can_chi),
                selected: d.date == selected,
            })
            .collect(),
        days: age
            .days
            .iter()
            .map(|d| good_row(d, selected, today))
            .collect(),
        clash_months: age.clash_months.clone(),
        clash_years: age.clash_years.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xemngay::age::ClashDay;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn good(date: NaiveDate, rating: &str) -> GoodDay {
        GoodDay {
            date,
            lunar: "5/11".into(),
            rating: rating.into(),
            can_chi: "Giáp Tý".into(),
            duty: "Kiến".into(),
            kind: "Hoàng Đạo".into(),
            good_stars: "Thiên ân".into(),
            bad_stars: "Địa phá".into(),
        }
    }

    #[test]
    fn a_good_day_row_marks_the_selected_and_past_days() {
        let row = good_row(
            &good(d(2026, 12, 10), "Hoàn hảo"),
            d(2026, 12, 10),
            d(2026, 12, 12),
        );
        assert!(row.selected && row.tier == Tier::Top);
        assert_eq!(row.day, "10");
        assert!(row.sub.contains("Thứ Năm") && row.sub.ends_with("đã qua"));
        let later = good_row(
            &good(d(2026, 12, 14), "Rất tốt"),
            d(2026, 12, 10),
            d(2026, 12, 12),
        );
        assert!(!later.selected && later.tier == Tier::Good && !later.sub.contains("đã qua"));
    }

    #[test]
    fn age_view_lists_clash_days_and_the_matching_good_days() {
        let age = AgeMonth {
            year: 2026,
            month: 12,
            birth_lunar: "27/04/1985".into(),
            birth_can_chi: "ngày:Ất Dậu, tháng:Tân Tỵ, năm:Ất Sửu".into(),
            clash_days: vec![ClashDay {
                date: d(2026, 12, 11),
                can_chi: "Kỷ Mùi".into(),
            }],
            clash_months: "tháng 3".into(),
            clash_years: "1983".into(),
            days: vec![good(d(2026, 12, 14), "Tuyệt vời")],
        };
        let view = age_view(&age, d(2026, 12, 11), d(2026, 12, 12));
        assert_eq!(view.birth, "Sinh 27/04/1985 âm lịch");
        assert_eq!(view.can_chi, "ngày Ất Dậu, tháng Tân Tỵ, năm Ất Sửu");
        assert_eq!(view.clash[0].text, "11/12 · Kỷ Mùi");
        assert!(view.clash[0].selected);
        assert_eq!(view.days.len(), 1);
    }

    #[test]
    fn the_offline_text_still_has_the_solar_term_and_lucky_hours() {
        let info = crate::lunar::day_info(d(2026, 12, 12));
        let text = offline_text(&info);
        assert!(text.contains(info.solar_term));
        assert!(text.contains(&info.lucky_hours[0]));
    }

    #[test]
    fn an_empty_list_reads_as_none_rather_than_blank() {
        assert_eq!(join_or_none(&[]), "Không có");
        assert_eq!(join_or_none(&["a".into(), "b".into()]), "a · b");
    }
}
