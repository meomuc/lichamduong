//! Trang Cài đặt dạng dữ liệu: lõi dựng các nhóm hàng điều khiển từ cấu hình, giao diện chỉ vẽ.
//! Mỗi thay đổi trở thành một bản vá JSON đi qua `ConfigStore::update` (đọc lại file, trộn, kẹp, ghi).

use crate::clock::FACE_CHOICES;
use crate::config::{
    default_look, is_built, Config, Layer, BUILT_SKINS, REMIND_BEFORE, SKINS, WIDGET_KEYS,
};
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    General,
    Appearance,
    Widget,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Toggle,
    Choice,
    /// Thẻ chọn theme; `options` là các theme đã dựng.
    Themes,
    Slider,
    Color,
    Action,
    /// Ô gõ chữ; `selected` là chữ hiện có, "" là xóa.
    Text,
    /// Ghi chú tĩnh, không điều khiển được.
    Note,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub id: String,
    pub kind: Kind,
    pub label: String,
    pub hint: String,
    pub on: bool,
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub unit: &'static str,
    /// Giá trị đang chọn của `Choice` và `Color` (`""` là "Theo theme").
    pub selected: String,
    /// (giá trị, nhãn) của `Choice`, hoặc màu gợi ý của `Color`.
    pub options: Vec<(String, String)>,
    pub error: String,
}

impl Row {
    fn new(id: &str, kind: Kind, label: &str) -> Self {
        Self {
            id: id.into(),
            kind,
            label: label.into(),
            hint: String::new(),
            on: false,
            value: 0,
            min: 0,
            max: 0,
            step: 1,
            unit: "",
            selected: String::new(),
            options: Vec::new(),
            error: String::new(),
        }
    }

    fn hint(mut self, hint: &str) -> Self {
        self.hint = hint.into();
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub title: String,
    pub rows: Vec<Row>,
}

/// Việc app phải làm thêm ngoài việc vá cấu hình.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    None,
    Autostart(bool),
    OpenFile,
    Reload,
    /// Mở hộp chọn màu của Windows cho hàng này.
    PickColor(String),
}

/// Thứ lõi không tự biết: trạng thái khởi động cùng Windows và đường dẫn file.
#[derive(Debug, Clone, Default)]
pub struct Context {
    pub autostart: bool,
    pub path: String,
}

pub const WIDGETS: [(&str, &str); 5] = [
    ("calendar", "Lịch tổng quan"),
    ("tearoff", "Tờ lịch"),
    ("reminder", "Nhắc nhở"),
    ("clock", "Đồng hồ"),
    ("tasks", "Công việc"),
];

/// Mốc nhắc ngày lễ, theo phút trước 7 giờ sáng của ngày lễ.
const REMIND_CHOICES: [(&str, &str); 3] = [
    ("0", "Đúng ngày"),
    ("1440", "1 ngày trước"),
    ("2880", "2 ngày trước"),
];

const LAYERS: [(&str, &str); 3] = [
    ("desktop", "Gắn desktop"),
    ("normal", "Bình thường"),
    ("top", "Trên cùng"),
];

const BACKGROUNDS: [(&str, &str); 6] = [
    ("#fce7f3", "Hồng phấn"),
    ("#fef3c7", "Vàng kem"),
    ("#dcfce7", "Xanh bạc hà"),
    ("#dbeafe", "Xanh da trời"),
    ("#172554", "Xanh đêm"),
    ("#1f2937", "Than chì"),
];

const TEXT_COLORS: [(&str, &str); 4] = [
    ("#0f172a", "Đen mực"),
    ("#ffffff", "Trắng"),
    ("#1e3a8a", "Xanh chàm"),
    ("#78350f", "Nâu"),
];

fn layer_hint(layer: Layer) -> &'static str {
    match layer {
        Layer::Desktop => "Nằm dưới mọi cửa sổ và vẫn hiện khi nhấn Win+D.",
        Layer::Normal => "Xếp lớp như một cửa sổ thông thường.",
        Layer::Top => "Luôn nổi trên các cửa sổ khác.",
    }
}

fn layer_id(layer: Layer) -> &'static str {
    match layer {
        Layer::Desktop => "desktop",
        Layer::Normal => "normal",
        Layer::Top => "top",
    }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(a, b)| ((*a).into(), (*b).into()))
        .collect()
}

fn toggle(id: &str, label: &str, on: bool) -> Row {
    Row {
        on,
        ..Row::new(id, Kind::Toggle, label)
    }
}

fn slider(id: &str, label: &str, value: u32, range: (i32, i32, i32), unit: &'static str) -> Row {
    Row {
        value: value as i32,
        min: range.0,
        max: range.1,
        step: range.2,
        unit,
        ..Row::new(id, Kind::Slider, label)
    }
}

fn color(id: &str, label: &str, value: Option<&str>, swatches: &[(&str, &str)]) -> Row {
    Row {
        selected: value.unwrap_or("").to_lowercase(),
        options: pairs(swatches),
        ..Row::new(id, Kind::Color, label)
    }
}

fn action(id: &str, label: &str) -> Row {
    Row::new(id, Kind::Action, label)
}

const THEMES: [(&str, &str); 3] = [("light", "Sáng"), ("dark", "Tối"), ("glass", "Trong mờ")];

/// Màu nhấn gợi ý của một theme; màu đầu là màu mặc định.
fn accents(skin: &str) -> &'static [(&'static str, &'static str)] {
    match skin {
        "zen" => &[
            ("#9c3d63", "Sen hồng"),
            ("#4a5d4e", "Xanh rêu"),
            ("#7a5205", "Hoàng y"),
            ("#2c5a78", "Lam đêm"),
        ],
        "bloc" => &[
            ("#1f4e79", "Men lam"),
            ("#6b3e1f", "Gỗ lim"),
            ("#2d6355", "Men ngọc"),
            ("#45382c", "Mực nho"),
        ],
        "inkwash" => &[
            ("#2b4c66", "Hoa thanh"),
            ("#080808", "Mực đen"),
            ("#7a4a24", "Đại giả"),
            ("#2f5d50", "Thạch lục"),
        ],
        "qinglu" => &[
            ("#17508a", "Thạch thanh"),
            ("#135c3d", "Thạch lục"),
            ("#a4231a", "Chu sa"),
            ("#7a4a1e", "Giả thạch"),
        ],
        _ => &ACCENTS,
    }
}

/// Theme đang hiện trên widget: theme chưa dựng hiện như Đơn giản.
fn shown_skin(config: &Config) -> &str {
    let skin = config.appearance.skin.as_str();
    if is_built(skin) {
        skin
    } else {
        SKINS[0]
    }
}

const ACCENTS: [(&str, &str); 6] = [
    ("#1e3a8a", "Xanh chàm"),
    ("#a62c21", "Đỏ son"),
    ("#166534", "Xanh lục"),
    ("#6d4b06", "Nâu đồng"),
    ("#4a5d4e", "Xanh rêu"),
    ("#6b21a8", "Tím"),
];

/// "15/06/1985" → "1985-06-15", hoặc `None` khi gõ dở, không có thật, trước 1900 hay sau hôm nay.
pub fn parse_birth_input(text: &str, today: chrono::NaiveDate) -> Option<String> {
    let parts: Vec<&str> = text.trim().split('/').collect();
    let [d, m, y] = parts[..] else { return None };
    if y.len() != 4 || d.len() > 2 || m.len() > 2 {
        return None;
    }
    let date = chrono::NaiveDate::from_ymd_opt(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)?;
    let earliest = chrono::NaiveDate::from_ymd_opt(1900, 1, 1)?;
    (earliest..=today)
        .contains(&date)
        .then(|| date.format("%Y-%m-%d").to_string())
}

fn birth_text(iso: Option<&str>) -> String {
    iso.map(|s| s.split('-').rev().collect::<Vec<_>>().join("/"))
        .unwrap_or_default()
}

fn appearance_page(config: &Config) -> Vec<Group> {
    let shown = shown_skin(config);
    let look = config.shown_look();
    let mode = match look.theme {
        crate::config::Theme::Light => "light",
        crate::config::Theme::Dark => "dark",
        crate::config::Theme::Glass => "glass",
    };
    let name = BUILT_SKINS
        .iter()
        .find(|(id, _)| *id == shown)
        .map_or("", |(_, name)| name);
    let note = if !is_built(&config.appearance.skin) {
        "Theme đã chọn chưa có trong bản này, đang hiện tạm theme Đơn giản. Lựa chọn của bạn vẫn được giữ."
    } else if shown == SKINS[0] {
        "Đổi theme không làm dời widget. Mỗi theme nhớ chế độ màu và màu nhấn riêng. Theme Đơn giản chỉ mở Lịch tổng quan và Tờ lịch: Đồng hồ và Nhắc nhở được tắt khi chuyển sang theme này; bật lại trong Từng widget hoặc menu khay."
    } else {
        "Đổi theme không làm dời widget. Mỗi theme nhớ chế độ màu và màu nhấn riêng."
    };
    let themes = vec![
        Row {
            selected: config.appearance.skin.clone(),
            options: pairs(&BUILT_SKINS),
            ..Row::new("appearance.skin", Kind::Themes, "Theme")
        },
        Row::new("appearance.note", Kind::Note, note),
    ];
    let colors = vec![
        Row {
            selected: mode.into(),
            options: pairs(&THEMES),
            ..Row::new("appearance.theme", Kind::Choice, "Chế độ màu")
                .hint(&format!("Áp cho các widget theo theme {name}."))
        },
        color(
            "appearance.accent",
            "Màu nhấn",
            Some(&look.accent),
            accents(shown),
        )
        .hint("Màu khó đọc sẽ được tự chỉnh đậm nhạt."),
    ];
    vec![
        Group {
            title: "Theme".into(),
            rows: themes,
        },
        Group {
            title: "Màu sắc".into(),
            rows: colors,
        },
    ]
}

/// Mặt đồng hồ: nằm ở trang Từng widget > Đồng hồ.
fn clock_face_row(config: &Config) -> Row {
    let saved_face = config.clock.face.as_str();
    let known = FACE_CHOICES.iter().any(|(id, _)| *id == saved_face);
    let face = Row {
        selected: if known {
            saved_face.into()
        } else {
            String::new()
        },
        options: pairs(&FACE_CHOICES),
        ..Row::new("clock.face", Kind::Choice, "Mặt đồng hồ")
    };
    if known {
        face
    } else {
        face.hint(
            "Mặt đã chọn chưa có trong bản này, đang hiện tạm mặt Tối giản; lựa chọn được giữ.",
        )
    }
}

fn general(config: &Config, ctx: &Context) -> Vec<Group> {
    let g = &config.general;
    let obs = |id: &str, label: &str, hint: &str, on: bool| toggle(id, label, on).hint(hint);
    let mut snap = vec![toggle("snap", "Hít vào mép", g.snap)
        .hint("Thả widget gần mép màn hình hoặc widget khác để tự căn thẳng.")];
    if g.snap {
        snap.push(slider(
            "snap.distance",
            "Khoảng hút",
            g.snap_distance,
            (4, 48, 1),
            "px",
        ));
    }
    vec![
        Group {
            title: "Hệ thống".into(),
            rows: vec![toggle("autostart", "Khởi động cùng Windows", ctx.autostart)],
        },
        Group {
            title: "Ngày lễ và kỷ niệm".into(),
            rows: vec![
                obs(
                    "obs.traditional.sheet",
                    "Ngày truyền thống trên Tờ lịch",
                    "Lễ theo âm lịch: Tết, Rằm, Giỗ Tổ…",
                    g.observances.traditional.sheet,
                ),
                obs(
                    "obs.traditional.list",
                    "Ngày truyền thống trong Nhắc nhở",
                    "Thành một tab riêng, không đổ chuông.",
                    g.observances.traditional.list,
                ),
                obs(
                    "obs.modern.sheet",
                    "Ngày kỷ niệm trên Tờ lịch",
                    "Ngày theo dương lịch: Quốc khánh, Nhà giáo…",
                    g.observances.modern.sheet,
                ),
                obs(
                    "obs.modern.list",
                    "Ngày kỷ niệm trong Nhắc nhở",
                    "Thành một tab riêng, không đổ chuông.",
                    g.observances.modern.list,
                ),
            ],
        },
        Group {
            title: "Chuông ngày lễ".into(),
            rows: vec![
                toggle(
                    "obs.traditional.remind",
                    "Nhắc ngày truyền thống",
                    g.observances.traditional.remind,
                )
                .hint("Đến ngày lễ âm lịch thì đổ chuông như một nhắc nhở, lúc 7 giờ sáng."),
                toggle(
                    "obs.modern.remind",
                    "Nhắc ngày kỷ niệm",
                    g.observances.modern.remind,
                )
                .hint("Đến ngày kỷ niệm dương lịch thì đổ chuông như một nhắc nhở, lúc 7 giờ sáng."),
                Row {
                    selected: g.observances.remind_before.to_string(),
                    options: pairs(&REMIND_CHOICES),
                    ..Row::new("obs.remindBefore", Kind::Choice, "Nhắc trước")
                }
                .hint("Mặc định là đúng ngày."),
            ],
        },
        Group {
            title: "Xem ngày theo tuổi".into(),
            rows: vec![Row {
                selected: birth_text(g.birth_date.as_deref()),
                ..Row::new("birth", Kind::Text, "Ngày sinh (dương lịch)").hint(
                    "Gõ ngày/tháng/năm, ví dụ 15/06/1985. Ngày sinh được gửi tới xemngay.com để tra ngày hợp tuổi, và lưu trên máy này. Xóa ô để bỏ.",
                )
            }],
        },
        Group {
            title: "Nhắc nhở".into(),
            rows: vec![toggle(
                "alarm.blocking",
                "Bắt buộc tắt khi đến giờ nhắc",
                g.blocking_alarm,
            )
            .hint(if g.blocking_alarm {
                "Phủ mọi màn hình cho tới khi bấm Tắt hoặc Nhắc lại."
            } else {
                "Chỉ hiện thông báo Windows rồi tự ẩn."
            })],
        },
        Group {
            title: "Căn chỉnh".into(),
            rows: snap,
        },
        Group {
            title: "File cấu hình".into(),
            rows: vec![
                Row::new("file.path", Kind::Note, &ctx.path)
                    .hint("Sửa file bằng trình soạn thảo, lưu lại rồi nhấn Nạp lại."),
                action("file.open", "Mở file cấu hình"),
                action("file.reload", "Nạp lại"),
            ],
        },
    ]
}

fn widget_page(config: &Config, key: &str) -> Vec<Group> {
    let Some(w) = config.widget(key) else {
        return Vec::new();
    };
    let is_clock = key == "clock";
    let mut window = vec![
        toggle("w.visible", "Hiển thị", w.visible),
        Row {
            selected: layer_id(w.layer).into(),
            options: pairs(&LAYERS),
            ..Row::new("w.layer", Kind::Choice, "Lớp hiển thị").hint(layer_hint(w.layer))
        },
        toggle("w.locked", "Khóa vị trí", w.locked).hint("Không kéo hay đổi cỡ được."),
        toggle("w.clickThrough", "Bấm xuyên", w.click_through)
            .hint("Chuột đi xuyên qua widget. Giữ Alt để thao tác; có thể tắt từ menu khay."),
    ];
    let mut shown = vec![
        slider("w.opacity", "Độ đậm", w.opacity, (10, 100, 5), "%")
            .hint("Càng thấp càng trong suốt."),
        toggle(
            "w.hover",
            "Rõ lên khi di chuột vào",
            w.hover_opacity.is_some(),
        ),
    ];
    if let Some(hover) = w.hover_opacity {
        shown.push(slider(
            "w.hoverOpacity",
            "Độ đậm khi di chuột",
            hover,
            (10, 100, 5),
            "%",
        ));
    }
    shown.push(
        slider(
            "w.scale",
            "Kích thước",
            w.scale,
            (if is_clock { 50 } else { 75 }, 150, 5),
            "%",
        )
        .hint("Phóng to hay thu nhỏ toàn bộ widget."),
    );
    let mut groups = vec![
        Group {
            title: "Cửa sổ".into(),
            rows: std::mem::take(&mut window),
        },
        Group {
            title: "Hiển thị".into(),
            rows: shown,
        },
    ];
    if is_clock {
        // Mặt đồng hồ là việc chính của widget này nên đứng đầu trang.
        groups.insert(
            0,
            Group {
                title: "Mặt đồng hồ".into(),
                rows: vec![
                    clock_face_row(config),
                    toggle(
                        "clock.showInfo",
                        "Thông tin phong thủy",
                        config.clock.show_info,
                    )
                    .hint("Bảng canh giờ, quẻ và âm lịch dưới mặt đồng hồ."),
                ],
            },
        );
    } else {
        groups.push(Group {
            title: "Chiều cao".into(),
            rows: vec![
                toggle("w.autoHeight", "Chiều cao theo nội dung", w.auto_height).hint(
                    if w.auto_height {
                        "Kéo mép trên hoặc dưới sẽ tắt mục này; nội dung dài quá thì cuộn."
                    } else {
                        "Kéo mép widget để đổi cả cao lẫn rộng."
                    },
                ),
            ],
        });
        groups.push(Group {
            title: "Chữ và nền".into(),
            rows: vec![
                slider("w.fontScale", "Cỡ chữ", w.font_scale, (85, 130, 5), "%")
                    .hint("Chỉ đổi chữ, giữ nguyên khung."),
                color(
                    "w.textColor",
                    "Màu chữ",
                    w.text_color.as_deref(),
                    &TEXT_COLORS,
                )
                .hint("Màu khó đọc trên nền hiện tại sẽ được tự chỉnh đậm nhạt."),
                color(
                    "w.background",
                    "Màu nền",
                    w.background.as_deref(),
                    &BACKGROUNDS,
                ),
                action("w.applyAll", "Áp cho ba widget lịch"),
            ],
        });
    }
    groups
}

/// Các nhóm hàng của một trang. `widget` chỉ dùng cho `Tab::Widget`.
/// Nhóm cảnh báo đầu trang khi `settings.json` không đọc hay ghi được.
pub fn config_warning(error: &str) -> Group {
    let text = format!(
        "Không đọc hoặc ghi được settings.json ({error}). Thay đổi hiện chỉ giữ tới khi thoát app."
    );
    Group {
        title: "Lưu cài đặt".into(),
        rows: vec![Row::new("config.error", Kind::Note, &text)],
    }
}

pub fn page(config: &Config, tab: Tab, widget: &str, ctx: &Context) -> Vec<Group> {
    match tab {
        Tab::General => general(config, ctx),
        Tab::Appearance => appearance_page(config),
        Tab::Widget => widget_page(config, widget),
        // Trang Giới thiệu do app vẽ (mã QR, phiên bản), không có dòng điều khiển.
        Tab::About => Vec::new(),
    }
}

fn is_hex(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Vá vẻ đang hiện: theme chưa dựng thì sửa lựa chọn đã nhớ của Đơn giản, để `appearance.skin` giữ nguyên.
fn look_patch(config: &Config, fields: Value) -> Value {
    if is_built(&config.appearance.skin) {
        json!({ "appearance": fields })
    } else {
        let mut look = serde_json::to_value(config.simple_look()).unwrap_or_default();
        if let (Some(base), Some(new)) = (look.as_object_mut(), fields.as_object()) {
            base.extend(new.clone());
        }
        json!({ "appearance": { "looks": { SKINS[0]: look } } })
    }
}

/// Đổi một hàng thành bản vá cấu hình và việc app phải làm thêm.
/// `value`: `"on"`/`"off"` cho công tắc, số cho thanh trượt, mã cho lựa chọn, `#rrggbb` hay `""` cho màu.
pub fn change(
    config: &Config,
    widget: &str,
    id: &str,
    value: &str,
) -> Result<(Value, Effect), String> {
    let on = value == "on";
    let number = || {
        value
            .parse::<i64>()
            .map_err(|_| format!("Giá trị không phải số: {value}"))
    };
    let widget_patch = |field: &str, v: Value| {
        if WIDGET_KEYS.contains(&widget) {
            Ok((json!({ "widgets": { widget: { field: v } } }), Effect::None))
        } else {
            Err(format!("Widget không có: {widget}"))
        }
    };
    let general_patch = |patch: Value| Ok((json!({ "general": patch }), Effect::None));
    match id {
        "autostart" => Ok((json!({}), Effect::Autostart(on))),
        "file.open" => Ok((json!({}), Effect::OpenFile)),
        "file.reload" => Ok((json!({}), Effect::Reload)),
        "snap" => general_patch(json!({ "snap": on })),
        "snap.distance" => general_patch(json!({ "snapDistance": number()? })),
        "alarm.blocking" => general_patch(json!({ "blockingAlarm": on })),
        "obs.traditional.sheet" => {
            general_patch(json!({ "observances": { "traditional": { "sheet": on } } }))
        }
        "obs.traditional.list" => {
            general_patch(json!({ "observances": { "traditional": { "list": on } } }))
        }
        "obs.modern.sheet" => {
            general_patch(json!({ "observances": { "modern": { "sheet": on } } }))
        }
        "obs.modern.list" => general_patch(json!({ "observances": { "modern": { "list": on } } })),
        "obs.traditional.remind" => {
            general_patch(json!({ "observances": { "traditional": { "remind": on } } }))
        }
        "obs.modern.remind" => {
            general_patch(json!({ "observances": { "modern": { "remind": on } } }))
        }
        "obs.remindBefore" => {
            let minutes = number()?;
            if REMIND_BEFORE.iter().any(|m| i64::from(*m) == minutes) {
                general_patch(json!({ "observances": { "remindBefore": minutes } }))
            } else {
                Err(format!("Mốc nhắc không có: {value}"))
            }
        }
        "clock.showInfo" => Ok((json!({ "clock": { "showInfo": on } }), Effect::None)),
        "clock.face" if FACE_CHOICES.iter().any(|(f, _)| *f == value) => {
            Ok((json!({ "clock": { "face": value } }), Effect::None))
        }
        "appearance.skin" if is_built(value) => {
            Ok((json!({ "appearance": { "skin": value } }), Effect::None))
        }
        "appearance.theme" if THEMES.iter().any(|(t, _)| *t == value) => {
            Ok((look_patch(config, json!({ "theme": value })), Effect::None))
        }
        "appearance.accent" => {
            let accent = match value {
                "" => default_look(shown_skin(config)).accent,
                v if is_hex(v) => v.to_lowercase(),
                "pick" => return Ok((json!({}), Effect::PickColor(id.into()))),
                _ => return Err("Mã màu cần đúng dạng #rrggbb".into()),
            };
            Ok((
                look_patch(config, json!({ "accent": accent })),
                Effect::None,
            ))
        }
        "birth" => {
            let text = value.trim();
            if text.is_empty() {
                return general_patch(json!({ "birthDate": Value::Null }));
            }
            let today = chrono::Local::now().date_naive();
            let iso = parse_birth_input(text, today)
                .ok_or("Nhập dạng ngày/tháng/năm, từ 1900 đến hôm nay, ví dụ 15/06/1985.")?;
            general_patch(json!({ "birthDate": iso }))
        }
        "w.visible" => widget_patch("visible", json!(on)),
        "w.layer" if LAYERS.iter().any(|(l, _)| *l == value) => widget_patch("layer", json!(value)),
        "w.locked" => widget_patch("locked", json!(on)),
        "w.clickThrough" => widget_patch("clickThrough", json!(on)),
        "w.opacity" => widget_patch("opacity", json!(number()?)),
        "w.hover" => {
            let current = config.widget(widget).map_or(100, |w| w.opacity);
            widget_patch(
                "hoverOpacity",
                if on { json!(current) } else { Value::Null },
            )
        }
        "w.hoverOpacity" => widget_patch("hoverOpacity", json!(number()?)),
        "w.scale" => widget_patch("scale", json!(number()?)),
        "w.fontScale" => widget_patch("fontScale", json!(number()?)),
        "w.autoHeight" => widget_patch("autoHeight", json!(on)),
        "w.textColor" | "w.background" => {
            let field = if id == "w.textColor" {
                "textColor"
            } else {
                "background"
            };
            match value {
                "pick" => Ok((json!({}), Effect::PickColor(id.into()))),
                "" => widget_patch(field, Value::Null),
                v if is_hex(v) => widget_patch(field, json!(v.to_lowercase())),
                _ => Err("Mã màu cần đúng dạng #rrggbb".into()),
            }
        }
        "w.applyAll" => {
            let w = config
                .widget(widget)
                .ok_or_else(|| format!("Widget không có: {widget}"))?;
            let look = json!({ "fontScale": w.font_scale, "textColor": w.text_color, "background": w.background });
            Ok((
                json!({ "widgets": { "calendar": look.clone(), "tearoff": look.clone(), "reminder": look } }),
                Effect::None,
            ))
        }
        _ => Err(format!("Mục cài đặt không có: {id}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(groups: &[Group]) -> Vec<&Row> {
        groups.iter().flat_map(|g| g.rows.iter()).collect()
    }

    fn find<'a>(groups: &'a [Group], id: &str) -> &'a Row {
        rows(groups)
            .into_iter()
            .find(|r| r.id == id)
            .unwrap_or_else(|| panic!("thiếu {id}"))
    }

    #[test]
    fn the_size_slider_reaches_fifty_percent_only_for_the_clock() {
        let config = Config::default();
        let min = |key| {
            find(
                &page(&config, Tab::Widget, key, &Context::default()),
                "w.scale",
            )
            .min
        };
        assert_eq!(min("clock"), 50);
        assert_eq!(min("tearoff"), 75);
    }

    #[test]
    fn the_general_page_reflects_the_config() {
        let mut config = Config::default();
        config.general.snap = false;
        let ctx = Context {
            autostart: true,
            path: "C:/x/settings.json".into(),
        };
        let groups = page(&config, Tab::General, "calendar", &ctx);
        assert!(find(&groups, "autostart").on);
        assert!(!find(&groups, "snap").on);
        // Tắt Hít mép thì không còn thanh Khoảng hút.
        assert!(!rows(&groups).iter().any(|r| r.id == "snap.distance"));
        assert_eq!(find(&groups, "file.path").label, "C:/x/settings.json");
        assert!(find(&groups, "alarm.blocking").on);
    }

    #[test]
    fn the_clock_page_has_no_text_or_height_options() {
        let config = Config::default();
        let groups = page(&config, Tab::Widget, "clock", &Context::default());
        assert!(rows(&groups).iter().any(|r| r.id == "clock.showInfo"));
        assert!(!rows(&groups)
            .iter()
            .any(|r| r.id == "w.textColor" || r.id == "w.autoHeight"));
        let calendar = page(&config, Tab::Widget, "calendar", &Context::default());
        assert!(rows(&calendar).iter().any(|r| r.id == "w.textColor"));
        assert!(page(&config, Tab::Widget, "không có", &Context::default()).is_empty());
    }

    #[test]
    fn changes_become_patches_for_the_right_widget() {
        let config = Config::default();
        let (patch, effect) = change(&config, "tearoff", "w.opacity", "55").unwrap();
        assert_eq!(
            patch,
            json!({ "widgets": { "tearoff": { "opacity": 55 } } })
        );
        assert_eq!(effect, Effect::None);
        let (patch, _) = change(&config, "calendar", "w.layer", "top").unwrap();
        assert_eq!(patch["widgets"]["calendar"]["layer"], "top");
        assert!(change(&config, "calendar", "w.layer", "bậy").is_err());
        assert!(change(&config, "calendar", "w.opacity", "abc").is_err());
        assert!(change(&config, "ma", "w.visible", "on").is_err());
        assert!(change(&config, "calendar", "không có", "on").is_err());
    }

    #[test]
    fn colors_accept_hex_theme_default_and_the_system_picker() {
        let config = Config::default();
        let (patch, _) = change(&config, "calendar", "w.textColor", "#ABCDEF").unwrap();
        assert_eq!(patch["widgets"]["calendar"]["textColor"], "#abcdef");
        let (patch, _) = change(&config, "calendar", "w.background", "").unwrap();
        assert!(patch["widgets"]["calendar"]["background"].is_null());
        assert!(change(&config, "calendar", "w.textColor", "đỏ").is_err());
        assert!(change(&config, "calendar", "w.textColor", "#12345").is_err());
        let (_, effect) = change(&config, "calendar", "w.background", "pick").unwrap();
        assert_eq!(effect, Effect::PickColor("w.background".into()));
    }

    #[test]
    fn birth_input_needs_a_real_day_between_1900_and_today() {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        assert_eq!(
            parse_birth_input("15/06/1985", today).as_deref(),
            Some("1985-06-15")
        );
        assert_eq!(
            parse_birth_input(" 5/6/1985 ", today).as_deref(),
            Some("1985-06-05")
        );
        for bad in [
            "",
            "15/06",
            "31/02/1985",
            "15/06/85",
            "15-06-1985",
            "01/01/1899",
            "13/12/2026",
            "a/b/cccc",
        ] {
            assert_eq!(parse_birth_input(bad, today), None, "{bad}");
        }
        assert_eq!(
            parse_birth_input("12/12/2026", today).as_deref(),
            Some("2026-12-12")
        );
        assert_eq!(birth_text(Some("1985-06-05")), "05/06/1985");
        assert_eq!(birth_text(None), "");
    }

    #[test]
    fn the_appearance_page_lists_modes_and_accents_only() {
        let groups = page(&Config::default(), Tab::Appearance, "", &Context::default());
        let theme = find(&groups, "appearance.theme");
        assert_eq!(theme.selected, "light");
        assert_eq!(theme.options.len(), 3);
        assert!(!rows(&groups).iter().any(|r| r.id == "clock.bagua"));
        // Mặt đồng hồ đã chuyển sang trang Từng widget > Đồng hồ.
        assert!(!rows(&groups).iter().any(|r| r.id == "clock.face"));
        assert!(!groups.iter().any(|g| g.title == "Đồng hồ"));
    }

    #[test]
    fn the_clock_widget_page_holds_the_face_with_only_existing_faces() {
        let groups = page(
            &Config::default(),
            Tab::Widget,
            "clock",
            &Context::default(),
        );
        let face = find(&groups, "clock.face");
        let ids: Vec<_> = face.options.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["theme", "luopan", "dharma"]);
        assert!(groups.iter().any(|g| g.title == "Mặt đồng hồ"));
        // Các widget khác không có mặt đồng hồ.
        let calendar = page(
            &Config::default(),
            Tab::Widget,
            "calendar",
            &Context::default(),
        );
        assert!(!rows(&calendar).iter().any(|r| r.id == "clock.face"));
    }

    #[test]
    fn holiday_reminders_are_off_and_lead_on_the_day() {
        let groups = page(
            &Config::default(),
            Tab::General,
            "calendar",
            &Context::default(),
        );
        assert!(!find(&groups, "obs.traditional.remind").on);
        assert!(!find(&groups, "obs.modern.remind").on);
        let lead = find(&groups, "obs.remindBefore");
        assert_eq!(lead.selected, "0");
        let minutes: Vec<_> = lead.options.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(minutes, ["0", "1440", "2880"]);
    }

    #[test]
    fn holiday_reminder_changes_become_observance_patches() {
        let config = Config::default();
        let (patch, _) = change(&config, "", "obs.traditional.remind", "on").unwrap();
        assert_eq!(
            patch,
            json!({ "general": { "observances": { "traditional": { "remind": true } } } })
        );
        let (patch, _) = change(&config, "", "obs.modern.remind", "off").unwrap();
        assert_eq!(
            patch,
            json!({ "general": { "observances": { "modern": { "remind": false } } } })
        );
        let (patch, _) = change(&config, "", "obs.remindBefore", "1440").unwrap();
        assert_eq!(
            patch,
            json!({ "general": { "observances": { "remindBefore": 1440 } } })
        );
        assert!(change(&config, "", "obs.remindBefore", "999").is_err());
    }

    fn themed(skin: &str) -> Config {
        let mut config = Config::default();
        config.appearance.skin = skin.into();
        config.appearance.accent = default_look(skin).accent;
        config
    }

    #[test]
    fn the_appearance_page_offers_every_built_theme_with_its_own_accents() {
        for (skin, accents) in [
            ("modern", 6),
            ("zen", 4),
            ("bloc", 4),
            ("inkwash", 4),
            ("qinglu", 4),
        ] {
            let config = themed(skin);
            let groups = page(&config, Tab::Appearance, "", &Context::default());
            let pick = find(&groups, "appearance.skin");
            assert_eq!(pick.kind, Kind::Themes);
            assert_eq!(pick.selected, skin);
            let ids: Vec<_> = pick.options.iter().map(|(id, _)| id.as_str()).collect();
            assert_eq!(ids, ["modern", "zen", "bloc", "inkwash", "qinglu"]);
            let accent = find(&groups, "appearance.accent");
            assert_eq!(accent.options.len(), accents, "{skin}");
            // Màu mặc định của theme đứng đầu danh sách gợi ý.
            assert_eq!(accent.options[0].0, default_look(skin).accent, "{skin}");
            assert_eq!(accent.selected, default_look(skin).accent, "{skin}");
            let note = &find(&groups, "appearance.note").label;
            assert!(!note.contains("chưa có"), "{note}");
            assert_eq!(
                note.contains("Đồng hồ và Nhắc nhở được tắt"),
                skin == "modern"
            );
        }
    }

    #[test]
    fn a_theme_this_build_lacks_is_said_so_and_shows_the_simple_look() {
        let mut config = themed("taoist");
        config.appearance.theme = crate::config::Theme::Dark;
        let groups = page(&config, Tab::Appearance, "", &Context::default());
        assert!(find(&groups, "appearance.note").label.contains("chưa có"));
        assert_eq!(find(&groups, "appearance.accent").options.len(), 6);
        assert_eq!(find(&groups, "appearance.theme").selected, "light");
    }

    #[test]
    fn mode_and_accent_change_the_theme_on_screen() {
        let config = themed("bloc");
        let (patch, _) = change(&config, "", "appearance.theme", "dark").unwrap();
        assert_eq!(patch, json!({ "appearance": { "theme": "dark" } }));
        let (patch, _) = change(&config, "", "appearance.accent", "").unwrap();
        assert_eq!(patch, json!({ "appearance": { "accent": "#1f4e79" } }));
        let (patch, _) = change(&config, "", "appearance.skin", "zen").unwrap();
        assert_eq!(patch, json!({ "appearance": { "skin": "zen" } }));
        assert!(change(&config, "", "appearance.skin", "taoist").is_err());
        // Theme chưa dựng: sửa vẻ đã nhớ của Đơn giản, lựa chọn theme giữ nguyên.
        let (patch, _) = change(&themed("taoist"), "", "appearance.theme", "dark").unwrap();
        assert_eq!(patch["appearance"]["looks"]["modern"]["theme"], "dark");
        assert!(patch["appearance"].get("skin").is_none());
    }

    #[test]
    fn system_rows_ask_the_app_to_act() {
        let config = Config::default();
        assert_eq!(
            change(&config, "", "autostart", "on").unwrap().1,
            Effect::Autostart(true)
        );
        assert_eq!(
            change(&config, "", "file.open", "").unwrap().1,
            Effect::OpenFile
        );
        assert_eq!(
            change(&config, "", "file.reload", "").unwrap().1,
            Effect::Reload
        );
    }

    #[test]
    fn hover_opacity_starts_from_the_current_opacity_and_off_clears_it() {
        let mut config = Config::default();
        config.widgets.calendar.opacity = 70;
        let (patch, _) = change(&config, "calendar", "w.hover", "on").unwrap();
        assert_eq!(patch["widgets"]["calendar"]["hoverOpacity"], 70);
        let (patch, _) = change(&config, "calendar", "w.hover", "off").unwrap();
        assert!(patch["widgets"]["calendar"]["hoverOpacity"].is_null());
    }

    #[test]
    fn apply_all_copies_the_text_look_to_the_three_calendar_widgets() {
        let mut config = Config::default();
        config.widgets.tearoff.font_scale = 120;
        config.widgets.tearoff.text_color = Some("#112233".into());
        let (patch, _) = change(&config, "tearoff", "w.applyAll", "").unwrap();
        for key in ["calendar", "tearoff", "reminder"] {
            assert_eq!(patch["widgets"][key]["fontScale"], 120);
            assert_eq!(patch["widgets"][key]["textColor"], "#112233");
        }
        assert!(patch["widgets"].get("clock").is_none());
    }
}
