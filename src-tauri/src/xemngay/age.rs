//! Xem ngày theo tuổi: trang "ngày tốt trong tháng" kèm ngày sinh người xem.

use super::month::{ranked_days, GoodDay};
use super::parser::{by_id, required};
use chrono::NaiveDate;
use scraper::Html;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClashDay {
    pub date: NaiveDate,
    pub can_chi: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgeMonth {
    pub year: i32,
    pub month: u32,
    /// Ngày sinh âm lịch, ví dụ "27/04/1985".
    pub birth_lunar: String,
    /// "ngày:Ất Dậu, tháng:Tân Tỵ, năm:Ất Sửu".
    pub birth_can_chi: String,
    /// Ngày dương trong tháng xung khắc với tuổi.
    pub clash_days: Vec<ClashDay>,
    pub clash_months: String,
    pub clash_years: String,
    /// Ngày tốt đã loại ngày xung khắc, tốt nhất đứng đầu.
    pub days: Vec<GoodDay>,
}

/// Phần sau dấu hai chấm của nhãn, ví dụ "Các năm không hợp tuổi:…".
fn value_of(label: &str) -> &str {
    label.rsplit_once(':').map_or("", |(_, value)| value).trim()
}

/// "11 (Kỷ Mùi),13 (Tân Dậu)"; câu bắt đầu bằng "Không" là không có ngày nào.
fn clash_days(text: &str, year: i32, month: u32) -> Option<Vec<ClashDay>> {
    if text.starts_with("Không") {
        return Some(Vec::new());
    }
    text.split(',')
        .map(|part| {
            let (day, can_chi) = part.trim().split_once('(')?;
            Some(ClashDay {
                date: NaiveDate::from_ymd_opt(year, month, day.trim().parse().ok()?)?,
                can_chi: can_chi.trim_end_matches(')').trim().to_string(),
            })
        })
        .collect()
}

/// Thông báo lỗi không bao giờ chép lại nội dung trang: trang có ngày sinh.
pub fn parse(html: &str, year: i32, month: u32, birth: NaiveDate) -> Result<AgeMonth, String> {
    let document = Html::parse_document(html);
    let root = document.root_element();
    let viewer = required(by_id(root, "lblSinhNgay")?, "ngày sinh")?;
    // Trang bỏ qua ngày sinh thì danh sách chưa lọc theo tuổi: không được dùng.
    if !viewer.contains(&birth.format("%d/%m/%Y").to_string()) {
        return Err("xemngay.com trả về kết quả của ngày sinh khác".into());
    }
    // Kiểm tra tiêu đề đúng tháng trước khi đọc các nhãn.
    let days = ranked_days(root, year, month)?;
    let birth_lunar = viewer
        .split_once("nhằm ngày")
        .and_then(|(_, rest)| rest.split_once("ÂL"))
        .map_or("", |(date, _)| date.trim());
    let birth_can_chi = viewer
        .split_once('(')
        .and_then(|(_, rest)| rest.split_once(')'))
        .map_or("", |(text, _)| text.trim());

    let changed = || "Không đọc được ngày xung khắc (trang có thể đã đổi cấu trúc)".to_string();
    let clashes = by_id(root, "lblNgayxung")?;
    let (_, listed) = clashes.split_once("(nên tránh):").ok_or_else(changed)?;

    Ok(AgeMonth {
        year,
        month,
        birth_lunar: required(birth_lunar.to_string(), "ngày sinh âm lịch")?,
        birth_can_chi: required(birth_can_chi.to_string(), "can chi ngày sinh")?,
        clash_days: clash_days(listed.trim(), year, month).ok_or_else(changed)?,
        clash_months: value_of(&by_id(root, "lblThangxung")?).to_string(),
        clash_years: value_of(&by_id(root, "lblNamxung")?)
            .split(',')
            .map(str::trim)
            .collect::<Vec<_>>()
            .join(", "),
        days,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEC: &str = include_str!("../../tests/fixtures/xemngay-age-2026-12.html");
    const NO_BIRTH: &str = include_str!("../../tests/fixtures/xemngay-month-2026-12.html");

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn birth() -> NaiveDate {
        date(1985, 6, 15)
    }

    #[test]
    fn reads_the_viewer_and_the_days_to_avoid() {
        let result = parse(DEC, 2026, 12, birth()).unwrap();
        assert_eq!(result.birth_lunar, "27/04/1985");
        assert_eq!(
            result.birth_can_chi,
            "ngày:Ất Dậu, tháng:Tân Tỵ, năm:Ất Sửu"
        );
        let clashes: Vec<_> = result
            .clash_days
            .iter()
            .map(|c| (c.date, c.can_chi.as_str()))
            .collect();
        assert_eq!(
            clashes,
            [
                (date(2026, 12, 11), "Kỷ Mùi"),
                (date(2026, 12, 13), "Tân Dậu")
            ]
        );
        assert_eq!(result.clash_months, "02/2026 (Tân Mão)");
        assert_eq!(result.clash_years, "Kỷ mùi, Quý mùi, Tân mão, Tân dậu");
    }

    #[test]
    fn good_days_leave_out_the_clashing_ones() {
        let result = parse(DEC, 2026, 12, birth()).unwrap();
        assert_eq!(result.days.len(), 9);
        assert!(result.days.iter().all(|d| d.date != date(2026, 12, 13)));
        assert!(result.days.iter().any(|d| d.date == date(2026, 12, 19)));
    }

    #[test]
    fn a_month_without_clashing_days_is_not_an_error() {
        let page = DEC.replace("11 (Kỷ Mùi),13 (Tân Dậu)", "Không có ngày nào xung cả");
        assert!(parse(&page, 2026, 12, birth())
            .unwrap()
            .clash_days
            .is_empty());
    }

    #[test]
    fn rejects_pages_that_are_not_about_this_viewer_and_month() {
        // Trang không có ngày sinh không được hiện như kết quả của người dùng.
        assert!(parse(NO_BIRTH, 2026, 12, birth()).is_err());
        assert!(parse(DEC, 2026, 12, date(1990, 1, 1)).is_err());
        assert!(parse(DEC, 2027, 1, birth()).is_err());
        let garbled = DEC.replace("11 (Kỷ Mùi),13 (Tân Dậu)", "xem bên dưới");
        assert!(parse(&garbled, 2026, 12, birth()).is_err());
    }

    #[test]
    fn error_messages_never_contain_the_birth_date() {
        let error = parse(DEC, 2026, 12, date(1990, 1, 1)).unwrap_err();
        assert!(
            !error.contains("1990") && !error.contains("1985"),
            "{error}"
        );
    }
}
