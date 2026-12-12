//! Widget Đồng hồ: ảnh mặt dựng bằng `resvg`, kim và chữ số giờ của Slint. Ẩn hoặc bị che hết thì
//! ngừng vẽ (ADR 0004): chỉ còn đồng hồ canh mỗi giây xem đã được thấy lại chưa.

use super::{push_theme, App, Shell};
use crate::{face, theme, win, ClockWindow, Theme};
use chrono::{Local, Timelike};
use lunar_core::clock::{beat, hand_angles, time_text, Face};
use lunar_core::config::Layer;
use lunar_core::pointer::asleep;
use slint::ComponentHandle;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Bao lâu soát một lần xem đồng hồ đã bị che hay hiện lại chưa.
const WATCH: Duration = Duration::from_secs(1);

/// Đồng hồ đang mở cùng các đồng hồ của nó.
pub struct Clock {
    pub shell: Shell<ClockWindow>,
    beat: slint::Timer,
    _watch: slint::Timer,
    asleep: Cell<bool>,
    /// Ảnh mặt đã dựng: (số điểm ảnh, SVG). Chỉ dựng lại khi một trong hai đổi.
    built: RefCell<Option<(u32, String)>>,
    minute: Cell<u32>,
}

impl App {
    pub(super) fn reconcile_clock(self: &Rc<Self>) {
        let wanted = self.session.borrow().is_visible("clock");
        let open = self.clock.borrow().is_some();
        match (wanted, open) {
            (true, false) => match self.open_clock() {
                Ok(clock) => {
                    *self.clock.borrow_mut() = Some(clock);
                    self.refresh_clock();
                }
                Err(e) => eprintln!("không mở được Đồng hồ: {e}"),
            },
            (false, true) => {
                if let Some(clock) = self.clock.borrow_mut().take() {
                    if let Err(e) = clock.shell.window.hide() {
                        eprintln!("không ẩn được Đồng hồ: {e}");
                    }
                }
            }
            _ => {}
        }
    }

    fn open_clock(self: &Rc<Self>) -> Result<Clock, slint::PlatformError> {
        let window = ClockWindow::new()?;
        push_theme(&window.global::<Theme>(), &self.session.borrow());
        let theme = window.global::<Theme>();
        theme.set_scale(self.session.borrow().font_scale("clock") as f32);
        theme.set_zoom(self.session.borrow().zoom("clock") as f32);
        wire_frame!(self, window, "clock");
        window.on_toggle_second_hand({
            let app = Rc::downgrade(self);
            move || {
                let Some(app) = app.upgrade() else { return };
                let on = app
                    .session
                    .borrow()
                    .clock(Local::now().naive_local())
                    .second_hand;
                let result = app.session.borrow_mut().set_second_hand(!on);
                app.finish(result);
            }
        });
        self.push_clock_window_state(&window);
        window.show()?;
        let shell = self.attach("clock", window, |_, _| {});
        let watch = slint::Timer::default();
        watch.start(slint::TimerMode::Repeated, WATCH, {
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    app.watch_clock();
                }
            }
        });
        Ok(Clock {
            shell,
            beat: slint::Timer::default(),
            _watch: watch,
            asleep: Cell::new(false),
            built: RefCell::new(None),
            minute: Cell::new(u32::MAX),
        })
    }

    fn push_clock_window_state(&self, window: &ClockWindow) {
        let session = self.session.borrow();
        window.set_pinned(session.layer("clock") == Layer::Top);
        window.set_locked(session.is_locked("clock"));
    }

    pub(super) fn push_clock_state(&self) {
        if let Some(clock) = &*self.clock.borrow() {
            self.push_clock_window_state(&clock.shell.window);
        }
    }

    /// Dựng lại mặt khi cần và đặt lại nhịp vẽ theo kim giây bật hay tắt.
    pub(super) fn refresh_clock(self: &Rc<Self>) {
        let guard = self.clock.borrow();
        let Some(clock) = guard.as_ref() else { return };
        let now = Local::now().naive_local();
        let view = self.session.borrow().clock(now);
        clock.shell.window.set_second_hand(view.second_hand);
        self.draw_face(clock, view.moon_age);
        clock.minute.set(now.minute());
        self.start_beat(clock, view.second_hand);
        self.draw_hands(clock, view.second_hand);
    }

    fn draw_face(&self, clock: &Clock, moon_age: f64) {
        let session = self.session.borrow();
        let look = session.look();
        let colors = theme::colors(look.theme, &look.accent);
        let svg = match session.clock(Local::now().naive_local()).face {
            Face::Minimal => face::minimal_svg(&colors, moon_age),
        };
        let window = clock.shell.window.window();
        let pixels =
            (300.0 * session.zoom("clock") * f64::from(window.scale_factor())).round() as u32;
        let wanted = (pixels.max(1), svg);
        if clock.built.borrow().as_ref() == Some(&wanted) {
            return;
        }
        match face::render(&wanted.1, wanted.0) {
            Ok(image) => {
                clock.shell.window.set_picture(image);
                *clock.built.borrow_mut() = Some(wanted);
            }
            Err(e) => eprintln!("{e}"),
        }
    }

    fn start_beat(self: &Rc<Self>, clock: &Clock, second_hand: bool) {
        clock.beat.stop();
        let Some(every) = beat(clock.asleep.get(), second_hand) else {
            return;
        };
        let app = Rc::downgrade(self);
        clock
            .beat
            .start(slint::TimerMode::Repeated, every, move || {
                if let Some(app) = app.upgrade() {
                    app.beat_clock();
                }
            });
    }

    fn draw_hands(&self, clock: &Clock, second_hand: bool) {
        let time = Local::now().time();
        let angles = hand_angles(time, second_hand);
        let window = &clock.shell.window;
        window.set_hour(angles.hour);
        window.set_minute(angles.minute);
        window.set_second(angles.second);
        window.set_time(time_text(time).into());
    }

    /// Mỗi nhịp: đặt lại kim; sang phút mới hoặc đổi DPI thì dựng lại mặt.
    fn beat_clock(self: &Rc<Self>) {
        let guard = self.clock.borrow();
        let Some(clock) = guard.as_ref() else { return };
        let second_hand = clock.shell.window.get_second_hand();
        let minute = Local::now().minute();
        if minute != clock.minute.get() {
            drop(guard);
            self.refresh_clock();
            return;
        }
        self.draw_face_if_resized(clock);
        self.draw_hands(clock, second_hand);
    }

    /// Kéo sang màn hình khác mức phóng: số điểm ảnh đổi nên phải dựng lại ảnh mặt.
    fn draw_face_if_resized(&self, clock: &Clock) {
        let session = self.session.borrow();
        let pixels =
            (300.0 * session.zoom("clock") * f64::from(clock.shell.window.window().scale_factor()))
                .round() as u32;
        let changed = clock
            .built
            .borrow()
            .as_ref()
            .is_some_and(|(built, _)| *built != pixels.max(1));
        if changed {
            let age = session.clock(Local::now().naive_local()).moon_age;
            drop(session);
            self.draw_face(clock, age);
        }
    }

    /// Mỗi giây: widget có đang được thấy không. Bị che hết thì dừng vẽ, thấy lại thì chạy tiếp ngay.
    fn watch_clock(self: &Rc<Self>) {
        let (sleeping, second_hand) = {
            let guard = self.clock.borrow();
            let Some(clock) = guard.as_ref() else { return };
            let Some(rect) = win::outer_rect(clock.shell.window.window()) else {
                return;
            };
            let session = self.session.borrow();
            let topmost = session.layer("clock") == Layer::Top;
            let sleeping = asleep(true, topmost, win::foreground_cover(), rect);
            if sleeping == clock.asleep.get() {
                return;
            }
            clock.asleep.set(sleeping);
            (sleeping, clock.shell.window.get_second_hand())
        };
        if sleeping {
            if let Some(clock) = &*self.clock.borrow() {
                clock.beat.stop();
            }
        } else {
            self.refresh_clock();
        }
        let _ = second_hand;
    }
}
