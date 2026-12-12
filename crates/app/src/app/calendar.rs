//! Cửa sổ Lịch tổng quan: dựng dữ liệu từ lõi, đổ lên giao diện, tải Ngày tốt ở luồng nền.

use super::{push_theme, App, Shell};
use crate::{CalendarHead, CalendarWindow, Day, Theme, YearDay, YearMonth};
use chrono::NaiveDate;
use lunar_core::calendar::{CalendarView, DayCell, Mode};
use lunar_core::good_days::Tier;
use lunar_core::loader::Status;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::rc::Rc;

fn mode_of(index: i32) -> Mode {
    match index {
        0 => Mode::Week,
        2 => Mode::Year,
        _ => Mode::Month,
    }
}

fn mode_index(mode: Mode) -> i32 {
    match mode {
        Mode::Week => 0,
        Mode::Month => 1,
        Mode::Year => 2,
    }
}

fn day(cell: &DayCell) -> Day {
    Day {
        iso: cell.iso.as_str().into(),
        blank: cell.blank,
        weekday: cell.weekday.as_str().into(),
        solar: cell.solar.as_str().into(),
        lunar: cell.lunar.as_str().into(),
        lunar_long: cell.lunar_long.as_str().into(),
        outside: cell.outside,
        selected: cell.selected,
        today: cell.today,
        red: cell.red,
        marked: cell.marked,
        holiday: cell.holiday.as_str().into(),
        bad: cell.bad.as_str().into(),
        rating: cell.rating.as_str().into(),
        tier: match cell.tier {
            Tier::None => 0,
            Tier::Top => 1,
            Tier::Good => 2,
        },
        reminder: cell.reminder,
        label: cell.label.as_str().into(),
    }
}

fn push_view(window: &CalendarWindow, view: &CalendarView) {
    let (good, good_error) = match &view.good {
        Status::Ready => (0, String::new()),
        Status::Loading => (1, String::new()),
        Status::Error(message) => (2, message.clone()),
    };
    let summary = view.summary.as_ref();
    let text = |pick: fn(&lunar_core::calendar::Summary) -> &str| -> slint::SharedString {
        summary.map_or("", pick).into()
    };
    window.set_head(CalendarHead {
        mode: mode_index(view.mode),
        title: view.title.as_str().into(),
        can_back: view.can_back,
        can_forward: view.can_forward,
        good,
        good_error: good_error.as_str().into(),
        has_summary: summary.is_some(),
        headline: text(|s| &s.headline),
        good_line: text(|s| &s.good_line),
        can_chi_line: text(|s| &s.can_chi_line),
        hours_line: text(|s| &s.hours_line),
        summary_red: summary.is_some_and(|s| s.red),
    });
    let days: Vec<Day> = view.cells.iter().map(day).collect();
    window.set_days(ModelRc::new(VecModel::from(days)));
    let months: Vec<YearMonth> = view
        .months
        .iter()
        .map(|m| YearMonth {
            first: m.first.as_str().into(),
            title: m.title.as_str().into(),
            label: m.label.as_str().into(),
            days: ModelRc::new(VecModel::from(
                m.days
                    .iter()
                    .map(|d| YearDay {
                        text: d.text.as_str().into(),
                        blank: d.blank,
                        red: d.red,
                        today: d.today,
                        reminder: d.reminder,
                    })
                    .collect::<Vec<_>>(),
            )),
        })
        .collect();
    window.set_year_months(ModelRc::new(VecModel::from(months)));
}

impl App {
    /// Mở hoặc đóng cửa sổ Lịch tổng quan cho khớp với công tắc.
    pub(super) fn reconcile_calendar(self: &Rc<Self>) {
        let wanted = self.session.borrow().is_visible("calendar");
        let open = self.calendar.borrow().is_some();
        match (wanted, open) {
            (true, false) => match self.open_calendar() {
                Ok(shell) => {
                    *self.calendar.borrow_mut() = Some(shell);
                    self.refresh_calendar();
                }
                Err(e) => eprintln!("không mở được Lịch tổng quan: {e}"),
            },
            (false, true) => {
                if let Some(shell) = self.calendar.borrow_mut().take() {
                    if let Err(e) = shell.window.hide() {
                        eprintln!("không ẩn được Lịch tổng quan: {e}");
                    }
                }
            }
            _ => {}
        }
    }

    fn open_calendar(self: &Rc<Self>) -> Result<Shell<CalendarWindow>, slint::PlatformError> {
        let window = CalendarWindow::new()?;
        push_theme(
            &window.global::<Theme>(),
            &self.session.borrow(),
            "calendar",
        );
        let theme = window.global::<Theme>();
        theme.set_scale(self.session.borrow().font_scale("calendar") as f32);
        theme.set_zoom(self.session.borrow().zoom("calendar") as f32);
        wire_frame!(self, window, "calendar");
        window.on_set_mode({
            let app = Rc::downgrade(self);
            move |index| {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().set_mode(mode_of(index));
                    app.apply(changes);
                }
            }
        });
        window.on_shift({
            let app = Rc::downgrade(self);
            move |by| {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().shift_view(by);
                    app.apply(changes);
                }
            }
        });
        window.on_today({
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    let changes = app.session.borrow_mut().view_today();
                    app.apply(changes);
                }
            }
        });
        window.on_pick({
            let app = Rc::downgrade(self);
            move |iso| {
                let (Some(app), Ok(date)) = (app.upgrade(), iso.parse::<NaiveDate>()) else {
                    return;
                };
                let changes = app.session.borrow_mut().select(date);
                app.apply(changes);
            }
        });
        window.on_open_month({
            let app = Rc::downgrade(self);
            move |iso| {
                let (Some(app), Ok(date)) = (app.upgrade(), iso.parse::<NaiveDate>()) else {
                    return;
                };
                let changes = app.session.borrow_mut().open_month(date);
                app.apply(changes);
            }
        });
        window.on_retry_good({
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    let jobs = app.session.borrow_mut().retry_good();
                    app.start_jobs(jobs);
                    app.refresh_calendar();
                }
            }
        });
        self.push_calendar_window_state(&window);
        window.show()?;
        Ok(self.attach("calendar", window, |w, height| w.set_screen_limit(height)))
    }

    fn push_calendar_window_state(&self, window: &CalendarWindow) {
        let session = self.session.borrow();
        window.set_pinned(session.layer("calendar") == lunar_core::config::Layer::Top);
        window.set_locked(session.is_locked("calendar"));
    }

    pub(super) fn push_calendar_state(&self) {
        if let Some(shell) = &*self.calendar.borrow() {
            self.push_calendar_window_state(&shell.window);
        }
    }

    /// Vẽ lại Lịch tổng quan và xin tải Ngày tốt còn thiếu.
    pub(super) fn refresh_calendar(self: &Rc<Self>) {
        if self.calendar.borrow().is_none() {
            return;
        }
        let view = self.session.borrow_mut().calendar();
        if let Some(shell) = &*self.calendar.borrow() {
            push_view(&shell.window, &view);
        }
    }
}
