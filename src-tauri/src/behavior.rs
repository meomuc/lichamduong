//! Áp cấu hình lên cửa sổ widget và lưu lại vị trí, kích thước.
//!
//! Không giữ khóa nào trong lúc gọi hàm cửa sổ: các hàm đó có thể phải chờ luồng
//! chính, còn luồng chính có thể đang chờ khóa.

use crate::commands::{lock, DetailService};
use crate::config::{Config, ConfigStore, Layer, Widget, WIDGET_KEYS};
use crate::xemngay::age;
use crate::{tray, win32, windows};
pub use lunar_core::layout::{
    fitted_height, key_of, label, layer_flags, lifted_top, starting_size, step, stored_size, Step,
};
use lunar_core::snap::{self, Rect};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

/// Viền trong suốt quanh thẻ widget (`p-2`), tính theo pixel logic.
const GUTTER: f64 = 8.0;
/// Chiều cao tối thiểu (pixel CSS) khi bám theo nội dung.
const MAX_WIDTH: f64 = 2000.0;
/// Cửa sổ đứng yên bao lâu thì coi như kéo xong.
const SETTLE: Duration = Duration::from_millis(300);

pub type Store = Mutex<ConfigStore>;

/// Giá trị đã áp lên từng cửa sổ, để chỉ đổi phần khác.
#[derive(Default)]
pub struct Applied(Mutex<HashMap<&'static str, Widget>>);

/// Chiều cao nội dung (pixel CSS) mỗi widget báo về gần nhất.
#[derive(Default)]
pub struct Fitted(Mutex<HashMap<&'static str, f64>>);

/// Mép trên mà người dùng đặt, của widget đang tạm dời lên cho đủ chỗ.
#[derive(Default)]
pub struct Lifted(Mutex<HashMap<&'static str, i32>>);

/// Cửa sổ vừa di chuyển hoặc đổi cỡ, chờ đứng yên để lưu.
#[derive(Default)]
pub struct Tracker(Mutex<HashMap<&'static str, Dirty>>);

#[derive(Clone, Copy)]
struct Dirty {
    since: Instant,
    dragged: bool,
}

pub fn window(app: &AppHandle, key: &str) -> Option<WebviewWindow> {
    app.get_webview_window(&label(key))
}

pub fn current(app: &AppHandle) -> Config {
    lock(&app.state::<Store>()).current().clone()
}

fn report(what: &str, result: tauri::Result<()>) {
    if let Err(e) = result {
        eprintln!("{what}: {e}");
    }
}

fn apply_layer(window: &WebviewWindow, layer: Layer) -> tauri::Result<()> {
    let flags = layer_flags(layer);
    window.set_always_on_top(flags.top)?;
    let target = window.clone();
    window.run_on_main_thread(move || {
        let result = target.hwnd().map_err(|e| e.to_string()).and_then(|hwnd| {
            let hwnd = hwnd.0 as isize;
            win32::set_desktop_owner(hwnd, flags.desktop_owner)?;
            if flags.bottom {
                win32::send_to_bottom(hwnd);
            }
            Ok(())
        });
        if let Err(e) = result {
            eprintln!("không đổi được lớp {}: {e}", target.label());
        }
    })
}

/// Widget gắn desktop vừa được dùng xong thì trả về dưới các cửa sổ khác.
pub fn lost_focus(app: &AppHandle, key: &str) {
    let bottom = current(app)
        .widget(key)
        .is_some_and(|w| layer_flags(w.layer).bottom);
    if !bottom {
        return;
    }
    if let Some(hwnd) = window(app, key).and_then(|w| w.hwnd().ok()) {
        win32::send_to_bottom(hwnd.0 as isize);
    }
}

fn screens(window: &WebviewWindow) -> Vec<Rect> {
    let primary = window.primary_monitor().ok().flatten();
    let mut monitors = window.available_monitors().unwrap_or_default();
    // Màn hình chính đứng đầu để widget lạc được đưa về đó.
    monitors.sort_by_key(|m| {
        primary
            .as_ref()
            .is_none_or(|p| p.position() != m.position())
    });
    monitors
        .iter()
        .map(|m| {
            let area = m.work_area();
            Rect {
                x: area.position.x,
                y: area.position.y,
                w: area.size.width as i32,
                h: area.size.height as i32,
            }
        })
        .collect()
}

/// Đồng hồ khai `resizable: false` nên không bao giờ cho kéo mép.
fn has_resizable_frame(window: &WebviewWindow) -> bool {
    window
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == window.label())
        .is_none_or(|w| w.resizable)
}

/// Cỡ tối thiểu khai trong `tauri.conf.json` (ở scale 100%).
fn minimum_size(window: &WebviewWindow) -> (f64, f64) {
    let label = window.label();
    window
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == label)
        .and_then(|w| w.min_width.zip(w.min_height))
        .unwrap_or((0.0, 0.0))
}

/// Khoảng cao còn lại (pixel logic) từ mép trên cửa sổ tới đáy vùng làm việc.
fn room_below(window: &WebviewWindow, zoom: f64) -> tauri::Result<f64> {
    let Some(monitor) = window.current_monitor()? else {
        return Ok(f64::MAX);
    };
    let area = monitor.work_area();
    let bottom = area.position.y + area.size.height as i32;
    let pixels = bottom - window.outer_position()?.y;
    // Lề trong suốt được phép tràn ra ngoài vùng làm việc.
    Ok(f64::from(pixels) / window.scale_factor()? + GUTTER * zoom)
}

/// Widget không cuộn được (đồng hồ) thì dời lên khi thiếu chỗ, và trở về khi co lại.
fn lift(window: &WebviewWindow, zoom: f64, css: f64) -> tauri::Result<()> {
    let (Some(key), Some(monitor)) = (key_of(window.label()), window.current_monitor()?) else {
        return Ok(());
    };
    if has_resizable_frame(window) || !css.is_finite() || css <= 0.0 {
        return Ok(());
    }
    let dpi = window.scale_factor()?;
    let position = window.outer_position()?;
    let area = monitor.work_area();
    let state = window.app_handle().state::<Lifted>();
    let home = lock(&state.0).get(key).copied().unwrap_or(position.y);
    let top = lifted_top(
        home,
        (css * zoom * dpi).ceil() as i32,
        (GUTTER * zoom * dpi).round() as i32,
        area.position.y,
        area.position.y + area.size.height as i32,
    );
    if top == home {
        lock(&state.0).remove(key);
    } else {
        lock(&state.0).insert(key, home);
    }
    if top != position.y {
        window.set_position(PhysicalPosition::new(position.x, top))?;
    }
    Ok(())
}

/// Khóa chiều cao theo nội dung; bề ngang vẫn kéo được.
fn fit_window(window: &WebviewWindow, zoom: f64, width: f64, css: f64) -> tauri::Result<()> {
    lift(window, zoom, css)?;
    let Some(height) = fitted_height(css, zoom, room_below(window, zoom)?) else {
        return Ok(());
    };
    let (min_width, _) = minimum_size(window);
    // Bỏ giới hạn cũ trước, nếu không nó chặn cỡ mới.
    window.set_min_size(None::<LogicalSize<f64>>)?;
    window.set_max_size(None::<LogicalSize<f64>>)?;
    window.set_size(LogicalSize::new(width, height))?;
    window.set_min_size(Some(LogicalSize::new(min_width * zoom, height)))?;
    window.set_max_size(Some(LogicalSize::new(MAX_WIDTH * zoom, height)))
}

fn apply_size(window: &WebviewWindow, widget: &Widget, content: Option<f64>) -> tauri::Result<()> {
    let zoom = f64::from(widget.scale) / 100.0;
    let (min_width, min_height) = minimum_size(window);
    let resizable = has_resizable_frame(window);
    // Đặt cỡ từ code không bị giới hạn tối thiểu chặn, nên tự chặn.
    let width = starting_size(widget.width, min_width, resizable) * zoom;
    window.set_zoom(zoom)?;
    if let Some(css) = content.filter(|_| widget.auto_height) {
        return fit_window(window, zoom, width, css);
    }
    window.set_max_size(None::<LogicalSize<f64>>)?;
    window.set_min_size(Some(LogicalSize::new(min_width * zoom, min_height * zoom)))?;
    window.set_size(LogicalSize::new(
        width,
        starting_size(widget.height, min_height, resizable) * zoom,
    ))
}

fn content_height(app: &AppHandle, key: &str) -> Option<f64> {
    lock(&app.state::<Fitted>().0).get(key).copied()
}

/// Chỉnh chiều cao theo nội dung, giữ nguyên bề ngang đang có.
fn refit(window: &WebviewWindow, widget: &Widget, css: f64) -> tauri::Result<()> {
    let zoom = f64::from(widget.scale) / 100.0;
    let width = f64::from(window.inner_size()?.width) / window.scale_factor()?;
    fit_window(window, zoom, width, css)
}

/// Chỉ đổi cỡ khi lệch thật, để sự kiện `Resized` do chính nó không lặp mãi.
fn refit_if_off(window: &WebviewWindow, widget: &Widget, css: f64) -> tauri::Result<()> {
    let zoom = f64::from(widget.scale) / 100.0;
    let Some(wanted) = fitted_height(css, zoom, room_below(window, zoom)?) else {
        return Ok(());
    };
    let current = f64::from(window.inner_size()?.height);
    if (current - wanted * window.scale_factor()?).abs() <= 1.5 {
        return Ok(());
    }
    refit(window, widget, css)
}

/// Giao diện báo nội dung cao `css` pixel.
pub fn fit(app: &AppHandle, key: &'static str, css: f64) -> Result<(), String> {
    if !css.is_finite() || css <= 0.0 {
        return Err("Chiều cao không hợp lệ".into());
    }
    lock(&app.state::<Fitted>().0).insert(key, css);
    let config = current(app);
    match (window(app, key), config.widget(key)) {
        (Some(window), Some(widget)) if widget.auto_height => {
            refit(&window, widget, css).map_err(|e| e.to_string())
        }
        _ => Ok(()),
    }
}

fn apply_position(window: &WebviewWindow, widget: &Widget) -> tauri::Result<()> {
    let zoom = f64::from(widget.scale) / 100.0;
    let dpi = window.scale_factor()?;
    let wanted = Rect {
        x: widget.x,
        y: widget.y,
        w: (f64::from(widget.width) * zoom * dpi) as i32,
        h: (f64::from(widget.height) * zoom * dpi) as i32,
    };
    // Màn hình phụ đã rút thì đưa widget về màn hình chính.
    let (x, y) = snap::keep_on_screen(wanted, &screens(window)).unwrap_or((widget.x, widget.y));
    window.set_position(PhysicalPosition::new(x, y))
}

fn apply_widget(window: &WebviewWindow, old: Option<&Widget>, new: &Widget, content: Option<f64>) {
    let changed = |differs: fn(&Widget, &Widget) -> bool| old.is_none_or(|old| differs(old, new));
    if changed(|a, b| (a.x, a.y) != (b.x, b.y)) {
        if let Some(key) = key_of(window.label()) {
            lock(&window.app_handle().state::<Lifted>().0).remove(key);
        }
        report("đặt vị trí", apply_position(window, new));
    }
    let resized = changed(|a, b| {
        (a.width, a.height, a.scale, a.auto_height) != (b.width, b.height, b.scale, b.auto_height)
    });
    // Đổi chỗ thì khoảng còn lại tới đáy màn hình cũng đổi.
    if resized || (new.auto_height && changed(|a, b| (a.x, a.y) != (b.x, b.y))) {
        report("đặt kích thước", apply_size(window, new, content));
    }
    if changed(|a, b| a.locked != b.locked) {
        let resizable = !new.locked && has_resizable_frame(window);
        report("khóa vị trí", window.set_resizable(resizable));
    }
    // Cửa sổ chỉ tồn tại khi widget đang bật: mới tạo thì cho hiện.
    if old.is_none() {
        report("hiện", window.unminimize().and_then(|()| window.show()));
    }
    if changed(|a, b| a.layer != b.layer) {
        report("đổi lớp cửa sổ", apply_layer(window, new.layer));
    }
}

/// Chỉ một luồng được tạo cửa sổ tại một thời điểm.
#[derive(Default)]
pub struct Creating(Mutex<()>);

/// Việc chờ widget Nhắc nhở vừa được tạo.
#[derive(Default)]
pub struct Pending {
    /// Mở form thêm nhắc nhở khi trang tải xong.
    pub new_reminder: AtomicBool,
    /// Đưa cửa sổ lên trước.
    pub focus_reminder: AtomicBool,
}

/// Đang thoát thì cửa sổ bị hủy là chuyện bình thường, không tạo lại.
static EXITING: AtomicBool = AtomicBool::new(false);

pub fn exiting() {
    EXITING.store(true, Ordering::SeqCst);
}

/// Quên trạng thái đã áp lên một cửa sổ không còn nữa.
fn forget(app: &AppHandle, key: &str) {
    lock(&app.state::<Applied>().0).remove(key);
    lock(&app.state::<Fitted>().0).remove(key);
    lock(&app.state::<Lifted>().0).remove(key);
    lock(&app.state::<Tracker>().0).remove(key);
}

pub fn apply(app: &AppHandle, config: &Config) {
    let mut missing = false;
    for key in WIDGET_KEYS {
        let Some(new) = config.widget(key) else {
            continue;
        };
        let window = window(app, key);
        match (step(new.visible, window.is_some()), window) {
            (Step::Apply, Some(window)) => {
                let old = lock(&app.state::<Applied>().0).insert(key, new.clone());
                apply_widget(&window, old.as_ref(), new, content_height(app, key));
            }
            (Step::Destroy, Some(window)) => {
                forget(app, key);
                report("đóng widget", window.destroy());
            }
            (Step::Create, _) => missing = true,
            _ => {}
        }
    }
    if missing {
        create_missing(app);
    }
}

/// Tạo cửa sổ ngay trong lệnh hoặc sự kiện làm treo vòng lặp sự kiện trên Windows,
/// nên tạo ở luồng riêng.
fn create_missing(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let creating = app.state::<Creating>();
        let _one_at_a_time = lock(&creating.0);
        let mut created = false;
        for key in WIDGET_KEYS {
            let wanted = current(&app).widget(key).is_some_and(|w| w.visible);
            if !wanted || window(&app, key).is_some() {
                continue;
            }
            forget(&app, key);
            match windows::create(&app, &label(key)) {
                Ok(()) => created = true,
                Err(e) => eprintln!("không tạo được widget {key}: {e}"),
            }
        }
        // Chỉ áp khi vừa tạo được, để lỗi tạo cửa sổ không lặp mãi.
        if !created {
            return;
        }
        apply(&app, &current(&app));
        if app
            .state::<Pending>()
            .focus_reminder
            .swap(false, Ordering::SeqCst)
        {
            if let Some(window) = window(&app, "reminder") {
                report("đưa Nhắc nhở lên trước", window.set_focus());
            }
        }
    });
}

/// Cửa sổ vừa bị hủy. Bật lại thật nhanh có thể gặp cửa sổ đang chết: tạo lại.
pub fn destroyed(app: &AppHandle, key: &str) {
    if EXITING.load(Ordering::SeqCst) {
        return;
    }
    forget(app, key);
    if current(app).widget(key).is_some_and(|w| w.visible) {
        create_missing(app);
    }
}

/// Áp cấu hình mới rồi báo cho khay và giao diện.
fn publish(app: &AppHandle, config: &Config) {
    apply(app, config);
    tray::refresh(app);
    if let Err(e) = app.emit("config-changed", config) {
        eprintln!("config-changed: {e}");
    }
}

/// Đường đổi cấu hình duy nhất: ghi file, áp lên cửa sổ, phát sự kiện.
pub fn change(app: &AppHandle, patch: Value) -> Result<Config, String> {
    let before = current(app).general.birth_date;
    let (result, config) = {
        let state = app.state::<Store>();
        let mut store = lock(&state);
        let result = store.update(patch);
        (result, store.current().clone())
    };
    forget_old_age_cache(app, before, &config);
    // File hỏng thì thay đổi vẫn áp trong phiên này (xem `ConfigStore::update`).
    publish(app, &config);
    result
}

/// Đổi hoặc bỏ ngày sinh thì bản tra cứu theo tuổi đã lưu không còn dùng.
fn forget_old_age_cache(app: &AppHandle, before: Option<String>, config: &Config) {
    if before != config.general.birth_date {
        if let Some(service) = app.try_state::<DetailService>() {
            age::forget(&service.cache_dir);
        }
    }
}

pub fn reload(app: &AppHandle) -> Result<Config, String> {
    let before = current(app).general.birth_date;
    let config = lock(&app.state::<Store>()).reload()?;
    forget_old_age_cache(app, before, &config);
    // Áp lại toàn bộ: cửa sổ có thể đã lệch (ví dụ explorer.exe khởi động lại).
    lock(&app.state::<Applied>().0).clear();
    publish(app, &config);
    Ok(config)
}

pub fn change_widget(app: &AppHandle, key: &str, patch: Value) {
    if let Err(e) = change(app, json!({ "widgets": { key: patch } })) {
        eprintln!("không đổi được cấu hình {key}: {e}");
    }
}

/// Hiện mọi widget và đưa lên trước.
pub fn show_all(app: &AppHandle) {
    let visible: serde_json::Map<String, Value> = WIDGET_KEYS
        .iter()
        .map(|key| (key.to_string(), json!({ "visible": true })))
        .collect();
    if let Err(e) = change(app, json!({ "widgets": visible })) {
        eprintln!("không lưu được trạng thái hiện: {e}");
    }
    // Widget không có nút trên taskbar nên phải tự khôi phục nếu bị thu nhỏ.
    for window in WIDGET_KEYS.iter().filter_map(|key| window(app, key)) {
        let result = window
            .unminimize()
            .and_then(|()| window.show())
            .and_then(|()| window.set_focus());
        report("hiện widget", result);
    }
}

pub fn moved(app: &AppHandle, label: &str, is_move: bool) {
    let Some(key) = key_of(label) else {
        return;
    };
    let dragged = is_move && win32::primary_button_down();
    let state = app.state::<Tracker>();
    let mut tracker = lock(&state.0);
    let dirty = tracker.entry(key).or_insert(Dirty {
        since: Instant::now(),
        dragged: false,
    });
    dirty.since = Instant::now();
    dirty.dragged |= dragged;
}

/// Gọi định kỳ: lưu các cửa sổ đã đứng yên.
pub fn settle(app: &AppHandle) {
    if win32::primary_button_down() {
        return;
    }
    let ready: Vec<(&'static str, Dirty)> = {
        let tracker = app.state::<Tracker>();
        let mut tracker = lock(&tracker.0);
        let ready: Vec<_> = tracker
            .iter()
            .filter(|(_, d)| d.since.elapsed() >= SETTLE)
            .map(|(k, d)| (*k, *d))
            .collect();
        for (key, _) in &ready {
            tracker.remove(key);
        }
        ready
    };
    if ready.is_empty() {
        return;
    }
    // Lưu trên luồng chính để không xen với thay đổi đến từ giao diện hay menu.
    let handle = app.clone();
    let saved = app.run_on_main_thread(move || {
        for (key, dirty) in ready {
            if let Err(e) = save_geometry(&handle, key, dirty.dragged) {
                eprintln!("không lưu được vị trí {key}: {e}");
            }
        }
    });
    if let Err(e) = saved {
        eprintln!("không lưu được vị trí cửa sổ: {e}");
    }
}

/// Khung của thẻ nhìn thấy (bỏ viền trong suốt), theo pixel vật lý.
fn card(window: &WebviewWindow, scale: u32) -> tauri::Result<(Rect, i32)> {
    let position = window.outer_position()?;
    let size = window.outer_size()?;
    let gutter = (GUTTER * window.scale_factor()? * f64::from(scale) / 100.0).round() as i32;
    let rect = Rect {
        x: position.x + gutter,
        y: position.y + gutter,
        w: size.width as i32 - 2 * gutter,
        h: size.height as i32 - 2 * gutter,
    };
    Ok((rect, gutter))
}

fn snap_window(window: &WebviewWindow, key: &str, config: &Config) -> tauri::Result<()> {
    let Some(widget) = config.widget(key) else {
        return Ok(());
    };
    let app = window.app_handle();
    let dpi = window.scale_factor()?;
    let others: Vec<Rect> = WIDGET_KEYS
        .iter()
        .filter(|other| **other != key)
        .filter_map(|other| Some((self::window(app, other)?, config.widget(other)?)))
        .filter(|(_, widget)| widget.visible)
        .filter_map(|(window, widget)| card(&window, widget.scale).ok())
        .map(|(rect, _)| rect)
        .collect();
    let (rect, _) = card(window, widget.scale)?;
    let physical = |logical: f64| (logical * dpi).round() as i32;
    let (dx, dy) = snap::snap(
        rect,
        &others,
        &screens(window),
        physical(f64::from(config.general.snap_distance)),
        physical(GUTTER),
    );
    if (dx, dy) != (0, 0) {
        let position = window.outer_position()?;
        window.set_position(PhysicalPosition::new(position.x + dx, position.y + dy))?;
    }
    Ok(())
}

fn save_geometry(app: &AppHandle, key: &'static str, dragged: bool) -> Result<(), String> {
    let Some(window) = window(app, key) else {
        return Ok(());
    };
    let error = |e: tauri::Error| e.to_string();
    // Cửa sổ thu nhỏ nằm ở toạ độ -32000, không được lưu.
    if window.is_minimized().map_err(error)? || !window.is_visible().map_err(error)? {
        return Ok(());
    }
    let config = current(app);
    let Some(widget) = config.widget(key) else {
        return Ok(());
    };
    if dragged && config.general.snap {
        snap_window(&window, key, &config).map_err(error)?;
    }
    // Kéo đi chỗ khác thì chỗ mới là chỗ người dùng chọn.
    if dragged {
        lock(&app.state::<Lifted>().0).remove(key);
    }
    // Kéo, đổi độ phân giải hay rút màn hình đều đổi khoảng còn lại tới đáy.
    if let Some(css) = content_height(app, key).filter(|_| widget.auto_height) {
        refit_if_off(&window, widget, css).map_err(error)?;
    }
    let position = window.outer_position().map_err(error)?;
    let size = window.inner_size().map_err(error)?;
    let dpi = window.scale_factor().map_err(error)?;
    // Vị trí tạm dời lên không được ghi đè chỗ người dùng đặt.
    let home = lock(&app.state::<Lifted>().0).get(key).copied();
    let next = Widget {
        x: position.x,
        y: home.unwrap_or(position.y),
        width: stored_size(size.width, dpi, widget.scale, widget.width),
        // Chiều cao tự động không ghi đè cỡ người dùng đã kéo.
        height: if widget.auto_height {
            widget.height
        } else {
            stored_size(size.height, dpi, widget.scale, widget.height)
        },
        ..widget.clone()
    };
    if &next == widget {
        return Ok(());
    }
    // Cửa sổ đã ở đúng chỗ, không cần áp lại.
    lock(&app.state::<Applied>().0).insert(key, next.clone());
    // Chỉ vá trường đã đổi, để không đè phần người dùng đang sửa tay trong file.
    let mut patch = serde_json::Map::new();
    if (next.x, next.y) != (widget.x, widget.y) {
        patch.insert("x".into(), next.x.into());
        patch.insert("y".into(), next.y.into());
    }
    if (next.width, next.height) != (widget.width, widget.height) {
        patch.insert("width".into(), next.width.into());
        patch.insert("height".into(), next.height.into());
    }
    change(app, json!({ "widgets": { key: patch } })).map(|_| ())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_widget_can_be_as_narrow_as_the_tear_off_sheet() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let narrowest: Vec<u64> = conf["app"]["windows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|w| {
                w["label"]
                    .as_str()
                    .is_some_and(|l| l.starts_with("widget-"))
            })
            .map(|w| w["minWidth"].as_u64().unwrap())
            .collect();
        assert_eq!(narrowest, [316; 4]);
    }
}
