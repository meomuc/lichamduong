//! Trạng thái của app native: một đối tượng giữ trên luồng giao diện, thay cho IPC của Tauri.
//!
//! Giờ hiện tại, thư mục dữ liệu và tỉ lệ màn hình do app truyền vào; lõi không đọc đồng hồ máy.
//! Mỗi thao tác trả về `Changes` (đã đổi gì) để app chỉ đổ lại phần bị ảnh hưởng.

use crate::calendar::{self, CalendarView, Context, Mode, View};
use crate::config::{Config, ConfigStore, Layer, Look, Theme, SKINS, WIDGET_KEYS};
use crate::good_days::{GoodDays, Request};
use crate::layout::{window_flags, WindowFlags, GUTTER};
use crate::pointer::{pointer, Pointer};
use crate::reminders::{agenda, ReminderStore};
use crate::sheet::{sheet_of, SheetView};
use crate::snap::{keep_on_screen, snap, Rect};
use crate::state::AppState;
use crate::summary::summarize;
use crate::tray_menu::{tray_menu, TrayMenu, TrayState};
use chrono::{NaiveDate, NaiveDateTime};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

/// Những gì app cung cấp cho lõi.
#[derive(Debug, Clone)]
pub struct Env {
    pub now: NaiveDateTime,
    /// Thư mục chứa `settings.json`, `reminders.json`, cache.
    pub data_dir: PathBuf,
    /// Tỉ lệ màn hình đang dùng (1.0 = 100%).
    pub scale: f32,
}

/// Đã đổi gì sau một thao tác.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changes {
    /// Ngày đang chọn đổi: Tờ lịch phải vẽ lại.
    pub selection: bool,
    /// Qua nửa đêm: "hôm nay" đổi.
    pub today: bool,
    /// Widget nào hiện hay ẩn đổi: app đối chiếu lại các cửa sổ.
    pub widgets: bool,
    /// Menu và chú thích khay phải dựng lại.
    pub tray: bool,
    /// Lớp, khóa, Độ đậm, Bấm xuyên đổi: app đặt lại cờ cửa sổ.
    pub flags: bool,
    /// Chế độ xem hay Ngày tốt của Lịch tổng quan đổi (ngày chọn đổi thì đã có `selection`).
    pub calendar: bool,
}

impl Changes {
    pub fn any(self) -> bool {
        self.selection || self.today || self.widgets || self.tray || self.flags || self.calendar
    }
}

pub struct Session {
    env: Env,
    config: ConfigStore,
    reminders: ReminderStore,
    state: AppState,
    view: View,
    good: GoodDays,
}

impl Session {
    pub fn open(env: Env) -> Self {
        let config = ConfigStore::load(env.data_dir.join("settings.json"), Config::default);
        let reminders = ReminderStore::load(env.data_dir.join("reminders.json"));
        let state = AppState::new(env.now.date());
        Self {
            env,
            config,
            reminders,
            view: View::new(state.selected_date),
            good: GoodDays::default(),
            state,
        }
    }

    pub fn today(&self) -> NaiveDate {
        self.env.now.date()
    }

    pub fn selected(&self) -> NaiveDate {
        self.state.selected_date
    }

    pub fn scale(&self) -> f32 {
        self.env.scale
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.env.scale = scale;
    }

    /// Số lần chọn ngày; kết quả đến muộn mang số cũ thì bỏ.
    pub fn revision(&self) -> u64 {
        self.state.revision
    }

    pub fn config(&self) -> &Config {
        self.config.current()
    }

    /// Lỗi đọc `settings.json` (file hỏng), nếu có.
    pub fn config_error(&self) -> Option<&str> {
        self.config.error()
    }

    /// Vẻ đang hiển thị. Bản đầu chỉ có theme Đơn giản: theme khác được hiển thị như Đơn giản,
    /// dùng lựa chọn đã nhớ của Đơn giản; `appearance.skin` giữ nguyên trong file.
    pub fn look(&self) -> Look {
        let simple = SKINS[0];
        let appearance = &self.config().appearance;
        if appearance.skin == simple {
            return Look {
                theme: appearance.theme,
                accent: appearance.accent.clone(),
            };
        }
        appearance.looks.get(simple).cloned().unwrap_or(Look {
            theme: Theme::Light,
            accent: "#1e3a8a".into(),
        })
    }

    /// Chọn một ngày; ngoài khoảng hỗ trợ hay không đổi thì không có gì thay đổi.
    pub fn select(&mut self, date: NaiveDate) -> Changes {
        use chrono::Datelike;
        let supported = crate::state::MIN_YEAR..=crate::state::MAX_YEAR;
        if date == self.state.selected_date || !supported.contains(&date.year()) {
            return Changes::default();
        }
        self.state.select(date);
        Changes {
            selection: true,
            ..Changes::default()
        }
    }

    /// Lùi hay tiến `days` ngày từ ngày đang chọn.
    pub fn step_day(&mut self, days: i64) -> Changes {
        match self
            .selected()
            .checked_add_signed(chrono::Duration::days(days))
        {
            Some(date) => self.select(date),
            None => Changes::default(),
        }
    }

    /// Giờ trôi qua. Qua nửa đêm mà đang xem "hôm nay" thì chuyển sang ngày mới.
    pub fn tick(&mut self, now: NaiveDateTime) -> Changes {
        let previous = self.today();
        self.env.now = now;
        if now.date() == previous {
            return Changes::default();
        }
        let followed = self.selected() == previous;
        let mut changes = Changes {
            today: true,
            tray: true,
            ..Changes::default()
        };
        if followed {
            changes.selection = self.select(now.date()).selection;
        }
        changes
    }

    /// Widget có đang bật không.
    pub fn is_visible(&self, key: &str) -> bool {
        self.config().widget(key).is_some_and(|w| w.visible)
    }

    /// Bật hay tắt một widget và ghi vào `settings.json`.
    pub fn set_visible(&mut self, key: &str, visible: bool) -> Result<Changes, String> {
        if !WIDGET_KEYS.contains(&key) {
            return Err(format!("Widget không có: {key}"));
        }
        self.patch_widgets(&[key], json!({ "visible": visible }))
    }

    /// Hiện hoặc ẩn cả bốn widget.
    pub fn set_all_visible(&mut self, visible: bool) -> Result<Changes, String> {
        self.patch_widgets(&WIDGET_KEYS, json!({ "visible": visible }))
    }

    /// Bấm xuyên: đang bật ở widget nào thì tắt hết, chưa bật thì bật cho cả bốn.
    pub fn toggle_click_through(&mut self) -> Result<Changes, String> {
        let on = !self.config().any_click_through();
        self.patch_widgets(&WIDGET_KEYS, json!({ "clickThrough": on }))
    }

    fn patch_widgets(&mut self, keys: &[&str], change: Value) -> Result<Changes, String> {
        let widgets: Map<String, Value> = keys
            .iter()
            .map(|key| (key.to_string(), change.clone()))
            .collect();
        let before = self.config().clone();
        self.config.update(json!({ "widgets": widgets }))?;
        let after = self.config();
        let visibility = |c: &Config| WIDGET_KEYS.map(|key| c.widget(key).map(|w| w.visible));
        let moved = visibility(&before) != visibility(after);
        Ok(Changes {
            widgets: moved,
            tray: before.widgets != after.widgets,
            flags: before.widgets != after.widgets,
            ..Changes::default()
        })
    }

    /// Menu và chú thích khay. `autostart` là trạng thái thật của Windows, do app hỏi.
    pub fn tray(&self, autostart: bool) -> TrayMenu {
        let config = self.config();
        let summary = summarize(
            &agenda(self.reminders.items(), self.today()),
            self.env.now.time(),
        );
        tray_menu(&TrayState {
            summary: &summary,
            visible: WIDGET_KEYS.map(|key| config.widget(key).is_some_and(|w| w.visible)),
            click_through: config.any_click_through(),
            autostart,
        })
    }

    /// Kích thước (Kích thước 75–150%) của widget, 1.0 là 100%.
    pub fn zoom(&self, key: &str) -> f64 {
        self.config()
            .widget(key)
            .map_or(1.0, |w| f64::from(w.scale) / 100.0)
    }

    /// Cỡ chữ (85–130%) của widget, 1.0 là 100%, độc lập với Kích thước.
    pub fn font_scale(&self, key: &str) -> f64 {
        self.config()
            .widget(key)
            .map_or(1.0, |w| f64::from(w.font_scale) / 100.0)
    }

    /// Chỗ đặt widget khi mở: chỗ đã lưu, hoặc góc màn hình đầu nếu chỗ đó không còn
    /// (rút màn hình phụ, đổi độ phân giải). `size` và `screens` tính bằng pixel vật lý.
    pub fn restore_position(
        &self,
        key: &str,
        size: (i32, i32),
        screens: &[Rect],
    ) -> Option<(i32, i32)> {
        let widget = self.config().widget(key)?;
        let wanted = Rect {
            x: widget.x,
            y: widget.y,
            w: size.0,
            h: size.1,
        };
        Some(keep_on_screen(wanted, screens).unwrap_or((widget.x, widget.y)))
    }

    /// Kéo xong: hít mép nếu đang bật rồi ghi chỗ mới. `window` là cả cửa sổ (kể cả viền trong suốt),
    /// `others` là cửa sổ các widget khác đang hiện, `dpi` là tỉ lệ của màn hình đang đứng.
    /// Trả về vị trí cuối cùng của cửa sổ để app đặt lại.
    pub fn finish_move(
        &mut self,
        key: &str,
        window: Rect,
        others: &[Rect],
        screens: &[Rect],
        dpi: f64,
    ) -> Result<(i32, i32), String> {
        let general = self.config().general.clone();
        let zoom = self.zoom(key);
        let (mut x, mut y) = (window.x, window.y);
        if general.snap {
            let physical = |logical: f64| (logical * dpi).round() as i32;
            let gutter = physical(GUTTER * zoom);
            let card_of = |r: Rect| Rect {
                x: r.x + gutter,
                y: r.y + gutter,
                w: r.w - 2 * gutter,
                h: r.h - 2 * gutter,
            };
            let others: Vec<Rect> = others.iter().map(|r| card_of(*r)).collect();
            let (dx, dy) = snap(
                card_of(window),
                &others,
                screens,
                physical(f64::from(general.snap_distance)),
                gutter,
            );
            (x, y) = (x + dx, y + dy);
        }
        if self
            .config()
            .widget(key)
            .is_some_and(|w| (w.x, w.y) != (x, y))
        {
            self.patch_widgets(&[key], json!({ "x": x, "y": y }))?;
        }
        Ok((x, y))
    }

    /// Chuột đang ở đâu so với widget và các cờ cửa sổ mong muốn lúc này.
    /// `cursor` và `window` tính bằng pixel vật lý, `alt` là phím Alt đang giữ.
    pub fn flags(
        &self,
        key: &str,
        alt: bool,
        cursor: (i32, i32),
        window: Rect,
    ) -> Option<(Pointer, WindowFlags)> {
        let widget = self.config().widget(key)?;
        let seen = pointer(widget.click_through, alt, cursor, window);
        Some((seen, window_flags(widget, alt, seen.hovered)))
    }

    pub fn is_locked(&self, key: &str) -> bool {
        self.config().widget(key).is_some_and(|w| w.locked)
    }

    /// Khóa hay mở khóa vị trí.
    pub fn toggle_lock(&mut self, key: &str) -> Result<Changes, String> {
        let locked = !self.is_locked(key);
        self.patch_widgets(&[key], json!({ "locked": locked }))
    }

    pub fn layer(&self, key: &str) -> Layer {
        self.config().widget(key).map_or(Layer::Normal, |w| w.layer)
    }

    pub fn set_layer(&mut self, key: &str, layer: Layer) -> Result<Changes, String> {
        self.patch_widgets(&[key], json!({ "layer": layer }))
    }

    /// Ghim: đưa lên trên cùng, hoặc trả về lớp bình thường.
    pub fn toggle_pin(&mut self, key: &str) -> Result<Changes, String> {
        let next = if self.layer(key) == Layer::Top {
            Layer::Normal
        } else {
            Layer::Top
        };
        self.set_layer(key, next)
    }

    /// Dữ liệu Lịch tổng quan; lịch lật theo ngày vừa được chọn.
    pub fn calendar(&mut self) -> CalendarView {
        self.view.follow(self.state.revision, self.selected());
        calendar::build(
            self.view.mode,
            self.view.anchor,
            &Context {
                selected: self.selected(),
                today: self.today(),
                reminders: self.reminders.items(),
                good: &self.good,
            },
        )
    }

    pub fn set_mode(&mut self, mode: Mode) -> Changes {
        self.view.follow(self.state.revision, self.selected());
        if self.view.mode == mode {
            return Changes::default();
        }
        self.view.mode = mode;
        Changes {
            calendar: true,
            ..Changes::default()
        }
    }

    /// Lùi hay tiến một Tuần, Tháng hoặc Năm.
    pub fn shift_view(&mut self, step: i32) -> Changes {
        self.view.follow(self.state.revision, self.selected());
        let next = calendar::shift_view(self.view.mode, self.view.anchor, step);
        if next == self.view.anchor {
            return Changes::default();
        }
        self.view.go_to(next);
        Changes {
            calendar: true,
            ..Changes::default()
        }
    }

    /// Nút "Hôm nay": lật tới hôm nay và chọn nó.
    pub fn view_today(&mut self) -> Changes {
        let mut changes = self.select(self.today());
        self.view.follow(self.state.revision, self.selected());
        self.view.go_to(self.today());
        changes.calendar = true;
        changes
    }

    /// Bấm một tháng ở chế độ Năm: sang chế độ Tháng của tháng đó.
    pub fn open_month(&mut self, date: NaiveDate) -> Changes {
        self.view.follow(self.state.revision, self.selected());
        self.view.mode = Mode::Month;
        self.view.go_to(date);
        Changes {
            calendar: true,
            ..Changes::default()
        }
    }

    fn months_in_view(&mut self) -> Vec<crate::good_days::MonthKey> {
        self.view.follow(self.state.revision, self.selected());
        calendar::months_needed(self.view.mode, self.view.anchor, self.selected())
    }

    /// Ngày tốt còn thiếu của chế độ xem hiện tại; app tải rồi gọi `deliver_good`.
    pub fn good_requests(&mut self) -> Vec<Request> {
        let months = self.months_in_view();
        self.good.request(&months, false)
    }

    /// Nút thử lại Ngày tốt.
    pub fn retry_good(&mut self) -> Vec<Request> {
        let months = self.months_in_view();
        self.good.retry(&months)
    }

    /// Kết quả tải một tháng. Kết quả mang phiếu cũ bị bỏ.
    pub fn deliver_good(
        &mut self,
        request: &Request,
        result: Result<Vec<crate::xemngay::month::GoodDay>, String>,
    ) -> Changes {
        Changes {
            calendar: self.good.deliver(request, result),
            ..Changes::default()
        }
    }

    /// Thư mục cache (Ngày tốt theo tháng).
    pub fn cache_dir(&self) -> PathBuf {
        self.env.data_dir.join("cache")
    }

    pub fn sheet(&self) -> SheetView {
        sheet_of(self.selected(), &self.config().general.observances)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, m: u32, d: u32, h: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(h, 0, 0)
            .unwrap()
    }

    fn open(dir: &tempfile::TempDir) -> Session {
        Session::open(Env {
            now: at(2026, 12, 12, 9),
            data_dir: dir.path().to_path_buf(),
            scale: 1.0,
        })
    }

    #[test]
    fn opens_on_today_and_shows_its_sheet() {
        let dir = tempfile::tempdir().unwrap();
        let session = open(&dir);
        assert_eq!(session.selected(), session.today());
        let sheet = session.sheet();
        assert_eq!(sheet.day, "12");
        assert_eq!(sheet.weekday, "Thứ Bảy");
    }

    #[test]
    fn stepping_a_day_reports_the_change_and_new_data() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let revision = session.revision();
        let changes = session.step_day(1);
        assert_eq!(
            changes,
            Changes {
                selection: true,
                ..Changes::default()
            }
        );
        assert_eq!(session.sheet().day, "13");
        assert!(session.revision() > revision);
        assert!(session.step_day(-1).selection);
        assert_eq!(session.sheet().day, "12");
    }

    #[test]
    fn choosing_the_same_or_an_unsupported_day_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.select(session.selected()).any());
        let too_late = NaiveDate::from_ymd_opt(2200, 1, 1).unwrap();
        assert!(!session.select(too_late).any());
        assert_eq!(session.selected(), session.today());
        assert_eq!(session.revision(), 0);
    }

    #[test]
    fn the_first_day_cannot_be_stepped_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.select(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap());
        assert!(!session.sheet().can_step_back);
        assert!(!session.step_day(-1).any());
    }

    #[test]
    fn midnight_moves_a_sheet_that_was_on_today() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.tick(at(2026, 12, 12, 23)).any());
        let changes = session.tick(at(2026, 12, 13, 0));
        assert_eq!(
            changes,
            Changes {
                selection: true,
                today: true,
                tray: true,
                ..Changes::default()
            }
        );
        assert_eq!(session.sheet().day, "13");
    }

    #[test]
    fn midnight_leaves_a_sheet_that_was_on_another_day() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.step_day(5);
        let changes = session.tick(at(2026, 12, 13, 0));
        assert_eq!(
            changes,
            Changes {
                today: true,
                tray: true,
                ..Changes::default()
            }
        );
        assert_eq!(session.sheet().day, "17");
    }

    #[test]
    fn a_theme_that_is_not_built_yet_shows_as_simple_and_keeps_the_saved_choice() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"zen","looks":{"modern":{"theme":"dark","accent":"#166534"}}}}"##,
        )
        .unwrap();
        let session = open(&dir);
        let look = session.look();
        assert_eq!((look.theme, look.accent.as_str()), (Theme::Dark, "#166534"));
        assert_eq!(session.config().appearance.skin, "zen");
    }

    #[test]
    fn a_missing_settings_file_is_created_with_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let session = open(&dir);
        assert!(dir.path().join("settings.json").exists());
        assert_eq!(session.look().theme, Theme::Light);
        assert!(session.config_error().is_none());
    }

    #[test]
    fn switching_a_widget_off_and_on_is_saved_and_reported() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.is_visible("tearoff"));
        let changes = session.set_visible("tearoff", false).unwrap();
        assert!(changes.widgets && changes.tray);
        assert!(!session.is_visible("tearoff"));
        // Ghi xuống đĩa: mở lại vẫn tắt.
        assert!(!open(&dir).is_visible("tearoff"));
        assert!(session.set_visible("tearoff", true).unwrap().widgets);
        // Đặt lại đúng giá trị thì không có gì đổi.
        assert!(!session.set_visible("tearoff", true).unwrap().any());
        assert!(session.set_visible("khác", true).is_err());
    }

    #[test]
    fn show_all_and_hide_all_cover_every_widget() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.set_all_visible(false).unwrap();
        assert!(WIDGET_KEYS.iter().all(|key| !session.is_visible(key)));
        assert!(session.tray(false).widgets.iter().all(|w| !w.checked));
        session.set_all_visible(true).unwrap();
        assert!(WIDGET_KEYS.iter().all(|key| session.is_visible(key)));
    }

    #[test]
    fn click_through_flips_for_all_widgets_and_shows_in_the_menu() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.tray(false).click_through.checked);
        session.toggle_click_through().unwrap();
        assert!(session.tray(false).click_through.checked);
        session.toggle_click_through().unwrap();
        assert!(!session.config().any_click_through());
    }

    #[test]
    fn the_tray_follows_the_reminders_and_the_autostart_state() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("reminders.json"),
            r#"[{"id":"a-0","title":"Họp","date":"2026-12-12","time":"15:00","repeat":"none","note":"","doneDates":[],"warnings":[0],"notified":[],"updatedAt":"2026-12-01T08:00:00"}]"#,
        )
        .unwrap();
        let session = open(&dir);
        let menu = session.tray(true);
        assert_eq!(menu.next.title, "Nhắc kế tiếp: 15:00 Họp");
        assert_eq!(menu.today_title, "Nhắc hôm nay (1)");
        assert!(menu.autostart.checked);
    }

    fn screen() -> Rect {
        Rect {
            x: 0,
            y: 0,
            w: 1920,
            h: 1080,
        }
    }

    fn card(x: i32, y: i32) -> Rect {
        Rect {
            x,
            y,
            w: 356,
            h: 400,
        }
    }

    #[test]
    fn a_dropped_position_is_written_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session
            .config
            .update(json!({ "general": { "snap": false } }))
            .unwrap();
        let placed = session
            .finish_move("tearoff", card(700, 300), &[], &[screen()], 1.0)
            .unwrap();
        assert_eq!(placed, (700, 300));
        let again = open(&dir);
        assert_eq!(
            again.restore_position("tearoff", (356, 400), &[screen()]),
            Some((700, 300))
        );
    }

    #[test]
    fn a_widget_dropped_near_a_screen_edge_snaps_leaving_the_gap() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        // Viền trong suốt 8px: thẻ sát mép (cách 8px) khi cửa sổ ở 0,0.
        let placed = session
            .finish_move("tearoff", card(3, 2), &[], &[screen()], 1.0)
            .unwrap();
        assert_eq!(placed, (0, 0));
        // Xa mép hơn khoảng hút thì giữ nguyên.
        let far = session
            .finish_move("tearoff", card(60, 70), &[], &[screen()], 1.0)
            .unwrap();
        assert_eq!(far, (60, 70));
    }

    #[test]
    fn snapping_can_be_turned_off_and_its_reach_changed() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session
            .config
            .update(json!({ "general": { "snap": false } }))
            .unwrap();
        assert_eq!(
            session
                .finish_move("tearoff", card(3, 2), &[], &[screen()], 1.0)
                .unwrap(),
            (3, 2)
        );
        session
            .config
            .update(json!({ "general": { "snap": true, "snapDistance": 20 } }))
            .unwrap();
        assert_eq!(
            session
                .finish_move("tearoff", card(15, 12), &[], &[screen()], 1.0)
                .unwrap(),
            (0, 0)
        );
    }

    #[test]
    fn a_widget_snaps_beside_another_one() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let other = card(0, 0);
        let placed = session
            .finish_move("tearoff", card(350, 4), &[other], &[screen()], 1.0)
            .unwrap();
        // Hai thẻ cách nhau đúng khoảng viền: 356 - 8 = 348.
        assert_eq!(placed, (348, 0));
    }

    #[test]
    fn a_position_off_every_screen_is_brought_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session
            .config
            .update(json!({ "general": { "snap": false } }))
            .unwrap();
        session
            .finish_move("tearoff", card(5000, 5000), &[], &[screen()], 1.0)
            .unwrap();
        assert_eq!(
            session.restore_position("tearoff", (356, 400), &[screen()]),
            Some((40, 40))
        );
    }

    #[test]
    fn zoom_and_font_scale_come_from_the_widget_settings() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session
            .patch_widgets(&["tearoff"], json!({ "scale": 150, "fontScale": 85 }))
            .unwrap();
        assert_eq!(session.zoom("tearoff"), 1.5);
        assert_eq!(session.font_scale("tearoff"), 0.85);
        // Ngoài giới hạn thì bị kéo về trong khoảng.
        session
            .patch_widgets(&["tearoff"], json!({ "scale": 500 }))
            .unwrap();
        assert_eq!(session.zoom("tearoff"), 1.5);
    }

    #[test]
    fn lock_pin_and_layer_are_saved_and_reported_as_flag_changes() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.is_locked("tearoff"));
        let changes = session.toggle_lock("tearoff").unwrap();
        assert!(changes.flags && !changes.widgets);
        assert!(open(&dir).is_locked("tearoff"));
        assert_eq!(session.layer("tearoff"), Layer::Normal);
        session.toggle_pin("tearoff").unwrap();
        assert_eq!(session.layer("tearoff"), Layer::Top);
        session.toggle_pin("tearoff").unwrap();
        assert_eq!(session.layer("tearoff"), Layer::Normal);
        session.set_layer("tearoff", Layer::Desktop).unwrap();
        assert_eq!(open(&dir).layer("tearoff"), Layer::Desktop);
    }

    #[test]
    fn the_wanted_flags_follow_the_settings_alt_and_the_cursor() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session
            .patch_widgets(
                &["tearoff"],
                json!({ "clickThrough": true, "opacity": 30, "hoverOpacity": 90 }),
            )
            .unwrap();
        let window = Rect {
            x: 100,
            y: 100,
            w: 356,
            h: 400,
        };
        let (seen, flags) = session.flags("tearoff", false, (10, 10), window).unwrap();
        assert!(seen.ignore && !seen.hovered && flags.ignore_mouse && flags.opacity == 30);
        // Con trỏ vào widget: rõ lên nhưng vẫn bỏ qua chuột.
        let (seen, flags) = session.flags("tearoff", false, (200, 200), window).unwrap();
        assert!(seen.hovered && seen.ignore && flags.opacity == 90);
        // Giữ Alt: nhận chuột.
        let (seen, flags) = session.flags("tearoff", true, (200, 200), window).unwrap();
        assert!(!seen.ignore && !flags.ignore_mouse);
        assert!(session.flags("khác", false, (0, 0), window).is_none());
    }

    #[test]
    fn the_calendar_turns_to_a_day_chosen_elsewhere_and_keeps_manual_paging() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert_eq!(session.calendar().title, "Tháng 12, 2026");
        // Chọn một ngày ở tháng khác (như từ widget khác): lịch lật tới đó.
        session.select(NaiveDate::from_ymd_opt(2027, 3, 3).unwrap());
        assert_eq!(session.calendar().title, "Tháng 3, 2027");
        // Lật tay sang tháng khác, không có lần chọn mới thì giữ nguyên.
        assert!(session.shift_view(1).calendar);
        assert_eq!(session.calendar().title, "Tháng 4, 2027");
        assert_eq!(session.calendar().title, "Tháng 4, 2027");
        assert!(session.view_today().calendar);
        assert_eq!(session.calendar().title, "Tháng 12, 2026");
        assert_eq!(session.selected(), session.today());
    }

    #[test]
    fn switching_the_mode_changes_the_title_and_stops_at_the_range() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.set_mode(Mode::Year).calendar);
        assert!(!session.set_mode(Mode::Year).any());
        assert_eq!(session.calendar().title, "Năm 2026");
        assert!(
            session
                .open_month(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap())
                .calendar
        );
        assert_eq!(session.calendar().title, "Tháng 3, 2026");
        session.select(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap());
        assert!(!session.shift_view(-1).any());
    }

    #[test]
    fn good_days_are_requested_once_and_a_late_answer_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let first = session.good_requests();
        assert_eq!(first.len(), 1);
        assert!(session.good_requests().is_empty());
        // Lỗi rồi thử lại: lần tải mới thay lần cũ.
        assert!(
            session
                .deliver_good(&first[0], Err("mất mạng".into()))
                .calendar
        );
        let retry = session.retry_good();
        assert_eq!(retry.len(), 1);
        // Kết quả của lần cũ đến muộn: bỏ, giao diện không phải vẽ lại.
        assert!(!session.deliver_good(&first[0], Ok(Vec::new())).any());
        assert!(session.deliver_good(&retry[0], Ok(Vec::new())).calendar);
        // Chế độ Năm không đánh dấu nên không tải gì.
        session.set_mode(Mode::Year);
        assert!(session.good_requests().is_empty());
    }
}
