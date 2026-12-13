//! Trạng thái của app native: một đối tượng giữ trên luồng giao diện, thay cho IPC của Tauri.
//!
//! Giờ hiện tại, thư mục dữ liệu và tỉ lệ màn hình do app truyền vào; lõi không đọc đồng hồ máy.
//! Mỗi thao tác trả về `Changes` (đã đổi gì) để app chỉ đổ lại phần bị ảnh hưởng.

use crate::alarm_queue::{AlarmItem, Queue};
use crate::calendar::{self, CalendarView, Context, Mode, View};
use crate::clock::Face;
use crate::config::{Config, ConfigStore, Layer, Look, Theme, WIDGET_KEYS};
use crate::data::{AgeKey, Done, Job};
use crate::detail_view::{
    age_view, detail_view, good_row, offline_text, AgeView, DetailView, GoodRow,
};
use crate::good_days::{GoodDays, MonthKey};
use crate::layout::{window_flags, WindowFlags, GUTTER};
use crate::loader::{Loader, Status};
use crate::observances::{upcoming as upcoming_observances, Group, Upcoming};
use crate::pointer::{pointer, Pointer};
use crate::reminder_form::{
    after_date_change, draft_for, due_label, has_calendar_choice, repeat_label, repeat_of,
    repeat_parts, to_input, toggle_warning, validate, warning_choices, warning_summary,
    warnings_for, CalendarKind, Cycle, Draft, CYCLES,
};
use crate::reminders::{agenda, Occurrence, ReminderStore};
use crate::schedule::{alarm_item, due};
use crate::settings_view::{self, Context as PageContext, Effect, Group as SettingGroup, Tab};
use crate::sheet::{sheet_of, SheetView};
use crate::snap::{keep_on_screen, snap, Rect};
use crate::state::AppState;
use crate::summary::summarize;
use crate::tray_menu::{tray_menu, TrayMenu, TrayState};
use crate::ui_state::{ReminderTab, Section, UiState, UiStore};
use crate::xemngay::{age::AgeMonth, DayDetail};
use chrono::{Datelike, NaiveDate, NaiveDateTime};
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
    /// Chi tiết ngày, Ngày tốt nhất, Xem ngày theo tuổi hoặc trạng thái gập mở của Tờ lịch đổi.
    pub sheet: bool,
    /// Danh sách nhắc nhở hay biểu mẫu đổi: widget Nhắc nhở, dấu trên lịch và khay phải dựng lại.
    pub reminders: bool,
    /// Hàng đợi Cửa sổ báo đổi: app mở, cập nhật hay đóng các cửa sổ báo.
    pub alarm: bool,
    /// Kim giây bật tắt hoặc mặt đồng hồ đổi: Đồng hồ phải dựng lại.
    pub clock: bool,
    /// Màu, Kích thước hoặc Cỡ chữ đổi: mọi cửa sổ phải đẩy lại theme và mức phóng.
    pub look: bool,
}

impl Changes {
    pub fn any(self) -> bool {
        self.selection
            || self.today
            || self.widgets
            || self.tray
            || self.flags
            || self.calendar
            || self.sheet
            || self.reminders
            || self.alarm
            || self.clock
            || self.look
    }
}

pub struct Session {
    env: Env,
    config: ConfigStore,
    reminders: ReminderStore,
    state: AppState,
    view: View,
    good: GoodDays,
    ui: UiStore,
    details: Loader<NaiveDate, DayDetail>,
    ages: Loader<AgeKey, AgeMonth>,
    form: Draft,
    form_error: String,
    /// Tăng mỗi khi Rust thay chữ trong biểu mẫu (bắt đầu sửa, hủy, lưu xong): app đẩy lại chữ vào ô nhập.
    form_epoch: u64,
    /// Ngày lễ sắp tới, tính một lần cho mỗi ngày.
    observance_cache: Option<(NaiveDate, Vec<Upcoming>)>,
    /// Các lịch đang báo và đang hoãn của Cửa sổ báo.
    alarms: Queue,
}

/// Những gì cần vẽ lại khi cấu hình đổi từ `before` sang `after`.
fn diff(before: &Config, after: &Config) -> Changes {
    let visibility = |c: &Config| WIDGET_KEYS.map(|key| c.widget(key).map(|w| w.visible));
    let looks = |c: &Config| {
        WIDGET_KEYS.map(|key| {
            c.widget(key).map(|w| {
                (
                    w.scale,
                    w.font_scale,
                    w.text_color.clone(),
                    w.background.clone(),
                    w.user_width,
                    w.user_height,
                    w.auto_height,
                )
            })
        })
    };
    let observances = before.general.observances != after.general.observances;
    Changes {
        widgets: visibility(before) != visibility(after),
        // Menu khay đánh dấu theme và Chế độ tối đang chọn.
        tray: before.widgets != after.widgets || before.appearance != after.appearance,
        flags: before.widgets != after.widgets,
        look: before.appearance != after.appearance || looks(before) != looks(after),
        clock: before.clock != after.clock,
        sheet: observances,
        reminders: observances,
        calendar: observances,
        selection: observances,
        ..Changes::default()
    }
}

/// Đồng hồ cần vẽ gì.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockView {
    pub face: Face,
    pub second_hand: bool,
    /// Bảng thông tin phong thủy dưới mặt đồng hồ.
    pub show_info: bool,
    /// Số ngày kể từ đầu tháng âm, để vẽ pha trăng.
    pub moon_age: f64,
}

/// Kết quả một lần soát giờ hẹn.
#[derive(Debug, Default)]
pub struct Alerts {
    pub changes: Changes,
    /// Lịch phải báo bằng thông báo Windows (đã ghi "đã báo").
    pub toasts: Vec<AlarmItem>,
}

impl Session {
    pub fn open(env: Env) -> Self {
        let config = ConfigStore::load(env.data_dir.join("settings.json"), Config::default);
        let reminders = ReminderStore::load(env.data_dir.join("reminders.json"));
        let state = AppState::new(env.now.date());
        let ui = UiStore::load(env.data_dir.join("ui-state.json"));
        Self {
            env,
            config,
            reminders,
            view: View::new(state.selected_date),
            good: GoodDays::default(),
            ui,
            details: Loader::default(),
            ages: Loader::default(),
            form: Draft::default(),
            form_error: String::new(),
            form_epoch: 0,
            observance_cache: None,
            alarms: Queue::default(),
            state,
        }
    }

    /// Giờ hiện tại của phiên (giờ lõi nhận lần cuối).
    pub fn now(&self) -> NaiveDateTime {
        self.env.now
    }

    /// Đồng hồ vẽ gì lúc `now`. Mặt đã lưu mà bản này chưa vẽ được thì hiện Tối giản, không ghi đè.
    pub fn clock(&self, now: NaiveDateTime) -> ClockView {
        let clock = &self.config().clock;
        ClockView {
            face: Face::resolve(&clock.face),
            second_hand: clock.second_hand,
            show_info: clock.show_info,
            moon_age: crate::fengshui::clock_info(now).moon.age,
        }
    }

    /// Trang Cài đặt dạng dữ liệu.
    pub fn settings_page(&self, tab: Tab, widget: &str, autostart: bool) -> Vec<SettingGroup> {
        let ctx = PageContext {
            autostart,
            path: self.config.path().display().to_string(),
        };
        let mut groups = settings_view::page(self.config(), tab, widget, &ctx);
        if let (Tab::General, Some(error)) = (tab, self.config_error()) {
            groups.insert(0, settings_view::config_warning(error));
        }
        groups
    }

    /// Đổi một mục của trang Cài đặt. Việc ngoài cấu hình (khởi động cùng Windows, mở file) trả về cho app.
    pub fn settings_change(
        &mut self,
        widget: &str,
        id: &str,
        value: &str,
    ) -> Result<(Changes, Effect), String> {
        let (patch, effect) = settings_view::change(self.config(), widget, id, value)?;
        let changes = if effect == Effect::Reload {
            self.reload_config()?
        } else if patch.as_object().is_some_and(|o| !o.is_empty()) {
            let before = self.config().clone();
            self.update_config(patch)?;
            let after = self.config().clone();
            // Đổi hay bỏ ngày sinh thì bản tra cứu theo tuổi đã lưu không còn dùng.
            if before.general.birth_date != after.general.birth_date {
                crate::xemngay::age::forget(&self.cache_dir());
            }
            let mut changes = diff(&before, &after);
            changes.sheet |= before.general.birth_date != after.general.birth_date;
            changes
        } else {
            Changes::default()
        };
        Ok((changes, effect))
    }

    /// Vá cấu hình. File hỏng hay không ghi được mà thay đổi đã có hiệu lực trong bộ nhớ thì vẫn
    /// đi tiếp để giao diện được vẽ lại; lỗi còn ở `config_error`. Chỉ bản vá sai mới là lỗi.
    fn update_config(&mut self, patch: serde_json::Value) -> Result<(), String> {
        let before = self.config().clone();
        match self.config.update(patch) {
            Err(e) if *self.config() == before => Err(e),
            _ => Ok(()),
        }
    }

    /// Nạp lại `settings.json` sau khi người dùng sửa tay.
    pub fn reload_config(&mut self) -> Result<Changes, String> {
        let before = self.config().clone();
        self.config.reload()?;
        Ok(diff(&before, self.config()))
    }

    /// Chọn mặt đồng hồ (mã trong `FACE_CHOICES`).
    pub fn set_clock_face(&mut self, id: &str) -> Result<Changes, String> {
        if !crate::clock::FACE_CHOICES
            .iter()
            .any(|(choice, _)| *choice == id)
        {
            return Err(format!("Mặt đồng hồ không có: {id}"));
        }
        if self.config().clock.face == id {
            return Ok(Changes::default());
        }
        self.update_config(json!({ "clock": { "face": id } }))?;
        Ok(Changes {
            clock: true,
            ..Changes::default()
        })
    }

    /// Hiện hoặc ẩn bảng thông tin phong thủy.
    pub fn set_show_info(&mut self, on: bool) -> Result<Changes, String> {
        if self.config().clock.show_info == on {
            return Ok(Changes::default());
        }
        self.update_config(json!({ "clock": { "showInfo": on } }))?;
        Ok(Changes {
            clock: true,
            ..Changes::default()
        })
    }

    /// Độ đậm của widget (10–100%).
    pub fn set_opacity(&mut self, key: &str, percent: u32) -> Result<Changes, String> {
        self.patch_widgets(&[key], json!({ "opacity": percent.clamp(10, 100) }))
    }

    pub fn opacity(&self, key: &str) -> u32 {
        self.config().widget(key).map_or(100, |w| w.opacity)
    }

    /// Bật hoặc tắt kim giây.
    pub fn set_second_hand(&mut self, on: bool) -> Result<Changes, String> {
        if self.config().clock.second_hand == on {
            return Ok(Changes::default());
        }
        self.config
            .update(json!({ "clock": { "secondHand": on } }))?;
        Ok(Changes {
            clock: true,
            ..Changes::default()
        })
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

    /// Đường dẫn `settings.json`.
    pub fn config_path(&self) -> PathBuf {
        self.config.path().to_path_buf()
    }

    pub fn config(&self) -> &Config {
        self.config.current()
    }

    /// Lỗi đọc `settings.json` (file hỏng), nếu có.
    pub fn config_error(&self) -> Option<&str> {
        self.config.error()
    }

    /// Vẻ của widget, xem `Config::shown_look`.
    pub fn look(&self) -> Look {
        self.config().shown_look()
    }

    /// Đổi theme từ menu khay; chỉ nhận theme đã dựng.
    pub fn set_skin(&mut self, skin: &str) -> Result<Changes, String> {
        if !crate::config::is_built(skin) {
            return Err(format!("Theme chưa có: {skin}"));
        }
        self.change_appearance(json!({ "skin": skin }))
    }

    /// Bật, tắt chế độ tối của theme đang hiện.
    pub fn toggle_dark(&mut self) -> Result<Changes, String> {
        let dark = self.look().theme == Theme::Dark;
        let theme = if dark { "light" } else { "dark" };
        self.change_appearance(json!({ "theme": theme }))
    }

    fn change_appearance(&mut self, appearance: Value) -> Result<Changes, String> {
        let before = self.config().clone();
        self.update_config(json!({ "appearance": appearance }))?;
        Ok(diff(&before, self.config()))
    }

    /// Chọn một ngày; ngoài khoảng hỗ trợ hay không đổi thì không có gì thay đổi.
    pub fn select(&mut self, date: NaiveDate) -> Changes {
        use chrono::Datelike;
        let supported = crate::state::MIN_YEAR..=crate::state::MAX_YEAR;
        if date == self.state.selected_date || !supported.contains(&date.year()) {
            return Changes::default();
        }
        self.state.select(date);
        let was_editing = self.form.editing.is_some();
        self.form = after_date_change(std::mem::take(&mut self.form));
        self.form_error.clear();
        if was_editing {
            self.form_epoch += 1;
        }
        Changes {
            selection: true,
            reminders: was_editing,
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

    /// Soát giờ hẹn (app gọi mỗi 30 giây). Bật Cửa sổ báo thì lịch tới hạn vào hàng đợi và còn đó
    /// tới khi người dùng tắt; tắt thì báo bằng thông báo Windows một lần.
    pub fn check_alarms(&mut self, now: NaiveDateTime) -> Alerts {
        let blocking = self.config().general.blocking_alarm;
        let items: Vec<AlarmItem> = due(self.reminders.items(), now)
            .iter()
            .map(|d| alarm_item(d, now))
            .collect();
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
        });
        alerts.changes.alarm = changed;
        alerts
    }

    fn mark_alarm_done(&mut self, item: &AlarmItem) {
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
        self.update_config(json!({ "widgets": widgets }))?;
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
            skin: &config.appearance.skin,
            dark: self.look().theme == Theme::Dark,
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

    /// Kéo cạnh xong: ghi chỗ và cỡ mới. Đã kéo chiều cao thì thôi bám theo nội dung.
    pub fn finish_resize(
        &mut self,
        key: &str,
        position: (i32, i32),
        width: Option<u32>,
        height: Option<u32>,
        scale: Option<u32>,
    ) -> Result<Changes, String> {
        let mut change = Map::new();
        change.insert("x".into(), json!(position.0));
        change.insert("y".into(), json!(position.1));
        if let Some(width) = width {
            change.insert("userWidth".into(), json!(width));
        }
        if let Some(height) = height {
            change.insert("userHeight".into(), json!(height));
            change.insert("autoHeight".into(), json!(false));
        }
        if let Some(scale) = scale {
            change.insert("scale".into(), json!(scale));
        }
        let before = self.config().clone();
        self.patch_widgets(&[key], Value::Object(change))?;
        Ok(diff(&before, self.config()))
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

    /// Những tháng cần Ngày tốt: các tháng Lịch tổng quan đang hiện, và tháng của ngày đang chọn
    /// khi Tờ lịch gập mục Phong thủy (lúc đó nó hiện Ngày tốt nhất).
    fn good_months(&mut self) -> Vec<MonthKey> {
        self.view.follow(self.state.revision, self.selected());
        let mut months = Vec::new();
        if self.is_visible("calendar") {
            months.extend(calendar::months_needed(
                self.view.mode,
                self.view.anchor,
                self.selected(),
            ));
        }
        if self.is_visible("tearoff") && !self.ui.state().fengshui_open {
            months.push((self.selected().year(), self.selected().month()));
        }
        months.sort_unstable();
        months.dedup();
        months
    }

    /// Khóa Xem ngày theo tuổi: ngày sinh đã nhập và tháng của ngày đang chọn.
    fn age_key(&self) -> Option<AgeKey> {
        let birth = crate::config::birth_date(self.config().general.birth_date.as_deref()?)?;
        let selected = self.selected();
        Some((birth, (selected.year(), selected.month())))
    }

    /// Mọi việc tải còn thiếu cho những gì đang hiện. App chạy rồi gọi `deliver`.
    pub fn jobs(&mut self) -> Vec<Job> {
        let months = self.good_months();
        let mut jobs: Vec<Job> = self
            .good
            .request(&months, false)
            .into_iter()
            .map(Job::Good)
            .collect();
        if self.is_visible("tearoff") {
            let ui = self.ui.state();
            if ui.fengshui_open {
                let day = self.selected();
                jobs.extend(
                    self.details
                        .request(&[day], false)
                        .into_iter()
                        .map(Job::Detail),
                );
            }
            if ui.age_open {
                if let Some(key) = self.age_key() {
                    jobs.extend(self.ages.request(&[key], false).into_iter().map(Job::Age));
                }
            }
        }
        jobs
    }

    /// Nút thử lại Ngày tốt của Lịch tổng quan.
    pub fn retry_good(&mut self) -> Vec<Job> {
        let months = self.good_months();
        self.good
            .retry(&months)
            .into_iter()
            .map(Job::Good)
            .collect()
    }

    /// Nút thử lại ở mục Ngày tốt nhất.
    pub fn retry_best(&mut self) -> Vec<Job> {
        let selected = self.selected();
        let key = (selected.year(), selected.month());
        self.good.retry(&[key]).into_iter().map(Job::Good).collect()
    }

    /// Nút thử lại ở mục Xem ngày theo tuổi.
    pub fn retry_age(&mut self) -> Vec<Job> {
        let Some(key) = self.age_key() else {
            return Vec::new();
        };
        self.ages.retry(&[key]).into_iter().map(Job::Age).collect()
    }

    /// Nút làm mới: tải lại phần đang hiển thị (Chi tiết ngày, hoặc Ngày tốt nhất khi Phong thủy gập).
    pub fn refresh(&mut self) -> Vec<Job> {
        let selected = self.selected();
        if self.ui.state().fengshui_open {
            self.details
                .request(&[selected], true)
                .into_iter()
                .map(Job::Detail)
                .collect()
        } else {
            let key = (selected.year(), selected.month());
            self.good
                .request(&[key], true)
                .into_iter()
                .map(Job::Good)
                .collect()
        }
    }

    /// Kết quả một việc tải. Kết quả mang phiếu cũ bị bỏ, giao diện không phải vẽ lại.
    pub fn deliver(&mut self, done: Done) -> Changes {
        let accepted = match done {
            Done::Good(request, result) => self.good.deliver(&request, result),
            Done::Detail(request, result) => self.details.deliver(&request, result.map(|d| *d)),
            Done::Age(request, result) => self.ages.deliver(&request, result),
        };
        Changes {
            calendar: accepted,
            sheet: accepted,
            ..Changes::default()
        }
    }

    /// Gập hay mở một mục của Tờ lịch và nhớ vào `ui-state.json`.
    pub fn set_open(&mut self, section: Section, open: bool) -> Result<Changes, String> {
        let changed = self.ui.set(section, open)?;
        Ok(Changes {
            sheet: changed,
            ..Changes::default()
        })
    }

    pub fn ui_state(&self) -> UiState {
        self.ui.state()
    }

    /// Các mục dưới Tờ lịch, dựng từ dữ liệu đã có.
    pub fn extras(&self) -> Extras {
        let selected = self.selected();
        let today = self.today();
        let open = self.ui.state();
        let detail = match (self.details.get(&selected), self.details.error(&selected)) {
            (Some(detail), error) => DetailPart::Ready {
                view: Box::new(detail_view(detail)),
                error: error.map(str::to_string),
            },
            (None, Some(error)) => DetailPart::Offline {
                text: offline_text(&crate::lunar::day_info(selected)),
                error: error.to_string(),
            },
            (None, None) => DetailPart::Loading,
        };
        let month_key = (selected.year(), selected.month());
        let best = (!open.fengshui_open).then(|| BestPart {
            title: format!(
                "Ngày tốt nhất tháng {}/{}",
                selected.month(),
                selected.year()
            ),
            status: self.good.status(&[month_key]),
            rows: self
                .good
                .month(month_key)
                .iter()
                .map(|d| good_row(d, selected, today))
                .collect(),
        });
        let age = match self.age_key() {
            None => AgePart::Unset,
            Some(key) => match (self.ages.get(&key), self.ages.error(&key)) {
                (Some(age), _) => AgePart::Ready(Box::new(age_view(age, selected, today))),
                (None, Some(error)) => AgePart::Error(error.to_string()),
                (None, None) => AgePart::Loading,
            },
        };
        let refreshing = if open.fengshui_open {
            self.details.is_pending(&selected)
        } else {
            self.good.is_pending(&month_key)
        };
        Extras {
            open,
            detail,
            refreshing,
            best,
            age,
        }
    }

    fn occurrence(&self, id: &str, occurs: NaiveDate) -> Option<Occurrence> {
        let today = self.today();
        let list = agenda(self.reminders.items(), today);
        list.today
            .into_iter()
            .chain(list.upcoming)
            .find(|o| o.reminder.id == id && o.occurs == occurs)
    }

    fn reminders_changed(&mut self) -> Changes {
        Changes {
            reminders: true,
            calendar: true,
            tray: true,
            ..Changes::default()
        }
    }

    /// Bắt đầu sửa một lần xảy ra của nhắc nhở.
    pub fn start_edit(&mut self, id: &str, occurs: NaiveDate) -> Changes {
        let Some(item) = self.occurrence(id, occurs) else {
            return Changes::default();
        };
        self.form = draft_for(&item);
        self.form_error.clear();
        self.form_epoch += 1;
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Hủy sửa, hoặc xóa biểu mẫu đang gõ dở.
    pub fn cancel_edit(&mut self) -> Changes {
        self.form = Draft::default();
        self.form_error.clear();
        self.form_epoch += 1;
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Menu khay "Thêm nhắc nhở…": biểu mẫu trắng, hướng vào ngày đang chọn.
    pub fn new_reminder(&mut self) -> Result<Changes, String> {
        let mut changes = self.set_visible("reminder", true)?;
        self.form = Draft::default();
        self.form_error.clear();
        self.form_epoch += 1;
        changes.reminders = true;
        Ok(changes)
    }

    /// Lưu biểu mẫu: thêm mới cho ngày đang chọn, hoặc sửa nhắc nhở đang sửa. Lỗi hiện ngay dưới biểu mẫu.
    pub fn submit_form(&mut self, title: &str, time: &str, note: &str) -> Changes {
        self.form.title = title.to_string();
        self.form.time = time.to_string();
        self.form.note = note.to_string();
        if let Some(error) = validate(&self.form) {
            self.form_error = error.to_string();
            return Changes {
                reminders: true,
                ..Changes::default()
            };
        }
        let input = to_input(&self.form, self.selected());
        let now = self.env.now;
        let result = match &self.form.editing {
            Some(editing) => self.reminders.update(&editing.id, input, now),
            None => self.reminders.add(input, now),
        };
        match result {
            Ok(_) => {
                self.form = Draft::default();
                self.form_error.clear();
                self.form_epoch += 1;
                self.reminders_changed()
            }
            Err(error) => {
                self.form_error = error;
                Changes {
                    reminders: true,
                    ..Changes::default()
                }
            }
        }
    }

    /// Xóa cả chuỗi nhắc nhở (người dùng đã xác nhận).
    pub fn delete_reminder(&mut self, id: &str) -> Changes {
        match self.reminders.delete(id) {
            Ok(()) => {
                if self.form.editing.as_ref().is_some_and(|e| e.id == id) {
                    self.form = Draft::default();
                    self.form_epoch += 1;
                }
                self.form_error.clear();
                self.reminders_changed()
            }
            Err(error) => {
                self.form_error = error;
                Changes {
                    reminders: true,
                    ..Changes::default()
                }
            }
        }
    }

    /// Đánh dấu hoàn thành đúng một lần xảy ra.
    pub fn set_reminder_done(&mut self, id: &str, occurs: NaiveDate, done: bool) -> Changes {
        match self.reminders.set_done(id, occurs, done) {
            Ok(()) => {
                self.form_error.clear();
                self.reminders_changed()
            }
            Err(error) => {
                self.form_error = error;
                Changes {
                    reminders: true,
                    ..Changes::default()
                }
            }
        }
    }

    /// Đổi kiểu lặp ở biểu mẫu; mức báo trước không hợp với kiểu mới bị bỏ.
    pub fn set_form_repeat(&mut self, cycle: Cycle, calendar: CalendarKind) -> Changes {
        self.form.repeat = repeat_of(cycle, calendar);
        self.form.warnings = warnings_for(self.form.repeat, &self.form.warnings);
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Bật hoặc tắt một mức báo trước ở biểu mẫu.
    pub fn toggle_form_warning(&mut self, value: u32) -> Changes {
        let next = toggle_warning(&self.form.warnings, value);
        self.form.warnings = warnings_for(self.form.repeat, &next);
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Các tab hiện được: Cá nhân luôn có, hai nhóm ngày lễ theo công tắc "danh sách" ở Cài đặt.
    pub fn reminder_tabs(&self) -> Vec<(ReminderTab, &'static str)> {
        let shown = &self.config().general.observances;
        let mut tabs = vec![(ReminderTab::Personal, "Cá nhân")];
        if shown.traditional.list {
            tabs.push((ReminderTab::Traditional, "Truyền thống"));
        }
        if shown.modern.list {
            tabs.push((ReminderTab::Modern, "Kỷ niệm"));
        }
        tabs
    }

    /// Tab đang mở; tab đã nhớ mà vừa bị tắt trong Cài đặt thì về Cá nhân.
    pub fn active_tab(&self) -> ReminderTab {
        let wanted = self.ui.state().reminder_tab;
        if self.reminder_tabs().iter().any(|(tab, _)| *tab == wanted) {
            wanted
        } else {
            ReminderTab::Personal
        }
    }

    pub fn set_reminder_tab(&mut self, tab: ReminderTab) -> Result<Changes, String> {
        let changed = self.ui.set_tab(tab)?;
        Ok(Changes {
            reminders: changed,
            ..Changes::default()
        })
    }

    /// Ngày lễ sắp tới của nhóm, theo thứ tự thời gian. Tính lại khi sang ngày mới.
    pub fn observance_rows(&mut self, group: Group) -> Vec<ObservanceRow> {
        let today = self.today();
        if self.observance_cache.as_ref().map(|(day, _)| *day) != Some(today) {
            self.observance_cache = Some((today, upcoming_observances(today)));
        }
        let selected = self.selected();
        self.observance_cache
            .iter()
            .flat_map(|(_, list)| list.iter())
            .filter(|u| u.observance.group == group)
            .map(|u| ObservanceRow {
                iso: u.date.format("%Y-%m-%d").to_string(),
                short_date: u.date.format("%d/%m").to_string(),
                short: u.observance.short.to_string(),
                tip: format!("{}. {}", u.observance.name, u.observance.description),
                day_off: u.observance.day_off,
                sub: format!(
                    "{} · âm {}/{}",
                    crate::sheet::weekday_name(u.date),
                    u.lunar.day,
                    u.lunar.month
                ),
                when: if u.date == today {
                    "Hôm nay".to_string()
                } else {
                    due_label(today, u.date)
                },
                selected: u.date == selected,
            })
            .collect()
    }

    /// Widget Nhắc nhở: danh sách Hôm nay và Sắp tới, cùng trạng thái biểu mẫu.
    pub fn reminders_view(&self) -> RemindersView {
        let today = self.today();
        let list = agenda(self.reminders.items(), today);
        let row = |o: &Occurrence, upcoming: bool| {
            let r = &o.reminder;
            let (cycle, _) = repeat_parts(r.repeat);
            let short = CYCLES
                .iter()
                .find(|(c, _, _)| *c == cycle && cycle != Cycle::None)
                .map_or("", |(_, _, short)| *short);
            let when = if upcoming {
                format!(
                    "{}, {} · {}",
                    crate::sheet::weekday_name(o.occurs),
                    o.occurs.format("%d/%m/%Y"),
                    due_label(today, o.occurs)
                )
            } else {
                String::new()
            };
            ReminderRow {
                id: r.id.clone(),
                occurs: o.occurs.format("%Y-%m-%d").to_string(),
                time: r.time.clone(),
                title: r.title.clone(),
                repeat: if short.is_empty() {
                    String::new()
                } else {
                    short.to_string()
                },
                repeat_label: repeat_label(r.repeat).to_string(),
                lunar: matches!(
                    r.repeat,
                    crate::reminders::Repeat::LunarMonthly | crate::reminders::Repeat::LunarYearly
                ),
                warnings: warning_summary(&r.warnings).unwrap_or_default(),
                when,
                note: r.note.clone(),
                done: o.done,
            }
        };
        let selected = self.selected();
        let info = match &self.form.editing {
            Some(editing) => format!(
                "Đang sửa nhắc nhở ngày {}",
                editing.occurs.format("%d/%m/%Y")
            ),
            None => {
                let lunar = crate::lunar::solar_to_lunar(selected);
                format!(
                    "Thêm cho {}, {} · âm {}/{}{}",
                    crate::sheet::weekday_name(selected),
                    selected.format("%d/%m/%Y"),
                    lunar.day,
                    lunar.month,
                    if lunar.leap { " nhuận" } else { "" }
                )
            }
        };
        RemindersView {
            today: list.today.iter().map(|o| row(o, false)).collect(),
            upcoming: list.upcoming.iter().map(|o| row(o, true)).collect(),
            info,
            editing: self.form.editing.is_some(),
            form_error: self.form_error.clone(),
            store_error: self
                .reminders
                .health()
                .err()
                .or_else(|| self.reminders.notice().map(String::from)),
            tabs: self
                .reminder_tabs()
                .into_iter()
                .map(|(tab, label)| (tab, label.to_string()))
                .collect(),
            active_tab: self.active_tab(),
            cycle: CYCLES
                .iter()
                .position(|(c, _, _)| *c == repeat_parts(self.form.repeat).0)
                .unwrap_or(0),
            lunar: repeat_parts(self.form.repeat).1 == CalendarKind::Lunar,
            calendar_choice: has_calendar_choice(repeat_parts(self.form.repeat).0),
            warning_choices: warning_choices(&self.form.warnings, self.form.repeat)
                .into_iter()
                .map(|(value, label)| {
                    (
                        value,
                        label.to_string(),
                        self.form.warnings.contains(&value),
                    )
                })
                .collect(),
            epoch: self.form_epoch,
            title: self.form.title.clone(),
            time: self.form.time.clone(),
            note: self.form.note.clone(),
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

/// Một dòng nhắc nhở trong danh sách.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderRow {
    pub id: String,
    /// Ngày của lần xảy ra này, `YYYY-MM-DD`.
    pub occurs: String,
    pub time: String,
    pub title: String,
    /// "ngày", "tuần"...; rỗng nếu không lặp.
    pub repeat: String,
    pub repeat_label: String,
    pub lunar: bool,
    /// Rỗng nếu chỉ báo đúng giờ.
    pub warnings: String,
    /// Chỉ ở danh sách sắp tới: "Thứ Hai, 14/12/2026 · Còn 2 ngày".
    pub when: String,
    pub note: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemindersView {
    pub today: Vec<ReminderRow>,
    pub upcoming: Vec<ReminderRow>,
    pub info: String,
    pub editing: bool,
    pub form_error: String,
    /// `reminders.json` không đọc hoặc ghi được: phải báo, không để danh sách trống lặng lẽ.
    pub store_error: Option<String>,
    pub epoch: u64,
    pub title: String,
    pub time: String,
    pub note: String,
    pub tabs: Vec<(ReminderTab, String)>,
    pub active_tab: ReminderTab,
    /// Chỉ số trong `CYCLES`: Không lặp, Ngày, Tuần, Tháng, Năm.
    pub cycle: usize,
    pub lunar: bool,
    /// Tháng và năm mới chọn được dương hay âm.
    pub calendar_choice: bool,
    /// (phút, nhãn, đang chọn)
    pub warning_choices: Vec<(u32, String, bool)>,
}

/// Một ngày lễ ở tab Truyền thống hoặc Kỷ niệm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservanceRow {
    pub iso: String,
    /// "20/11"
    pub short_date: String,
    pub short: String,
    /// Tên đầy đủ và mô tả.
    pub tip: String,
    pub day_off: bool,
    /// "Thứ Sáu · âm 12/10"
    pub sub: String,
    pub when: String,
    pub selected: bool,
}

/// Mục Phong thủy (Chi tiết ngày).
#[derive(Debug, Clone, PartialEq)]
pub enum DetailPart {
    Loading,
    /// Có dữ liệu; `error` là lỗi của lần làm mới gần nhất (vẫn hiện dữ liệu cũ).
    Ready {
        view: Box<DetailView>,
        error: Option<String>,
    },
    /// Chưa có dữ liệu và tải lỗi: hiện phần tính được trên máy cùng lỗi.
    Offline {
        text: String,
        error: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BestPart {
    pub title: String,
    pub status: Status,
    pub rows: Vec<GoodRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AgePart {
    /// Chưa nhập ngày sinh.
    Unset,
    Loading,
    Error(String),
    Ready(Box<AgeView>),
}

/// Ba mục dưới Tờ lịch.
#[derive(Debug, Clone, PartialEq)]
pub struct Extras {
    pub open: UiState,
    pub detail: DetailPart,
    /// Nút làm mới đang quay.
    pub refreshing: bool,
    /// Chỉ có khi Phong thủy gập.
    pub best: Option<BestPart>,
    pub age: AgePart,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Theme;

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
    fn a_damaged_settings_file_still_lets_widgets_be_hidden_and_says_why() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), "{ hỏng").unwrap();
        let mut session = open(&dir);
        let changes = session.set_visible("tearoff", false).unwrap();
        assert!(changes.widgets);
        assert!(!session.config().widgets.tearoff.visible);
        assert!(session.config_error().is_some());
        let groups = session.settings_page(Tab::General, "tearoff", false);
        let note = &groups[0].rows[0];
        assert!(note.label.contains("settings.json"), "{}", note.label);
    }

    #[test]
    fn changing_the_theme_or_dark_mode_refreshes_the_tray_marks() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.set_skin("zen").unwrap().tray);
        assert!(session.toggle_dark().unwrap().tray);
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
            r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"taoist","looks":{"modern":{"theme":"dark","accent":"#166534"}}}}"##,
        )
        .unwrap();
        let session = open(&dir);
        let look = session.look();
        assert_eq!((look.theme, look.accent.as_str()), (Theme::Dark, "#166534"));
        assert_eq!(session.config().appearance.skin, "taoist");
    }

    #[test]
    fn appearance_edits_on_an_unavailable_theme_go_to_simple_and_keep_the_skin_and_widgets() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"vajrayana"},"widgets":{"clock":{"visible":true},"reminder":{"visible":true}}}"##,
        )
        .unwrap();
        let mut session = open(&dir);
        let (changes, _) = session
            .settings_change("calendar", "appearance.theme", "glass")
            .unwrap();
        assert!(changes.look);
        assert_eq!(session.look().theme, Theme::Glass);
        assert_eq!(session.config().appearance.skin, "vajrayana");
        // Vẻ của theme đang chọn (vajrayana) không bị đụng tới; chỉ lựa chọn của Đơn giản đổi.
        assert_eq!(session.config().appearance.theme, Theme::Light);
        assert_eq!(
            session.config().appearance.looks["modern"].theme,
            Theme::Glass
        );
        assert!(session.config().widget("clock").unwrap().visible);
        assert!(session.config().widget("reminder").unwrap().visible);
        session
            .settings_change("calendar", "appearance.accent", "#A62C21")
            .unwrap();
        assert_eq!(session.look().accent, "#a62c21");
    }

    #[test]
    fn a_built_theme_shows_its_own_look_while_settings_stays_simple() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"zen","looks":{"modern":{"theme":"light","accent":"#166534"}}}}"##,
        )
        .unwrap();
        let session = open(&dir);
        let look = session.look();
        assert_eq!((look.theme, look.accent.as_str()), (Theme::Dark, "#4a5d4e"));
        let simple = session.config().simple_look();
        assert_eq!(
            (simple.theme, simple.accent.as_str()),
            (Theme::Light, "#166534")
        );
    }

    #[test]
    fn the_tray_switches_the_theme_and_its_dark_mode() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.set_skin("zen").unwrap().look);
        assert_eq!(session.config().appearance.skin, "zen");
        assert_eq!(session.look().accent, "#9c3d63");
        assert!(session.toggle_dark().unwrap().look);
        assert_eq!(session.look().theme, Theme::Dark);
        assert!(session.set_skin("taoist").is_err());
        assert!(session.set_skin("bloc").unwrap().look);
        assert_eq!(session.look().accent, "#1f4e79");
        session.set_skin("modern").unwrap();
        assert_eq!(session.look().theme, Theme::Light);
        session.set_skin("zen").unwrap();
        assert_eq!(session.look().theme, Theme::Dark);
    }

    #[test]
    fn an_unavailable_clock_face_is_kept_while_the_page_offers_only_existing_ones() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r##"{"version":1,"clock":{"face":"bagua"}}"##,
        )
        .unwrap();
        let mut session = open(&dir);
        assert_eq!(session.config().clock.face, "bagua");
        let groups = session.settings_page(Tab::Appearance, "calendar", false);
        let face = groups
            .iter()
            .flat_map(|g| &g.rows)
            .find(|r| r.id == "clock.face")
            .unwrap();
        assert_eq!(face.selected, "");
        assert_eq!(face.options.len(), 3);
        assert!(face.hint.contains("Tối giản"));
        assert!(session
            .settings_change("calendar", "clock.face", "bagua")
            .is_err());
        assert_eq!(session.config().clock.face, "bagua");
    }

    #[test]
    fn removing_the_birth_date_also_removes_the_saved_age_lookups() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let cache = session.cache_dir();
        std::fs::create_dir_all(&cache).unwrap();
        session
            .settings_change("calendar", "birth", "15/06/1985")
            .unwrap();
        assert_eq!(
            session.config().general.birth_date.as_deref(),
            Some("1985-06-15")
        );
        std::fs::write(cache.join("age-abc.json"), "{}").unwrap();
        std::fs::write(cache.join("keep.json"), "{}").unwrap();
        let (changes, _) = session.settings_change("calendar", "birth", "").unwrap();
        assert!(changes.sheet);
        assert_eq!(session.config().general.birth_date, None);
        assert!(!cache.join("age-abc.json").exists());
        assert!(cache.join("keep.json").exists());
        assert!(session
            .settings_change("calendar", "birth", "31/02/1985")
            .is_err());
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
    fn a_finished_resize_is_saved_and_a_dragged_height_stops_following_the_content() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let changes = session
            .finish_resize("tearoff", (10, 20), Some(500), None, None)
            .unwrap();
        assert!(changes.look);
        let w = session.config().widget("tearoff").unwrap().clone();
        assert_eq!(
            (w.x, w.y, w.user_width, w.user_height),
            (10, 20, Some(500), None)
        );
        assert!(w.auto_height);
        session
            .finish_resize("tearoff", (10, 20), None, Some(700), None)
            .unwrap();
        let w = session.config().widget("tearoff").unwrap().clone();
        assert_eq!((w.user_width, w.user_height), (Some(500), Some(700)));
        assert!(!w.auto_height);
        session
            .finish_resize("clock", (0, 0), None, None, Some(50))
            .unwrap();
        assert_eq!(session.zoom("clock"), 0.5);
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

    use crate::data::Done;
    use crate::detail_view::good_row;
    use crate::xemngay::month::GoodDay;

    fn good_day(date: &str, rating: &str) -> GoodDay {
        GoodDay {
            date: date.parse().unwrap(),
            lunar: "5/11".into(),
            rating: rating.into(),
            can_chi: String::new(),
            duty: "Kiến".into(),
            kind: "Hoàng Đạo".into(),
            good_stars: String::new(),
            bad_stars: String::new(),
        }
    }

    fn good_jobs(jobs: &[Job]) -> Vec<crate::loader::Request<MonthKey>> {
        jobs.iter()
            .filter_map(|j| match j {
                Job::Good(r) => Some(r.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn good_days_are_requested_once_and_a_late_answer_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let first = good_jobs(&session.jobs());
        assert_eq!(first.len(), 1);
        assert!(good_jobs(&session.jobs()).is_empty());
        // Lỗi rồi thử lại: lần tải mới thay lần cũ.
        assert!(
            session
                .deliver(Done::Good(first[0].clone(), Err("mất mạng".into())))
                .calendar
        );
        let retry = good_jobs(&session.retry_good());
        assert_eq!(retry.len(), 1);
        // Kết quả của lần cũ đến muộn: bỏ, giao diện không phải vẽ lại.
        assert!(!session
            .deliver(Done::Good(first[0].clone(), Ok(Vec::new())))
            .any());
        assert!(
            session
                .deliver(Done::Good(retry[0].clone(), Ok(Vec::new())))
                .calendar
        );
        // Chế độ Năm không đánh dấu nên không tải gì cho Lịch tổng quan.
        session.set_mode(Mode::Year);
        assert!(good_jobs(&session.jobs()).is_empty());
    }

    #[test]
    fn folding_the_fengshui_section_is_remembered_and_swaps_in_the_best_days() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.extras().best.is_none());
        assert!(session.set_open(Section::Fengshui, false).unwrap().sheet);
        assert!(!session.set_open(Section::Fengshui, false).unwrap().any());
        let best = session
            .extras()
            .best
            .expect("Phong thủy gập thì hiện Ngày tốt nhất");
        assert_eq!(best.title, "Ngày tốt nhất tháng 12/2026");
        // Khởi động lại: vẫn gập.
        let again = open(&dir);
        assert!(!again.ui_state().fengshui_open);
    }

    #[test]
    fn a_best_day_row_selects_that_day_when_chosen() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.set_open(Section::Fengshui, false).unwrap();
        let request = good_jobs(&session.jobs()).remove(0);
        session.deliver(Done::Good(
            request,
            Ok(vec![good_day("2026-12-20", "Hoàn hảo")]),
        ));
        let row = session.extras().best.unwrap().rows.remove(0);
        assert_eq!(row.iso, "2026-12-20");
        assert!(session.select(row.iso.parse().unwrap()).selection);
        assert_eq!(
            session.selected(),
            NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
        );
        assert!(session.extras().best.unwrap().rows[0].selected);
        let _ = good_row;
    }

    #[test]
    fn without_a_network_the_detail_falls_back_to_what_the_machine_can_compute() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(matches!(session.extras().detail, DetailPart::Loading));
        let request = session
            .jobs()
            .into_iter()
            .find_map(|j| match j {
                Job::Detail(r) => Some(r),
                _ => None,
            })
            .unwrap();
        session.deliver(Done::Detail(
            request,
            Err("Không tải được xemngay.com".into()),
        ));
        match session.extras().detail {
            DetailPart::Offline { text, error } => {
                assert!(text.contains("Tiết khí:") && text.contains("Giờ hoàng đạo:"));
                assert_eq!(error, "Không tải được xemngay.com");
            }
            other => panic!("cần Offline, nhận {other:?}"),
        }
        // Lịch âm vẫn đúng.
        assert_eq!(session.sheet().lunar_line, "Ngày 4 tháng 11 âm lịch");
        // Nút làm mới xin tải lại có ép bỏ cache.
        let refresh = session.refresh();
        assert!(matches!(&refresh[0], Job::Detail(r) if r.force));
    }

    #[test]
    fn age_days_need_a_birth_date_and_follow_the_selected_month() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert_eq!(session.extras().age, AgePart::Unset);
        assert!(session.jobs().iter().all(|j| !matches!(j, Job::Age(_))));
        session
            .config
            .update(json!({ "general": { "birthDate": "1985-06-15" } }))
            .unwrap();
        assert_eq!(session.extras().age, AgePart::Loading);
        let ages: Vec<_> = session
            .jobs()
            .into_iter()
            .filter_map(|j| match j {
                Job::Age(r) => Some(r),
                _ => None,
            })
            .collect();
        assert_eq!(ages.len(), 1);
        let (birth, month) = ages[0].key;
        assert_eq!(birth, NaiveDate::from_ymd_opt(1985, 6, 15).unwrap());
        assert_eq!(month, (2026, 12));
        session.deliver(Done::Age(ages[0].clone(), Err("hết thời gian".into())));
        assert_eq!(session.extras().age, AgePart::Error("hết thời gian".into()));
        // Sang tháng khác thì tra tháng đó.
        session.select(NaiveDate::from_ymd_opt(2027, 2, 1).unwrap());
        assert!(session
            .jobs()
            .iter()
            .any(|j| matches!(j, Job::Age(r) if r.key.1 == (2027, 2))));
    }

    fn stored(dir: &tempfile::TempDir) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(dir.path().join("reminders.json")).unwrap()).unwrap()
    }

    #[test]
    fn adding_a_reminder_saves_it_in_the_existing_format_and_lists_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let changes = session.submit_form("  Họp nhóm  ", "9:5", "Mang laptop");
        assert!(changes.reminders && changes.calendar && changes.tray);
        let file = stored(&dir);
        let item = &file[0];
        assert_eq!(item["title"], "Họp nhóm");
        assert_eq!(item["date"], "2026-12-12");
        assert_eq!(item["time"], "09:05");
        assert_eq!(item["repeat"], "none");
        assert_eq!(item["note"], "Mang laptop");
        assert_eq!(item["warnings"], serde_json::json!([0]));
        let view = session.reminders_view();
        assert_eq!(view.today.len(), 1);
        assert_eq!(view.today[0].title, "Họp nhóm");
        assert!(view.upcoming.is_empty());
        // Biểu mẫu trống lại và ô nhập được đẩy lại.
        assert!(view.title.is_empty() && view.epoch > 0);
    }

    #[test]
    fn a_bad_form_shows_its_error_and_saves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.submit_form("  ", "08:00", "").reminders);
        assert!(session.reminders_view().form_error.contains("tiêu đề"));
        session.submit_form("Họp", "99", "");
        assert!(session.reminders_view().form_error.contains("HH:MM"));
        assert!(!dir.path().join("reminders.json").exists());
    }

    #[test]
    fn editing_keeps_the_series_and_changing_the_date_cancels_the_edit() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.submit_form("Uống thuốc", "07:00", "");
        let row = session.reminders_view().today.remove(0);
        let occurs: NaiveDate = row.occurs.parse().unwrap();
        assert!(session.start_edit(&row.id, occurs).reminders);
        let view = session.reminders_view();
        assert!(view.editing && view.title == "Uống thuốc" && view.info.contains("Đang sửa"));
        session.submit_form("Uống thuốc sáng", "07:30", "");
        let file = stored(&dir);
        assert_eq!(file.as_array().unwrap().len(), 1);
        assert_eq!(file[0]["title"], "Uống thuốc sáng");
        assert_eq!(file[0]["time"], "07:30");
        // Bắt đầu sửa rồi chọn ngày khác: thoát chế độ sửa.
        session.start_edit(&row.id, occurs);
        let epoch = session.reminders_view().epoch;
        let changes = session.select(NaiveDate::from_ymd_opt(2026, 12, 20).unwrap());
        assert!(changes.selection && changes.reminders);
        let view = session.reminders_view();
        assert!(!view.editing && view.epoch > epoch && view.info.starts_with("Thêm cho"));
    }

    #[test]
    fn done_is_recorded_per_occurrence_and_delete_removes_the_whole_series() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.submit_form("Giỗ", "08:00", "");
        let row = session.reminders_view().today.remove(0);
        let occurs: NaiveDate = row.occurs.parse().unwrap();
        assert!(session.set_reminder_done(&row.id, occurs, true).reminders);
        assert!(session.reminders_view().today[0].done);
        assert_eq!(
            stored(&dir)[0]["doneDates"],
            serde_json::json!(["2026-12-12"])
        );
        session.set_reminder_done(&row.id, occurs, false);
        assert!(!session.reminders_view().today[0].done);
        assert!(session.delete_reminder(&row.id).reminders);
        assert!(session.reminders_view().today.is_empty());
        assert_eq!(stored(&dir), serde_json::json!([]));
    }

    #[test]
    fn a_broken_reminders_file_is_set_aside_and_never_overwritten_silently() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("reminders.json"), "không phải json").unwrap();
        let mut session = open(&dir);
        assert!(session.reminders_view().today.is_empty());
        session.submit_form("Họp", "08:00", "");
        assert_eq!(stored(&dir).as_array().unwrap().len(), 1);
        // File hỏng cũ được giữ lại bên cạnh để người dùng cứu dữ liệu.
        let kept = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| {
                e.file_name().to_string_lossy().starts_with("reminders")
                    && e.file_name() != "reminders.json"
            })
            .count();
        assert_eq!(kept, 1);
    }

    #[test]
    fn the_tray_new_reminder_shows_the_widget_with_a_blank_form() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.is_visible("reminder"));
        let changes = session.new_reminder().unwrap();
        assert!(changes.widgets && changes.reminders);
        assert!(session.is_visible("reminder"));
    }

    fn add_with(session: &mut Session, repeat: crate::reminders::Repeat, title: &str) {
        let (cycle, calendar) = repeat_parts(repeat);
        session.set_form_repeat(cycle, calendar);
        session.submit_form(title, "08:00", "");
    }

    #[test]
    fn each_repeat_kind_finds_its_next_occurrence() {
        use crate::lunar::solar_to_lunar;
        use crate::reminders::Repeat::*;
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let today = session.today();
        for repeat in [
            Daily,
            Weekly,
            SolarMonthly,
            SolarYearly,
            LunarMonthly,
            LunarYearly,
        ] {
            add_with(&mut session, repeat, &format!("{repeat:?}"));
        }
        add_with(&mut session, None, "Một lần");
        let view = session.reminders_view();
        // Cả bảy đều rơi vào hôm nay (ngày gốc là hôm nay).
        assert_eq!(view.today.len(), 7);
        let next = |name: &str| -> NaiveDate {
            view.upcoming
                .iter()
                .find(|r| r.title == name)
                .unwrap()
                .occurs
                .parse()
                .unwrap()
        };
        assert!(view.upcoming.iter().all(|r| r.title != "Một lần"));
        assert_eq!(
            next("Daily"),
            NaiveDate::from_ymd_opt(2026, 12, 13).unwrap()
        );
        assert_eq!(
            next("Weekly"),
            NaiveDate::from_ymd_opt(2026, 12, 19).unwrap()
        );
        assert_eq!(
            next("SolarMonthly"),
            NaiveDate::from_ymd_opt(2027, 1, 12).unwrap()
        );
        assert_eq!(
            next("SolarYearly"),
            NaiveDate::from_ymd_opt(2027, 12, 12).unwrap()
        );
        let origin = solar_to_lunar(today);
        let monthly = solar_to_lunar(next("LunarMonthly"));
        assert_eq!(
            (monthly.day, monthly.month),
            (origin.day, origin.month % 12 + 1)
        );
        let yearly = solar_to_lunar(next("LunarYearly"));
        assert_eq!(
            (yearly.day, yearly.month, yearly.year),
            (origin.day, origin.month, origin.year + 1)
        );
    }

    #[test]
    fn the_repeat_and_warnings_chosen_in_the_form_are_saved_and_shown() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.reminders_view().calendar_choice);
        session.set_form_repeat(Cycle::Yearly, CalendarKind::Lunar);
        let view = session.reminders_view();
        assert!(view.calendar_choice && view.lunar && view.cycle == 4);
        session.toggle_form_warning(1440);
        session.toggle_form_warning(30);
        assert!(
            session
                .reminders_view()
                .warning_choices
                .iter()
                .filter(|c| c.2)
                .count()
                == 3
        );
        session.submit_form("Giỗ", "08:00", "");
        let file = stored(&dir);
        assert_eq!(file[0]["repeat"], "lunarYearly");
        assert_eq!(file[0]["warnings"], serde_json::json!([0, 30, 1440]));
        let row = session.reminders_view().today.remove(0);
        assert_eq!(row.warnings, "đúng giờ, 30 phút, 1 ngày");
        assert!(row.lunar && row.repeat == "năm");
        // Biểu mẫu về mặc định sau khi lưu.
        assert_eq!(session.reminders_view().cycle, 0);
    }

    #[test]
    fn a_daily_reminder_cannot_keep_warnings_measured_in_days() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.toggle_form_warning(1440);
        session.set_form_repeat(Cycle::Daily, CalendarKind::Solar);
        let view = session.reminders_view();
        assert!(view.warning_choices.iter().all(|c| c.0 < 1440));
        assert!(view
            .warning_choices
            .iter()
            .filter(|c| c.2)
            .all(|c| c.0 < 1440));
    }

    #[test]
    fn the_tabs_follow_the_settings_and_the_choice_is_remembered() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert_eq!(session.reminder_tabs().len(), 3);
        assert!(
            session
                .set_reminder_tab(ReminderTab::Modern)
                .unwrap()
                .reminders
        );
        assert_eq!(session.active_tab(), ReminderTab::Modern);
        assert_eq!(open(&dir).active_tab(), ReminderTab::Modern);
        // Tắt danh sách Kỷ niệm trong Cài đặt: tab đã nhớ rơi về Cá nhân, tab đó biến mất.
        session
            .config
            .update(json!({ "general": { "observances": { "modern": { "list": false } } } }))
            .unwrap();
        assert_eq!(session.reminder_tabs().len(), 2);
        assert_eq!(session.active_tab(), ReminderTab::Personal);
    }

    #[test]
    fn the_holiday_tabs_list_upcoming_days_and_picking_one_selects_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let rows = session.observance_rows(Group::Traditional);
        assert!(!rows.is_empty());
        // Theo thứ tự thời gian, mỗi ngày lễ một lần.
        assert!(rows.windows(2).all(|w| w[0].iso <= w[1].iso));
        let names: std::collections::HashSet<_> = rows.iter().map(|r| &r.short).collect();
        assert_eq!(names.len(), rows.len());
        let modern = session.observance_rows(Group::Modern);
        assert!(modern
            .iter()
            .all(|m| rows.iter().all(|r| r.short != m.short)));
        let pick = rows[0].iso.parse().unwrap();
        assert!(session.select(pick).selection);
        assert!(session.observance_rows(Group::Traditional)[0].selected);
    }

    static SAVED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    fn store_with(dir: &tempfile::TempDir, time: &str, warnings: Vec<u32>) -> String {
        let mut store = ReminderStore::load(dir.path().join("reminders.json"));
        store
            .add(
                crate::reminders::ReminderInput {
                    title: "Họp nhóm".into(),
                    date: "2026-12-12".into(),
                    time: time.into(),
                    repeat: crate::reminders::Repeat::None,
                    note: String::new(),
                    warnings,
                },
                at_min(8, SAVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)),
            )
            .unwrap()
            .id
    }

    fn at_min(h: u32, m: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 12)
            .unwrap()
            .and_hms_opt(h, m, 0)
            .unwrap()
    }

    #[test]
    fn a_due_reminder_raises_one_alarm_and_stays_until_dismissed() {
        let dir = tempfile::tempdir().unwrap();
        let id = store_with(&dir, "10:00", vec![0]);
        let mut session = open(&dir);
        assert!(!session.check_alarms(at_min(9, 59)).changes.alarm);
        let first = session.check_alarms(at_min(10, 0));
        assert!(first.changes.alarm && first.toasts.is_empty());
        assert_eq!(session.alarm_items().len(), 1);
        assert!(!session.check_alarms(at_min(10, 1)).changes.alarm);
        assert!(session.dismiss_alarm(Some(&id)).alarm);
        assert!(session.alarm_items().is_empty());
        assert!(!session.check_alarms(at_min(10, 2)).changes.alarm);
    }

    #[test]
    fn an_alarm_left_open_comes_back_after_reopening_the_app() {
        let dir = tempfile::tempdir().unwrap();
        store_with(&dir, "10:00", vec![0]);
        let mut session = open(&dir);
        assert!(session.check_alarms(at_min(10, 0)).changes.alarm);
        drop(session);
        let mut reopened = open(&dir);
        assert!(reopened.check_alarms(at_min(10, 5)).changes.alarm);
        assert_eq!(reopened.alarm_items().len(), 1);
    }

    #[test]
    fn snoozing_hides_the_alarm_for_five_minutes_then_brings_it_back() {
        let dir = tempfile::tempdir().unwrap();
        store_with(&dir, "10:00", vec![0]);
        let mut session = open(&dir);
        session.check_alarms(at_min(10, 0));
        assert!(session.snooze_alarm(at_min(10, 0)).alarm);
        assert!(session.alarm_items().is_empty());
        assert!(!session.check_alarms(at_min(10, 4)).changes.alarm);
        assert!(session.check_alarms(at_min(10, 5)).changes.alarm);
        assert_eq!(session.alarm_items().len(), 1);
    }

    #[test]
    fn a_missed_appointment_alarms_once_for_the_nearest_level() {
        let dir = tempfile::tempdir().unwrap();
        store_with(&dir, "10:00", vec![0, 60, 1440]);
        let mut session = open(&dir);
        let late = session.check_alarms(at_min(10, 30));
        assert!(late.changes.alarm);
        assert_eq!(session.alarm_items().len(), 1);
        assert_eq!(session.alarm_items()[0].offset, 0);
    }

    #[test]
    fn with_blocking_off_the_alarm_becomes_a_toast_and_is_not_repeated() {
        let dir = tempfile::tempdir().unwrap();
        store_with(&dir, "10:00", vec![0]);
        std::fs::write(
            dir.path().join("settings.json"),
            r#"{"general":{"blockingAlarm":false}}"#,
        )
        .unwrap();
        let mut session = open(&dir);
        let first = session.check_alarms(at_min(10, 0));
        assert_eq!(first.toasts.len(), 1);
        assert!(!first.changes.alarm && session.alarm_items().is_empty());
        assert!(session.check_alarms(at_min(10, 1)).toasts.is_empty());
        drop(session);
        assert!(open(&dir).check_alarms(at_min(10, 2)).toasts.is_empty());
    }

    #[test]
    fn when_the_window_cannot_open_the_alarm_falls_back_to_a_toast() {
        let dir = tempfile::tempdir().unwrap();
        store_with(&dir, "10:00", vec![0]);
        let mut session = open(&dir);
        session.check_alarms(at_min(10, 0));
        let (toasts, changes) = session.alarms_to_toast();
        assert_eq!(toasts.len(), 1);
        assert!(changes.alarm && session.alarm_items().is_empty());
        assert!(!session.check_alarms(at_min(10, 1)).changes.alarm);
    }

    #[test]
    fn dismissing_everything_clears_the_queue() {
        let dir = tempfile::tempdir().unwrap();
        store_with(&dir, "10:00", vec![0]);
        store_with(&dir, "10:00", vec![0]);
        let mut session = open(&dir);
        session.check_alarms(at_min(10, 0));
        assert_eq!(session.alarm_items().len(), 2);
        assert!(session.dismiss_alarm(None).alarm);
        assert!(session.alarm_items().is_empty());
    }

    #[test]
    fn the_second_hand_can_be_switched_and_is_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.clock(session.now()).second_hand);
        let changes = session.set_second_hand(false).unwrap();
        assert_eq!(
            changes,
            Changes {
                clock: true,
                ..Changes::default()
            }
        );
        assert!(!session.clock(session.now()).second_hand);
        assert!(!open(&dir).clock(at(2026, 12, 12, 9)).second_hand);
        assert!(!session.set_second_hand(false).unwrap().any());
    }

    #[test]
    fn a_face_the_app_cannot_draw_shows_minimal_and_keeps_the_saved_choice() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r#"{"clock":{"face":"mandala"}}"#,
        )
        .unwrap();
        let mut session = open(&dir);
        assert_eq!(
            session.clock(session.now()).face,
            crate::clock::Face::Minimal
        );
        session.set_second_hand(false).unwrap();
        assert_eq!(session.config().clock.face, "mandala");
    }

    #[test]
    fn the_clock_carries_the_moon_age_of_the_given_time() {
        let dir = tempfile::tempdir().unwrap();
        let session = open(&dir);
        let first = session.clock(at(2026, 12, 12, 9)).moon_age;
        let later = session.clock(at(2026, 12, 15, 9)).moon_age;
        assert!((later - first - 3.0).abs() < 0.5, "{first} {later}");
    }

    #[test]
    fn the_quick_settings_change_face_info_and_opacity_and_are_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(session.set_clock_face("luopan").unwrap().clock);
        assert_eq!(
            session.clock(session.now()).face,
            crate::clock::Face::LuoPan
        );
        assert!(!session.set_clock_face("luopan").unwrap().any());
        assert!(session.set_clock_face("không có").is_err());
        assert!(session.set_show_info(true).unwrap().clock);
        assert!(session.clock(session.now()).show_info);
        let changes = session.set_opacity("clock", 55).unwrap();
        assert!(changes.flags);
        assert_eq!(session.opacity("clock"), 55);
        assert_eq!(
            session
                .set_opacity("clock", 3)
                .map(|_| session.opacity("clock")),
            Ok(10)
        );
        let again = open(&dir);
        assert_eq!(again.clock(again.now()).face, crate::clock::Face::LuoPan);
        assert!(again.clock(again.now()).show_info);
    }

    #[test]
    fn a_settings_change_is_saved_and_keeps_edits_made_by_hand() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.set_second_hand(true).unwrap();
        // Người dùng sửa tay file trong lúc app đang chạy.
        let path = dir.path().join("settings.json");
        let mut json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        json["general"]["snapDistance"] = serde_json::json!(33);
        std::fs::write(&path, json.to_string()).unwrap();
        let (changes, _) = session
            .settings_change("tearoff", "w.opacity", "60")
            .unwrap();
        assert!(changes.flags);
        assert_eq!(session.opacity("tearoff"), 60);
        assert_eq!(session.config().general.snap_distance, 33);
        assert_eq!(open(&dir).config().general.snap_distance, 33);
    }

    #[test]
    fn size_and_color_changes_ask_every_window_to_restyle() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(
            session
                .settings_change("calendar", "w.scale", "120")
                .unwrap()
                .0
                .look
        );
        assert!(
            session
                .settings_change("calendar", "w.textColor", "#112233")
                .unwrap()
                .0
                .look
        );
        assert!(
            !session
                .settings_change("calendar", "w.locked", "on")
                .unwrap()
                .0
                .look
        );
        assert!(
            session
                .settings_change("calendar", "w.visible", "off")
                .unwrap()
                .0
                .widgets
        );
        assert!(
            session
                .settings_change("tearoff", "obs.modern.sheet", "off")
                .unwrap()
                .0
                .sheet
        );
    }

    #[test]
    fn reload_picks_up_a_hand_edit_and_a_broken_file_reports_the_error() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let path = dir.path().join("settings.json");
        let mut json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        json["widgets"]["calendar"]["scale"] = serde_json::json!(140);
        std::fs::write(&path, json.to_string()).unwrap();
        let changes = session.settings_change("", "file.reload", "").unwrap().0;
        assert!(changes.look);
        assert_eq!(session.zoom("calendar"), 1.4);
        std::fs::write(&path, "{ hỏng").unwrap();
        assert!(session.reload_config().is_err());
    }
}
