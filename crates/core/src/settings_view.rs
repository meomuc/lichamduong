//! Trang Cài đặt dạng dữ liệu: lõi dựng các nhóm hàng điều khiển từ cấu hình, giao diện chỉ vẽ.
//! Mỗi thay đổi trở thành một bản vá JSON đi qua `ConfigStore::update` (đọc lại file, trộn, kẹp, ghi).

use crate::config::{Config, Layer, WIDGET_KEYS};
use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    General,
    Widget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Toggle,
    Choice,
    Slider,
    Color,
    Action,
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

pub const WIDGETS: [(&str, &str); 4] = [
    ("calendar", "Lịch tổng quan"),
    ("tearoff", "Tờ lịch"),
    ("reminder", "Nhắc nhở"),
    ("clock", "Đồng hồ"),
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
        slider("w.scale", "Kích thước", w.scale, (75, 150, 5), "%")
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
        groups.push(Group {
            title: "Mặt đồng hồ".into(),
            rows: vec![toggle(
                "clock.showInfo",
                "Thông tin phong thủy",
                config.clock.show_info,
            )
            .hint("Bảng canh giờ, quẻ và âm lịch dưới mặt đồng hồ.")],
        });
    } else {
        groups.push(Group {
            title: "Chiều cao".into(),
            rows: vec![
                toggle("w.autoHeight", "Chiều cao theo nội dung", w.auto_height).hint(
                    if w.auto_height {
                        "Chỉ kéo được bề ngang; nội dung dài quá màn hình thì cuộn."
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
pub fn page(config: &Config, tab: Tab, widget: &str, ctx: &Context) -> Vec<Group> {
    match tab {
        Tab::General => general(config, ctx),
        Tab::Widget => widget_page(config, widget),
    }
}

fn is_hex(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].chars().all(|c| c.is_ascii_hexdigit())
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
        "clock.showInfo" => Ok((json!({ "clock": { "showInfo": on } }), Effect::None)),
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
