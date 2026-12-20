//! Nối lõi với cửa sổ: giữ `Session`, tạo hoặc hủy cửa sổ widget theo cài đặt, đổ dữ liệu lên giao diện.

use crate::theme;
use crate::win;
use crate::{
    AppTray, CalendarWindow, Observance, ReminderWindow, Sheet, TearoffWindow, Theme, TrayItem,
};
use chrono::Local;
use lunar_core::layout::{dragged, dragged_scale, scaled_about, Edge};
use lunar_core::menu_action::{parse_action, Action};
use lunar_core::session::{Changes, Session};
use lunar_core::sheet::SheetView;
use lunar_core::snap::Rect;
use lunar_core::tray_menu::{TrayItem as CoreItem, TrayMenu};
use paint::push_theme;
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
                    app.choose_later(concat!("ctx:", $key, ":hide").into());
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
                    app.choose_later(id);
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
mod paint;
mod reminders;
mod settings;
mod tasks;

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
    task_widget: RefCell<Option<Shell<crate::TaskWidgetWindow>>>,
    task_manager: RefCell<Option<crate::TasksWindow>>,
    /// Việc đã đổ vào ô nhập của cửa sổ quản lý (rỗng là việc mới); `None` thì phải đổ lại.
    task_form_for: RefCell<Option<String>>,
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
            task_widget: RefCell::new(None),
            task_manager: RefCell::new(None),
            task_form_for: RefCell::new(None),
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
        self.reconcile_tasks();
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
                    (scaled_about(start, edge, scale, new), Some(new))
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
            self.push_tasks_state();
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
        if changes.tasks {
            self.refresh_tasks();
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
        if let Some(shell) = &*self.task_widget.borrow() {
            push_theme(&shell.window.global::<Theme>(), &session, "tasks");
        }
        if let Some(window) = &*self.task_manager.borrow() {
            push_theme(&window.global::<Theme>(), &session, "tasks");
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
        tray.set_manage_tasks(tray_item(&menu.manage_tasks));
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

    /// Như `choose`, cho lệnh đến từ cửa sổ widget: chạy ở lượt sau của vòng lặp. Lúc gọi từ menu
    /// chuột phải, Slint còn đang giữ menu đó; hủy cửa sổ ngay lúc ấy làm app sập (RefCell đang mượn).
    fn choose_later(self: &Rc<Self>, id: SharedString) {
        let app = Rc::downgrade(self);
        slint::Timer::single_shot(Duration::ZERO, move || {
            if let Some(app) = app.upgrade() {
                app.choose(&id);
            }
        });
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
                    self.report_autostart(&e);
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
            Action::OpenTasks => {
                self.open_tasks();
                return;
            }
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
