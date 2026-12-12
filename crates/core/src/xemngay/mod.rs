//! Dữ liệu chi tiết ngày từ xemngay.com, cache theo từng ngày.

pub mod age;
pub mod month;
mod parser;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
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
const MAX_PAGE_BYTES: u64 = 2 * 1024 * 1024;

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
pub fn load_day<F>(
    cache_dir: &Path,
    date: NaiveDate,
    force: bool,
    fetch: F,
) -> Result<DayDetail, String>
where
    F: FnOnce(NaiveDate) -> Result<String, String>,
{
    if !force {
        if let Some(cached) = read_cache(cache_dir, date) {
            return Ok(cached);
        }
    }
    let detail = parser::parse(&fetch(date)?, date)?;
    // Lỗi ghi cache không được làm mất dữ liệu vừa tải.
    if let Err(error) = serde_json::to_vec(&detail)
        .map_err(std::io::Error::from)
        .and_then(|bytes| crate::storage::write_atomic(&cache_file(cache_dir, date), &bytes))
    {
        eprintln!("không ghi được cache ngày {date}: {error}");
    }
    Ok(detail)
}

const MAX_REDIRECTS: usize = 5;

/// Kết nối mạng dùng chung; sao chép rẻ, gọi được từ nhiều luồng.
#[derive(Clone)]
pub struct Client(ureq::Agent);

pub fn http_client() -> Client {
    let config = ureq::Agent::config_builder()
        .user_agent(concat!("LunarWidget/", env!("CARGO_PKG_VERSION")))
        .timeout_global(Some(Duration::from_secs(15)))
        // Tự theo dõi chuyển hướng để chỉ đi trong cùng trang.
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .build();
    Client(config.into())
}

pub fn fetch_page(client: &Client, date: NaiveDate) -> Result<String, String> {
    download(client, &page_url("xngay", date), MAX_PAGE_BYTES)
}

/// Trang "ngày tốt trong tháng"; `first` là ngày 1 của tháng cần xem.
pub fn fetch_month_page(client: &Client, first: NaiveDate) -> Result<String, String> {
    download(client, &page_url("bestDa", first), MAX_PAGE_BYTES)
}

/// Trang tháng đã lọc theo tuổi người sinh ngày `birth`.
pub fn fetch_age_page(
    client: &Client,
    first: NaiveDate,
    birth: NaiveDate,
) -> Result<String, String> {
    let url = format!(
        "{}&c=0&o={}",
        page_url("bestDa", first),
        birth.format("%d%m%Y")
    );
    download(client, &url, MAX_PAGE_BYTES)
}

fn page_url(page: &str, date: NaiveDate) -> String {
    format!(
        "https://{SITE_HOST}/Default.aspx?blog={page}&d={}",
        date.format("%d%m%Y")
    )
}

fn on_site(host: &str) -> bool {
    host == SITE_HOST || host.ends_with(".xemngay.com")
}

/// Đích chuyển hướng được phép: đường dẫn trong cùng trang, hoặc địa chỉ https của xemngay.com.
fn redirect_target(current: &str, location: &str) -> Option<String> {
    if location.starts_with('/') && !location.starts_with("//") {
        let origin_end = current.find("://")? + 3;
        let path_start = current[origin_end..]
            .find('/')
            .map_or(current.len(), |i| origin_end + i);
        return Some(format!("{}{location}", &current[..path_start]));
    }
    let rest = location.strip_prefix("https://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    // Có tài khoản hay cổng thì không phải địa chỉ thường của trang.
    if authority.contains(['@', ':']) || !on_site(authority) {
        return None;
    }
    Some(location.to_string())
}

fn download(client: &Client, url: &str, max_bytes: u64) -> Result<String, String> {
    // Địa chỉ có thể chứa ngày sinh nên không đưa vào thông báo lỗi.
    let offline = |e: ureq::Error| match e {
        ureq::Error::BodyExceedsLimit(_) => {
            "Trang xemngay.com lớn bất thường, đã dừng tải".to_string()
        }
        ureq::Error::Timeout(_) => "Không tải được xemngay.com: hết thời gian chờ".to_string(),
        _ => "Không tải được xemngay.com: không kết nối được".to_string(),
    };
    let mut url = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let mut response = client.0.get(&url).call().map_err(offline)?;
        let status = response.status();
        if status.is_redirection() {
            let location = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .to_string();
            url = redirect_target(&url, &location)
                .ok_or("Trang xemngay.com chuyển sang nơi khác, đã từ chối")?;
            continue;
        }
        if !status.is_success() {
            return Err(format!(
                "Không tải được xemngay.com: máy chủ trả mã {}",
                status.as_u16()
            ));
        }
        return response
            .body_mut()
            .with_config()
            .limit(max_bytes)
            .lossy_utf8(true)
            .read_to_string()
            .map_err(offline);
    }
    Err("Trang xemngay.com chuyển hướng quá nhiều lần".into())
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
        load_day(dir, dec_10(), force, |_| {
            calls.set(calls.get() + 1);
            Ok(DEC_10.to_string())
        })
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
        let error = download(&http_client(), "http://127.0.0.1:9/?o=15061985", 1024).unwrap_err();
        assert!(
            !error.contains("15061985") && !error.contains("127.0.0.1"),
            "{error}"
        );
    }

    #[test]
    #[ignore = "cần mạng"]
    fn live_age_page_still_parses() {
        use chrono::Datelike;
        let client = http_client();
        // Ngày sinh giả.
        let birth = NaiveDate::from_ymd_opt(1985, 6, 15).unwrap();
        let today = chrono::Local::now().date_naive();
        let first = today.with_day(1).unwrap();
        let html = fetch_age_page(&client, first, birth).unwrap();
        let result = age::parse(&html, today.year(), today.month(), birth).unwrap();
        assert!(!result.days.is_empty());
    }

    #[test]
    #[ignore = "cần mạng"]
    fn live_month_page_still_parses() {
        use chrono::Datelike;
        let client = http_client();
        let today = chrono::Local::now().date_naive();
        let first = today.with_day(1).unwrap();
        let html = fetch_month_page(&client, first).unwrap();
        let days = month::parse(&html, today.year(), today.month()).unwrap();
        assert!(!days.days.is_empty());
    }

    /// Kiểm tra với trang thật: `cargo test -- --ignored`.
    #[test]
    #[ignore = "cần mạng"]
    fn live_site_still_parses() {
        let dir = tempfile::tempdir().unwrap();
        let client = http_client();
        let today = chrono::Local::now().date_naive();
        let detail = load_day(dir.path(), today, false, |d| fetch_page(&client, d)).unwrap();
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
        let result = load_day(dir.path(), dec_10(), false, |_| {
            Ok("<html></html>".to_string())
        });
        assert!(result.is_err());
        assert!(!dir.path().join("2026-12-10.json").exists());
    }

    /// Máy chủ giả trả lần lượt các phản hồi cho từng yêu cầu; trả về địa chỉ gốc.
    fn serve(responses: Vec<String>) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for response in responses {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut buffer = [0u8; 2048];
                let _ = stream.read(&mut buffer);
                let _ = stream.write_all(response.as_bytes());
            }
        });
        origin
    }

    fn ok(body: &str) -> String {
        format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    fn redirect(to: &str) -> String {
        format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
    }

    #[test]
    fn a_redirect_to_another_site_is_refused() {
        let origin = serve(vec![redirect("https://evil.example/trang")]);
        let error = download(&http_client(), &format!("{origin}/a"), 1024).unwrap_err();
        assert!(error.contains("đã từ chối"), "{error}");
    }

    #[test]
    fn a_redirect_within_the_site_is_followed() {
        let origin = serve(vec![redirect("/moi"), ok("xin chào")]);
        let body = download(&http_client(), &format!("{origin}/cu"), 1024).unwrap();
        assert_eq!(body, "xin chào");
    }

    #[test]
    fn redirect_targets_must_stay_on_the_site_over_https() {
        let here = "https://xemngay.com/Default.aspx";
        for good in [
            "/b",
            "https://xemngay.com/b",
            "https://www.xemngay.com/b?x=1",
        ] {
            assert!(redirect_target(here, good).is_some(), "{good}");
        }
        for bad in [
            "http://xemngay.com/b",
            "https://xemngay.com.evil.example/b",
            "https://evil.example/xemngay.com",
            "https://xemngay.com@evil.example/b",
            "https://xemngay.com:444/b",
            "//evil.example/b",
            "",
        ] {
            assert!(redirect_target(here, bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_response_over_the_size_limit_is_refused() {
        let origin = serve(vec![ok(&"a".repeat(5000))]);
        let error = download(&http_client(), &format!("{origin}/lon"), 1024).unwrap_err();
        assert!(error.contains("lớn bất thường"), "{error}");
    }

    #[test]
    fn an_error_status_is_reported_without_the_address() {
        let origin = serve(vec![
            "HTTP/1.1 500 Oops\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
        ]);
        let error = download(&http_client(), &format!("{origin}/x?o=15061985"), 1024).unwrap_err();
        assert!(
            error.contains("500") && !error.contains("15061985"),
            "{error}"
        );
    }
}
