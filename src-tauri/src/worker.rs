//! Luồng nền: kiểm tra nhắc nhở đến hạn mỗi 30 giây.

use crate::alarm::{self, AlarmItem};
use crate::commands::{self, lock, Reminders, Selected};
use crate::lunar::solar_to_lunar;
use crate::reminders::{parse_time, Reminder};
use crate::{behavior, tray};
use chrono::{NaiveDate, NaiveDateTime, Timelike};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const TICK: Duration = Duration::from_secs(30);

/// Các nhắc nhở cần báo tại thời điểm `now` (giờ máy).
pub fn due(items: &[Reminder], now: NaiveDateTime) -> Vec<&Reminder> {
    let today = now.date();
    items
        .iter()
        .filter(|r| {
            let Ok(time) = parse_time(&r.time) else {
                return false;
            };
            // Giờ đã qua từ trước lúc lưu thì không báo bù.
            let saved_at = r.updated_at.with_second(0).unwrap_or(r.updated_at);
            // Báo trước không lùi qua 00:00.
            let ahead = chrono::Duration::minutes(i64::from(r.remind_before));
            let fire = match time.overflowing_sub_signed(ahead) {
                (earlier, 0) => earlier,
                _ => chrono::NaiveTime::MIN,
            };
            r.occurs_on(today)
                && fire <= now.time()
                && today.and_time(time) >= saved_at.with_nanosecond(0).unwrap_or(saved_at)
                && r.notified_on != Some(today)
                && !r.done_dates.contains(&today)
        })
        .collect()
}

fn alarm_item(reminder: &Reminder, today: NaiveDate) -> AlarmItem {
    let lunar = solar_to_lunar(today);
    AlarmItem {
        id: reminder.id.clone(),
        date: today,
        title: reminder.title.clone(),
        time: reminder.time.clone(),
        note: reminder.note.clone(),
        lunar_day: lunar.day,
        lunar_month: lunar.month,
        lunar_leap: lunar.leap,
    }
}

fn notify_due(app: &AppHandle, now: NaiveDateTime) {
    let today = now.date();
    // Không giữ khóa trong lúc gọi hệ thống.
    let pending: Vec<AlarmItem> = due(lock(&app.state::<Reminders>()).items(), now)
        .into_iter()
        .map(|r| alarm_item(r, today))
        .collect();
    if !behavior::current(app).general.blocking_alarm {
        for item in pending {
            let result = alarm::toast(app, &item)
                .and_then(|()| lock(&app.state::<Reminders>()).mark_notified(&item.id, today));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reminders::Repeat;
    use chrono::NaiveDate;

    fn at(day: u32, hour: u32, minute: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, day)
            .unwrap()
            .and_hms_opt(hour, minute, 20)
            .unwrap()
    }

    fn reminder() -> Reminder {
        Reminder {
            id: "1".into(),
            title: "Họp".into(),
            date: at(10, 0, 0).date(),
            time: "09:00".into(),
            repeat: Repeat::None,
            note: String::new(),
            done_dates: vec![],
            notified_on: None,
            remind_before: 0,
            updated_at: at(1, 8, 0),
        }
    }

    #[test]
    fn fires_from_the_minute_it_is_due() {
        let items = [reminder()];
        assert!(due(&items, at(10, 8, 59)).is_empty());
        assert_eq!(due(&items, at(10, 9, 0)).len(), 1);
    }

    #[test]
    fn catches_up_later_the_same_day_but_not_the_next() {
        let items = [reminder()];
        assert_eq!(due(&items, at(10, 22, 0)).len(), 1);
        assert!(due(&items, at(11, 9, 0)).is_empty());
    }

    #[test]
    fn does_not_fire_twice_or_when_done() {
        let notified = [Reminder {
            notified_on: Some(at(10, 0, 0).date()),
            ..reminder()
        }];
        let done = [Reminder {
            done_dates: vec![at(10, 0, 0).date()],
            ..reminder()
        }];
        assert!(due(&notified, at(10, 9, 30)).is_empty());
        assert!(due(&done, at(10, 9, 30)).is_empty());
    }

    #[test]
    fn a_time_already_past_when_saved_does_not_fire() {
        let items = [Reminder {
            updated_at: at(10, 14, 0),
            ..reminder()
        }];
        assert!(due(&items, at(10, 14, 1)).is_empty());
    }

    #[test]
    fn can_fire_ahead_of_the_appointment() {
        let items = [Reminder {
            remind_before: 30,
            ..reminder()
        }];
        assert!(due(&items, at(10, 8, 29)).is_empty());
        assert_eq!(due(&items, at(10, 8, 30)).len(), 1);
        // Lưu khi đã qua giờ báo trước nhưng chưa tới hẹn thì báo ngay.
        let late = [Reminder {
            remind_before: 30,
            updated_at: at(10, 8, 45),
            ..reminder()
        }];
        assert_eq!(due(&late, at(10, 8, 46)).len(), 1);
    }

    #[test]
    fn warning_never_moves_to_the_previous_day() {
        let items = [Reminder {
            time: "00:10".into(),
            remind_before: 60,
            ..reminder()
        }];
        assert!(due(&items, at(9, 23, 30)).is_empty());
        assert_eq!(due(&items, at(10, 0, 0)).len(), 1);
    }

    #[test]
    fn the_current_minute_still_fires_when_just_saved() {
        let items = [Reminder {
            updated_at: at(10, 9, 0),
            ..reminder()
        }];
        assert_eq!(due(&items, at(10, 9, 0)).len(), 1);
    }
}
