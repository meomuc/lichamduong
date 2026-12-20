//! Phần vẽ từ file của các theme, đọc từ `assets/themes/`, xuất từ bản vẽ đã duyệt: Thủy Mặc và
//! Công Bút lấy cả bảng màu, ký hiệu, icon; Thiền và Đình Làng chỉ lấy tranh đồng hồ, hộp thoại.
//! Tranh là SVG mang chỗ trống `{{tên}}`, điền màu rồi dựng bằng `resvg`.

use crate::theme::Rgba;
use lunar_core::config::Theme;
use serde_json::Value;
use std::sync::OnceLock;

/// Theme lấy cả bảng màu, ký hiệu và icon từ file.
pub fn is_drawn(skin: &str) -> bool {
    matches!(skin, "inkwash" | "qinglu")
}

fn data(skin: &str) -> Option<&'static Value> {
    static INK: OnceLock<Value> = OnceLock::new();
    static QINGLU: OnceLock<Value> = OnceLock::new();
    static ZEN: OnceLock<Value> = OnceLock::new();
    static BLOC: OnceLock<Value> = OnceLock::new();
    let parse = |text| serde_json::from_str(text).expect("dữ liệu theme đóng kèm hỏng");
    match skin {
        "inkwash" => Some(INK.get_or_init(|| parse(include_str!("../assets/themes/inkwash.json")))),
        "qinglu" => {
            Some(QINGLU.get_or_init(|| parse(include_str!("../assets/themes/qinglu.json"))))
        }
        "zen" => Some(ZEN.get_or_init(|| parse(include_str!("../assets/themes/zen.json")))),
        "bloc" => Some(BLOC.get_or_init(|| parse(include_str!("../assets/themes/bloc.json")))),
        _ => None,
    }
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn mode_key(mode: Theme) -> &'static str {
    match mode {
        Theme::Dark => "dark",
        Theme::Light | Theme::Glass => "light",
    }
}

/// Màu `#rrggbb` hoặc `#rrggbbaa`; hỏng thì trong suốt.
fn color(hex: &str) -> Rgba {
    let part = |at: usize| {
        hex.get(at..at + 2)
            .and_then(|p| u8::from_str_radix(p, 16).ok())
    };
    match (part(1), part(3), part(5)) {
        (Some(r), Some(g), Some(b)) => [r, g, b, part(7).unwrap_or(255)],
        _ => [0; 4],
    }
}

/// Một màu của bảng màu theme, ví dụ `paper`, `ink`.
pub fn palette_color(skin: &str, mode: Theme, key: &str) -> Rgba {
    data(skin).map_or([0; 4], |d| color(text(&d["modes"][mode_key(mode)], key)))
}

/// Một màu khoáng trang trí của theme (không chở chữ).
pub fn deco(skin: &str, mode: Theme, key: &str) -> Rgba {
    data(skin).map_or([0; 4], |d| color(text(&d["deco"][mode_key(mode)], key)))
}

/// Ký hiệu ngày: `selected`, `today`, `good`, `bad`, `reminder`. Theme không khai thì rỗng.
pub fn mark(skin: &str, key: &str) -> &'static str {
    data(skin).map_or("", |d| text(&d["marks"], key))
}

/// Một icon của theme: phần nét, phần tô đặc và phần điểm vàng, khung 24×24.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Icon {
    pub line: &'static str,
    pub solid: &'static str,
    pub gold: &'static str,
}

/// Icon theo tên; rỗng nghĩa là dùng icon Lucide.
pub fn icon(skin: &str, name: &str) -> Icon {
    let Some(entry) = data(skin).map(|d| &d["icons"][name]) else {
        return Icon::default();
    };
    Icon {
        line: text(entry, "line"),
        solid: text(entry, "solid"),
        gold: text(entry, "gold"),
    }
}

/// Đường dẫn khai ở gốc file theme (`band`, `divider`, `dots`, `stamp`).
pub fn path(skin: &str, key: &str) -> &'static str {
    data(skin).map_or("", |d| text(d, key))
}

/// Dấu đầu ba mục gập.
pub fn section_marks(skin: &str) -> [String; 3] {
    std::array::from_fn(|i| {
        data(skin)
            .and_then(|d| d["sections"][i].as_str())
            .unwrap_or_default()
            .to_string()
    })
}

/// Tranh của theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// Sau số ngày trên Tờ lịch.
    Scene,
    /// Dưới lưới tháng.
    Hills,
    /// Dải trên đầu Hộp thoại nhắc nhở.
    AlarmBanner,
    /// Vòng ôm giờ hẹn trong Hộp thoại nhắc nhở.
    AlarmDial,
    /// Nền mặt đồng hồ "Theo theme".
    Clock,
}

fn template(skin: &str, picture: Picture) -> Option<&'static str> {
    use Picture::{AlarmBanner, AlarmDial, Clock, Hills, Scene};
    macro_rules! file {
        ($name:literal) => {
            Some(include_str!(concat!("../assets/themes/", $name, ".svg")))
        };
    }
    match (skin, picture) {
        ("inkwash", Scene) => file!("inkwash-scene"),
        ("inkwash", Hills) => file!("inkwash-hills"),
        ("inkwash", AlarmDial) => file!("inkwash-alarm-dial"),
        ("inkwash", Clock) => file!("inkwash-clock"),
        ("qinglu", Scene) => file!("qinglu-scene"),
        ("qinglu", Hills) => file!("qinglu-hills"),
        ("qinglu", AlarmBanner) => file!("qinglu-alarm"),
        ("qinglu", Clock) => file!("qinglu-clock"),
        ("zen", AlarmDial) => file!("zen-alarm-dial"),
        ("zen", Clock) => file!("zen-clock"),
        ("bloc", AlarmBanner) => file!("bloc-alarm-banner"),
        ("bloc", AlarmDial) => file!("bloc-alarm-dial"),
        ("bloc", Clock) => file!("bloc-clock"),
        _ => None,
    }
}

/// Ảnh đại diện của theme trên thẻ chọn ở Cài đặt, đã tô sẵn màu.
pub fn card(skin: &str) -> Option<&'static str> {
    Some(match skin {
        "modern" => include_str!("../assets/themes/card-modern.svg"),
        "zen" => include_str!("../assets/themes/card-zen.svg"),
        "bloc" => include_str!("../assets/themes/card-bloc.svg"),
        "inkwash" => include_str!("../assets/themes/card-inkwash.svg"),
        "qinglu" => include_str!("../assets/themes/card-qinglu.svg"),
        _ => return None,
    })
}

/// Ảnh thẻ dựng ở cỡ 140×96, nét đủ cho màn hình 200%.
pub fn card_image(skin: &str) -> slint::Image {
    card(skin)
        .and_then(|svg| rasterize(svg, 280, 192))
        .unwrap_or_default()
}

/// Tranh đồng hồ có vẽ sẵn ô cho giờ số ở phía dưới.
pub fn has_time_tag(skin: &str) -> bool {
    matches!(skin, "zen" | "bloc")
}

/// Cách dựng Hộp thoại nhắc nhở không nền, không khung. Theme không khai thì giữ hộp thoại thường.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dialog {
    /// Cao của dải trên đầu; 0 là không có.
    pub banner_height: f32,
    /// Cỡ vòng ôm giờ hẹn; 0 là giờ đứng một mình.
    pub dial: (f32, f32),
    /// Tâm chữ giờ, tính theo phần chiều cao của vòng.
    pub time_at: f32,
    pub time_size: f32,
    /// Tiêu đề nằm trên biển son.
    pub plaque: bool,
}

pub fn dialog(skin: &str) -> Option<Dialog> {
    let plain = Dialog {
        banner_height: 0.0,
        dial: (0.0, 0.0),
        time_at: 0.5,
        time_size: 0.0,
        plaque: false,
    };
    Some(match skin {
        "zen" => Dialog {
            dial: (220.0, 232.0),
            time_at: 160.0 / 338.0,
            time_size: 36.0,
            ..plain
        },
        "bloc" => Dialog {
            banner_height: 84.0,
            dial: (184.0, 184.0),
            time_size: 38.0,
            plaque: true,
            ..plain
        },
        "inkwash" => Dialog {
            dial: (176.0, 176.0),
            time_size: 46.0,
            ..plain
        },
        "qinglu" => Dialog {
            banner_height: 56.0,
            ..plain
        },
        _ => return None,
    })
}

/// SVG của tranh với màu đã điền: tên trong bảng màu hoặc trong bộ màu khoáng của theme.
pub fn svg(skin: &str, mode: Theme, picture: Picture) -> Option<String> {
    let source = template(skin, picture)?;
    let data = data(skin)?;
    let key = mode_key(mode);
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while let Some((head, tail)) = rest.split_once("{{") {
        let (name, after) = tail.split_once("}}")?;
        let value = data["modes"][key][name]
            .as_str()
            .or_else(|| data["deco"][key][name].as_str())?;
        out.push_str(head);
        out.push_str(value);
        rest = after;
    }
    out.push_str(rest);
    Some(out)
}

/// Độ nét của tranh so với cỡ logic: đủ cho màn hình 150% mà không tốn bộ nhớ.
const SHARPNESS: f64 = 1.5;

/// Cỡ logic (ở Kích thước 100%) mà mỗi tranh được hiện.
fn shown_size(skin: &str, picture: Picture) -> (f64, f64) {
    let of_dialog = |pick: fn(Dialog) -> (f32, f32)| {
        dialog(skin).map_or((0.0, 0.0), |d| {
            let (width, height) = pick(d);
            (f64::from(width), f64::from(height))
        })
    };
    match picture {
        Picture::Scene => (356.0, 128.0),
        Picture::Hills => (356.0, 88.0),
        Picture::AlarmBanner => of_dialog(|d| (440.0, d.banner_height)),
        Picture::AlarmDial => of_dialog(|d| d.dial),
        Picture::Clock => (320.0, 320.0),
    }
}

/// Ảnh của tranh ở Kích thước `zoom`; theme không có tranh thì ảnh rỗng.
pub fn image(skin: &str, mode: Theme, picture: Picture, zoom: f64) -> slint::Image {
    let (width, height) = shown_size(skin, picture);
    let pixels = |side: f64| ((side * zoom * SHARPNESS).round() as u32).max(1);
    svg(skin, mode, picture)
        .and_then(|svg| rasterize(&svg, pixels(width), pixels(height)))
        .unwrap_or_default()
}

/// Dựng SVG thành ảnh `width`×`height`, co theo từng chiều.
fn rasterize(svg: &str, width: u32, height: u32) -> Option<slint::Image> {
    use resvg::{tiny_skia, usvg};
    // Chỉ tranh có chữ mới cần cơ sở dữ liệu phông.
    let fonts = svg.contains("<text").then(crate::fonts::resolver);
    let mut resolvers = usvg::Resolvers::default();
    if let Some(fonts) = &fonts {
        resolvers.font = fonts.as_ref();
    }
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers).ok()?;
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(width, height);
    let mut target = tiny_skia::PixmapMut::from_bytes(buffer.make_mut_bytes(), width, height)?;
    let size = tree.size();
    let scale = tiny_skia::Transform::from_scale(
        width as f32 / size.width(),
        height as f32 / size.height(),
    );
    resvg::render(&tree, scale, &mut target);
    Some(slint::Image::from_rgba8_premultiplied(buffer))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKINS: [&str; 2] = ["inkwash", "qinglu"];
    const PICTURES: [Picture; 3] = [Picture::Scene, Picture::Hills, Picture::Clock];

    #[test]
    fn every_picture_is_filled_and_can_be_drawn_in_both_modes() {
        for skin in SKINS {
            for mode in [Theme::Light, Theme::Dark] {
                for picture in PICTURES {
                    let svg = svg(skin, mode, picture)
                        .unwrap_or_else(|| panic!("{skin} {picture:?}: còn chỗ trống"));
                    assert!(!svg.contains("{{"), "{skin} {picture:?}");
                    resvg::usvg::Tree::from_str(
                        &svg,
                        &resvg::usvg::Options::default(),
                        &resvg::usvg::Resolvers::default(),
                    )
                    .unwrap_or_else(|e| panic!("{skin} {picture:?}: {e}"));
                }
            }
        }
        assert_eq!(svg("modern", Theme::Light, Picture::Scene), None);
    }

    #[test]
    fn both_themes_draw_every_icon_of_the_widgets() {
        const NAMES: [&str; 13] = [
            "pin",
            "minus",
            "plus",
            "x",
            "down",
            "right",
            "refresh",
            "bell",
            "bell-off",
            "clock",
            "nav-left",
            "nav-right",
            "left",
        ];
        for skin in SKINS {
            for name in NAMES {
                let icon = icon(skin, name);
                assert!(
                    !icon.line.is_empty() || !icon.solid.is_empty(),
                    "{skin} thiếu icon {name}"
                );
            }
        }
        assert_eq!(icon("modern", "pin"), Icon::default());
    }

    #[test]
    fn the_lotus_and_communal_house_themes_have_a_clock_and_dialog_drawing() {
        for mode in [Theme::Light, Theme::Dark] {
            for (skin, pictures) in [
                ("zen", &[Picture::Clock, Picture::AlarmDial][..]),
                (
                    "bloc",
                    &[Picture::Clock, Picture::AlarmDial, Picture::AlarmBanner][..],
                ),
            ] {
                for &picture in pictures {
                    let svg = svg(skin, mode, picture)
                        .unwrap_or_else(|| panic!("{skin} {picture:?}: thiếu tranh"));
                    assert!(!svg.contains("{{"), "{skin} {picture:?}");
                    assert!(rasterize(&svg, 64, 64).is_some(), "{skin} {picture:?}");
                }
            }
        }
    }

    #[test]
    fn each_frameless_dialog_shows_the_pictures_it_declares() {
        for skin in ["zen", "bloc", "inkwash", "qinglu"] {
            let dialog = dialog(skin).unwrap_or_else(|| panic!("{skin}"));
            let banner = svg(skin, Theme::Light, Picture::AlarmBanner).is_some();
            let dial = svg(skin, Theme::Light, Picture::AlarmDial).is_some();
            assert_eq!(banner, dialog.banner_height > 0.0, "{skin} dải đầu");
            assert_eq!(dial, dialog.dial.0 > 0.0, "{skin} vòng giờ");
        }
        assert_eq!(dialog("modern"), None);
    }

    #[test]
    fn every_built_theme_has_a_card_picture() {
        for (skin, _) in lunar_core::config::BUILT_SKINS {
            let svg = card(skin).unwrap_or_else(|| panic!("{skin} thiếu ảnh thẻ"));
            assert!(rasterize(svg, 140, 96).is_some(), "{skin}");
            // Tranh lồng bên trong phải thu vào khung thẻ, không giữ cỡ gốc 340px.
            assert!(!svg.contains(r#"width="340""#), "{skin}");
        }
    }

    #[test]
    fn palettes_read_both_modes_and_keep_alpha() {
        assert_eq!(
            palette_color("inkwash", Theme::Light, "paper"),
            [0xf7, 0xf5, 0xee, 255]
        );
        assert_eq!(palette_color("inkwash", Theme::Light, "ring")[3], 0x47);
        assert_eq!(
            palette_color("qinglu", Theme::Dark, "paper"),
            [0x10, 0x1c, 0x33, 255]
        );
    }
}
