//! Cửa sổ báo nhắc nhở: phủ mọi màn hình cho tới khi người dùng tắt hoặc hoãn.
//!
//! Lối thoát an toàn: giao diện không báo sẵn sàng sau `READY_LIMIT` thì đóng và
//! chuyển sang thông báo Windows; cửa sổ báo tự lùi xuống dưới Task Manager.
//! Lịch chỉ được ghi là đã báo khi người dùng tắt, để thoát app không làm mất lịch.

use crate::commands::{lock, Reminders};
use crate::reminders::parse_time;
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
    /// Mức báo: số phút trước giờ hẹn.
    pub offset: u32,
    /// "còn 1 ngày", "còn 30 phút"; rỗng khi đã đến giờ.
    pub lead: String,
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

    /// Cùng lần hẹn và gần giờ hẹn ít nhất bằng `other`.
    fn covers(&self, other: &AlarmItem) -> bool {
        self.same(other) && self.offset <= other.offset
    }
}

/// Thời gian còn lại tới giờ hẹn, làm tròn lên theo phút.
pub fn lead(date: NaiveDate, time: &str, now: NaiveDateTime) -> String {
    let Ok(time) = parse_time(time) else {
        return String::new();
    };
    let seconds = (date.and_time(time) - now).num_seconds();
    if seconds <= 0 {
        return String::new();
    }
    let minutes = (seconds + 59) / 60;
    let (days, hours, rest) = (minutes / 1440, minutes % 1440 / 60, minutes % 60);
    match (days, hours, rest) {
        (0, 0, m) => format!("còn {m} phút"),
        (0, h, 0) => format!("còn {h} giờ"),
        (0, h, m) => format!("còn {h} giờ {m} phút"),
        (d, 0, _) => format!("còn {d} ngày"),
        (d, h, _) => format!("còn {d} ngày {h} giờ"),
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

    /// `false` khi lịch này đang được báo hoặc đang hoãn ở mức bằng hay gần hơn.
    /// Giờ hẹn đã đổi hoặc tới mức gần hơn thì báo lại.
    pub fn push(&mut self, item: AlarmItem) -> bool {
        let is_waiting = self
            .snoozed
            .iter()
            .any(|(_, s)| s.covers(&item) && s.time == item.time);
        // Lần nhắc mới hơn của cùng một chuỗi lặp thay lần cũ còn bỏ ngỏ.
        let is_outdated = self
            .active
            .iter()
            .any(|a| a.id == item.id && a.date > item.date);
        if is_waiting || is_outdated || self.active.iter().any(|a| a.covers(&item)) {
            return false;
        }
        self.snoozed
            .retain(|(_, s)| !(s.id == item.id && s.date <= item.date));
        self.active.retain(|a| a.id != item.id);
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

    /// Tính lại thời gian còn lại của các lịch đang báo; `true` khi có chữ đổi.
    pub fn refresh(&mut self, now: NaiveDateTime) -> bool {
        let mut changed = false;
        for item in &mut self.active {
            let left = lead(item.date, &item.time, now);
            changed |= left != item.lead;
            item.lead = left;
        }
        changed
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
        "{}{}{} · {} (âm {}/{}{})",
        item.lead,
        if item.lead.is_empty() { "" } else { " · " },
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
        let marked =
            lock(&app.state::<Reminders>()).mark_notified(&item.id, item.date, item.offset);
        if let Err(e) = marked {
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
                .title("Nhắc nhở · Lịch Âm Dương")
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
                lead: lead(item.date, &item.time, now),
                title: r.title.clone(),
                note: r.note.clone(),
                ..item.clone()
            })
    };
    let (woke, stale) = {
        let state = app.state::<Alarm>();
        let mut state = lock(&state);
        (state.queue.wake(now, current), state.queue.refresh(now))
    };
    if woke {
        present(app);
    } else if stale {
        announce(app);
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
            offset: 0,
            lead: String::new(),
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
    fn a_new_day_of_a_repeating_reminder_replaces_the_unanswered_one() {
        let on = |day: u32| AlarmItem {
            date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            ..item("a")
        };
        let mut queue = Queue::default();
        queue.push(on(10));
        assert!(queue.push(on(11)));
        assert_eq!(queue.active().len(), 1);
        assert_eq!(queue.active()[0].date, on(11).date);
        assert!(!queue.push(on(10)), "ngày cũ không quay lại");
        queue.snooze(at(0));
        assert!(queue.push(on(12)));
        assert!(!queue.wake(at(6), keep), "bản hoãn của ngày cũ đã bỏ");
        assert_eq!(queue.active().len(), 1);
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

    fn level(offset: u32) -> AlarmItem {
        AlarmItem {
            offset,
            ..item("a")
        }
    }

    #[test]
    fn a_nearer_warning_replaces_the_one_still_waiting() {
        let mut queue = Queue::default();
        queue.push(level(1440));
        assert!(queue.push(level(30)));
        assert_eq!(queue.active(), [level(30)]);
        // Mức xa hơn đến sau thì bỏ qua.
        assert!(!queue.push(level(1440)));
        queue.snooze(at(0));
        assert!(!queue.push(level(30)));
        assert!(queue.push(level(0)));
        assert_eq!(queue.active(), [level(0)]);
        assert!(!queue.wake(at(30), keep));
    }

    #[test]
    fn the_time_left_keeps_counting_while_the_alarm_is_up() {
        let mut queue = Queue::default();
        queue.push(AlarmItem {
            time: "09:30".into(),
            lead: "còn 30 phút".into(),
            ..item("a")
        });
        assert!(queue.refresh(at(10)));
        assert_eq!(queue.active()[0].lead, "còn 20 phút");
        assert!(!queue.refresh(at(10)));
        assert!(queue.refresh(at(40)));
        assert_eq!(queue.active()[0].lead, "");
    }

    #[test]
    fn the_lead_says_how_long_is_left() {
        let appointment = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        let from = |day: u32, hour: u32, minute: u32| {
            let now = NaiveDate::from_ymd_opt(2026, 12, day)
                .unwrap()
                .and_hms_opt(hour, minute, 20)
                .unwrap();
            lead(appointment, "09:00", now)
        };
        assert_eq!(from(10, 9, 0), "còn 2 ngày");
        assert_eq!(from(11, 9, 0), "còn 1 ngày");
        assert_eq!(from(11, 6, 0), "còn 1 ngày 3 giờ");
        assert_eq!(from(12, 8, 0), "còn 1 giờ");
        assert_eq!(from(12, 7, 45), "còn 1 giờ 15 phút");
        assert_eq!(from(12, 8, 30), "còn 30 phút");
        assert_eq!(from(12, 9, 0), "");
        assert_eq!(from(12, 11, 0), "");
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
