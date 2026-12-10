//! Cửa sổ báo lịch hẹn: phủ mọi màn hình cho tới khi người dùng tắt hoặc hoãn.
//!
//! Lối thoát an toàn: giao diện không báo sẵn sàng sau `READY_LIMIT` thì đóng và
//! chuyển sang thông báo Windows; cửa sổ báo tự lùi xuống dưới Task Manager.
//! Lịch chỉ được ghi là đã báo khi người dùng tắt, để thoát app không làm mất lịch.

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
    pub lunar_leap: bool,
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

    /// `false` khi lịch này đang được báo hoặc đang hoãn. Giờ hẹn đã đổi thì báo theo giờ mới.
    pub fn push(&mut self, item: AlarmItem) -> bool {
        let is_waiting = self
            .snoozed
            .iter()
            .any(|(_, s)| s.same(&item) && s.time == item.time);
        if is_waiting || self.active.iter().any(|a| a.same(&item)) {
            return false;
        }
        self.snoozed.retain(|(_, s)| !s.same(&item));
        self.active.push(item);
        true
    }

    /// `None` tắt tất cả; trả về những lịch vừa tắt.
    pub fn dismiss(&mut self, id: Option<&str>) -> Vec<AlarmItem> {
        let (kept, gone) = self
            .active
            .drain(..)
            .partition(|a| id.is_some_and(|id| a.id != id));
        self.active = kept;
        gone
    }

    pub fn snooze(&mut self, now: NaiveDateTime) {
        let until = now + chrono::Duration::minutes(SNOOZE_MINUTES);
        self.snoozed
            .extend(self.active.drain(..).map(|item| (until, item)));
    }

    /// Đưa lịch hết hạn hoãn trở lại với nội dung mới nhất; `None` thì bỏ.
    pub fn wake(
        &mut self,
        now: NaiveDateTime,
        current: impl Fn(&AlarmItem) -> Option<AlarmItem>,
    ) -> bool {
        let (due, waiting): (Vec<_>, Vec<_>) =
            self.snoozed.drain(..).partition(|(until, _)| *until <= now);
        self.snoozed = waiting;
        let mut woke = false;
        for item in due.iter().filter_map(|(_, item)| current(item)) {
            woke |= self.push(item);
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
    /// Đang mở hoặc đã có cửa sổ báo; cửa sổ dựng trên luồng khác nên không đếm được ngay.
    showing: bool,
}

impl AlarmState {
    /// Số hiệu cho bộ cửa sổ mới, hoặc `None` khi đã có một bộ.
    fn begin_showing(&mut self) -> Option<u64> {
        if self.showing {
            return None;
        }
        self.showing = true;
        self.ready = false;
        self.generation += 1;
        Some(self.generation)
    }

    /// `true` khi không còn lịch nào chờ tắt, tức là được phép đóng cửa sổ.
    fn end_if_idle(&mut self) -> bool {
        let is_idle = self.queue.active().is_empty();
        if is_idle {
            self.showing = false;
        }
        is_idle
    }
}

pub type Alarm = Mutex<AlarmState>;

/// Thông báo Windows thường (khi tắt "bắt buộc tắt" hoặc cửa sổ báo lỗi).
pub fn toast(app: &AppHandle, item: &AlarmItem) -> Result<(), String> {
    let mut body = format!(
        "{} · {} (âm {}/{}{})",
        item.time,
        item.date.format("%d/%m/%Y"),
        item.lunar_day,
        item.lunar_month,
        if item.lunar_leap { " nhuận" } else { "" }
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

fn destroy(windows: Vec<WebviewWindow>) {
    for window in windows {
        if let Err(e) = window.destroy() {
            eprintln!("không đóng được cửa sổ báo: {e}");
        }
    }
}

/// Đóng cửa sổ báo nếu không còn lịch chờ tắt; `false` khi vừa có lịch mới đến.
fn close_if_idle(app: &AppHandle) -> bool {
    // Lấy danh sách trước, để không đóng nhầm bộ cửa sổ mở ngay sau đó.
    let windows = open_windows(app);
    let is_idle = lock(&app.state::<Alarm>()).end_if_idle();
    if is_idle {
        destroy(windows);
    }
    is_idle
}

/// Ghi lại là đã báo, để luồng nền không báo lại.
fn mark_done_alerting(app: &AppHandle, items: &[AlarmItem]) {
    for item in items {
        if let Err(e) = lock(&app.state::<Reminders>()).mark_notified(&item.id, item.date) {
            eprintln!("nhắc nhở \"{}\": {e}", item.title);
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
    let windows = open_windows(app);
    let items = {
        let state = app.state::<Alarm>();
        let mut state = lock(&state);
        state.showing = false;
        state.queue.take_active()
    };
    destroy(windows);
    for item in &items {
        if let Err(e) = toast(app, item) {
            eprintln!("nhắc nhở \"{}\": {e}", item.title);
        }
    }
    mark_done_alerting(app, &items);
}

/// Giữ cửa sổ báo trên cùng. `tried` tránh giành focus lặp lại với cùng một cửa sổ.
fn keep_on_top(windows: &[WebviewWindow], tried: &mut isize) {
    let handles: Vec<isize> = windows
        .iter()
        .filter_map(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .collect();
    if win32::foreground_is_task_manager() {
        // Chỉ ngừng nâng là chưa đủ: cửa sổ luôn-trên-cùng vẫn che Task Manager.
        let task_manager = win32::foreground_window();
        for handle in &handles {
            win32::place_below(*handle, task_manager);
        }
        return;
    }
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
        if empty && close_if_idle(&app) {
            return;
        }
        let windows = open_windows(&app);
        // Cửa sổ chết giữa chừng cũng chuyển sang thông báo Windows.
        if windows.is_empty() || (!ready && started.elapsed() >= READY_LIMIT) {
            fall_back(&app);
            return;
        }
        if ready {
            keep_on_top(&windows, &mut tried);
        }
    }
}

/// Hiện các lịch đến hạn. Không gọi từ luồng chính.
fn present(app: &AppHandle) {
    let started = lock(&app.state::<Alarm>()).begin_showing();
    match started {
        Some(generation) => {
            let app = app.clone();
            std::thread::spawn(move || show(app, generation));
        }
        None => {
            announce(app);
            win32::alert_sound();
        }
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
    let reminders = lock(&app.state::<Reminders>()).items().to_vec();
    // Lịch đã xóa, hoàn thành hoặc dời ngày giờ thì bỏ; giờ mới do luồng nền báo.
    let current = |item: &AlarmItem| {
        reminders
            .iter()
            .find(|r| r.id == item.id)
            .filter(|r| {
                r.occurs_on(item.date) && r.time == item.time && !r.done_dates.contains(&item.date)
            })
            .map(|r| AlarmItem {
                title: r.title.clone(),
                note: r.note.clone(),
                ..item.clone()
            })
    };
    let woke = lock(&app.state::<Alarm>()).queue.wake(now, current);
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
    let gone = lock(&app.state::<Alarm>()).queue.dismiss(id.as_deref());
    mark_done_alerting(&app, &gone);
    if !close_if_idle(&app) {
        announce(&app);
    }
}

#[tauri::command]
pub fn snooze_alarm(app: AppHandle) {
    lock(&app.state::<Alarm>())
        .queue
        .snooze(chrono::Local::now().naive_local());
    close_if_idle(&app);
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
            lunar_leap: false,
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

    fn keep(item: &AlarmItem) -> Option<AlarmItem> {
        Some(item.clone())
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
        assert!(!queue.wake(at(4), keep));
        assert!(queue.wake(at(5), keep));
        assert_eq!(ids(&queue), ["a"]);
        assert!(!queue.wake(at(30), keep));
    }

    #[test]
    fn a_snoozed_appointment_that_is_gone_does_not_return() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        queue.snooze(at(0));
        assert!(queue.wake(at(6), |item| (item.id == "b").then(|| item.clone())));
        assert_eq!(ids(&queue), ["b"]);
    }

    #[test]
    fn dismissing_hands_back_what_was_dismissed() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.push(item("b"));
        assert_eq!(queue.dismiss(Some("b")), [item("b")]);
        assert_eq!(queue.dismiss(None), [item("a")]);
    }

    #[test]
    fn a_snoozed_appointment_waits_unless_its_time_changes() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.snooze(at(0));
        // Luồng nền vẫn thấy lịch đến hạn vì chưa được tắt.
        assert!(!queue.push(item("a")));
        let moved = AlarmItem {
            time: "09:02".into(),
            ..item("a")
        };
        assert!(queue.push(moved));
        assert!(!queue.wake(at(30), keep));
    }

    #[test]
    fn waking_shows_the_latest_text() {
        let mut queue = Queue::default();
        queue.push(item("a"));
        queue.snooze(at(0));
        let renamed = |old: &AlarmItem| {
            Some(AlarmItem {
                title: "mới".into(),
                ..old.clone()
            })
        };
        assert!(queue.wake(at(5), renamed));
        assert_eq!(queue.active()[0].title, "mới");
    }

    #[test]
    fn only_one_set_of_windows_is_opened_at_a_time() {
        let mut state = AlarmState::default();
        state.queue.push(item("a"));
        let first = state.begin_showing();
        assert!(first.is_some());
        assert_eq!(state.begin_showing(), None);
        // Còn lịch chờ tắt thì chưa được đóng.
        assert!(!state.end_if_idle());
        state.queue.dismiss(None);
        assert!(state.end_if_idle());
        assert!(state.begin_showing() > first);
    }
}
