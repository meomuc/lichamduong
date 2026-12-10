//! Xem ngày theo tuổi: trang "ngày tốt trong tháng" kèm ngày sinh người xem.

use super::month::{ranked_days, GoodDay};
use super::parser::{by_id, required};
use chrono::NaiveDate;
use scraper::Html;
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::path::Path;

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

/// "11 (Kỷ Mùi),13 (Tân Dậu)"; trang ghi "không có" khi tháng không có ngày nào.
fn clash_days(text: &str, year: i32, month: u32) -> Option<Vec<ClashDay>> {
    if text.to_lowercase().starts_with("không") {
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
        clash_months: required(
            value_of(&by_id(root, "lblThangxung")?).to_string(),
            "tháng xung tuổi",
        )?,
        clash_years: required(
            value_of(&by_id(root, "lblNamxung")?).to_string(),
            "năm không hợp tuổi",
        )?
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(", "),
        days,
    })
}

/// Bản lưu nhớ cả ngày sinh để biết nó thuộc về ai.
#[derive(Serialize, Deserialize)]
struct Cached {
    birth: NaiveDate,
    result: AgeMonth,
}

/// Trả dữ liệu từ cache của đúng người, đúng tháng; không có thì gọi `fetch`.
pub async fn load_age<F, Fut>(
    cache_dir: &Path,
    year: i32,
    month: u32,
    birth: NaiveDate,
    force: bool,
    fetch: F,
) -> Result<AgeMonth, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<String, String>>,
{
    // Tên file không chứa ngày sinh.
    let file = cache_dir.join(format!("age-{year}-{month:02}.json"));
    if !force {
        let cached = std::fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Cached>(&bytes).ok())
            .filter(|c| c.birth == birth && (c.result.year, c.result.month) == (year, month));
        if let Some(cached) = cached {
            return Ok(cached.result);
        }
    }
    let cached = Cached {
        birth,
        result: parse(&fetch().await?, year, month, birth)?,
    };
    // Lỗi ghi cache không được làm mất dữ liệu vừa tải.
    if let Err(error) = serde_json::to_vec(&cached)
        .map_err(std::io::Error::from)
        .and_then(|bytes| crate::storage::write_atomic(&file, &bytes))
    {
        eprintln!("không ghi được cache theo tuổi {month}/{year}: {error}");
    }
    Ok(cached.result)
}

/// Xóa mọi bản lưu theo tuổi, dùng khi đổi hoặc bỏ ngày sinh.
pub fn forget(cache_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // Cả file tạm `age-*.tmp` còn sót.
        if name.starts_with("age-") {
            if let Err(error) = std::fs::remove_file(entry.path()) {
                eprintln!("không xóa được {name}: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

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
        let page = DEC.replace("11 (Kỷ Mùi),13 (Tân Dậu)", "không có");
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

    fn load(
        dir: &Path,
        birth: NaiveDate,
        page: &str,
        calls: &Cell<u32>,
    ) -> Result<AgeMonth, String> {
        tauri::async_runtime::block_on(load_age(dir, 2026, 12, birth, false, || async {
            calls.set(calls.get() + 1);
            Ok(page.to_string())
        }))
    }

    #[test]
    fn a_month_is_downloaded_once_for_the_same_person() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let first = load(dir.path(), birth(), DEC, &calls).unwrap();
        assert_eq!(load(dir.path(), birth(), DEC, &calls).unwrap(), first);
        assert_eq!(calls.get(), 1);
        // Đổi ngày sinh: cache của người trước không được dùng.
        let other = DEC.replace("15/06/1985", "16/06/1985");
        load(dir.path(), date(1985, 6, 16), &other, &calls).unwrap();
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn forgetting_removes_only_age_caches_and_names_hide_the_birth_date() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("month-2026-12.json"), "{}").unwrap();
        load(dir.path(), birth(), DEC, &Cell::new(0)).unwrap();
        let names = |dir: &Path| {
            let mut names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        };
        assert_eq!(
            names(dir.path()),
            ["age-2026-12.json", "month-2026-12.json"]
        );
        // File tạm sót lại sau khi bị tắt giữa chừng cũng chứa ngày sinh.
        std::fs::write(dir.path().join("age-2026-12.7.tmp"), "{}").unwrap();
        forget(dir.path());
        assert_eq!(names(dir.path()), ["month-2026-12.json"]);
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
