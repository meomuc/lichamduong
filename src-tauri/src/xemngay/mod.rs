//! Dữ liệu chi tiết ngày từ xemngay.com, cache theo từng ngày.

pub mod age;
pub mod month;
mod parser;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub name: String,
    pub score: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Star {
    pub name: String,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayDetail {
    pub date: NaiveDate,
    pub lunar_date: String,
    pub day_can_chi: String,
    pub month_can_chi: String,
    pub year_can_chi: String,
    pub day_kind: String,
    pub score: Option<f32>,
    pub verdict: String,
    pub lucky_hours: String,
    pub activities: Vec<Activity>,
    pub should_do: Vec<String>,
    pub limit: Vec<String>,
    pub avoid: Vec<String>,
    pub duty: String,
    pub duty_note: String,
    pub nap_am: String,
    pub season: String,
    pub solar_term: String,
    pub mansion: String,
    pub mansion_element: String,
    pub mansion_animal: String,
    pub wealth_direction: String,
    pub love_direction: String,
    pub bad_direction: String,
    pub day_conflicts: String,
    pub month_conflicts: String,
    pub good_stars: Vec<Star>,
    pub bad_stars: Vec<Star>,
}

const SITE_HOST: &str = "xemngay.com";
const MAX_PAGE_BYTES: usize = 2 * 1024 * 1024;

fn cache_file(cache_dir: &Path, date: NaiveDate) -> PathBuf {
    cache_dir.join(format!("{}.json", date.format("%Y-%m-%d")))
}

fn read_cache(cache_dir: &Path, date: NaiveDate) -> Option<DayDetail> {
    let text = std::fs::read_to_string(cache_file(cache_dir, date)).ok()?;
    serde_json::from_str::<DayDetail>(&text)
        .ok()
        .filter(|d| d.date == date)
}

/// Trả dữ liệu từ cache; chỉ gọi `fetch` khi chưa có cache hoặc `force`.
pub async fn load_day<F, Fut>(
    cache_dir: &Path,
    date: NaiveDate,
    force: bool,
    fetch: F,
) -> Result<DayDetail, String>
where
    F: FnOnce(NaiveDate) -> Fut,
    Fut: Future<Output = Result<String, String>>,
{
    if !force {
        if let Some(cached) = read_cache(cache_dir, date) {
            return Ok(cached);
        }
    }
    let detail = parser::parse(&fetch(date).await?, date)?;
    // Lỗi ghi cache không được làm mất dữ liệu vừa tải.
    if let Err(error) = serde_json::to_vec(&detail)
        .map_err(std::io::Error::from)
        .and_then(|bytes| crate::storage::write_atomic(&cache_file(cache_dir, date), &bytes))
    {
        eprintln!("không ghi được cache ngày {date}: {error}");
    }
    Ok(detail)
}

pub fn http_client() -> Result<reqwest::Client, String> {
    let same_site = reqwest::redirect::Policy::custom(|attempt| {
        let on_site = attempt
            .url()
            .host_str()
            .is_some_and(|h| h == SITE_HOST || h.ends_with(".xemngay.com"));
        if on_site && attempt.url().scheme() == "https" && attempt.previous().len() < 5 {
            attempt.follow()
        } else {
            attempt.stop()
        }
    });
    reqwest::Client::builder()
        .user_agent(concat!("LunarWidget/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(15))
        .redirect(same_site)
        .build()
        .map_err(|e| format!("Không tạo được kết nối mạng: {e}"))
}

pub async fn fetch_page(client: reqwest::Client, date: NaiveDate) -> Result<String, String> {
    fetch(client, "xngay", date).await
}

/// Trang "ngày tốt trong tháng"; `first` là ngày 1 của tháng cần xem.
pub async fn fetch_month_page(client: reqwest::Client, first: NaiveDate) -> Result<String, String> {
    fetch(client, "bestDa", first).await
}

/// Trang tháng đã lọc theo tuổi người sinh ngày `birth`.
pub async fn fetch_age_page(
    client: reqwest::Client,
    first: NaiveDate,
    birth: NaiveDate,
) -> Result<String, String> {
    let url = format!(
        "{}&c=0&o={}",
        page_url("bestDa", first),
        birth.format("%d%m%Y")
    );
    download(client, url).await
}

fn page_url(page: &str, date: NaiveDate) -> String {
    format!(
        "https://{SITE_HOST}/Default.aspx?blog={page}&d={}",
        date.format("%d%m%Y")
    )
}

async fn fetch(client: reqwest::Client, page: &str, date: NaiveDate) -> Result<String, String> {
    download(client, page_url(page, date)).await
}

async fn download(client: reqwest::Client, url: String) -> Result<String, String> {
    // Địa chỉ có thể chứa ngày sinh nên không đưa vào thông báo lỗi.
    let offline = |e: reqwest::Error| format!("Không tải được xemngay.com: {}", e.without_url());
    let mut response = client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(offline)?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(offline)? {
        if body.len() + chunk.len() > MAX_PAGE_BYTES {
            return Err("Trang xemngay.com lớn bất thường, đã dừng tải".into());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    const DEC_10: &str = include_str!("../../tests/fixtures/xemngay-2026-12-10.html");

    fn dec_10() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()
    }

    fn load(dir: &Path, force: bool, calls: &Cell<u32>) -> Result<DayDetail, String> {
        tauri::async_runtime::block_on(load_day(dir, dec_10(), force, |_| async {
            calls.set(calls.get() + 1);
            Ok(DEC_10.to_string())
        }))
    }

    #[test]
    fn second_read_comes_from_cache() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        let first = load(dir.path(), false, &calls).unwrap();
        let second = load(dir.path(), false, &calls).unwrap();
        assert_eq!(first, second);
        assert_eq!(calls.get(), 1);
        assert!(dir.path().join("2026-12-10.json").exists());
    }

    #[test]
    fn force_refresh_fetches_again() {
        let dir = tempfile::tempdir().unwrap();
        let calls = Cell::new(0);
        load(dir.path(), false, &calls).unwrap();
        load(dir.path(), true, &calls).unwrap();
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn corrupt_cache_is_fetched_again() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("2026-12-10.json"), "{ hỏng").unwrap();
        let calls = Cell::new(0);
        assert!(load(dir.path(), false, &calls).is_ok());
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn network_errors_do_not_reveal_the_address() {
        // Cổng 9 không ai nghe: lỗi mạng thật, không ra ngoài máy.
        let error = tauri::async_runtime::block_on(download(
            http_client().unwrap(),
            "http://127.0.0.1:9/?o=15061985".to_string(),
        ))
        .unwrap_err();
        assert!(
            !error.contains("15061985") && !error.contains("127.0.0.1"),
            "{error}"
        );
    }

    #[test]
    #[ignore = "cần mạng"]
    fn live_age_page_still_parses() {
        use chrono::Datelike;
        let client = http_client().unwrap();
        // Ngày sinh giả.
        let birth = NaiveDate::from_ymd_opt(1985, 6, 15).unwrap();
        let today = chrono::Local::now().date_naive();
        let first = today.with_day(1).unwrap();
        let html = tauri::async_runtime::block_on(fetch_age_page(client, first, birth)).unwrap();
        let result = age::parse(&html, today.year(), today.month(), birth).unwrap();
        assert!(!result.days.is_empty());
    }

    #[test]
    #[ignore = "cần mạng"]
    fn live_month_page_still_parses() {
        use chrono::Datelike;
        let client = http_client().unwrap();
        let today = chrono::Local::now().date_naive();
        let first = today.with_day(1).unwrap();
        let html = tauri::async_runtime::block_on(fetch_month_page(client, first)).unwrap();
        let days = month::parse(&html, today.year(), today.month()).unwrap();
        assert!(!days.days.is_empty());
    }

    /// Kiểm tra với trang thật: `cargo test -- --ignored`.
    #[test]
    #[ignore = "cần mạng"]
    fn live_site_still_parses() {
        let dir = tempfile::tempdir().unwrap();
        let client = http_client().unwrap();
        let today = chrono::Local::now().date_naive();
        let detail = tauri::async_runtime::block_on(load_day(dir.path(), today, false, |d| {
            fetch_page(client, d)
        }))
        .unwrap();
        assert_eq!(detail.date, today);
        assert_eq!(
            detail.day_can_chi,
            crate::lunar::day_info(today).day_can_chi
        );
        assert_eq!(detail.solar_term, crate::lunar::day_info(today).solar_term);
        assert!(!detail.wealth_direction.is_empty());
    }

    #[test]
    fn failed_parse_is_not_cached() {
        let dir = tempfile::tempdir().unwrap();
        let result =
            tauri::async_runtime::block_on(load_day(dir.path(), dec_10(), false, |_| async {
                Ok("<html></html>".to_string())
            }));
        assert!(result.is_err());
        assert!(!dir.path().join("2026-12-10.json").exists());
    }
}
