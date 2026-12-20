//! Widget Đồng hồ: ảnh mặt dựng bằng `resvg`, kim và chữ số giờ của Slint. Ẩn hoặc bị che hết thì
//! ngừng vẽ (ADR 0004): chỉ còn đồng hồ canh mỗi giây xem đã được thấy lại chưa.

use super::{color, push_theme, App, Shell};
use crate::{face, win, Choice, ClockWindow, InfoData, Theme};
use chrono::{Local, Timelike};
use lunar_core::clock::{
    beat, hand_angles, info_plate, time_text, wheel_angle, wheel_moves, Face, FACE_CHOICES,
};
use lunar_core::config::Layer;
use lunar_core::fengshui::clock_info;
use lunar_core::pointer::asleep;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Bao lâu soát một lần xem đồng hồ đã bị che hay hiện lại chưa.
const WATCH: Duration = Duration::from_secs(1);
/// Kích thước mặt tròn (điểm ảnh logic ở mức phóng 100%).
const DIAL: f64 = 300.0;

/// Đồng hồ đang mở cùng các đồng hồ của nó.
pub struct Clock {
    pub shell: Shell<ClockWindow>,
    beat: slint::Timer,
    _watch: slint::Timer,
    asleep: Cell<bool>,
    /// Ảnh mặt đã dựng: (số điểm ảnh, SVG). Chỉ dựng lại khi một trong hai đổi.
    built: RefCell<Option<(u32, String)>>,
    /// Ảnh vành Pháp luân đã dựng: (số điểm ảnh, góc nguyên độ, màu).
    wheel: RefCell<Option<(u32, i32, String)>>,
    minute: Cell<u32>,
}

fn info_data(plate: &lunar_core::clock::InfoPlate) -> InfoData {
    InfoData {
        hour: plate.hour.as_str().into(),
        element: plate.element.into(),
        element_tip: plate.element_tip.as_str().into(),
        hexagram: plate.hexagram.into(),
        meaning: plate.meaning.into(),
        hexagram_tip: plate.hexagram_tip.as_str().into(),
        lines: ModelRc::new(VecModel::from(plate.lines.to_vec())),
        moving: i32::from(plate.moving_line),
        footer: plate.footer.as_str().into(),
    }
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
        push_theme(&window.global::<Theme>(), &self.session.borrow(), "clock");
        let theme = window.global::<Theme>();
        theme.set_scale(self.session.borrow().font_scale("clock") as f32);
        theme.set_zoom(self.session.borrow().zoom("clock") as f32);
        wire_frame!(self, window, "clock");
        window.set_faces(ModelRc::new(VecModel::from(
            FACE_CHOICES
                .iter()
                .map(|(id, label)| Choice {
                    id: (*id).into(),
                    label: (*label).into(),
                    tint: slint::Color::default(),
                })
                .collect::<Vec<_>>(),
        )));
        self.wire_clock_settings(&window);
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
            wheel: RefCell::new(None),
            minute: Cell::new(u32::MAX),
        })
    }

    /// Ngăn cài đặt nhanh và menu chuột phải ghi thẳng vào lõi.
    fn wire_clock_settings(self: &Rc<Self>, window: &ClockWindow) {
        window.on_set_face({
            let app = Rc::downgrade(self);
            move |id| {
                if let Some(app) = app.upgrade() {
                    let result = app.session.borrow_mut().set_clock_face(&id);
                    app.finish(result);
                }
            }
        });
        window.on_set_info({
            let app = Rc::downgrade(self);
            move |on| {
                if let Some(app) = app.upgrade() {
                    let result = app.session.borrow_mut().set_show_info(on);
                    app.finish(result);
                }
            }
        });
        window.on_set_second_hand({
            let app = Rc::downgrade(self);
            move |on| {
                if let Some(app) = app.upgrade() {
                    let result = app.session.borrow_mut().set_second_hand(on);
                    app.finish(result);
                }
            }
        });
        window.on_change_opacity({
            let app = Rc::downgrade(self);
            move |by| {
                let Some(app) = app.upgrade() else { return };
                let now = i64::from(app.session.borrow().opacity("clock"));
                let next = (now + i64::from(by)).clamp(10, 100) as u32;
                let result = app.session.borrow_mut().set_opacity("clock", next);
                app.finish(result);
            }
        });
    }

    fn push_clock_window_state(&self, window: &ClockWindow) {
        let session = self.session.borrow();
        window.set_pinned(session.layer("clock") == Layer::Top);
        window.set_locked(session.is_locked("clock"));
        window.set_strength(session.opacity("clock") as i32);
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
        let window = &clock.shell.window;
        window.set_second_hand(view.second_hand);
        window.set_show_info(view.show_info);
        window.set_face(view.face.choice().into());
        if view.show_info {
            window.set_info(info_data(&info_plate(now)));
        }
        self.draw_face(clock, view.face);
        clock.minute.set(now.minute());
        self.start_beat(clock, view.second_hand);
        self.draw_hands(clock, view.second_hand);
    }

    fn pixels(&self, clock: &Clock) -> u32 {
        let zoom = self.session.borrow().zoom("clock");
        let scale = f64::from(clock.shell.window.window().scale_factor());
        ((DIAL * zoom * scale).round() as u32).max(1)
    }

    /// Mặt sẽ vẽ và màu của nó theo theme đang dùng.
    fn styled_face(&self, face_kind: Face) -> (Face, face::Tokens) {
        let session = self.session.borrow();
        let look = session.look();
        face::styled(
            face_kind,
            &session.config().appearance.skin,
            look.theme,
            &look.accent,
        )
    }

    fn draw_face(&self, clock: &Clock, face_kind: Face) {
        let (face_kind, tokens) = self.styled_face(face_kind);
        let now = Local::now().naive_local();
        let (art, tagged) = {
            let session = self.session.borrow();
            let skin = &session.config().appearance.skin;
            let art = face::themed_dial(face_kind, skin, session.look().theme);
            let tagged = art.is_some() && crate::skins::has_time_tag(skin);
            (art, tagged)
        };
        clock.shell.window.set_time_on_tag(tagged);
        let svg =
            art.unwrap_or_else(|| face::face_svg(face_kind, &tokens, &clock_info(now), now.time()));
        let window = &clock.shell.window;
        window.set_hand_ink(color(tokens.ink));
        window.set_hand_second(color(tokens.second));
        window.set_dial_color(color(tokens.dial));
        window.set_has_wheel(face_kind == Face::Dharma);
        let wanted = (self.pixels(clock), svg);
        if clock.built.borrow().as_ref() != Some(&wanted) {
            match face::render(&wanted.1, wanted.0) {
                Ok(image) => {
                    window.set_picture(image);
                    *clock.built.borrow_mut() = Some(wanted);
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        self.draw_wheel(clock, face_kind, &tokens);
    }

    /// Vành Pháp luân: mỗi giây một nấc 3° khi đang quay, đứng yên ở góc 0 khi không.
    fn draw_wheel(&self, clock: &Clock, face_kind: Face, tokens: &face::Tokens) {
        if face_kind != Face::Dharma {
            *clock.wheel.borrow_mut() = None;
            return;
        }
        let second_hand = clock.shell.window.get_second_hand();
        let moving = wheel_moves(second_hand, clock.asleep.get(), win::animations_enabled());
        let angle = wheel_angle(Local::now().timestamp(), moving);
        let key = (
            self.pixels(clock),
            angle as i32,
            format!("{:?}", tokens.rim),
        );
        if clock.wheel.borrow().as_ref() == Some(&key) {
            return;
        }
        match face::render(&face::wheel_svg(tokens, angle), key.0) {
            Ok(image) => {
                clock.shell.window.set_wheel(image);
                *clock.wheel.borrow_mut() = Some(key);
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

    /// Mỗi nhịp: đặt lại kim; sang phút mới thì dựng lại mặt; đổi DPI thì dựng lại ảnh; Pháp luân nhích một nấc.
    fn beat_clock(self: &Rc<Self>) {
        let guard = self.clock.borrow();
        let Some(clock) = guard.as_ref() else { return };
        let second_hand = clock.shell.window.get_second_hand();
        if Local::now().minute() != clock.minute.get() {
            drop(guard);
            self.refresh_clock();
            return;
        }
        let face_kind = self.session.borrow().clock(Local::now().naive_local()).face;
        let resized = clock
            .built
            .borrow()
            .as_ref()
            .is_some_and(|(built, _)| *built != self.pixels(clock));
        if resized {
            drop(guard);
            self.refresh_clock();
            return;
        }
        let (face_kind, tokens) = self.styled_face(face_kind);
        if face_kind == Face::Dharma {
            self.draw_wheel(clock, face_kind, &tokens);
        }
        self.draw_hands(clock, second_hand);
    }

    /// Mỗi giây: widget có đang được thấy không. Bị che hết thì dừng vẽ, thấy lại thì chạy tiếp ngay.
    fn watch_clock(self: &Rc<Self>) {
        let sleeping = {
            let guard = self.clock.borrow();
            let Some(clock) = guard.as_ref() else { return };
            let Some(rect) = win::outer_rect(clock.shell.window.window()) else {
                return;
            };
            let topmost = self.session.borrow().layer("clock") == Layer::Top;
            let sleeping = asleep(true, topmost, win::foreground_cover(), rect);
            if sleeping == clock.asleep.get() {
                return;
            }
            clock.asleep.set(sleeping);
            sleeping
        };
        if sleeping {
            if let Some(clock) = &*self.clock.borrow() {
                clock.beat.stop();
            }
        } else {
            self.refresh_clock();
        }
    }
}
