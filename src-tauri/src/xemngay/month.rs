//! Trang "ngày tốt trong tháng" của xemngay.com: một lần tải cho cả tháng.

use super::parser::{clean, selector};
use crate::lunar::solar_to_lunar;
use chrono::{Datelike, NaiveDate};
use scraper::{ElementRef, Html};
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoodDay {
    pub date: NaiveDate,
    /// Ngày âm tính offline, dạng "9/11".
    pub lunar: String,
    /// "Hoàn hảo", "Tuyệt vời", "Rất tốt"...
    pub rating: String,
    pub can_chi: String,
    pub duty: String,
    /// Ví dụ "Bảo Quang Hoàng Đạo".
    pub kind: String,
    pub good_stars: String,
    pub bad_stars: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonthDays {
    pub year: i32,
    pub month: u32,
    /// Theo thứ tự xếp hạng của trang, tốt nhất đứng đầu.
    pub days: Vec<GoodDay>,
}

/// Đoạn nằm giữa nhãn `start` và nhãn `end` (hoặc hết chuỗi).
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let after = text.split_once(start).map_or("", |(_, rest)| rest);
    after.split_once(end).map_or(after, |(head, _)| head).trim()
}

fn date_in(text: &str) -> Option<NaiveDate> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '/'))
        .find_map(|part| NaiveDate::parse_from_str(part, "%d/%m/%Y").ok())
}

fn good_day(item: ElementRef) -> Result<Option<GoodDay>, String> {
    let (Some(link), Some(details)) = (
        item.select(&selector("a")?).next(),
        item.select(&selector(".day-details")?).next(),
    ) else {
        return Ok(None);
    };
    let Some(date) = date_in(&clean(link)) else {
        return Ok(None);
    };
    // Dạng: ", Hoàn hảo, Ngày Ất Sửu Trực: Trừ, là ngày ... Sao tốt: ... Sao xấu: ..."
    let text = clean(details);
    let head = text.split_once("Trực:").map_or("", |(head, _)| head);
    let Some((rating, can_chi)) = head.split_once("Ngày ") else {
        return Ok(None);
    };
    let rating = rating.trim_matches(|c: char| c == ',' || c.is_whitespace());
    let duty = between(&text, "Trực:", "Sao tốt:");
    let (duty, kind) = duty.split_once(", là ngày ").unwrap_or((duty, ""));
    if rating.is_empty() {
        return Ok(None);
    }
    let lunar = solar_to_lunar(date);
    let leap = if lunar.leap { " nhuận" } else { "" };
    Ok(Some(GoodDay {
        date,
        lunar: format!("{}/{}{leap}", lunar.day, lunar.month),
        rating: rating.to_string(),
        can_chi: can_chi.trim().to_string(),
        duty: duty.trim().to_string(),
        kind: kind.trim().to_string(),
        good_stars: between(&text, "Sao tốt:", "Sao xấu:").to_string(),
        bad_stars: between(&text, "Sao xấu:", "\u{0}").to_string(),
    }))
}

pub fn parse(html: &str, year: i32, month: u32) -> Result<MonthDays, String> {
    let document = Html::parse_document(html);
    let days = ranked_days(document.root_element(), year, month)?;
    Ok(MonthDays { year, month, days })
}

/// Danh sách ngày tốt của đúng tháng yêu cầu, theo thứ tự xếp hạng.
pub(super) fn ranked_days(root: ElementRef, year: i32, month: u32) -> Result<Vec<GoodDay>, String> {
    let changed = || "Không đọc được ngày tốt từ xemngay.com (trang có thể đã đổi cấu trúc)";
    let title = root
        .select(&selector("[id$='__ctl0_hTieuDe']")?)
        .next()
        .map(clean)
        .ok_or_else(changed)?;
    if !title.ends_with(&format!(" {month}/{year}")) {
        return Err(format!("xemngay.com trả về tháng khác: {title}"));
    }
    let mut days = Vec::new();
    for item in root.select(&selector("ul.day-list > li")?) {
        if let Some(day) = good_day(item)? {
            if (day.date.year(), day.date.month()) == (year, month) {
                days.push(day);
            }
        }
    }
    if days.is_empty() {
        return Err(changed().into());
    }
    Ok(days)
}

/// Trả dữ liệu từ cache; chỉ gọi `fetch` khi chưa có cache hoặc `force`.
pub async fn load_month<F, Fut>(
    cache_dir: &Path,
    year: i32,
    month: u32,
    force: bool,
    fetch: F,
) -> Result<MonthDays, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<String, String>>,
{
    let file = cache_dir.join(format!("month-{year}-{month:02}.json"));
    if !force {
        let cached = std::fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<MonthDays>(&bytes).ok())
            .filter(|c| (c.year, c.month) == (year, month) && !c.days.is_empty());
        if let Some(cached) = cached {
            return Ok(cached);
        }
    }
    let result = parse(&fetch().await?, year, month)?;
    // Lỗi ghi cache không được làm mất dữ liệu vừa tải.
    if let Err(error) = serde_json::to_vec(&result)
        .map_err(std::io::Error::from)
        .and_then(|bytes| crate::storage::write_atomic(&file, &bytes))
    {
        eprintln!("không ghi được cache tháng {month}/{year}: {error}");
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const DEC: &str = include_str!("../../tests/fixtures/xemngay-month-2026-12.html");
    const JAN: &str = include_str!("../../tests/fixtures/xemngay-month-2027-01.html");

    fn dates(month: &MonthDays) -> Vec<String> {
        month
            .days
            .iter()
            .map(|d| d.date.format("%d/%m").to_string())
            .collect()
    }

    #[test]
    fn reads_the_days_in_ranking_order() {
        let dec = parse(DEC, 2026, 12).unwrap();
        assert_eq!(
            dates(&dec),
            ["17/12", "24/12", "12/12", "13/12", "28/12", "29/12", "16/12", "31/12", "25/12"]
        );
        let best = &dec.days[0];
        assert_eq!(best.rating, "Hoàn hảo");
        assert_eq!(best.can_chi, "Ất Sửu");
        assert_eq!(best.lunar, "9/11");
        assert_eq!(best.duty, "Trừ");
        assert_eq!(best.kind, "Bảo Quang Hoàng Đạo");
        assert!(best.good_stars.starts_with("Thiên ân, Địa tài"));
        assert!(best.bad_stars.ends_with("Tam tang"));
        assert_eq!(dec.days[2].rating, "Gần như hoàn hảo");

        let jan = parse(JAN, 2027, 1).unwrap();
        assert_eq!(jan.days.len(), 9);
        assert_eq!(dates(&jan)[..2], ["05/01", "08/01"]);
        assert_eq!(jan.days[8].rating, "Khá tốt");
    }

    #[test]
    fn rejects_a_page_for_another_month_or_without_days() {
        assert!(parse(DEC, 2027, 1).is_err());
        assert!(parse("<html><body>bảo trì</body></html>", 2026, 12).is_err());
    }

    fn load(dir: &Path, force: bool, page: &str, calls: &Cell<u32>) -> Result<MonthDays, String> {
        tauri::async_runtime::block_on(load_month(dir, 2026, 12, force, || async {
            calls.set(calls.get() + 1);
            Ok(page.to_string())
        }))
    }

    #[test]
    fn a_month_is_downloaded_once() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let first = load(dir.path(), false, DEC, &calls).unwrap();
        assert_eq!(load(dir.path(), false, DEC, &calls).unwrap(), first);
        assert_eq!(calls.get(), 1);
        load(dir.path(), true, DEC, &calls).unwrap();
        assert_eq!(calls.get(), 2);
        assert!(dir.path().join("month-2026-12.json").exists());
    }

    #[test]
    fn a_bad_page_is_not_cached() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        assert!(load(dir.path(), false, "<html></html>", &calls).is_err());
        assert!(!dir.path().join("month-2026-12.json").exists());
    }
}
