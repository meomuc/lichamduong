//! `settings.json`: nguồn cấu hình duy nhất. Mỗi thay đổi vá lên nội dung đang có
//! trên đĩa nên phần người dùng sửa tay không bị ghi đè.

use crate::storage::write_atomic;
use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Theme đã dựng cho bản native: (mã trong `SKINS`, tên hiện trên menu khay).
pub const BUILT_SKINS: [(&str, &str); 5] = [
    ("modern", "Đơn giản"),
    ("zen", "Thiền · Liên Hoa"),
    ("bloc", "Đình Làng · Sen Gốm"),
    ("inkwash", "Thủy Mặc · Thư Họa"),
    ("qinglu", "Công Bút · Thanh Lục"),
];

pub fn is_built(skin: &str) -> bool {
    BUILT_SKINS.iter().any(|(id, _)| *id == skin)
}

/// Theme chọn được, cái đầu là mặc định; theme mới phải thêm vào đây.
pub const SKINS: [&str; 8] = [
    "modern",
    "bloc",
    "inkwash",
    "taoist",
    "vajrayana",
    "yinyang",
    "zen",
    "qinglu",
];

pub const WIDGET_KEYS: [&str; 5] = ["calendar", "tearoff", "reminder", "clock", "tasks"];
/// Mặt đồng hồ và cách xếp Bát Quái chọn được, cái đầu là mặc định.
pub const FACES: [&str; 8] = [
    "theme", "ink", "elements", "bagua", "luopan", "mandala", "zodiac", "dharma",
];
pub const BAGUA_ORDERS: [&str; 2] = ["early", "later"];

// File sửa tay có thể ghi số âm hay số lẻ: làm tròn rồi để `sanitize` kẹp,
// thay vì từ chối cả file. Ép kiểu `as` tự chặn ở biên của kiểu đích.
fn unsigned<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    f64::deserialize(d).map(|v| v.round() as u32)
}

fn signed<'de, D: Deserializer<'de>>(d: D) -> Result<i32, D::Error> {
    f64::deserialize(d).map(|v| v.round() as i32)
}

fn optional<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
    Option::<f64>::deserialize(d).map(|v| v.map(|v| v.round() as u32))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    Desktop,
    Normal,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    Glass,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct General {
    pub snap: bool,
    #[serde(deserialize_with = "unsigned")]
    pub snap_distance: u32,
    /// Đến hẹn thì phủ màn hình cho tới khi người dùng tắt.
    pub blocking_alarm: bool,
    /// `YYYY-MM-DD`, dùng cho "Xem ngày theo tuổi"; `None` là chưa nhập.
    pub birth_date: Option<String>,
    pub observances: Observances,
}

/// Hiện một nhóm ngày lễ ở đâu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    /// Trên Tờ lịch.
    pub sheet: bool,
    /// Thành một tab trong Nhắc nhở.
    pub list: bool,
    /// Đổ chuông nhắc vào ngày lễ của nhóm, theo `remind_before`. Mặc định tắt.
    #[serde(default)]
    pub remind: bool,
}

/// Mốc nhắc trước ngày lễ, theo phút: đúng ngày, 1 ngày, 2 ngày.
pub const REMIND_BEFORE: [u32; 3] = [0, 1440, 2880];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Observances {
    pub traditional: Shown,
    pub modern: Shown,
    /// Chuông nhắc ngày lễ báo trước bao nhiêu phút; mặc định 0 là đúng ngày.
    #[serde(default, deserialize_with = "unsigned")]
    pub remind_before: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Appearance {
    /// Chế độ màu và màu nhấn của theme đang dùng.
    pub theme: Theme,
    pub accent: String,
    /// Bộ theme (xem `src/shared/themes`).
    pub skin: String,
    /// Lựa chọn đã nhớ của các theme từng dùng.
    pub looks: BTreeMap<String, Look>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub theme: Theme,
    pub accent: String,
}

/// Vẻ ban đầu của mỗi theme; `accent` là sắc sáng của màu đầu tiên theme khai
/// trong `src/shared/themes` (test giao diện kiểm hai bên khớp nhau).
pub fn default_look(skin: &str) -> Look {
    let (theme, accent) = match skin {
        "bloc" => (Theme::Light, "#1f4e79"),
        "inkwash" => (Theme::Light, "#2b4c66"),
        "qinglu" => (Theme::Light, "#17508a"),
        "taoist" => (Theme::Dark, "#644806"),
        "vajrayana" => (Theme::Light, "#6d4b06"),
        "yinyang" => (Theme::Light, "#a82119"),
        "zen" => (Theme::Light, "#9c3d63"),
        _ => (Theme::Light, "#1e3a8a"),
    };
    Look {
        theme,
        accent: accent.into(),
    }
}

impl Config {
    /// Vẻ của widget: theme đã dựng dùng lựa chọn của chính nó, theme chưa dựng hiện như Đơn giản.
    pub fn shown_look(&self) -> Look {
        if is_built(&self.appearance.skin) {
            return Look {
                theme: self.appearance.theme,
                accent: self.appearance.accent.clone(),
            };
        }
        self.simple_look()
    }

    /// Vẻ của theme Đơn giản. Cửa sổ báo luôn dùng vẻ này.
    pub fn simple_look(&self) -> Look {
        self.look_of(SKINS[0])
    }

    /// Vẻ của một theme: đang dùng thì là chế độ và màu hiện tại, không thì lựa chọn đã nhớ.
    pub fn look_of(&self, skin: &str) -> Look {
        let appearance = &self.appearance;
        if appearance.skin == skin {
            return Look {
                theme: appearance.theme,
                accent: appearance.accent.clone(),
            };
        }
        appearance
            .looks
            .get(skin)
            .cloned()
            .unwrap_or_else(|| default_look(skin))
    }
}

/// Đổi theme thì cất lựa chọn của theme cũ và lấy lại lựa chọn của theme mới.
fn switch_look(base: &Config, mut patch: Value) -> Value {
    let old = &base.appearance;
    let Some(skin) = patch["appearance"]["skin"]
        .as_str()
        .filter(|skin| *skin != old.skin && SKINS.contains(skin))
        .map(str::to_owned)
    else {
        return patch;
    };
    let restored = old
        .looks
        .get(&skin)
        .cloned()
        .unwrap_or_else(|| default_look(&skin));
    let mut swap = serde_json::json!({
        "theme": restored.theme,
        "accent": restored.accent,
        "looks": { old.skin.clone(): { "theme": old.theme, "accent": old.accent } },
    });
    // Giá trị gửi kèm trong cùng thay đổi vẫn được ưu tiên.
    merge(&mut swap, patch["appearance"].take());
    patch["appearance"] = swap;
    patch
}

/// Chuyển sang theme Đơn giản thì tắt Đồng hồ và Nhắc nhở để nhẹ máy.
/// Chỉ làm lúc chuyển: người dùng bật lại thì giữ nguyên.
fn lighten(base: &Config, mut patch: Value) -> Value {
    let chooses_simple = patch["appearance"]["skin"].as_str() == Some(SKINS[0]);
    if !chooses_simple || base.appearance.skin == SKINS[0] {
        return patch;
    }
    let mut off = serde_json::json!({
        "widgets": { "reminder": { "visible": false }, "clock": { "visible": false } },
    });
    // Giá trị gửi kèm trong cùng thay đổi vẫn được ưu tiên.
    merge(&mut off, patch.take());
    off
}

/// File của bản 1.0 chỉ có một cặp chế độ và màu, dành cho theme Đơn giản.
fn upgrade_looks(mut value: Value) -> Value {
    let Some(appearance) = value.get_mut("appearance").and_then(Value::as_object_mut) else {
        return value;
    };
    if appearance.contains_key("looks") {
        return value;
    }
    let skin = appearance
        .get("skin")
        .and_then(Value::as_str)
        .filter(|skin| *skin != SKINS[0] && SKINS.contains(skin))
        .map(str::to_owned);
    let Some(skin) = skin else {
        return value;
    };
    let fallback = default_look(SKINS[0]);
    let modern = serde_json::json!({
        "theme": appearance.get("theme").cloned().unwrap_or(serde_json::json!(fallback.theme)),
        "accent": appearance.get("accent").cloned().unwrap_or(Value::String(fallback.accent)),
    });
    let look = default_look(&skin);
    appearance.insert("theme".into(), serde_json::json!(look.theme));
    appearance.insert("accent".into(), Value::String(look.accent));
    appearance.insert("looks".into(), serde_json::json!({ SKINS[0]: modern }));
    value
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    pub visible: bool,
    pub layer: Layer,
    pub locked: bool,
    pub click_through: bool,
    #[serde(deserialize_with = "unsigned")]
    pub opacity: u32,
    #[serde(deserialize_with = "optional")]
    pub hover_opacity: Option<u32>,
    #[serde(deserialize_with = "unsigned")]
    pub scale: u32,
    /// Phần trăm cỡ chữ, độc lập với `scale`.
    #[serde(deserialize_with = "unsigned")]
    pub font_scale: u32,
    /// `#rrggbb`; `None` là theo theme.
    pub text_color: Option<String>,
    pub background: Option<String>,
    /// Chiều cao cửa sổ bám theo nội dung; `height` giữ cỡ kéo tay.
    pub auto_height: bool,
    /// Pixel vật lý.
    #[serde(deserialize_with = "signed")]
    pub x: i32,
    #[serde(deserialize_with = "signed")]
    pub y: i32,
    /// Pixel logic ở scale 100%.
    #[serde(deserialize_with = "unsigned")]
    pub width: u32,
    #[serde(deserialize_with = "unsigned")]
    pub height: u32,
    /// Bề ngang người dùng kéo (pixel logic ở scale 100%); `None` là bề ngang chuẩn.
    #[serde(default, deserialize_with = "optional")]
    pub user_width: Option<u32>,
    /// Chiều cao kéo tay, chỉ dùng khi `auto_height` tắt.
    #[serde(default, deserialize_with = "optional")]
    pub user_height: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Widgets {
    pub calendar: Widget,
    pub tearoff: Widget,
    pub reminder: Widget,
    pub clock: Widget,
    pub tasks: Widget,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clock {
    /// Mặt đồng hồ; `theme` là theo theme chung.
    pub face: String,
    pub second_hand: bool,
    /// `early` là Tiên Thiên, `later` là Hậu Thiên.
    pub bagua: String,
    /// Bảng thông tin phong thủy dưới mặt đồng hồ.
    pub show_info: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub version: u32,
    pub general: General,
    pub appearance: Appearance,
    pub widgets: Widgets,
    pub clock: Clock,
}

impl Config {
    pub fn any_click_through(&self) -> bool {
        WIDGET_KEYS
            .iter()
            .any(|key| self.widget(key).is_some_and(|w| w.click_through))
    }

    pub fn widget(&self, key: &str) -> Option<&Widget> {
        match key {
            "calendar" => Some(&self.widgets.calendar),
            "tearoff" => Some(&self.widgets.tearoff),
            "reminder" => Some(&self.widgets.reminder),
            "clock" => Some(&self.widgets.clock),
            "tasks" => Some(&self.widgets.tasks),
            _ => None,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        let widget = |visible, x, width, height| Widget {
            visible,
            layer: Layer::Normal,
            locked: false,
            click_through: false,
            opacity: 100,
            hover_opacity: None,
            scale: 100,
            font_scale: 100,
            text_color: None,
            background: None,
            auto_height: true,
            x,
            y: 40,
            width,
            height,
            user_width: None,
            user_height: None,
        };
        Self {
            version: 1,
            general: General {
                snap: true,
                snap_distance: 12,
                blocking_alarm: true,
                birth_date: None,
                observances: Observances {
                    traditional: Shown {
                        sheet: true,
                        list: true,
                        remind: false,
                    },
                    modern: Shown {
                        sheet: true,
                        list: true,
                        remind: false,
                    },
                    remind_before: 0,
                },
            },
            appearance: Appearance {
                theme: Theme::Light,
                accent: "#1e3a8a".into(),
                skin: SKINS[0].into(),
                looks: BTreeMap::new(),
            },
            widgets: Widgets {
                calendar: widget(true, 40, 436, 536),
                tearoff: widget(true, 600, 356, 656),
                // Theme Đơn giản mặc định chỉ mở lịch và tờ lịch.
                reminder: widget(false, 1060, 376, 576),
                clock: widget(false, 1460, 316, 316),
                tasks: widget(false, 1060, 356, 520),
            },
            clock: Clock {
                face: FACES[0].into(),
                second_hand: true,
                bagua: BAGUA_ORDERS[0].into(),
                show_info: false,
            },
        }
    }
}

/// Đọc nội dung file (có thể thiếu trường) thành cấu hình hợp lệ.
pub fn parse(text: &str) -> Result<Config, String> {
    // Notepad và PowerShell 5.1 có thể thêm BOM khi lưu.
    let text = text.trim_start_matches('\u{feff}');
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("settings.json sai cú pháp: {e}"))?;
    if !value.is_object() {
        return Err("settings.json phải là một đối tượng JSON".into());
    }
    apply_patch(&Config::default(), upgrade_looks(value))
}

fn merge(base: &mut Value, patch: Value) {
    match (base, patch) {
        (Value::Object(base), Value::Object(patch)) => {
            for (key, value) in patch {
                merge(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, patch) => *base = patch,
    }
}

fn apply_patch(base: &Config, patch: Value) -> Result<Config, String> {
    let mut value = serde_json::to_value(base).map_err(|e| e.to_string())?;
    merge(&mut value, patch);
    serde_json::from_value(value)
        .map(sanitize)
        .map_err(|e| format!("Giá trị cấu hình không hợp lệ: {e}"))
}

fn is_hex_color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn hex_color(text: Option<String>) -> Option<String> {
    text.filter(|t| is_hex_color(t))
        .map(|t| t.to_ascii_lowercase())
}

/// Ngày sinh hợp lệ: có thật, từ 1900 đến hôm nay.
pub fn birth_date(text: &str) -> Option<NaiveDate> {
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
    let earliest = NaiveDate::from_ymd_opt(1900, 1, 1)?;
    (earliest..=chrono::Local::now().date_naive())
        .contains(&date)
        .then_some(date)
}

fn sanitize_widget(w: Widget) -> Widget {
    Widget {
        font_scale: w.font_scale.clamp(85, 130),
        text_color: hex_color(w.text_color),
        background: hex_color(w.background),
        opacity: w.opacity.clamp(10, 100),
        hover_opacity: w.hover_opacity.map(|v| v.clamp(10, 100)),
        scale: w.scale.clamp(75, 150),
        width: w.width.clamp(200, 2000),
        height: w.height.clamp(200, 2000),
        user_width: w.user_width.map(|v| v.clamp(200, 2000)),
        user_height: w.user_height.map(|v| v.clamp(200, 2000)),
        ..w
    }
}

/// Giá trị ngoài danh sách thì lấy mục đầu (mặc định).
fn one_of(value: String, known: &[&str]) -> String {
    if known.contains(&value.as_str()) {
        value
    } else {
        known[0].into()
    }
}

fn accent_or(accent: String, skin: &str) -> String {
    if is_hex_color(&accent) {
        accent.to_ascii_lowercase()
    } else {
        default_look(skin).accent
    }
}

fn sanitize(config: Config) -> Config {
    let skin = one_of(config.appearance.skin, &SKINS);
    let accent = accent_or(config.appearance.accent, &skin);
    let looks = config
        .appearance
        .looks
        .into_iter()
        .filter(|(name, _)| SKINS.contains(&name.as_str()))
        .map(|(name, look)| {
            let accent = accent_or(look.accent, &name);
            (name, Look { accent, ..look })
        })
        .collect();
    Config {
        version: 1,
        general: General {
            snap_distance: config.general.snap_distance.min(48),
            observances: Observances {
                remind_before: if REMIND_BEFORE.contains(&config.general.observances.remind_before)
                {
                    config.general.observances.remind_before
                } else {
                    0
                },
                ..config.general.observances
            },
            birth_date: config
                .general
                .birth_date
                .filter(|text| birth_date(text).is_some()),
            ..config.general
        },
        appearance: Appearance {
            accent,
            skin,
            theme: config.appearance.theme,
            looks,
        },
        widgets: Widgets {
            calendar: sanitize_widget(config.widgets.calendar),
            tearoff: sanitize_widget(config.widgets.tearoff),
            reminder: sanitize_widget(config.widgets.reminder),
            tasks: sanitize_widget(config.widgets.tasks),
            clock: Widget {
                auto_height: true,
                // Đồng hồ thu được tới 50%, các widget lịch tới 75%.
                scale: config.widgets.clock.scale.clamp(50, 150),
                ..sanitize_widget(config.widgets.clock)
            },
        },
        clock: Clock {
            face: one_of(config.clock.face, &FACES),
            bagua: one_of(config.clock.bagua, &BAGUA_ORDERS),
            ..config.clock
        },
    }
}

/// `None` khi chưa có file.
fn read(path: &Path) -> Result<Option<Config>, String> {
    match std::fs::read(path) {
        Ok(bytes) => parse(&String::from_utf8_lossy(&bytes)).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Không đọc được settings.json: {e}")),
    }
}

fn write(path: &Path, config: &Config) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
    write_atomic(path, &bytes).map_err(|e| format!("Không lưu được settings.json: {e}"))
}

pub struct ConfigStore {
    path: PathBuf,
    current: Config,
    error: Option<String>,
}

impl ConfigStore {
    /// `initial` chỉ dùng khi chưa có file.
    pub fn load(path: PathBuf, initial: impl FnOnce() -> Config) -> Self {
        let (current, error) = match read(&path) {
            Ok(Some(config)) => (config, None),
            Ok(None) => {
                let config = initial();
                let error = write(&path, &config).err();
                (config, error)
            }
            Err(error) => (Config::default(), Some(error)),
        };
        Self {
            path,
            current,
            error,
        }
    }

    fn remember<T>(&mut self, result: Result<T, String>) -> Result<T, String> {
        self.error = result.as_ref().err().cloned();
        result
    }

    pub fn current(&self) -> &Config {
        &self.current
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Thay đổi luôn có hiệu lực trong bộ nhớ, kể cả khi trả lỗi vì file hỏng
    /// hay không ghi được: người dùng vẫn phải ẩn hay mở khóa được widget.
    pub fn update(&mut self, patch: Value) -> Result<Config, String> {
        let (base, broken) = match read(&self.path) {
            Ok(disk) => (disk.unwrap_or_else(|| self.current.clone()), None),
            Err(error) => (self.current.clone(), Some(error)),
        };
        // Patch sai không phải lỗi của file nên không ghi vào `error`.
        let next = apply_patch(&base, switch_look(&base, lighten(&base, patch)))?;
        self.current = next.clone();
        let saved = match broken {
            Some(error) => Err(error),
            None => write(&self.path, &next),
        };
        self.remember(saved)?;
        Ok(next)
    }

    pub fn reload(&mut self) -> Result<Config, String> {
        let disk = read(&self.path);
        if let Some(config) = self.remember(disk)? {
            self.current = config;
        }
        Ok(self.current.clone())
    }
}

/// Lần đầu chạy sau khi nâng cấp: chuyển vị trí, cỡ và ghim của bản cũ sang `settings.json`.
pub fn import_previous(data_dir: &Path, scale_at: impl Fn(i32, i32) -> f64) {
    let read = |name: &str| std::fs::read_to_string(data_dir.join(name)).ok();
    let (state, pinned) = (read(".window-state.json"), read("pinned.json"));
    if state.is_some() || pinned.is_some() {
        // Đã có `settings.json` thì `load` chỉ đọc, không gọi `migrate`.
        ConfigStore::load(data_dir.join("settings.json"), || {
            migrate(state.as_deref(), pinned.as_deref(), scale_at)
        });
    }
}

/// Dữ liệu của bản cũ: `.window-state.json` và `pinned.json`.
fn migrate(
    window_state: Option<&str>,
    pinned: Option<&str>,
    scale_at: impl Fn(i32, i32) -> f64,
) -> Config {
    let state: Value = window_state
        .and_then(|t| serde_json::from_str(t).ok())
        .unwrap_or_default();
    let pinned: Vec<String> = pinned
        .and_then(|t| serde_json::from_str(t).ok())
        .unwrap_or_default();
    // Có dấu vết bản cũ thì đây là nâng cấp: bản cũ luôn mở đủ bốn widget.
    let upgrading = state.is_object() || !pinned.is_empty();
    let mut patch = serde_json::Map::new();
    for key in WIDGET_KEYS {
        let label = format!("widget-{key}");
        let mut widget = serde_json::Map::new();
        if upgrading {
            widget.insert("visible".into(), true.into());
        }
        if let Some(old) = state.get(&label) {
            for field in ["x", "y"] {
                if let Some(v) = old.get(field).and_then(Value::as_i64) {
                    widget.insert(field.into(), v.into());
                }
            }
            // Bản cũ lưu kích thước vật lý, cấu hình mới dùng pixel logic. Mỗi
            // màn hình có tỉ lệ riêng nên lấy theo chỗ widget đang đứng.
            let at = |field: &str| old.get(field).and_then(Value::as_i64).unwrap_or(0) as i32;
            let scale_factor = scale_at(at("x"), at("y"));
            for field in ["width", "height"] {
                if let Some(v) = old.get(field).and_then(Value::as_f64) {
                    widget.insert(field.into(), ((v / scale_factor).round() as u64).into());
                }
            }
        }
        if pinned.contains(&label) {
            widget.insert("layer".into(), "top".into());
        }
        patch.insert(key.into(), widget.into());
    }
    let defaults = Config::default();
    apply_patch(&defaults, serde_json::json!({ "widgets": patch })).unwrap_or(defaults)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn store(content: Option<&str>) -> (tempfile::TempDir, ConfigStore) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        if let Some(text) = content {
            std::fs::write(&path, text).unwrap();
        }
        let store = ConfigStore::load(path, Config::default);
        (dir, store)
    }

    fn on_disk(store: &ConfigStore) -> Config {
        parse(&std::fs::read_to_string(store.path()).unwrap()).unwrap()
    }

    #[test]
    fn only_the_clock_can_shrink_to_half_size() {
        let c = parse(r#"{"widgets":{"clock":{"scale":50},"tearoff":{"scale":50}}}"#).unwrap();
        assert_eq!(c.widgets.clock.scale, 50);
        assert_eq!(c.widgets.tearoff.scale, 75);
        let c =
            parse(r#"{"widgets":{"clock":{"scale":10},"calendar":{"userWidth":99999}}}"#).unwrap();
        assert_eq!(c.widgets.clock.scale, 50);
        assert_eq!(c.widgets.calendar.user_width, Some(2000));
        assert_eq!(c.widgets.calendar.user_height, None);
    }

    #[test]
    fn each_theme_keeps_its_own_look_and_an_unused_one_shows_its_default() {
        let mut config = Config::default();
        config.appearance.skin = "bloc".into();
        config.appearance.theme = Theme::Dark;
        config.appearance.accent = "#6b3e1f".into();
        let zen = Look {
            theme: Theme::Glass,
            accent: "#4a5d4e".into(),
        };
        config.appearance.looks.insert("zen".into(), zen.clone());
        assert_eq!(config.look_of("bloc").accent, "#6b3e1f");
        assert_eq!(config.look_of("bloc").theme, Theme::Dark);
        assert_eq!(config.look_of("zen"), zen);
        assert_eq!(config.look_of("modern"), default_look("modern"));
    }

    #[test]
    fn each_theme_remembers_its_own_mode_and_accent() {
        let (_dir, mut s) = store(None);
        s.update(json!({ "appearance": { "theme": "dark", "accent": "#b91c1c" } }))
            .unwrap();

        // Theme chưa từng chọn thì mở bằng vẻ mặc định của nó.
        let c = s
            .update(json!({ "appearance": { "skin": "taoist" } }))
            .unwrap();
        assert_eq!(c.appearance.theme, Theme::Dark);
        assert_eq!(c.appearance.accent, "#644806");
        s.update(json!({ "appearance": { "theme": "light", "accent": "#9c2416" } }))
            .unwrap();

        let c = s
            .update(json!({ "appearance": { "skin": "modern" } }))
            .unwrap();
        assert_eq!(
            (c.appearance.theme, c.appearance.accent.as_str()),
            (Theme::Dark, "#b91c1c")
        );
        let c = s
            .update(json!({ "appearance": { "skin": "taoist" } }))
            .unwrap();
        assert_eq!(
            (c.appearance.theme, c.appearance.accent.as_str()),
            (Theme::Light, "#9c2416")
        );
        assert_eq!(on_disk(&s), c);
    }

    #[test]
    fn upgrading_keeps_the_look_that_was_on_screen() {
        // Bản 1.0 chỉ có một cặp chế độ và màu, dành cho theme Đơn giản.
        let old = |skin: &str| {
            parse(&format!(
                r##"{{"appearance":{{"theme":"light","accent":"#b91c1c","skin":"{skin}"}}}}"##
            ))
            .unwrap()
            .appearance
        };
        let taoist = old("taoist");
        assert_eq!(
            (taoist.theme, taoist.accent.as_str()),
            (Theme::Dark, "#644806")
        );
        assert_eq!(taoist.looks["modern"].accent, "#b91c1c");
        assert_eq!(old("bloc").accent, "#1f4e79");
        let modern = old("modern");
        assert_eq!(
            (modern.theme, modern.accent.as_str()),
            (Theme::Light, "#b91c1c")
        );
    }

    #[test]
    fn remembered_looks_are_cleaned_up() {
        let c = parse(
            r#"{"appearance":{"looks":{"bloc":{"theme":"dark","accent":"red"},"other":{"theme":"light","accent":"x"}}}}"#,
        )
        .unwrap();
        assert_eq!(c.appearance.looks.len(), 1);
        assert_eq!(c.appearance.looks["bloc"].accent, "#1f4e79");
    }

    #[test]
    fn first_run_writes_the_defaults() {
        let (_dir, s) = store(None);
        assert_eq!(on_disk(&s), Config::default());
        assert_eq!(s.error(), None);
    }

    #[test]
    fn missing_fields_come_from_the_defaults_of_that_widget() {
        let c = parse(r#"{"widgets":{"tearoff":{"opacity":50}}}"#).unwrap();
        assert_eq!(c.widgets.tearoff.opacity, 50);
        assert_eq!(c.widgets.tearoff.width, 356);
        assert_eq!(c.widgets.calendar, Config::default().widgets.calendar);
    }

    #[test]
    fn settings_saved_before_the_clock_existed_get_its_defaults() {
        let c = parse(r#"{"widgets":{"calendar":{"x":5}}}"#).unwrap();
        assert!(WIDGET_KEYS.contains(&"clock"));
        assert_eq!(c.widget("clock"), Some(&Config::default().widgets.clock));
        assert_eq!((c.widgets.clock.width, c.widgets.clock.height), (316, 316));
        assert_eq!(c.clock, Config::default().clock);
        // Mặc định chỉ còn mặt tròn.
        assert!(!c.clock.show_info);
        let shown = parse(r#"{"clock":{"showInfo":true}}"#).unwrap();
        assert!(shown.clock.show_info);
        // Đồng hồ luôn cao theo nội dung vì không có công tắc cho nó.
        let fixed = parse(r#"{"widgets":{"clock":{"autoHeight":false}}}"#).unwrap();
        assert!(fixed.widgets.clock.auto_height);
        assert_eq!(
            (c.clock.face.as_str(), c.clock.bagua.as_str()),
            ("theme", "early")
        );
        assert_eq!(
            parse(r#"{"clock":{"face":"ink"}}"#).unwrap().clock.face,
            "ink"
        );
        assert!(c.clock.second_hand);
    }

    #[test]
    fn clock_choices_are_limited_to_the_known_ones() {
        let c = parse(r#"{"clock":{"face":"luopan","secondHand":false,"bagua":"later"}}"#).unwrap();
        assert_eq!(
            (c.clock.face.as_str(), c.clock.bagua.as_str()),
            ("luopan", "later")
        );
        assert!(!c.clock.second_hand);
        let mandala = parse(r#"{"clock":{"face":"mandala"}}"#).unwrap();
        assert_eq!(mandala.clock.face, "mandala");
        let dharma = parse(r#"{"clock":{"face":"dharma"}}"#).unwrap();
        assert_eq!(dharma.clock.face, "dharma");
        let zodiac = parse(r#"{"clock":{"face":"zodiac"}}"#).unwrap();
        assert_eq!(zodiac.clock.face, "zodiac");

        let c = parse(r#"{"clock":{"face":"<img>","bagua":"x"}}"#).unwrap();
        assert_eq!(c.clock, Config::default().clock);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let c = parse(
            r#"{"general":{"snapDistance":999},"appearance":{"accent":"đỏ"},
                "widgets":{"calendar":{"opacity":0,"scale":500,"hoverOpacity":300,"width":1}}}"#,
        )
        .unwrap();
        assert_eq!(c.general.snap_distance, 48);
        assert_eq!(c.appearance.accent, "#1e3a8a");
        let w = c.widgets.calendar;
        assert_eq!(
            (w.opacity, w.scale, w.hover_opacity, w.width),
            (10, 150, Some(100), 200)
        );
    }

    #[test]
    fn only_a_plausible_birth_date_is_kept() {
        let birth = |value: &str| {
            parse(&json!({"general":{"birthDate": value}}).to_string())
                .unwrap()
                .general
                .birth_date
        };
        assert_eq!(birth("1985-06-15").as_deref(), Some("1985-06-15"));
        for bad in ["", "15/06/1985", "1985-02-30", "1899-12-31", "2999-01-01"] {
            assert_eq!(birth(bad), None, "{bad}");
        }
        assert_eq!(Config::default().general.birth_date, None);
    }

    #[test]
    fn observance_switches_default_on_and_change_one_at_a_time() {
        // File của bản cũ không có mục này.
        let old = parse(r#"{ "general": { "snap": false } }"#).unwrap();
        let all = Shown {
            sheet: true,
            list: true,
            remind: false,
        };
        assert_eq!(old.general.observances.traditional, all);
        assert_eq!(old.general.observances.modern, all);
        let patch =
            serde_json::json!({ "general": { "observances": { "modern": { "list": false } } } });
        let new = apply_patch(&old, patch).unwrap().general.observances;
        assert!(!new.modern.list && new.modern.sheet && new.traditional.list);
    }

    #[test]
    fn holiday_reminders_are_off_and_remind_on_the_day_by_default() {
        let config = Config::default();
        assert!(!config.general.observances.traditional.remind);
        assert!(!config.general.observances.modern.remind);
        assert_eq!(config.general.observances.remind_before, 0);
        // File của bản cũ không có các mục này: vẫn tắt và báo đúng ngày.
        let old = parse(r#"{ "general": { "observances": { "traditional": { "sheet": true, "list": true } } } }"#).unwrap();
        assert!(!old.general.observances.traditional.remind);
        assert_eq!(old.general.observances.remind_before, 0);
    }

    #[test]
    fn the_remind_lead_keeps_only_the_offered_choices() {
        let (_dir, mut s) = store(None);
        for (sent, kept) in [(1440, 1440), (2880, 2880), (0, 0), (999, 0), (-5, 0)] {
            let patch = json!({ "general": { "observances": { "remindBefore": sent } } });
            let c = s.update(patch).unwrap();
            assert_eq!(c.general.observances.remind_before, kept, "gửi {sent}");
        }
    }

    #[test]
    fn the_birth_date_can_be_removed_again() {
        let (_dir, mut s) = store(None);
        s.update(json!({"general":{"birthDate":"1985-06-15"}}))
            .unwrap();
        let c = s.update(json!({"general":{"birthDate":null}})).unwrap();
        assert_eq!(c.general.birth_date, None);
        assert_eq!(on_disk(&s), c);
    }

    #[test]
    fn patch_changes_only_its_fields_and_keeps_manual_edits() {
        let (_dir, mut s) = store(None);
        std::fs::write(s.path(), r##"{"appearance":{"accent":"#aa0000"}}"##).unwrap();
        let c = s
            .update(json!({"widgets":{"reminder":{"locked":true}}}))
            .unwrap();
        assert!(c.widgets.reminder.locked);
        assert_eq!(c.appearance.accent, "#aa0000");
        assert_eq!(on_disk(&s), c);
    }

    #[test]
    fn a_patch_can_switch_hover_opacity_off() {
        let (_dir, mut s) = store(Some(r#"{"widgets":{"calendar":{"hoverOpacity":80}}}"#));
        let c = s
            .update(json!({"widgets":{"calendar":{"hoverOpacity":null}}}))
            .unwrap();
        assert_eq!(c.widgets.calendar.hover_opacity, None);
    }

    #[test]
    fn invalid_patches_are_rejected() {
        let (_dir, mut s) = store(None);
        assert!(s.update(json!({"appearance":{"theme":"neon"}})).is_err());
        assert_eq!(on_disk(&s), Config::default());
    }

    #[test]
    fn broken_file_is_reported_and_never_overwritten() {
        let (_dir, mut s) = store(Some("{ hỏng"));
        assert!(s.error().is_some());
        assert!(s.update(json!({"general":{"snap":false}})).is_err());
        assert!(s.reload().is_err());
        assert_eq!(std::fs::read_to_string(s.path()).unwrap(), "{ hỏng");
        std::fs::write(s.path(), r#"{"general":{"snap":false}}"#).unwrap();
        assert!(!s.reload().unwrap().general.snap);
        assert_eq!(s.error(), None);
    }

    #[test]
    fn a_broken_file_still_lets_changes_apply_until_it_is_fixed() {
        let (_dir, mut s) = store(Some("{ hỏng"));
        assert!(s
            .update(json!({"widgets":{"calendar":{"visible":false}}}))
            .is_err());
        assert!(!s.current().widgets.calendar.visible);
        assert_eq!(std::fs::read_to_string(s.path()).unwrap(), "{ hỏng");
    }

    #[test]
    fn font_and_colors_are_validated_and_default_to_the_theme() {
        let d = Config::default().widgets.calendar;
        assert_eq!(
            (d.font_scale, d.text_color, d.background),
            (100, None, None)
        );
        let c = parse(
            r##"{"widgets":{"calendar":{"fontScale":300,"textColor":"#AABBCC","background":"red"},
                           "tearoff":{"fontScale":10,"background":"#112233"}}}"##,
        )
        .unwrap();
        let calendar = c.widgets.calendar;
        assert_eq!(calendar.font_scale, 130);
        assert_eq!(calendar.text_color.as_deref(), Some("#aabbcc"));
        assert_eq!(calendar.background, None);
        let tearoff = c.widgets.tearoff;
        assert_eq!(tearoff.font_scale, 85);
        assert_eq!(tearoff.background.as_deref(), Some("#112233"));
    }

    #[test]
    fn widget_height_follows_content_unless_turned_off() {
        assert!(Config::default().widgets.reminder.auto_height);
        let c = parse(r#"{"widgets":{"reminder":{"autoHeight":false}}}"#).unwrap();
        assert!(!c.widgets.reminder.auto_height);
        assert!(c.widgets.calendar.auto_height);
    }

    #[test]
    fn appointments_block_the_screen_unless_turned_off() {
        assert!(Config::default().general.blocking_alarm);
        let c = parse(r#"{"general":{"blockingAlarm":false}}"#).unwrap();
        assert!(!c.general.blocking_alarm);
    }

    #[test]
    fn ink_wash_and_mineral_landscape_are_built_with_their_approved_accents() {
        for (skin, accent) in [("inkwash", "#2b4c66"), ("qinglu", "#17508a")] {
            assert!(is_built(skin), "{skin}");
            assert_eq!(default_look(skin).accent, accent, "{skin}");
            assert_eq!(default_look(skin).theme, Theme::Light, "{skin}");
        }
    }

    #[test]
    fn only_known_themes_can_be_chosen() {
        assert_eq!(Config::default().appearance.skin, "modern");
        let skin = |name: &str| {
            parse(&format!(r#"{{"appearance":{{"skin":"{name}"}}}}"#))
                .unwrap()
                .appearance
                .skin
        };
        assert_eq!(skin("bloc"), "bloc");
        assert_eq!(skin("inkwash"), "inkwash");
        assert_eq!(skin("taoist"), "taoist");
        assert_eq!(skin("vajrayana"), "vajrayana");
        assert_eq!(skin("yinyang"), "yinyang");
        assert_eq!(skin("zen"), "zen");
        assert_eq!(skin("qinglu"), "qinglu");
        assert_eq!(skin("neon"), "modern");
        assert_eq!(skin("../x"), "modern");
    }

    #[test]
    fn a_byte_order_mark_is_accepted() {
        let c = parse("\u{feff}{\"general\":{\"snap\":false}}").unwrap();
        assert!(!c.general.snap);
    }

    #[test]
    fn negative_and_fractional_numbers_are_clamped_not_rejected() {
        let c = parse(
            r#"{"general":{"snapDistance":-1},
                "widgets":{"calendar":{"opacity":-5,"scale":80.4,"hoverOpacity":55.6,"x":10.7}}}"#,
        )
        .unwrap();
        let w = c.widgets.calendar;
        assert_eq!(c.general.snap_distance, 0);
        assert_eq!(
            (w.opacity, w.scale, w.hover_opacity, w.x),
            (10, 80, Some(56), 11)
        );
    }

    fn shown(config: &Config) -> [bool; 5] {
        WIDGET_KEYS.map(|key| config.widget(key).is_some_and(|w| w.visible))
    }

    #[test]
    fn a_fresh_install_opens_only_the_calendar_and_the_sheet() {
        assert_eq!(shown(&Config::default()), [true, true, false, false, false]);
    }

    #[test]
    fn choosing_the_simple_theme_switches_the_clock_and_reminders_off_once() {
        let (_dir, mut s) = store(None);
        let every =
            json!({ "widgets": { "reminder": { "visible": true }, "clock": { "visible": true } } });
        s.update(every.clone()).unwrap();
        s.update(json!({ "appearance": { "skin": "bloc" } }))
            .unwrap();
        assert_eq!(shown(s.current()), [true, true, true, true, false]);
        s.update(json!({ "appearance": { "skin": "modern" } }))
            .unwrap();
        assert_eq!(shown(s.current()), [true, true, false, false, false]);
        // Bật lại bằng tay thì giữ, kể cả khi chọn lại đúng theme đang dùng.
        s.update(every).unwrap();
        s.update(json!({ "appearance": { "skin": "modern" } }))
            .unwrap();
        assert_eq!(shown(s.current()), [true, true, true, true, false]);
        // Giá trị gửi kèm cùng lượt được ưu tiên.
        s.update(json!({ "appearance": { "skin": "bloc" } }))
            .unwrap();
        s.update(json!({ "appearance": { "skin": "modern" }, "widgets": { "clock": { "visible": true } } }))
            .unwrap();
        assert_eq!(shown(s.current()), [true, true, false, true, false]);
    }

    #[test]
    fn the_first_start_after_upgrading_imports_the_old_positions_and_pins() {
        let dir = tempfile::tempdir().unwrap();
        let state = r#"{"widget-tearoff":{"x":600,"y":50,"width":445,"height":820}}"#;
        std::fs::write(dir.path().join(".window-state.json"), state).unwrap();
        std::fs::write(dir.path().join("pinned.json"), r#"["widget-reminder"]"#).unwrap();
        import_previous(dir.path(), |_, _| 1.25);
        let store = ConfigStore::load(dir.path().join("settings.json"), Config::default);
        let t = &store.current().widgets.tearoff;
        assert_eq!((t.x, t.y, t.width, t.height), (600, 50, 356, 656));
        assert_eq!(store.current().widgets.reminder.layer, Layer::Top);
    }

    #[test]
    fn old_files_never_overwrite_settings_and_nothing_is_written_without_them() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        import_previous(dir.path(), |_, _| 1.0);
        assert!(!file.exists());
        std::fs::write(&file, "{}").unwrap();
        std::fs::write(dir.path().join("pinned.json"), r#"["widget-clock"]"#).unwrap();
        import_previous(dir.path(), |_, _| 1.0);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{}");
    }

    #[test]
    fn upgrading_from_the_old_version_keeps_every_widget_open() {
        let state = r#"{ "widget-clock": { "x": 10, "y": 10 } }"#;
        assert_eq!(shown(&migrate(Some(state), None, |_, _| 1.0)), [true; 5]);
        assert_eq!(migrate(None, None, |_, _| 1.0), Config::default());
    }

    #[test]
    fn migrates_positions_sizes_and_pins_from_the_previous_version() {
        let state = r#"{"widget-tearoff":{"x":600,"y":50,"width":445,"height":820}}"#;
        let c = migrate(Some(state), Some(r#"["widget-reminder"]"#), |_, _| 1.25);
        let t = &c.widgets.tearoff;
        assert_eq!((t.x, t.y, t.width, t.height), (600, 50, 356, 656));
        assert_eq!(c.widgets.reminder.layer, Layer::Top);
        assert_eq!(c.widgets.calendar, Config::default().widgets.calendar);
        assert_eq!(migrate(Some("rác"), None, |_, _| 1.0), Config::default());
    }

    #[test]
    fn migration_uses_the_scale_of_the_screen_each_widget_is_on() {
        let state = r#"{"widget-tearoff":{"x":4185,"y":427,"width":356,"height":656},
                        "widget-calendar":{"x":40,"y":40,"width":545,"height":670}}"#;
        let c = migrate(Some(state), None, |x, _| if x >= 3440 { 1.0 } else { 1.25 });
        let size = |w: &Widget| (w.width, w.height);
        assert_eq!(size(&c.widgets.tearoff), (356, 656));
        assert_eq!(size(&c.widgets.calendar), (436, 536));
    }
}
