//! Cửa sổ báo lịch hẹn: phủ mọi màn hình cho tới khi người dùng tắt hoặc hoãn.
//!
//! Lối thoát an toàn: giao diện không báo sẵn sàng sau `READY_LIMIT` thì đóng và
//! chuyển sang thông báo Windows; Task Manager luôn được để yên.

use crate::commands::{lock, Reminders};
use crate::{win32, windows};
use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_notification::NotificationExt;

pub const PREFIX: &str = "alarm-";
const SNOOZE_MINUTES: i64 = 5;
const READY_LIMIT: Duration = Duration::from_secs(5);
const WATCH: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlarmItem {
    pub id: String,
    pub date: NaiveDate,
    pub title: String,
    pub time: String,
    pub note: String,
    pub lunar_day: u32,
    pub lunar_month: u32,
}

impl AlarmItem {
    fn same(&self, other: &AlarmItem) -> bool {
        self.id == other.id && self.date == other.date
    }
}

/// Các lịch đang báo và đang hoãn.
#[derive(Default)]
pub struct Queue {
    active: Vec<AlarmItem>,
    snoozed: Vec<(NaiveDateTime, AlarmItem)>,
}

impl Queue {
    pub fn active(&self) -> &[AlarmItem] {
        &self.active
    }

    /// `false` khi lịch này đang được báo rồi.
    pub fn push(&mut self, item: AlarmItem) -> bool {
        if self.active.iter().any(|a| a.same(&item)) {
            return false;
        }
        self.snoozed.retain(|(_, s)| !s.same(&item));
        self.active.push(item);
        true
    }

    /// `None` tắt tất cả.
    pub fn dismiss(&mut self, id: Option<&str>) {
        self.active.retain(|a| id.is_some_and(|id| a.id != id));
    }

    pub fn snooze(&mut self, now: NaiveDateTime) {
        let until = now + chrono::Duration::minutes(SNOOZE_MINUTES);
        self.snoozed
            .extend(self.active.drain(..).map(|item| (until, item)));
    }

    /// Đưa lịch hết hạn hoãn trở lại; bỏ lịch đã xóa hoặc đã hoàn thành.
    pub fn wake(&mut self, now: NaiveDateTime, wanted: impl Fn(&AlarmItem) -> bool) -> bool {
        let (due, waiting): (Vec<_>, Vec<_>) =
            self.snoozed.drain(..).partition(|(until, _)| *until <= now);
        self.snoozed = waiting;
        let mut woke = false;
        for (_, item) in due {
            if wanted(&item) {
                woke |= self.push(item);
            }
        }
        woke
    }

    fn take_active(&mut self) -> Vec<AlarmItem> {
        std::mem::take(&mut self.active)
    }
}

#[derive(Default)]
pub struct AlarmState {
    queue: Queue,
    /// Giao diện đã vẽ xong và có nút để tắt.
    ready: bool,
    /// Tăng mỗi lần mở cửa sổ, để luồng giám sát cũ tự dừng.
    generation: u64,
}

pub type Alarm = Mutex<AlarmState>;

/// Thông báo Windows thường (khi tắt "bắt buộc tắt" hoặc cửa sổ báo lỗi).
pub fn toast(app: &AppHandle, item: &AlarmItem) -> Result<(), String> {
    let mut body = format!(
        "{} · {} (âm {}/{})",
        item.time,
        item.date.format("%d/%m/%Y"),
        item.lunar_day,
        item.lunar_month
    );
    if !item.note.is_empty() {
        body.push('\n');
        body.push_str(&item.note);
    }
    app.notification()
        .builder()
        .title(&item.title)
        .body(body)
        .show()
        .map_err(|e| e.to_string())
}

fn open_windows(app: &AppHandle) -> Vec<WebviewWindow> {
    app.webview_windows()
        .into_iter()
        .filter(|(label, _)| label.starts_with(PREFIX))
        .map(|(_, window)| window)
        .collect()
}

fn close(app: &AppHandle) {
    for window in open_windows(app) {
        if let Err(e) = window.destroy() {
            eprintln!("không đóng được cửa sổ báo: {e}");
        }
    }
}

fn announce(app: &AppHandle) {
    let items = lock(&app.state::<Alarm>()).queue.active().to_vec();
    if let Err(e) = app.emit("alarm-changed", items) {
        eprintln!("alarm-changed: {e}");
    }
}

/// Một cửa sổ cho mỗi màn hình; màn hình chính đứng đầu danh sách.
fn build_windows(app: &AppHandle, generation: u64) -> tauri::Result<Vec<WebviewWindow>> {
    let primary = app.primary_monitor()?;
    let mut monitors = app.available_monitors()?;
    monitors.sort_by_key(|m| {
        primary
            .as_ref()
            .is_none_or(|p| p.position() != m.position())
    });
    monitors
        .iter()
        .enumerate()
        .map(|(index, monitor)| {
            let url = format!("alarm.html?primary={}", u8::from(index == 0));
            let label = format!("{PREFIX}{generation}-{index}");
            let window = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
                .title("Lịch hẹn · Lịch Âm Dương")
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .maximizable(false)
                .minimizable(false)
                .skip_taskbar(true)
                .always_on_top(true)
                .visible(false)
                .build()?;
            let area = PhysicalSize::new(monitor.size().width, monitor.size().height);
            let origin = PhysicalPosition::new(monitor.position().x, monitor.position().y);
            window.set_position(origin)?;
            window.set_size(area)?;
            // Sang màn hình khác DPI, Windows tự co cửa sổ: đặt lại lần nữa.
            window.set_position(origin)?;
            window.set_size(area)?;
            windows::block_alt_menu(&window)?;
            window.show()?;
            Ok(window)
        })
        .collect()
}

/// Bỏ cửa sổ báo, chuyển các lịch đang chờ sang thông báo Windows.
fn fall_back(app: &AppHandle) {
    let items = lock(&app.state::<Alarm>()).queue.take_active();
    close(app);
    for item in items {
        if let Err(e) = toast(app, &item) {
            eprintln!("nhắc nhở \"{}\": {e}", item.title);
        }
    }
}

/// Giữ cửa sổ báo trên cùng. `tried` tránh giành focus lặp lại với cùng một cửa sổ.
fn keep_on_top(windows: &[WebviewWindow], tried: &mut isize) {
    if win32::foreground_is_task_manager() {
        return;
    }
    let handles: Vec<isize> = windows
        .iter()
        .filter_map(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .collect();
    for handle in &handles {
        win32::raise_topmost(*handle);
    }
    let foreground = win32::foreground_window();
    if handles.contains(&foreground) {
        *tried = 0;
    } else if foreground != *tried {
        *tried = foreground;
        let primary = windows.iter().find(|w| w.label().ends_with("-0"));
        if let Some(Err(e)) = primary.map(WebviewWindow::set_focus) {
            eprintln!("không đưa được cửa sổ báo lên: {e}");
        }
    }
}

/// Mở cửa sổ và canh chúng cho tới khi đóng. Chạy trên luồng riêng.
fn show(app: AppHandle, generation: u64) {
    if let Err(e) = build_windows(&app, generation) {
        eprintln!("không mở được cửa sổ báo: {e}");
        fall_back(&app);
        return;
    }
    win32::alert_sound();
    let started = Instant::now();
    let mut tried = 0;
    loop {
        std::thread::sleep(WATCH);
        let (current, ready, empty) = {
            let state = app.state::<Alarm>();
            let state = lock(&state);
            (
                state.generation,
                state.ready,
                state.queue.active().is_empty(),
            )
        };
        if current != generation {
            return;
        }
        if empty {
            close(&app);
            return;
        }
        if !ready && started.elapsed() >= READY_LIMIT {
            fall_back(&app);
            return;
        }
        if ready {
            keep_on_top(&open_windows(&app), &mut tried);
        }
    }
}

fn open(app: &AppHandle) {
    let generation = {
        let state = app.state::<Alarm>();
        let mut state = lock(&state);
        state.generation += 1;
        state.ready = false;
        state.generation
    };
    let app = app.clone();
    std::thread::spawn(move || show(app, generation));
}

/// Hiện các lịch đến hạn. Không gọi từ luồng chính.
fn present(app: &AppHandle) {
    if open_windows(app).is_empty() {
        open(app);
    } else {
        announce(app);
        win32::alert_sound();
    }
}

pub fn raise(app: &AppHandle, items: Vec<AlarmItem>) {
    let added = {
        let state = app.state::<Alarm>();
        let mut state = lock(&state);
        items
            .into_iter()
            .fold(false, |added, item| state.queue.push(item) | added)
    };
    if added {
        present(app);
    }
}

/// Gọi định kỳ: báo lại các lịch đã hết thời gian hoãn.
pub fn wake(app: &AppHandle, now: NaiveDateTime) {
    let kept: Vec<(String, Vec<NaiveDate>)> = lock(&app.state::<Reminders>())
        .items()
        .iter()
        .map(|r| (r.id.clone(), r.done_dates.clone()))
        .collect();
    let woke = lock(&app.state::<Alarm>()).queue.wake(now, |item| {
        kept.iter()
            .any(|(id, done)| *id == item.id && !done.contains(&item.date))
    });
    if woke {
        present(app);
    }
}

#[tauri::command]
pub fn get_alarm(app: AppHandle) -> Vec<AlarmItem> {
    lock(&app.state::<Alarm>()).queue.active().to_vec()
}

#[tauri::command]
pub fn alarm_ready(app: AppHandle) {
    lock(&app.state::<Alarm>()).ready = true;
}

#[tauri::command]
pub fn dismiss_alarm(app: AppHandle, id: Option<String>) {
    let empty = {
        let state = app.state::<Alarm>();
        let mut state = lock(&state);
        state.queue.dismiss(id.as_deref());
        state.queue.active().is_empty()
    };
    if empty {
        close(&app);
    } else {
        announce(&app);
    }
}

#[tauri::command]
pub fn snooze_alarm(app: AppHandle) {
    lock(&app.state::<Alarm>())
        .queue
        .snooze(chrono::Local::now().naive_local());
    close(&app);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str) -> AlarmItem {
        AlarmItem {
            id: id.into(),
            date: NaiveDate::from_ymd_opt(2026, 12, 10).unwrap(),
            title: id.into(),
            time: "09:00".into(),
            note: String::new(),
            lunar_day: 2,
            lunar_month: 11,
        }
    }

    fn at(minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 10)
            .unwrap()
            .and_hms_opt(9, minute, 0)
            .unwrap()
    }

    fn ids(queue: &Queue) -> Vec<&str> {
        queue.active().iter().map(|a| a.id.as_str()).collect()
    }

    #[test]
    fn the_same_appointment_is_queued_once() {
        let mut queue = Queue::default();
        assert!(queue.push(item("a")));
        assert!(!queue.push(item("a")));
        assert!(queue.push(item("b")));
        assert_eq!(ids(&queue), ["a", "b"]);
    }

    #[test]
    fn dismissing_removes_one_or_all() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        queue.dismiss(Some("a"));
        assert_eq!(ids(&queue), ["b"]);
        queue.dismiss(Some("không có"));
        assert_eq!(ids(&queue), ["b"]);
        queue.dismiss(None);
        assert!(queue.active().is_empty());
    }

    #[test]
    fn snoozed_appointments_come_back_after_five_minutes() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.snooze(at(0));
        assert!(queue.active().is_empty());
        assert!(!queue.wake(at(4), |_| true));
        assert!(queue.wake(at(5), |_| true));
        assert_eq!(ids(&queue), ["a"]);
        assert!(!queue.wake(at(30), |_| true));
    }

    #[test]
    fn a_snoozed_appointment_that_is_gone_does_not_return() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        queue.snooze(at(0));
        assert!(queue.wake(at(6), |item| item.id == "b"));
        assert_eq!(ids(&queue), ["b"]);
    }
}
