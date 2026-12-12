//! Lệnh IPC cho 3 widget. Mọi đầu vào được kiểm tra tại đây hoặc ở tầng dưới.

use crate::fengshui::{clock_info, ClockInfo};
use crate::lunar::{day_info, DayInfo, LunarDate};
use crate::observances;
use crate::reminders::{agenda, Agenda, ReminderInput, ReminderStore};
use crate::state::{parse_date, AppState};
use crate::xemngay::age::{self, AgeMonth};
use crate::xemngay::month::{load_month, MonthDays};
use crate::xemngay::{self, DayDetail};
use crate::{behavior, config};
use chrono::NaiveDate;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Emitter, Manager, State};

pub type Selected = Mutex<AppState>;
pub type Reminders = Mutex<ReminderStore>;

pub struct DetailService {
    pub cache_dir: PathBuf,
    pub client: xemngay::Client,
}

/// Dữ liệu chỉ được thay thế sau khi ghi thành công nên vẫn dùng được khi khóa bị "poisoned".
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> chrono::NaiveDateTime {
    chrono::Local::now().naive_local()
}

/// Dữ liệu cho widget Đồng hồ tại giờ máy hiện tại.
#[tauri::command]
pub fn get_clock_info() -> ClockInfo {
    clock_info(now())
}

#[derive(Debug, Clone, Serialize)]
pub struct Selection {
    pub revision: u64,
    pub today: NaiveDate,
    pub info: DayInfo,
}

#[derive(Debug, Clone, Serialize)]
struct DetailEvent {
    revision: u64,
    date: NaiveDate,
    detail: Option<DayDetail>,
    error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDay {
    date: NaiveDate,
    lunar: LunarDate,
    holiday: Option<&'static str>,
    /// Tên tiết khí nếu đây là ngày bắt đầu tiết.
    term_start: Option<&'static str>,
    has_reminder: bool,
}

fn selection(revision: u64, date: NaiveDate) -> Selection {
    Selection {
        revision,
        today: now().date(),
        info: day_info(date),
    }
}

/// Việc tải chặn luồng, nên chạy ở luồng riêng của bộ chạy nền.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| format!("Việc tải bị gián đoạn: {e}"))?
}

async fn fetch_detail(app: &AppHandle, date: NaiveDate, force: bool) -> Result<DayDetail, String> {
    let (cache_dir, client) = {
        let service = app.state::<DetailService>();
        (service.cache_dir.clone(), service.client.clone())
    };
    blocking(move || {
        xemngay::load_day(&cache_dir, date, force, |d| xemngay::fetch_page(&client, d))
    })
    .await
}

/// Đổi ngày đang chọn, báo cho cả 3 widget rồi tải chi tiết ở nền.
pub fn apply_selection(app: &AppHandle, date: NaiveDate) -> Result<Selection, String> {
    let selected = app.state::<Selected>();
    let (revision, payload) = {
        // Phát sự kiện khi còn giữ khóa để thứ tự sự kiện khớp thứ tự chọn.
        let mut state = lock(&selected);
        let revision = state.select(date);
        let payload = selection(revision, date);
        app.emit("date-changed", &payload)
            .map_err(|e| e.to_string())?;
        (revision, payload)
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let result = fetch_detail(&app, date, false).await;
        if !lock(&app.state::<Selected>()).is_current(revision) {
            return;
        }
        let (detail, error) = match result {
            Ok(detail) => (Some(detail), None),
            Err(error) => (None, Some(error)),
        };
        let event = DetailEvent {
            revision,
            date,
            detail,
            error,
        };
        if let Err(e) = app.emit("day-detail", event) {
            eprintln!("day-detail: {e}");
        }
    });
    Ok(payload)
}

#[tauri::command]
pub fn get_selection(selected: State<'_, Selected>) -> Selection {
    let state = lock(&selected);
    selection(state.revision, state.selected_date)
}

#[tauri::command]
pub fn select_date(app: AppHandle, date: String) -> Result<Selection, String> {
    apply_selection(&app, parse_date(&date)?)
}

/// `None` khi chưa nhập ngày sinh. Webview không truyền ngày sinh: đọc từ cài đặt.
#[tauri::command]
pub async fn get_age_days(
    app: AppHandle,
    year: i32,
    month: u32,
    force: bool,
) -> Result<Option<AgeMonth>, String> {
    let first = parse_date(&format!("{year:04}-{month:02}-01"))?;
    let (cache_dir, client) = {
        let service = app.state::<DetailService>();
        (service.cache_dir.clone(), service.client.clone())
    };
    let saved = behavior::current(&app).general.birth_date;
    let Some(birth) = saved.as_deref().and_then(config::birth_date) else {
        age::forget(&cache_dir);
        return Ok(None);
    };
    let cache = cache_dir.clone();
    let result = blocking(move || {
        age::load_age(&cache, year, month, birth, force, || {
            xemngay::fetch_age_page(&client, first, birth)
        })
    })
    .await;
    // Ngày sinh bị đổi hoặc xóa trong lúc đang tải: không để lại bản lưu của người cũ.
    if behavior::current(&app).general.birth_date != saved {
        age::forget(&cache_dir);
    }
    result.map(Some)
}

#[tauri::command]
pub async fn get_good_days(
    app: AppHandle,
    year: i32,
    month: u32,
    force: bool,
) -> Result<MonthDays, String> {
    // Dùng chung giới hạn ngày với phần còn lại của app.
    let first = parse_date(&format!("{year:04}-{month:02}-01"))?;
    let (cache_dir, client) = {
        let service = app.state::<DetailService>();
        (service.cache_dir.clone(), service.client.clone())
    };
    blocking(move || {
        load_month(&cache_dir, year, month, force, || {
            xemngay::fetch_month_page(&client, first)
        })
    })
    .await
}

#[tauri::command]
pub async fn get_day_detail(
    app: AppHandle,
    date: String,
    force: bool,
) -> Result<DayDetail, String> {
    fetch_detail(&app, parse_date(&date)?, force).await
}

/// Lưới lịch: tối đa hơn một năm mỗi lần.
#[tauri::command]
pub fn get_calendar(
    reminders: State<'_, Reminders>,
    start: String,
    end: String,
) -> Result<Vec<CalendarDay>, String> {
    let (start, end) = (parse_date(&start)?, parse_date(&end)?);
    if end < start || (end - start).num_days() > 400 {
        return Err("Khoảng ngày không hợp lệ".into());
    }
    let store = lock(&reminders);
    Ok(start
        .iter_days()
        .take_while(|d| *d <= end)
        .map(|date| {
            let info = day_info(date);
            CalendarDay {
                date,
                lunar: info.lunar,
                holiday: info.holiday,
                term_start: info.starts_solar_term.then_some(info.solar_term),
                has_reminder: store.items().iter().any(|r| r.marks(date)),
            }
        })
        .collect())
}

/// Danh sách cho hai tab ngày lễ của widget Nhắc nhở.
#[tauri::command]
pub fn get_observances() -> Vec<observances::Upcoming> {
    observances::upcoming(now().date())
}

/// Widget Nhắc nhở vừa mở hỏi xem có được gọi ra để thêm nhắc nhở không.
#[tauri::command]
pub fn take_new_reminder(pending: State<'_, behavior::Pending>) -> bool {
    pending.new_reminder.swap(false, Ordering::SeqCst)
}

#[tauri::command]
pub fn get_agenda(reminders: State<'_, Reminders>) -> Result<Agenda, String> {
    let store = lock(&reminders);
    store.health()?;
    Ok(agenda(store.items(), now().date()))
}

fn changed(app: &AppHandle) -> Result<(), String> {
    {
        crate::tray::refresh(app);
        app.emit("reminders-changed", ())
    }
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_reminder(app: AppHandle, input: ReminderInput) -> Result<(), String> {
    lock(&app.state::<Reminders>()).add(input, now())?;
    changed(&app)
}

#[tauri::command]
pub fn update_reminder(app: AppHandle, id: String, input: ReminderInput) -> Result<(), String> {
    lock(&app.state::<Reminders>()).update(&id, input, now())?;
    changed(&app)
}

#[tauri::command]
pub fn delete_reminder(app: AppHandle, id: String) -> Result<(), String> {
    lock(&app.state::<Reminders>()).delete(&id)?;
    changed(&app)
}

#[tauri::command]
pub fn set_reminder_done(
    app: AppHandle,
    id: String,
    date: String,
    done: bool,
) -> Result<(), String> {
    lock(&app.state::<Reminders>()).set_done(&id, parse_date(&date)?, done)?;
    changed(&app)
}
