//! Cửa sổ báo: phủ mọi màn hình khi đến giờ, giữ trên cùng cho tới khi người dùng tắt.

use super::{push_theme, App};
use crate::{notify, win, AlarmRow, AlarmWindow, Theme};
use lunar_core::alarm_queue::AlarmItem;
use slint::winit_030::WinitWindowAccessor;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Cửa sổ chưa sẵn sàng sau từng này thì coi như không mở được và chuyển sang thông báo Windows.
const READY_LIMIT: Duration = Duration::from_secs(5);
/// Nút khóa từng này sau khi có nhắc nhở mới, để phím Enter đang giữ không tắt nhầm.
const GRACE: Duration = Duration::from_millis(1000);
const KEEP_ON_TOP: Duration = Duration::from_millis(500);
/// Số dòng tối đa trong danh sách; phần còn lại ghi "Còn N nhắc nhở khác".
const MAX_ROWS: usize = 5;

/// Các cửa sổ báo đang mở (một cho mỗi màn hình) và đồng hồ giữ chúng.
pub struct Alarm {
    windows: Vec<AlarmWindow>,
    opened: Instant,
    _keep: slint::Timer,
    unlock: slint::Timer,
    shown: Vec<String>,
}

fn row(item: &AlarmItem) -> AlarmRow {
    AlarmRow {
        id: item.id.as_str().into(),
        time: item.time.as_str().into(),
        title: item.title.as_str().into(),
        lead: item.lead.as_str().into(),
        lunar: format!(
            "Âm lịch {}/{}{}",
            item.lunar_day,
            item.lunar_month,
            if item.lunar_leap { " (nhuận)" } else { "" }
        )
        .into(),
        note: item.note.as_str().into(),
    }
}

fn heading(items: &[AlarmItem]) -> &'static str {
    if items.iter().all(|i| !i.lead.is_empty()) {
        "Sắp đến giờ"
    } else {
        "Đến giờ nhắc"
    }
}

fn fill(window: &AlarmWindow, items: &[AlarmItem]) {
    let rows: Vec<AlarmRow> = items.iter().take(MAX_ROWS).map(row).collect();
    window.set_more(items.len().saturating_sub(MAX_ROWS) as i32);
    window.set_rows(ModelRc::new(VecModel::from(rows)));
    window.set_heading(heading(items).into());
}

impl App {
    /// Đối chiếu Cửa sổ báo với hàng đợi của lõi: mở, cập nhật hoặc đóng.
    pub fn refresh_alarm(self: &Rc<Self>) {
        let items = self.session.borrow().alarm_items().to_vec();
        if items.is_empty() {
            self.alarm.borrow_mut().take();
            return;
        }
        let fresh = {
            let mut guard = self.alarm.borrow_mut();
            match guard.as_mut() {
                Some(alarm) => {
                    let fresh = items.iter().any(|i| !alarm.shown.contains(&i.id));
                    alarm.shown = items.iter().map(|i| i.id.clone()).collect();
                    for window in &alarm.windows {
                        fill(window, &items);
                    }
                    Some(fresh)
                }
                None => None,
            }
        };
        match fresh {
            Some(true) => self.lock_alarm(),
            Some(false) => {}
            None => self.open_alarm(&items),
        }
    }

    fn open_alarm(self: &Rc<Self>, items: &[AlarmItem]) {
        let screens = win::monitors();
        let windows: Result<Vec<AlarmWindow>, _> = screens
            .iter()
            .enumerate()
            .map(|(index, rect)| self.alarm_window(index == 0, rect, items))
            .collect();
        match windows {
            Ok(windows) if !windows.is_empty() => {
                let keep = slint::Timer::default();
                keep.start(slint::TimerMode::Repeated, KEEP_ON_TOP, {
                    let app = Rc::downgrade(self);
                    move || {
                        if let Some(app) = app.upgrade() {
                            app.keep_alarm_on_top();
                        }
                    }
                });
                win::alert_sound();
                *self.alarm.borrow_mut() = Some(Alarm {
                    windows,
                    opened: Instant::now(),
                    _keep: keep,
                    unlock: slint::Timer::default(),
                    shown: items.iter().map(|i| i.id.clone()).collect(),
                });
                self.lock_alarm();
            }
            Ok(_) => self.alarm_to_toast(),
            Err(e) => {
                eprintln!("không mở được Cửa sổ báo: {e}");
                self.alarm_to_toast();
            }
        }
    }

    fn alarm_window(
        self: &Rc<Self>,
        primary: bool,
        rect: &lunar_core::snap::Rect,
        items: &[AlarmItem],
    ) -> Result<AlarmWindow, slint::PlatformError> {
        let window = AlarmWindow::new()?;
        push_theme(&window.global::<Theme>(), &self.session.borrow(), "");
        window.set_primary(primary);
        fill(&window, items);
        // Alt+F4 và nút đóng của hệ thống không tắt được nhắc nhở: chỉ nút "Tắt" mới ghi "đã báo".
        window
            .window()
            .on_close_requested(|| slint::CloseRequestResponse::KeepWindowShown);
        window.on_dismiss({
            let app = Rc::downgrade(self);
            move |id| {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().dismiss_alarm(Some(&id));
                    app.apply(changes);
                }
            }
        });
        window.on_dismiss_all({
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().dismiss_alarm(None);
                    app.apply(changes);
                }
            }
        });
        window.on_snooze({
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    let now = chrono::Local::now().naive_local();
                    let changes = app.session.borrow_mut().snooze_alarm(now);
                    app.apply(changes);
                }
            }
        });
        window.show()?;
        let w = window.window();
        w.set_position(slint::PhysicalPosition::new(rect.x, rect.y));
        w.set_size(slint::PhysicalSize::new(rect.w as u32, rect.h as u32));
        Ok(window)
    }

    /// Khóa nút một lúc khi có nhắc nhở mới hiện.
    fn lock_alarm(self: &Rc<Self>) {
        let guard = self.alarm.borrow();
        let Some(alarm) = guard.as_ref() else { return };
        for window in &alarm.windows {
            window.set_locked(true);
        }
        let weak: Vec<_> = alarm.windows.iter().map(|w| w.as_weak()).collect();
        alarm
            .unlock
            .start(slint::TimerMode::SingleShot, GRACE, move || {
                for window in weak.iter().filter_map(|w| w.upgrade()) {
                    window.set_locked(false);
                }
            });
        for window in &alarm.windows {
            window.set_focus_tick(window.get_focus_tick() + 1);
        }
    }

    /// Mỗi 0,5 giây: giữ cửa sổ trên cùng (trừ khi Task Manager đang ở trước); quá hạn chuẩn bị thì chuyển toast.
    fn keep_alarm_on_top(self: &Rc<Self>) {
        let stalled = {
            let guard = self.alarm.borrow();
            let Some(alarm) = guard.as_ref() else { return };
            let ready = alarm.windows.iter().all(|w| w.window().has_winit_window());
            if !ready {
                alarm.opened.elapsed() >= READY_LIMIT
            } else {
                let task_manager = win::foreground_is_task_manager();
                for window in &alarm.windows {
                    win::hold_on_top(window.window(), task_manager);
                }
                false
            }
        };
        if stalled {
            self.alarm_to_toast();
        }
    }

    /// Cửa sổ báo không mở được: báo bằng thông báo Windows.
    fn alarm_to_toast(self: &Rc<Self>) {
        let (items, changes) = self.session.borrow_mut().alarms_to_toast();
        self.alarm.borrow_mut().take();
        items.iter().for_each(notify::show);
        self.apply(changes);
    }

    /// Soát giờ hẹn (app gọi mỗi 30 giây và lúc mở).
    pub fn check_alarms(self: &Rc<Self>) {
        let alerts = self
            .session
            .borrow_mut()
            .check_alarms(chrono::Local::now().naive_local());
        alerts.toasts.iter().for_each(notify::show);
        self.apply(alerts.changes);
    }
}

impl Drop for Alarm {
    /// Bỏ các tay cầm không đóng cửa sổ: phải ẩn tường minh.
    fn drop(&mut self) {
        for window in &self.windows {
            if let Err(e) = window.hide() {
                eprintln!("không ẩn được Cửa sổ báo: {e}");
            }
        }
    }
}
