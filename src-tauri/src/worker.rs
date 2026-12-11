//! Luồng nền: kiểm tra nhắc nhở đến hạn mỗi 30 giây.

use crate::alarm::{self, AlarmItem};
use crate::commands::{self, lock, Reminders, Selected};
use crate::lunar::solar_to_lunar;
use crate::reminders::{parse_time, Reminder, WARNING_DAYS_AHEAD};
use crate::{behavior, tray};
use chrono::{Days, NaiveDate, NaiveDateTime, Timelike};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const TICK: Duration = Duration::from_secs(30);

/// Một lần báo đến hạn: lần hẹn ngày `date`, mức báo trước `offset` phút.
pub struct Due<'a> {
    pub reminder: &'a Reminder,
    pub date: NaiveDate,
    pub offset: u32,
}

/// Các nhắc nhở cần báo tại thời điểm `now` (giờ máy).
pub fn due(items: &[Reminder], now: NaiveDateTime) -> Vec<Due<'_>> {
    items
        .iter()
        .flat_map(|r| {
            (0..=WARNING_DAYS_AHEAD)
                .filter_map(move |ahead| now.date().checked_add_days(Days::new(ahead)))
                .filter_map(move |date| due_on(r, date, now))
        })
        .collect()
}

/// Lỡ nhiều mức (máy tắt) thì chỉ báo mức gần giờ hẹn nhất.
fn due_on(reminder: &Reminder, date: NaiveDate, now: NaiveDateTime) -> Option<Due<'_>> {
    if !reminder.occurs_on(date) || reminder.done_dates.contains(&date) {
        return None;
    }
    let appointment = date.and_time(parse_time(&reminder.time).ok()?);
    // Giờ hẹn đã qua từ trước lúc lưu thì không báo bù.
    let saved_at = reminder
        .updated_at
        .with_second(0)
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(reminder.updated_at);
    if appointment < saved_at {
        return None;
    }
    let offset = reminder
        .warnings
        .iter()
        .copied()
        .filter(|o| appointment - chrono::Duration::minutes(i64::from(*o)) <= now)
        .min()?;
    let is_delivered = reminder
        .notified
        .iter()
        .any(|n| n.date == date && n.offset <= offset);
    (!is_delivered).then_some(Due {
        reminder,
        date,
        offset,
    })
}

fn alarm_item(due: &Due, now: NaiveDateTime) -> AlarmItem {
    let lunar = solar_to_lunar(due.date);
    let reminder = due.reminder;
    AlarmItem {
        id: reminder.id.clone(),
        date: due.date,
        offset: due.offset,
        lead: alarm::lead(due.date, &reminder.time, now),
        title: reminder.title.clone(),
        time: reminder.time.clone(),
        note: reminder.note.clone(),
        lunar_day: lunar.day,
        lunar_month: lunar.month,
        lunar_leap: lunar.leap,
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reminders::{Notice, Repeat};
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
            warnings: vec![0],
            notified: vec![],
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

    fn levels(items: &[Reminder], now: NaiveDateTime) -> Vec<u32> {
        due(items, now).iter().map(|d| d.offset).collect()
    }

    fn warned(warnings: &[u32]) -> Reminder {
        Reminder {
            warnings: warnings.to_vec(),
            ..reminder()
        }
    }

    fn told(offset: u32) -> Vec<Notice> {
        vec![Notice {
            date: at(10, 0, 0).date(),
            offset,
        }]
    }

    #[test]
    fn does_not_fire_twice_or_when_done() {
        let notified = [Reminder {
            notified: told(0),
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
    fn each_level_fires_at_its_own_moment() {
        let items = [warned(&[0, 10, 30, 60, 1440, 2880])];
        assert!(levels(&items, at(8, 8, 59)).is_empty());
        let moments = [
            (at(8, 9, 0), 2880),
            (at(9, 9, 0), 1440),
            (at(10, 8, 0), 60),
            (at(10, 8, 30), 30),
            (at(10, 8, 50), 10),
            (at(10, 9, 0), 0),
        ];
        for (now, offset) in moments {
            assert_eq!(levels(&items, now), [offset], "{now}");
            assert_eq!(due(&items, now)[0].date, at(10, 0, 0).date());
        }
    }

    #[test]
    fn a_delivered_level_stays_quiet_until_the_next_one() {
        let items = [Reminder {
            notified: told(30),
            ..warned(&[0, 30, 1440])
        }];
        assert!(levels(&items, at(10, 8, 45)).is_empty());
        assert_eq!(levels(&items, at(10, 9, 0)), [0]);
    }

    #[test]
    fn missed_levels_are_caught_up_once_with_the_nearest() {
        let items = [warned(&[0, 30, 60, 1440])];
        assert_eq!(levels(&items, at(10, 8, 40)), [30]);
    }

    #[test]
    fn day_warnings_follow_yearly_repeats() {
        let lunar = Reminder {
            repeat: Repeat::LunarYearly,
            ..warned(&[2880])
        };
        let next = lunar.next_occurrence(lunar.date).unwrap();
        let two_before = (next - chrono::Days::new(2)).and_hms_opt(9, 0, 0).unwrap();
        let items = [lunar];
        let found = due(&items, two_before);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].date, next);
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
        let items = [warned(&[30])];
        assert!(due(&items, at(10, 8, 29)).is_empty());
        assert_eq!(due(&items, at(10, 8, 30)).len(), 1);
        // Lưu khi đã qua giờ báo trước nhưng chưa tới hẹn thì báo ngay.
        let late = [Reminder {
            updated_at: at(10, 8, 45),
            ..warned(&[30])
        }];
        assert_eq!(due(&late, at(10, 8, 46)).len(), 1);
    }

    #[test]
    fn a_warning_can_fall_on_the_previous_day() {
        let items = [Reminder {
            time: "00:10".into(),
            ..warned(&[60])
        }];
        assert!(due(&items, at(9, 23, 9)).is_empty());
        let found = due(&items, at(9, 23, 10));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].date, at(10, 0, 0).date());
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
