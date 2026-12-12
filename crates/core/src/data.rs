//! Các việc tải dữ liệu xemngay.com ở luồng nền: lõi nói cần gì (`Job`), app chạy `run` ở một luồng
//! rồi đưa `Done` trở lại cho `Session::deliver`.

use crate::good_days::MonthKey;
use crate::loader::Request;
use crate::xemngay::{
    self,
    age::{load_age, AgeMonth},
    month::{load_month, GoodDay},
    DayDetail,
};
use chrono::NaiveDate;
use std::path::Path;

/// Ngày sinh và tháng cần xem theo tuổi.
pub type AgeKey = (NaiveDate, MonthKey);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    Good(Request<MonthKey>),
    Detail(Request<NaiveDate>),
    Age(Request<AgeKey>),
}

#[derive(Debug)]
pub enum Done {
    Good(Request<MonthKey>, Result<Vec<GoodDay>, String>),
    Detail(Request<NaiveDate>, Result<Box<DayDetail>, String>),
    Age(Request<AgeKey>, Result<AgeMonth, String>),
}

/// Làm một việc (chặn luồng gọi): đọc cache, không có thì tải rồi ghi cache.
pub fn run(job: Job, cache_dir: &Path) -> Done {
    let client = xemngay::http_client();
    let ready = std::fs::create_dir_all(cache_dir)
        .map_err(|e| format!("Không tạo được thư mục cache: {e}"));
    let first_of = |(year, month): MonthKey| {
        NaiveDate::from_ymd_opt(year, month, 1).ok_or_else(|| "Tháng không hợp lệ".to_string())
    };
    match job {
        Job::Good(request) => {
            let (year, month) = request.key;
            let result = ready.and_then(|()| {
                let first = first_of(request.key)?;
                load_month(cache_dir, year, month, request.force, || {
                    xemngay::fetch_month_page(&client, first)
                })
                .map(|m| m.days)
            });
            Done::Good(request, result)
        }
        Job::Detail(request) => {
            let result = ready.and_then(|()| {
                xemngay::load_day(cache_dir, request.key, request.force, |date| {
                    xemngay::fetch_page(&client, date)
                })
            });
            Done::Detail(request, result.map(Box::new))
        }
        Job::Age(request) => {
            let (birth, (year, month)) = request.key;
            let result = ready.and_then(|()| {
                let first = first_of((year, month))?;
                load_age(cache_dir, year, month, birth, request.force, || {
                    xemngay::fetch_age_page(&client, first, birth)
                })
            });
            Done::Age(request, result)
        }
    }
}
