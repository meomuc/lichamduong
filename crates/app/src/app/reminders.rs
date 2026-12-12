//! Cửa sổ Nhắc nhở: danh sách Hôm nay, Sắp tới và biểu mẫu thêm, sửa, xóa, hoàn thành.

use super::{push_theme, App, Shell};
use crate::{Holiday, ReminderItem, ReminderWindow, RemindersData, Tab, Theme, WarnChoice};
use chrono::NaiveDate;
use lunar_core::observances::Group;
use lunar_core::reminder_form::{normalize_time, CalendarKind, CYCLES};
use lunar_core::session::{ObservanceRow, ReminderRow, RemindersView};
use lunar_core::ui_state::ReminderTab;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;

fn item(row: &ReminderRow) -> ReminderItem {
    ReminderItem {
        id: row.id.as_str().into(),
        occurs: row.occurs.as_str().into(),
        time: row.time.as_str().into(),
        title: row.title.as_str().into(),
        repeat: row.repeat.as_str().into(),
        repeat_label: row.repeat_label.as_str().into(),
        lunar: row.lunar,
        warnings: row.warnings.as_str().into(),
        when: row.when.as_str().into(),
        note: row.note.as_str().into(),
        done: row.done,
    }
}

fn tab_id(tab: ReminderTab) -> &'static str {
    match tab {
        ReminderTab::Personal => "personal",
        ReminderTab::Traditional => "traditional",
        ReminderTab::Modern => "modern",
    }
}

fn tab_of(id: &str) -> ReminderTab {
    match id {
        "traditional" => ReminderTab::Traditional,
        "modern" => ReminderTab::Modern,
        _ => ReminderTab::Personal,
    }
}

fn data(view: &RemindersView, holidays: &[ObservanceRow]) -> RemindersData {
    let list = |rows: &[ReminderRow]| {
        ModelRc::new(VecModel::from(rows.iter().map(item).collect::<Vec<_>>()))
    };
    RemindersData {
        tabs: ModelRc::new(VecModel::from(
            view.tabs
                .iter()
                .map(|(tab, label)| Tab {
                    id: tab_id(*tab).into(),
                    label: label.as_str().into(),
                })
                .collect::<Vec<_>>(),
        )),
        tab: tab_id(view.active_tab).into(),
        cycle: view.cycle as i32,
        lunar: view.lunar,
        calendar_choice: view.calendar_choice,
        warns: ModelRc::new(VecModel::from(
            view.warning_choices
                .iter()
                .map(|(value, label, checked)| WarnChoice {
                    value: *value as i32,
                    label: label.as_str().into(),
                    checked: *checked,
                })
                .collect::<Vec<_>>(),
        )),
        holidays: ModelRc::new(VecModel::from(
            holidays
                .iter()
                .map(|h| Holiday {
                    iso: h.iso.as_str().into(),
                    short_date: h.short_date.as_str().into(),
                    short: h.short.as_str().into(),
                    tip: h.tip.as_str().into(),
                    day_off: h.day_off,
                    sub: h.sub.as_str().into(),
                    when: h.when.as_str().into(),
                    selected: h.selected,
                })
                .collect::<Vec<_>>(),
        )),
        info: view.info.as_str().into(),
        editing: view.editing,
        form_error: view.form_error.as_str().into(),
        store_error: view.store_error.as_deref().unwrap_or("").into(),
        today: list(&view.today),
        upcoming: list(&view.upcoming),
    }
}

impl App {
    /// Mở hoặc đóng cửa sổ Nhắc nhở cho khớp với công tắc.
    pub(super) fn reconcile_reminder(self: &Rc<Self>) {
        let wanted = self.session.borrow().is_visible("reminder");
        let open = self.reminder.borrow().is_some();
        match (wanted, open) {
            (true, false) => match self.open_reminder() {
                Ok(shell) => *self.reminder.borrow_mut() = Some(shell),
                Err(e) => eprintln!("không mở được Nhắc nhở: {e}"),
            },
            (false, true) => {
                if let Some(shell) = self.reminder.borrow_mut().take() {
                    if let Err(e) = shell.window.hide() {
                        eprintln!("không ẩn được Nhắc nhở: {e}");
                    }
                }
            }
            _ => {}
        }
    }

    fn open_reminder(self: &Rc<Self>) -> Result<Shell<ReminderWindow>, slint::PlatformError> {
        let window = ReminderWindow::new()?;
        push_theme(
            &window.global::<Theme>(),
            &self.session.borrow(),
            "reminder",
        );
        let theme = window.global::<Theme>();
        theme.set_scale(self.session.borrow().font_scale("reminder") as f32);
        theme.set_zoom(self.session.borrow().zoom("reminder") as f32);
        wire_frame!(self, window, "reminder");
        window.on_submit({
            let app = Rc::downgrade(self);
            move |title, time, note| {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().submit_form(&title, &time, &note);
                    app.apply(changes);
                }
            }
        });
        window.on_cancel_edit({
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().cancel_edit();
                    app.apply(changes);
                }
            }
        });
        window.on_edit({
            let app = Rc::downgrade(self);
            move |id, occurs| {
                let (Some(app), Ok(date)) = (app.upgrade(), occurs.parse::<NaiveDate>()) else {
                    return;
                };
                let changes = app.session.borrow_mut().start_edit(&id, date);
                app.apply(changes);
            }
        });
        window.on_delete({
            let app = Rc::downgrade(self);
            move |id| {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().delete_reminder(&id);
                    app.apply(changes);
                }
            }
        });
        window.on_set_done({
            let app = Rc::downgrade(self);
            move |id, occurs, done| {
                let (Some(app), Ok(date)) = (app.upgrade(), occurs.parse::<NaiveDate>()) else {
                    return;
                };
                let changes = app.session.borrow_mut().set_reminder_done(&id, date, done);
                app.apply(changes);
            }
        });
        window.on_select_tab({
            let app = Rc::downgrade(self);
            move |id| {
                let Some(app) = app.upgrade() else { return };
                let result = app.session.borrow_mut().set_reminder_tab(tab_of(&id));
                app.finish(result);
            }
        });
        window.on_set_cycle({
            let app = Rc::downgrade(self);
            move |index| {
                let Some(app) = app.upgrade() else { return };
                let cycle = CYCLES.get(index as usize).map_or(CYCLES[0].0, |c| c.0);
                // Giữ lựa chọn dương hay âm đang có.
                let lunar = app.session.borrow().reminders_view().lunar;
                let calendar = if lunar {
                    CalendarKind::Lunar
                } else {
                    CalendarKind::Solar
                };
                let changes = app.session.borrow_mut().set_form_repeat(cycle, calendar);
                app.apply(changes);
            }
        });
        window.on_set_calendar({
            let app = Rc::downgrade(self);
            move |lunar| {
                let Some(app) = app.upgrade() else { return };
                let view = app.session.borrow().reminders_view();
                let cycle = CYCLES.get(view.cycle).map_or(CYCLES[0].0, |c| c.0);
                let calendar = if lunar {
                    CalendarKind::Lunar
                } else {
                    CalendarKind::Solar
                };
                let changes = app.session.borrow_mut().set_form_repeat(cycle, calendar);
                app.apply(changes);
            }
        });
        window.on_toggle_warning({
            let app = Rc::downgrade(self);
            move |value| {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().toggle_form_warning(value as u32);
                    app.apply(changes);
                }
            }
        });
        window.on_pick_date({
            let app = Rc::downgrade(self);
            move |iso| {
                let (Some(app), Ok(date)) = (app.upgrade(), iso.parse::<NaiveDate>()) else {
                    return;
                };
                let changes = app.session.borrow_mut().select(date);
                app.apply(changes);
            }
        });
        window.on_normalize_time(|text| normalize_time(&text).map_or(text, |normal| normal.into()));
        let view = self.session.borrow().reminders_view();
        window.set_data(data(&view, &self.holidays(view.active_tab)));
        self.push_form_text(&window, &view);
        self.push_reminder_window_state(&window);
        window.show()?;
        Ok(self.attach("reminder", window, |w, height| w.set_screen_limit(height)))
    }

    /// Đẩy chữ vào ba ô nhập, chỉ khi Rust vừa thay chúng (bắt đầu sửa, hủy, lưu xong).
    fn push_form_text(&self, window: &ReminderWindow, view: &RemindersView) {
        self.reminder_epoch.set(view.epoch);
        window.set_title_text(view.title.as_str().into());
        window.set_time_text(view.time.as_str().into());
        window.set_note_text(view.note.as_str().into());
    }

    fn push_reminder_window_state(&self, window: &ReminderWindow) {
        let session = self.session.borrow();
        window.set_pinned(session.layer("reminder") == lunar_core::config::Layer::Top);
        window.set_locked(session.is_locked("reminder"));
    }

    pub(super) fn push_reminder_state(&self) {
        if let Some(shell) = &*self.reminder.borrow() {
            self.push_reminder_window_state(&shell.window);
        }
    }

    /// Vẽ lại danh sách; chữ trong ô nhập chỉ bị thay khi Rust đã đổi biểu mẫu.
    pub(super) fn refresh_reminders(&self) {
        let Some(shell) = &*self.reminder.borrow() else {
            return;
        };
        let view = self.session.borrow().reminders_view();
        shell
            .window
            .set_data(data(&view, &self.holidays(view.active_tab)));
        if view.epoch != self.reminder_epoch.get() {
            self.push_form_text(&shell.window, &view);
        }
    }

    /// Ngày lễ của tab đang mở (tab Cá nhân không có).
    fn holidays(&self, tab: ReminderTab) -> Vec<ObservanceRow> {
        match tab {
            ReminderTab::Personal => Vec::new(),
            ReminderTab::Traditional => self
                .session
                .borrow_mut()
                .observance_rows(Group::Traditional),
            ReminderTab::Modern => self.session.borrow_mut().observance_rows(Group::Modern),
        }
    }

    /// Đặt con trỏ vào ô tiêu đề (menu khay "Thêm nhắc nhở…").
    pub(super) fn focus_reminder_title(&self) {
        if let Some(shell) = &*self.reminder.borrow() {
            shell.window.invoke_focus_title();
        }
    }
}
