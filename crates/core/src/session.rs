//! Trạng thái của app native: một đối tượng giữ trên luồng giao diện, thay cho IPC của Tauri.
//!
//! Giờ hiện tại, thư mục dữ liệu và tỉ lệ màn hình do app truyền vào; lõi không đọc đồng hồ máy.
//! Mỗi thao tác trả về `Changes` (đã đổi gì) để app chỉ đổ lại phần bị ảnh hưởng.

use crate::alarm_queue::{lead, AlarmItem, Queue};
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
use crate::lunar::day_info;
use crate::observances::{upcoming as upcoming_observances, Group, Upcoming};
use crate::pointer::{pointer, Pointer};
use crate::reminder_form::{
    after_date_change, draft_for, due_label, has_calendar_choice, repeat_label, repeat_of,
    repeat_parts, to_input, toggle_warning, validate, warning_choices, warning_summary,
    warnings_for, CalendarKind, Cycle, Draft, CYCLES,
};
use crate::reminders::{agenda, parse_time, Occurrence, ReminderStore};
use crate::schedule::{alarm_item, due};
use crate::settings_view::{self, Context as PageContext, Effect, Group as SettingGroup, Tab};
use crate::sheet::{sheet_of, SheetView};
use crate::snap::{keep_on_screen, snap, Rect};
use crate::state::AppState;
use crate::summary::summarize;
use crate::tasks::TaskStore;
use crate::tray_menu::{tray_menu, TrayMenu, TrayState};
use crate::ui_state::{ReminderTab, Section, UiState, UiStore};
use crate::xemngay::{age::AgeMonth, DayDetail};
use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime};
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Giờ đổ chuông nhắc một ngày lễ.
const HOLIDAY_TIME: &str = "07:00";
/// Mã lịch của ngày lễ có tiền tố này, để không lẫn với nhắc nhở cá nhân.
const HOLIDAY_ID_PREFIX: &str = "ngay-le:";
/// Nhắc trước tối đa bấy nhiêu ngày (mốc cao nhất trong cài đặt).
const HOLIDAY_DAYS_AHEAD: u64 = 2;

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
    /// Việc đổi (thêm, sửa, xong, lọc hay chọn): widget Công việc và cửa sổ quản lý dựng lại.
    pub tasks: bool,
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
            || self.tasks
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
    /// Ngày lễ đã đổ chuông (mã có tiền tố, ngày). Chỉ nhớ trong phiên chạy này.
    told_holidays: BTreeSet<(String, NaiveDate)>,
    tasks: TaskStore,
    task_filter: TaskFilter,
    /// Việc đang chọn trong cửa sổ quản lý.
    task_selected: Option<String>,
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
        // Ngày sinh bị xóa tay lúc app đã tắt: bản tra cứu theo tuổi không được ở lại.
        if config.current().general.birth_date.is_none() && config.error().is_none() {
            crate::xemngay::age::forget(&env.data_dir.join("cache"));
        }
        let reminders = ReminderStore::load(env.data_dir.join("reminders.json"));
        let tasks = TaskStore::load(env.data_dir.join("tasks.json"));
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
            told_holidays: BTreeSet::new(),
            tasks,
            task_filter: TaskFilter::default(),
            task_selected: None,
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
            self.changes_since(&before)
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
        Ok(self.changes_since(&before))
    }

    /// Đổi gì so với `before`. Đổi hay bỏ ngày sinh thì bản tra cứu theo tuổi đã lưu không còn dùng.
    fn changes_since(&mut self, before: &Config) -> Changes {
        let born = before.general.birth_date != self.config().general.birth_date;
        if born {
            crate::xemngay::age::forget(&self.cache_dir());
        }
        let mut changes = diff(before, self.config());
        changes.sheet |= born;
        changes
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
        // "Hôm nay" còn hiện trên lưới tháng, danh sách nhắc nhở và ngày lễ sắp tới.
        let mut changes = Changes {
            today: true,
            tray: true,
            reminders: true,
            calendar: true,
            sheet: true,
            ..Changes::default()
        };
        if followed {
            changes.selection = self.select(now.date()).selection;
        }
        changes
    }
}

mod alarms;
mod month;
mod reminders;
mod tasks;
mod widgets;

pub use tasks::{Counted, ManagerView, SubtaskRow, TaskDetail, TaskFilter, TaskRow, TaskSection};

pub use reminders::{
    AgePart, BestPart, DetailPart, Extras, ObservanceRow, ReminderRow, RemindersView,
};

#[cfg(test)]
mod tests;
