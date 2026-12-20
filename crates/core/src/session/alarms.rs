//! Soát giờ hẹn và Cửa sổ báo.

use super::*;

impl Session {
    /// Soát giờ hẹn (app gọi mỗi 30 giây). Bật Cửa sổ báo thì lịch tới hạn vào hàng đợi và còn đó
    /// tới khi người dùng tắt; tắt thì báo bằng thông báo Windows một lần.
    pub fn check_alarms(&mut self, now: NaiveDateTime) -> Alerts {
        let blocking = self.config().general.blocking_alarm;
        self.told_holidays.retain(|(_, date)| *date >= now.date());
        let holidays = self.holiday_alarms(now);
        let mut items: Vec<AlarmItem> = due(self.reminders.items(), now)
            .iter()
            .map(|d| alarm_item(d, now))
            .collect();
        items.extend(holidays.iter().cloned());
        let tasks_due = self.task_alarms(now);
        items.extend(tasks_due.iter().cloned());
        let mut alerts = Alerts::default();
        if !blocking {
            for item in items {
                self.mark_alarm_done(&item);
                alerts.toasts.push(item);
            }
            return alerts;
        }
        let mut changed = self.alarms.refresh(now);
        for item in items {
            changed |= self.alarms.push(item);
        }
        let reminders = self.reminders.items();
        changed |= self.alarms.wake(now, |old| {
            due(reminders, now)
                .iter()
                .find(|d| d.reminder.id == old.id && d.date == old.date)
                .map(|d| alarm_item(d, now))
                .or_else(|| {
                    tasks_due
                        .iter()
                        .find(|t| t.id == old.id && t.date == old.date)
                        .cloned()
                })
                .or_else(|| {
                    holidays
                        .iter()
                        .find(|h| h.id == old.id && h.date == old.date)
                        .cloned()
                })
        });
        alerts.changes.alarm = changed;
        alerts
    }

    /// Ngày lễ đến lúc đổ chuông theo mục "Chuông ngày lễ": từ mốc nhắc tới hết ngày lễ,
    /// trừ những ngày đã đổ chuông hoặc đã tắt.
    fn holiday_alarms(&self, now: NaiveDateTime) -> Vec<AlarmItem> {
        let settings = self.config().general.observances;
        let remind = |group: Group| match group {
            Group::Traditional => settings.traditional.remind,
            Group::Modern => settings.modern.remind,
        };
        let Ok(clock) = parse_time(HOLIDAY_TIME) else {
            return Vec::new();
        };
        let mut items = Vec::new();
        for ahead in 0..=HOLIDAY_DAYS_AHEAD {
            let Some(date) = now.date().checked_add_days(Days::new(ahead)) else {
                continue;
            };
            let appointment = date.and_time(clock);
            let fire_at = appointment - Duration::minutes(i64::from(settings.remind_before));
            if now < fire_at || now.date() > date {
                continue;
            }
            let info = day_info(date);
            for observance in info.observances {
                if !remind(observance.group) {
                    continue;
                }
                let id = format!("{HOLIDAY_ID_PREFIX}{}", observance.id);
                if self.told_holidays.contains(&(id.clone(), date)) {
                    continue;
                }
                items.push(AlarmItem {
                    id,
                    date,
                    offset: settings.remind_before,
                    lead: lead(date, HOLIDAY_TIME, now),
                    title: observance.name.into(),
                    time: HOLIDAY_TIME.into(),
                    note: observance.short.into(),
                    lunar_day: info.lunar.day,
                    lunar_month: info.lunar.month,
                    lunar_leap: info.lunar.leap,
                });
            }
        }
        items
    }

    fn mark_alarm_done(&mut self, item: &AlarmItem) {
        if let Some(task) = item.id.strip_prefix(tasks::TASK_ALARM_PREFIX) {
            // Như nhắc nhở: ghi không được thì lần soát sau báo lại.
            let _ = self.tasks.mark_notified(task, item.date, item.offset);
            return;
        }
        if item.id.starts_with(HOLIDAY_ID_PREFIX) {
            self.told_holidays.insert((item.id.clone(), item.date));
            return;
        }
        // Ghi không được thì lần soát sau báo lại: thà báo thừa còn hơn lỡ hẹn.
        let _ = self
            .reminders
            .mark_notified(&item.id, item.date, item.offset);
    }

    pub fn alarm_items(&self) -> &[AlarmItem] {
        self.alarms.active()
    }

    /// Tắt một lịch (`Some(id)`) hoặc tất cả (`None`) và ghi "đã báo".
    pub fn dismiss_alarm(&mut self, id: Option<&str>) -> Changes {
        let gone = self.alarms.dismiss(id);
        for item in &gone {
            self.mark_alarm_done(item);
        }
        Changes {
            alarm: !gone.is_empty(),
            ..Changes::default()
        }
    }

    /// "Nhắc lại sau 5 phút" cho các lịch đang báo.
    pub fn snooze_alarm(&mut self, now: NaiveDateTime) -> Changes {
        let had = !self.alarms.active().is_empty();
        self.alarms.snooze(now);
        Changes {
            alarm: had,
            ..Changes::default()
        }
    }

    /// Cửa sổ báo không mở được: chuyển các lịch đang báo sang thông báo Windows.
    pub fn alarms_to_toast(&mut self) -> (Vec<AlarmItem>, Changes) {
        let items = self.alarms.take_active();
        for item in &items {
            self.mark_alarm_done(item);
        }
        let changes = Changes {
            alarm: !items.is_empty(),
            ..Changes::default()
        };
        (items, changes)
    }
}
