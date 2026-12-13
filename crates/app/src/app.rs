//! Nối lõi với cửa sổ: giữ `Session`, tạo hoặc hủy cửa sổ widget theo cài đặt, đổ dữ liệu lên giao diện.

use crate::theme;
use crate::win;
use crate::{
    AlarmLook, AppTray, Art, CalendarWindow, IconSet, IconShape, Marks, Observance, Palette,
    ReminderWindow, Sheet, TearoffWindow, Theme, TrayItem,
};
use chrono::Local;
use lunar_core::config::Theme as ConfigTheme;
use lunar_core::layout::{dragged, dragged_scale, Edge};
use lunar_core::menu_action::{parse_action, Action};
use lunar_core::session::{Changes, Session};
use lunar_core::sheet::SheetView;
use lunar_core::snap::Rect;
use lunar_core::tray_menu::{TrayItem as CoreItem, TrayMenu};
use slint::winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

/// Nối các nút chung của khung (kéo, ghim, ẩn, menu chuột phải) của một cửa sổ widget với lõi.
macro_rules! wire_frame {
    ($app:expr, $window:expr, $key:literal) => {{
        $window.on_drag({
            let (weak, app) = ($window.as_weak(), Rc::downgrade($app));
            move || {
                let (Some(window), Some(app)) = (weak.upgrade(), app.upgrade()) else {
                    return;
                };
                if !app.session.borrow().is_locked($key) {
                    crate::win::drag(window.window());
                }
            }
        });
        $window.on_pin({
            let app = Rc::downgrade($app);
            move || {
                if let Some(app) = app.upgrade() {
                    let result = app.session.borrow_mut().toggle_pin($key);
                    app.finish(result);
                }
            }
        });
        $window.on_hide_widget({
            let app = Rc::downgrade($app);
            move || {
                if let Some(app) = app.upgrade() {
                    app.choose(concat!("ctx:", $key, ":hide"));
                }
            }
        });
        $window.on_resize({
            let (weak, app) = ($window.as_weak(), Rc::downgrade($app));
            move |edge| {
                let (Some(window), Some(app)) = (weak.upgrade(), app.upgrade()) else {
                    return;
                };
                let weak = weak.clone();
                app.start_resize($key, window.window(), edge, move |preview| {
                    let Some(window) = weak.upgrade() else { return };
                    let theme = window.global::<Theme>();
                    if let Some(width) = preview.width {
                        theme.set_user_width(width);
                    }
                    if let Some(height) = preview.height {
                        theme.set_user_height(height);
                    }
                    if let Some(zoom) = preview.zoom {
                        theme.set_zoom(zoom);
                    }
                    crate::win::move_to(window.window(), preview.position.0, preview.position.1);
                });
            }
        });
        $window.on_chosen({
            let app = Rc::downgrade($app);
            move |id| {
                if let Some(app) = app.upgrade() {
                    app.choose(&id);
                }
            }
        });
    }};
}

mod alarm;
mod calendar;
mod clock;
mod extras;
mod jobs;
mod reminders;
mod settings;

/// Cửa sổ đứng yên bao lâu thì coi như kéo xong.
const SETTLE: Duration = Duration::from_millis(300);

/// Bề ngang chuẩn của ba widget lịch ở 100%, kể cả lề trong suốt.
const BASE_WIDTH: f64 = 356.0;
const MIN_HEIGHT: f64 = 200.0;

/// Cỡ đang kéo, đẩy vào cửa sổ trước khi ghi.
pub struct Preview {
    pub position: (i32, i32),
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub zoom: Option<f32>,
}

/// Việc của khung widget đang chờ làm khi vòng lặp rảnh.
#[derive(Default)]
struct Pending {
    moved_at: Cell<Option<Instant>>,
    rescale: Cell<bool>,
    /// Đã đặt vào chỗ lưu lúc mở.
    placed: Cell<bool>,
    applied: RefCell<win::Applied>,
}

/// Khung dùng chung cho mọi widget: giữ cửa sổ, hẹn giờ xử lý kéo xong và đổi DPI.
pub struct Shell<C: ComponentHandle> {
    pub window: C,
    _timer: slint::Timer,
}

pub struct App {
    session: RefCell<Session>,
    sheet: RefCell<Option<Shell<TearoffWindow>>>,
    calendar: RefCell<Option<Shell<CalendarWindow>>>,
    reminder: RefCell<Option<Shell<ReminderWindow>>>,
    clock: RefCell<Option<clock::Clock>>,
    alarm: RefCell<Option<alarm::Alarm>>,
    settings: RefCell<Option<settings::Settings>>,
    /// Lần đổi chữ biểu mẫu mà ô nhập đã nhận.
    reminder_epoch: Cell<u64>,
    /// Hẹn giờ theo con trỏ khi đang kéo cạnh một widget.
    resizing: RefCell<Option<slint::Timer>>,
    fetcher: jobs::Fetcher,
    tray: AppTray,
}

pub(super) fn color(c: theme::Rgba) -> slint::Color {
    slint::Color::from_argb_u8(c[3], c[0], c[1], c[2])
}

fn tray_item(item: &CoreItem) -> TrayItem {
    TrayItem {
        id: item.id.as_str().into(),
        title: item.title.as_str().into(),
        checked: item.checked,
        enabled: item.enabled,
    }
}

fn tray_items(items: &[CoreItem]) -> ModelRc<TrayItem> {
    ModelRc::new(VecModel::from(
        items.iter().map(tray_item).collect::<Vec<_>>(),
    ))
}

/// Khóa của cửa sổ Cài đặt khi đẩy theme.
const SETTINGS_THEME: &str = "settings";
/// Khóa của Cửa sổ báo: theme vẽ từ file có hộp thoại riêng, theme khác giữ Đơn giản.
const ALARM_THEME: &str = "alarm";

/// Đẩy bảng màu, Kích thước và Cỡ chữ của widget `key` (rỗng là cửa sổ không có màu riêng) vào `Theme`.
fn push_theme(theme: &Theme<'_>, session: &Session, key: &str) {
    // Cài đặt luôn theo Đình Làng, sáng hay tối theo theme đang chọn.
    let custom = session.config().widget(key);
    let current = session.config().appearance.skin.as_str();
    let (skin, look) =
        if custom.is_some() || (key == ALARM_THEME && crate::skins::dialog(current).is_some()) {
            (current, session.look())
        } else if key == SETTINGS_THEME {
            let mut look = session.config().look_of("bloc");
            // Trong mờ không dùng cho cửa sổ thường: hiện như sáng.
            look.theme = match session.look().theme {
                ConfigTheme::Dark => ConfigTheme::Dark,
                _ => ConfigTheme::Light,
            };
            ("bloc", look)
        } else {
            ("modern", session.config().simple_look())
        };
    let c = theme::skin_colors(
        skin,
        look.theme,
        &look.accent,
        custom.and_then(|w| w.background.as_deref()),
        custom.and_then(|w| w.text_color.as_deref()),
    );
    if let Some(widget) = custom {
        theme.set_scale(session.font_scale(key) as f32);
        theme.set_zoom(session.zoom(key) as f32);
        theme.set_user_width(widget.user_width.unwrap_or(0) as f32);
        let height = widget.user_height.filter(|_| !widget.auto_height);
        theme.set_user_height(height.unwrap_or(0) as f32);
    }
    let custom_background = custom.is_some_and(|w| w.background.is_some());
    push_art(theme, skin, look.theme, &c, custom_background);
    // Tranh chỉ dựng cho widget dùng tới, để không tốn bộ nhớ vô ích.
    let picture = |wanted: &str, picture| {
        if key == wanted {
            let zoom = session.zoom(key);
            crate::skins::image(skin, look.theme, picture, zoom)
        } else {
            slint::Image::default()
        }
    };
    theme.set_scene(picture("tearoff", crate::skins::Picture::Scene));
    theme.set_hills(picture("calendar", crate::skins::Picture::Hills));
    if let Some(dialog) = crate::skins::dialog(skin).filter(|_| key == ALARM_THEME) {
        let (primary, on_primary, frame) = theme::dialog_paint(skin, look.theme, &c);
        theme.set_alarm(AlarmLook {
            frameless: true,
            plaque: dialog.plaque,
            banner: picture(ALARM_THEME, crate::skins::Picture::AlarmBanner),
            banner_height: dialog.banner_height,
            dial: picture(ALARM_THEME, crate::skins::Picture::AlarmDial),
            dial_width: dialog.dial.0,
            dial_height: dialog.dial.1,
            time_at: dialog.time_at,
            time_size: dialog.time_size,
            primary: color(primary),
            on_primary: color(on_primary),
            frame: color(frame),
        });
    }
    push_icons(theme, skin);
    let marks = theme::skin_marks(skin);
    theme.set_marks(Marks {
        selected: marks.selected.as_str().into(),
        today: marks.today.as_str().into(),
        good: marks.good.as_str().into(),
        bad: marks.bad.as_str().into(),
        reminder: marks.reminder.as_str().into(),
    });
    theme.set_colors(Palette {
        paper: color(c.paper),
        surface: color(c.surface),
        line: color(c.line),
        edge: color(c.edge),
        ink: color(c.ink),
        muted: color(c.muted),
        accent: color(c.accent),
        on_accent: color(c.on_accent),
        gold: color(c.gold),
        red: color(c.red),
        green: color(c.green),
        band: color(c.band),
        ring: color(c.ring),
    });
}

/// Bộ icon riêng của theme; theme khác nhận bộ rỗng, tức là dùng Lucide.
fn push_icons(theme: &Theme<'_>, skin: &str) {
    let shape = |name| {
        let icon = crate::skins::icon(skin, name);
        IconShape {
            line: icon.line.into(),
            solid: icon.solid.into(),
            gold: icon.gold.into(),
        }
    };
    theme.set_icons(IconSet {
        pin: shape("pin"),
        minus: shape("minus"),
        plus: shape("plus"),
        x: shape("x"),
        down: shape("down"),
        right: shape("right"),
        refresh: shape("refresh"),
        bell: shape("bell"),
        bell_off: shape("bell-off"),
        clock: shape("clock"),
        nav_left: shape("nav-left"),
        nav_right: shape("nav-right"),
    });
}

/// Hình dạng và hoa văn của theme; màu nét gáy lấy từ bảng màu đang dùng.
fn push_art(
    theme: &Theme<'_>,
    skin: &str,
    mode: ConfigTheme,
    colors: &theme::Colors,
    custom_background: bool,
) {
    let art = theme::skin_art(skin);
    theme.set_flat(art.flat);
    theme.set_ornaments(art.ornaments);
    theme.set_serif(art.serif.into());
    theme.set_sans(art.sans.into());
    theme.set_display_font(art.display.into());
    theme.set_boost(art.boost);
    let [sm, md, lg] = art.radius;
    theme.set_radius_base_sm(sm);
    theme.set_radius_base_md(md);
    theme.set_radius_base_lg(lg);
    let gold = art.band_gold_in_dark && mode == ConfigTheme::Dark;
    let own = theme::drawn_paint(skin, mode, colors);
    let [mark_detail, mark_best, mark_age] = art.section_marks.map(SharedString::from);
    let [corner_tl, corner_tr, corner_bl, corner_br] = art.corners.map(SharedString::from);
    theme.set_art(Art {
        band: art.band.into(),
        band_ink: color(if skin == "qinglu" {
            own.icon_gold
        } else {
            theme::band_ink(colors, gold, custom_background)
        }),
        header_band: art.header_band,
        watermark: art.watermark.into(),
        watermark_box_w: art.watermark_box[0],
        watermark_box_h: art.watermark_box[1],
        watermark_w: art.watermark_size[0],
        watermark_h: art.watermark_size[1],
        watermark_opacity: art.watermark_opacity,
        grid_opacity: art.grid_opacity,
        halo: art.halo,
        divider: art.divider.into(),
        cloud: art.cloud.into(),
        cloud_width: art.cloud_width,
        cloud_gold: art.cloud_gold,
        nav_left: art.nav_left.into(),
        nav_right: art.nav_right.into(),
        mark_detail,
        mark_best,
        mark_age,
        section_box: art.section_box,
        drawn: art.drawn,
        band_filled: art.band_filled,
        frame: art.frame,
        header_bar: art.header_bar,
        header_top: color(own.header_top),
        header_bottom: color(own.header_bottom),
        header_ink: color(own.header_ink),
        icon_gold: color(own.icon_gold),
        today_fill: color(own.today_fill),
        today_line: color(own.today_line),
        today_text: color(own.today_text),
        ring_selected: art.ring_selected,
        selected_tint: color(own.selected_tint),
        disc: art.disc,
        disc_detail: color(own.discs[0]),
        disc_best: color(own.discs[1]),
        disc_age: color(own.discs[2]),
        disc_ink: color(own.disc_ink),
        disc_round: art.disc_round,
        corner_tl,
        corner_tr,
        corner_bl,
        corner_br,
        today_width: art.today_width,
        turn: art.turn && crate::win::animations_enabled(),
    });
}

fn push_sheet(window: &TearoffWindow, view: &SheetView) {
    window.set_sheet(Sheet {
        title: view.title.as_str().into(),
        weekday: view.weekday.as_str().into(),
        day: view.day.as_str().into(),
        red: view.red,
        more: view.more as i32,
        more_names: view.more_names.as_str().into(),
        lunar: view.lunar_line.as_str().into(),
        can_chi: view.can_chi_line.as_str().into(),
        seal: view
            .seal
            .chars()
            .map(String::from)
            .collect::<Vec<_>>()
            .join("\n")
            .into(),
        quote: view.quote.as_str().into(),
        can_back: view.can_step_back,
        can_forward: view.can_step_forward,
        label: view.label.as_str().into(),
    });
    let items: Vec<Observance> = view
        .observances
        .iter()
        .map(|o| Observance {
            short: o.short.as_str().into(),
            full: o.full.as_str().into(),
            off: o.day_off,
        })
        .collect();
    window.set_observances(ModelRc::new(VecModel::from(items)));
    window.set_open_observance(-1);
}

impl App {
    pub fn new(session: Session) -> Result<Rc<Self>, slint::PlatformError> {
        let app = Rc::new(Self {
            session: RefCell::new(session),
            sheet: RefCell::new(None),
            calendar: RefCell::new(None),
            reminder: RefCell::new(None),
            clock: RefCell::new(None),
            alarm: RefCell::new(None),
            settings: RefCell::new(None),
            reminder_epoch: Cell::new(0),
            resizing: RefCell::new(None),
            fetcher: jobs::Fetcher::default(),
            tray: AppTray::new()?,
        });
        app.tray.on_chosen({
            let weak = Rc::downgrade(&app);
            move |id| {
                if let Some(app) = weak.upgrade() {
                    app.choose(&id);
                }
            }
        });
        app.reconcile();
        app.refresh_tray();
        app.sync_jobs();
        Ok(app)
    }

    /// Mở hoặc đóng cửa sổ để khớp với widget nào đang bật; widget tắt không giữ cửa sổ nào.
    pub fn reconcile(self: &Rc<Self>) {
        self.reconcile_calendar();
        self.reconcile_reminder();
        self.reconcile_clock();
        let wanted = self.session.borrow().is_visible("tearoff");
        let open = self.sheet.borrow().is_some();
        match (wanted, open) {
            (true, false) => match self.open_sheet() {
                Ok(window) => *self.sheet.borrow_mut() = Some(window),
                Err(e) => eprintln!("không mở được Tờ lịch: {e}"),
            },
            (false, true) => {
                if let Some(shell) = self.sheet.borrow_mut().take() {
                    if let Err(e) = shell.window.hide() {
                        eprintln!("không ẩn được Tờ lịch: {e}");
                    }
                }
            }
            _ => {}
        }
    }

    fn open_sheet(self: &Rc<Self>) -> Result<Shell<TearoffWindow>, slint::PlatformError> {
        let window = TearoffWindow::new()?;
        push_theme(&window.global::<Theme>(), &self.session.borrow(), "tearoff");
        push_sheet(&window, &self.session.borrow().sheet());
        wire_frame!(self, window, "tearoff");
        self.wire_extras(&window);
        window.set_extras(extras::extras_of(&self.session.borrow()));
        window.on_step_day({
            let weak = Rc::downgrade(self);
            move |by| {
                if let Some(app) = weak.upgrade() {
                    let changes = app.session.borrow_mut().step_day(i64::from(by));
                    app.apply(changes);
                }
            }
        });
        self.push_state(&window);
        window.show()?;
        Ok(self.attach("tearoff", window, |w, height| w.set_screen_limit(height)))
    }

    /// Cửa sổ của các widget khác đang hiện (để Hít mép vào nhau).
    fn other_rects(&self, key: &str) -> Vec<Rect> {
        let mut rects = Vec::new();
        if key != "tearoff" {
            if let Some(shell) = &*self.sheet.borrow() {
                rects.extend(win::outer_rect(shell.window.window()));
            }
        }
        if key != "reminder" {
            if let Some(shell) = &*self.reminder.borrow() {
                rects.extend(win::outer_rect(shell.window.window()));
            }
        }
        if key != "clock" {
            if let Some(clock) = &*self.clock.borrow() {
                rects.extend(win::outer_rect(clock.shell.window.window()));
            }
        }
        if key != "clock" {
            if let Some(clock) = &*self.clock.borrow() {
                rects.extend(win::outer_rect(clock.shell.window.window()));
            }
        }
        if key != "calendar" {
            if let Some(shell) = &*self.calendar.borrow() {
                rects.extend(win::outer_rect(shell.window.window()));
            }
        }
        rects
    }

    /// Gắn khung chung vào một cửa sổ widget vừa tạo: vị trí đã lưu, Kích thước theo DPI,
    /// kéo bằng thanh tiêu đề, Hít mép khi thả, ghi lại chỗ mới.
    fn attach<C: ComponentHandle + 'static>(
        self: &Rc<Self>,
        key: &'static str,
        window: C,
        limit_height: fn(&C, f32),
    ) -> Shell<C> {
        let pending = Rc::new(Pending::default());
        pending.rescale.set(true);
        window.window().on_winit_window_event({
            let pending = pending.clone();
            move |_, event| {
                match event {
                    WindowEvent::Moved(_) => pending.moved_at.set(Some(Instant::now())),
                    WindowEvent::ScaleFactorChanged { .. } => pending.rescale.set(true),
                    _ => {}
                }
                EventResult::Propagate
            }
        });
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(100), {
            let (weak, app) = (window.as_weak(), Rc::downgrade(self));
            move || {
                let (Some(window), Some(app)) = (weak.upgrade(), app.upgrade()) else {
                    return;
                };
                if !window.window().has_winit_window() {
                    return;
                }
                app.poll_flags(key, window.window(), &mut pending.applied.borrow_mut());
                let settled = pending
                    .moved_at
                    .get()
                    .is_some_and(|at| at.elapsed() >= SETTLE);
                let rescaled = pending.rescale.replace(false);
                // Chỉ đưa về chỗ đã lưu lúc mở. Sang màn hình khác mức phóng khi đang kéo mà đặt lại
                // thì cửa sổ bị giật về màn hình cũ.
                if rescaled && !pending.placed.replace(true) {
                    app.place(key, window.window());
                }
                if settled {
                    pending.moved_at.set(None);
                    app.settle(key, window.window());
                }
                // Màn hình khác có chiều cao khác.
                if rescaled || settled {
                    if let Some(rect) = win::outer_rect(window.window()) {
                        let area = win::work_area_at(&rect);
                        limit_height(
                            &window,
                            (f64::from(area.h) / win::dpi(window.window())) as f32,
                        );
                    }
                }
            }
        });
        Shell {
            window,
            _timer: timer,
        }
    }

    /// Đặt cửa sổ ở chỗ đã lưu (đưa về màn hình nếu chỗ cũ không còn).
    fn place(&self, key: &str, window: &slint::Window) {
        let Some(rect) = win::outer_rect(window) else {
            return;
        };
        let position =
            self.session
                .borrow()
                .restore_position(key, (rect.w, rect.h), &win::work_areas());
        if let Some((x, y)) = position.filter(|p| *p != (rect.x, rect.y)) {
            win::move_to(window, x, y);
        }
    }

    /// Kéo xong: Hít mép, ghi chỗ mới.
    fn settle(&self, key: &str, window: &slint::Window) {
        let Some(rect) = win::outer_rect(window) else {
            return;
        };
        let others = self.other_rects(key);
        let result = self.session.borrow_mut().finish_move(
            key,
            rect,
            &others,
            &win::work_areas(),
            win::dpi(window),
        );
        match result {
            Ok((x, y)) if (x, y) != (rect.x, rect.y) => win::move_to(window, x, y),
            Ok(_) => {}
            Err(e) => eprintln!("{e}"),
        }
    }

    /// Kéo cạnh hay góc: theo con trỏ tới khi nhả chuột rồi ghi cỡ mới. Đồng hồ chỉ đổi tỷ lệ.
    fn start_resize(
        self: &Rc<Self>,
        key: &'static str,
        window: &slint::Window,
        edge: i32,
        preview: impl Fn(Preview) + 'static,
    ) {
        let Some(start) = win::outer_rect(window) else {
            return;
        };
        let session = self.session.borrow();
        if session.is_locked(key) {
            return;
        }
        let zoom = session.zoom(key);
        let scale = (zoom * 100.0).round() as u32;
        drop(session);
        let edge = Edge::from_bits(edge);
        let dpi = win::dpi(window);
        // Pixel vật lý trên một đơn vị cỡ ở 100%.
        let unit = dpi * zoom;
        let physical = move |logical: f64| (logical * unit).round() as i32;
        let area = win::work_area_at(&start);
        let min = (physical(BASE_WIDTH), physical(MIN_HEIGHT));
        let max = (physical(2.0 * BASE_WIDTH), area.h);
        let pressed = win::cursor();
        let last = Cell::new((0, 0));
        let app = Rc::downgrade(self);
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(16),
            move || {
                let Some(app) = app.upgrade() else { return };
                let down = win::mouse_down();
                let cursor = if down { win::cursor() } else { (0, 0) };
                let delta = if down {
                    (cursor.0 - pressed.0, cursor.1 - pressed.1)
                } else {
                    last.get()
                };
                last.set(delta);
                let logical = |px: i32| (f64::from(px) / unit).round() as u32;
                let (rect, new_scale) = if key == "clock" {
                    let new = dragged_scale(scale, start.w, edge, delta);
                    let side =
                        |from: i32| (f64::from(from) * f64::from(new) / f64::from(scale)) as i32;
                    let (w, h) = (side(start.w), side(start.h));
                    let rect = Rect {
                        x: if edge.left {
                            start.x + start.w - w
                        } else {
                            start.x
                        },
                        y: if edge.top {
                            start.y + start.h - h
                        } else {
                            start.y
                        },
                        w,
                        h,
                    };
                    (rect, Some(new))
                } else {
                    (dragged(start, edge, delta, min, max), None)
                };
                let width = (new_scale.is_none() && edge.horizontal()).then(|| logical(rect.w));
                let height = (new_scale.is_none() && edge.vertical()).then(|| logical(rect.h));
                if down {
                    preview(Preview {
                        position: (rect.x, rect.y),
                        width: width.map(|v| v as f32),
                        height: height.map(|v| v as f32),
                        zoom: new_scale.map(|v| v as f32 / 100.0),
                    });
                    return;
                }
                if let Some(timer) = &*app.resizing.borrow() {
                    timer.stop();
                }
                // Bấm vào cạnh rồi nhả, không kéo: không đổi gì.
                if delta == (0, 0) {
                    return;
                }
                let result = app.session.borrow_mut().finish_resize(
                    key,
                    (rect.x, rect.y),
                    width,
                    height,
                    new_scale,
                );
                app.finish(result);
            },
        );
        *self.resizing.borrow_mut() = Some(timer);
    }

    /// Trạng thái ghim và khóa hiện trên nút và menu chuột phải.
    fn push_state(&self, window: &TearoffWindow) {
        let session = self.session.borrow();
        window.set_pinned(session.layer("tearoff") == lunar_core::config::Layer::Top);
        window.set_locked(session.is_locked("tearoff"));
    }

    /// Hỏi lõi cờ cửa sổ mong muốn (chuột, phím Alt, cài đặt) rồi đặt ở MỘT chỗ.
    fn poll_flags(&self, key: &str, window: &slint::Window, applied: &mut win::Applied) {
        let Some(rect) = win::outer_rect(window) else {
            return;
        };
        let wanted = self
            .session
            .borrow()
            .flags(key, win::alt_down(), win::cursor(), rect);
        if let Some((_, flags)) = wanted {
            win::apply_flags(window, &flags, applied);
        }
    }

    fn finish(self: &Rc<Self>, result: Result<Changes, String>) {
        match result {
            Ok(changes) => self.apply(changes),
            Err(e) => eprintln!("{e}"),
        }
    }

    /// Hàm duy nhất đổ lại giao diện sau mỗi thay đổi của lõi.
    pub fn apply(self: &Rc<Self>, changes: Changes) {
        if changes.widgets {
            self.reconcile();
        }
        if changes.flags {
            if let Some(shell) = &*self.sheet.borrow() {
                self.push_state(&shell.window);
            }
            self.push_calendar_state();
            self.push_reminder_state();
            self.push_clock_state();
        }
        if changes.look {
            self.restyle();
        }
        if changes.clock || changes.look {
            self.refresh_clock();
        }
        if changes.reminders || changes.selection {
            self.refresh_reminders();
        }
        if changes.alarm {
            self.refresh_alarm();
        }
        if changes.selection || changes.sheet {
            self.refresh_extras();
        }
        if changes.selection || changes.calendar {
            self.refresh_calendar();
        }
        self.sync_jobs();
        if changes.selection {
            if let Some(shell) = &*self.sheet.borrow() {
                push_sheet(&shell.window, &self.session.borrow().sheet());
            }
        }
        if changes.tray || changes.today {
            self.refresh_tray();
        }
        self.refresh_settings();
    }

    /// Đẩy lại theme, Kích thước và Cỡ chữ vào mọi cửa sổ đang mở (sau khi đổi màu hay mức phóng).
    fn restyle(&self) {
        let session = self.session.borrow();
        if let Some(shell) = &*self.sheet.borrow() {
            push_theme(&shell.window.global::<Theme>(), &session, "tearoff");
        }
        if let Some(shell) = &*self.calendar.borrow() {
            push_theme(&shell.window.global::<Theme>(), &session, "calendar");
        }
        if let Some(shell) = &*self.reminder.borrow() {
            push_theme(&shell.window.global::<Theme>(), &session, "reminder");
        }
        if let Some(clock) = &*self.clock.borrow() {
            push_theme(&clock.shell.window.global::<Theme>(), &session, "clock");
        }
        if let Some(settings) = &*self.settings.borrow() {
            push_theme(&settings.window.global::<Theme>(), &session, SETTINGS_THEME);
        }
    }

    pub fn tick(self: &Rc<Self>) {
        let changes = self.session.borrow_mut().tick(Local::now().naive_local());
        self.apply(changes);
        self.check_alarms();
    }

    /// Hiện lại mọi widget (bản chạy thứ hai nhắn tới, hoặc mục "Hiện tất cả").
    pub fn show_all(self: &Rc<Self>) {
        let result = self.session.borrow_mut().set_all_visible(true);
        match result {
            Ok(changes) => self.apply(changes),
            Err(e) => eprintln!("{e}"),
        }
    }

    fn refresh_tray(&self) {
        let enabled = win::autostart_enabled(win::AUTOSTART_VALUE);
        let menu: TrayMenu = self.session.borrow().tray(enabled);
        let tray = &self.tray;
        tray.set_tip(menu.tooltip.as_str().into());
        tray.set_next(tray_item(&menu.next));
        tray.set_today_title(menu.today_title.as_str().into());
        tray.set_today_enabled(menu.today_enabled);
        tray.set_today(tray_items(&menu.today));
        tray.set_new_reminder(tray_item(&menu.new_reminder));
        tray.set_widgets(tray_items(&menu.widgets));
        tray.set_skins(tray_items(&menu.skins));
        tray.set_dark(tray_item(&menu.dark));
        tray.set_show_all(tray_item(&menu.show_all));
        tray.set_hide_all(tray_item(&menu.hide_all));
        tray.set_click_through(tray_item(&menu.click_through));
        tray.set_autostart(tray_item(&menu.autostart));
        tray.set_settings(tray_item(&menu.settings));
        tray.set_about(tray_item(&menu.about));
        tray.set_donate(tray_item(&menu.donate));
        tray.set_quit(tray_item(&menu.quit));
    }

    /// Một mục menu khay được chọn.
    pub fn choose(self: &Rc<Self>, id: &str) {
        let Some(action) = parse_action(id) else {
            return;
        };
        let result = match action {
            Action::ToggleVisible(key) => {
                let visible = !self.session.borrow().is_visible(key);
                self.session.borrow_mut().set_visible(key, visible)
            }
            Action::ShowAll => self.session.borrow_mut().set_all_visible(true),
            Action::HideAll => self.session.borrow_mut().set_all_visible(false),
            Action::ToggleClickThrough => self.session.borrow_mut().toggle_click_through(),
            Action::ToggleAutostart => {
                let now = win::autostart_enabled(win::AUTOSTART_VALUE);
                if let Err(e) = win::set_autostart(win::AUTOSTART_VALUE, !now) {
                    eprintln!("{e}");
                }
                self.refresh_tray();
                return;
            }
            Action::Quit => {
                let _ = slint::quit_event_loop();
                return;
            }
            // Các cửa sổ này chưa có: nối ở các ticket nhắc nhở, Cài đặt, Giới thiệu.
            Action::Hide(key) => self.session.borrow_mut().set_visible(key, false),
            Action::ToggleLock(key) => self.session.borrow_mut().toggle_lock(key),
            Action::NewAppointment => {
                let result = self.session.borrow_mut().new_reminder();
                self.finish(result);
                self.focus_reminder_title();
                return;
            }
            Action::OpenAgenda => self.session.borrow_mut().set_visible("reminder", true),
            Action::Settings(focus) => {
                self.open_settings(focus);
                return;
            }
            Action::Skin(id) => self.session.borrow_mut().set_skin(id),
            Action::ToggleDark => self.session.borrow_mut().toggle_dark(),
        };
        match result {
            Ok(changes) => self.apply(changes),
            Err(e) => eprintln!("{e}"),
        }
    }
}
