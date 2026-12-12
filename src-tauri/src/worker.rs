//! Luồng nền: kiểm tra nhắc nhở đến hạn mỗi 30 giây.

use crate::alarm::{self, AlarmItem};
use crate::commands::{self, lock, Reminders, Selected};
use crate::{behavior, tray};
use chrono::{NaiveDate, NaiveDateTime};
use lunar_core::schedule::{alarm_item, due};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const TICK: Duration = Duration::from_secs(30);

fn notify_due(app: &AppHandle, now: NaiveDateTime) {
    // Không giữ khóa trong lúc gọi hệ thống.
    let pending: Vec<AlarmItem> = due(lock(&app.state::<Reminders>()).items(), now)
        .iter()
        .map(|d| alarm_item(d, now))
        .collect();
    if !behavior::current(app).general.blocking_alarm {
        for item in pending {
            let result = alarm::toast(app, &item).and_then(|()| {
                lock(&app.state::<Reminders>()).mark_notified(&item.id, item.date, item.offset)
            });
            if let Err(error) = result {
                eprintln!("nhắc nhở \"{}\": {error}", item.title);
            }
        }
        alarm::wake(app, now);
        return;
    }
    // Chế độ chặn: chỉ ghi "đã báo" khi người dùng tắt; hàng đợi tự lọc lịch đang chờ.
    alarm::raise(app, pending);
    alarm::wake(app, now);
}

/// Qua nửa đêm: widget đang xem "hôm nay" thì chuyển sang ngày mới.
fn roll_over(app: &AppHandle, previous: NaiveDate, today: NaiveDate) {
    let was_on_today = lock(&app.state::<Selected>()).selected_date == previous;
    if let Err(e) = app.emit("today-changed", today) {
        eprintln!("today-changed: {e}");
    }
    if was_on_today {
        if let Err(e) = commands::apply_selection(app, today) {
            eprintln!("date-changed: {e}");
        }
    }
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        let mut current_day = chrono::Local::now().date_naive();
        loop {
            let now = chrono::Local::now().naive_local();
            if now.date() != current_day {
                roll_over(&app, current_day, now.date());
                current_day = now.date();
            }
            notify_due(&app, now);
            // Giờ trôi qua thì "hẹn kế tiếp" cũng đổi.
            tray::refresh(&app);
            std::thread::sleep(TICK);
        }
    });
}
