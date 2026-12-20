//! Hình dạng và hoa văn của từng theme.

/// Hình dạng và hoa văn của một theme. Chuỗi rỗng nghĩa là theme không dùng họa tiết đó.
#[derive(Debug, Clone, PartialEq)]
pub struct Art {
    /// Không viền khối, ô nhập chỉ có nền, đang chọn hiện bằng kiểu chữ.
    pub flat: bool,
    pub ornaments: bool,
    pub serif: &'static str,
    pub radius: [f32; 3],
    /// Dải gáy, khung 340×12.
    pub band: String,
    /// Chế độ Tối vẽ hoa văn gáy bằng màu vàng thay màu giấy.
    pub band_gold_in_dark: bool,
    /// Theme vẽ dải gáy cả ở Lịch tổng quan và Nhắc nhở.
    pub header_band: bool,
    pub watermark: String,
    pub watermark_box: [f32; 2],
    pub watermark_size: [f32; 2],
    pub watermark_opacity: f32,
    pub grid_opacity: f32,
    pub halo: bool,
    pub divider: String,
    pub cloud: String,
    /// Bề ngang vân mây ở giữa đường chia (khung cao 16).
    pub cloud_width: f32,
    pub cloud_gold: bool,
    /// Mũi tên lùi, tiến; rỗng thì dùng mũi tên Lucide.
    pub nav_left: String,
    pub nav_right: String,
    /// Dấu đầu mục: Phong thủy, Ngày tốt nhất, Xem ngày theo tuổi.
    pub section_marks: [String; 3],
    pub section_box: f32,
    /// Bốn góc khung: trên trái, trên phải, dưới trái, dưới phải; khung 24×24.
    pub corners: [String; 4],
    pub today_width: f32,
    /// Phông chữ thường, phông số ngày và thứ, hệ số phóng chữ.
    pub sans: &'static str,
    pub display: &'static str,
    pub boost: f32,
    /// Theme vẽ từ file: các cờ và màu dưới đây mới có nghĩa.
    pub drawn: bool,
    pub band_filled: bool,
    /// Chữ trên dải đầu thẻ dùng màu vàng của icon.
    pub band_ink_gold: bool,
    pub frame: bool,
    pub header_bar: bool,
    pub ring_selected: bool,
    pub disc: bool,
    pub disc_round: bool,
    /// Trượt nhẹ khi đổi ngày trên Tờ lịch.
    pub turn: bool,
}

/// Đổi tọa độ của một đường chỉ gồm lệnh tuyệt đối M, L, C, H, V, Z.
fn map_path(path: &str, x: impl Fn(f64) -> f64, y: impl Fn(f64) -> f64) -> String {
    let mut out = String::new();
    let mut command = ' ';
    let mut index = 0;
    let mut number = String::new();
    let flush = |number: &mut String, command: char, index: &mut usize, out: &mut String| {
        if number.is_empty() {
            return;
        }
        let value: f64 = number.parse().unwrap_or_default();
        let is_x = command == 'H' || (command != 'V' && index.is_multiple_of(2));
        let mapped = if is_x { x(value) } else { y(value) };
        if !out.ends_with(|c: char| c.is_ascii_alphabetic()) {
            out.push(' ');
        }
        out.push_str(&mapped.to_string());
        *index += 1;
        number.clear();
    };
    for c in path.chars() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            number.push(c);
            continue;
        }
        flush(&mut number, command, &mut index, &mut out);
        if c.is_ascii_alphabetic() {
            command = c;
            index = 0;
            out.push(c);
        }
    }
    flush(&mut number, command, &mut index, &mut out);
    out
}

/// Dải gáy dài hơn mọi cửa sổ; `Band` cắt theo bề ngang thật.
const BAND_SPAN: f64 = 2560.0;

/// Lặp một đoạn hoa văn rộng `step` cho đủ `BAND_SPAN`.
fn tiled(tile: &str, step: f64) -> String {
    (0..)
        .map(|i| f64::from(i) * step)
        .take_while(|offset| *offset < BAND_SPAN)
        .map(|offset| map_path(tile, |x| x + offset, |y| y))
        .collect::<Vec<_>>()
        .join(" ")
}

fn corners(top_left: &str) -> [String; 4] {
    let flip = |v: f64| 24.0 - v;
    let keep = |v: f64| v;
    [
        top_left.to_string(),
        map_path(top_left, flip, keep),
        map_path(top_left, keep, flip),
        map_path(top_left, flip, flip),
    ]
}

const ZEN_WHEEL: &str = "M48 4A44 44 0 1 1 47.9 4Z M48 14A34 34 0 1 1 47.9 14Z M48 40A8 8 0 1 1 47.9 40Z M48 4V40 M48 56V92 M4 48H40 M56 48H92 M16.9 16.9L42.3 42.3 M53.7 53.7L79.1 79.1 M79.1 16.9L53.7 42.3 M42.3 53.7L16.9 79.1";

pub fn skin_art(skin: &str) -> Art {
    let plain = Art {
        flat: false,
        ornaments: false,
        serif: "Cambria",
        radius: [4.0, 8.0, 12.0],
        band: String::new(),
        band_gold_in_dark: false,
        header_band: false,
        watermark: String::new(),
        watermark_box: [96.0, 96.0],
        watermark_size: [96.0, 96.0],
        watermark_opacity: 0.0,
        grid_opacity: 0.0,
        halo: false,
        divider: String::new(),
        cloud: String::new(),
        cloud_width: 48.0,
        cloud_gold: false,
        nav_left: String::new(),
        nav_right: String::new(),
        section_marks: Default::default(),
        section_box: 24.0,
        corners: Default::default(),
        today_width: 1.5,
        turn: false,
        sans: "Segoe UI Variable Text",
        display: "Cambria",
        boost: 1.0,
        drawn: false,
        band_filled: false,
        band_ink_gold: false,
        frame: false,
        header_bar: false,
        ring_selected: false,
        disc: false,
        disc_round: false,
    };
    match skin {
        "inkwash" => Art {
            flat: true,
            ornaments: true,
            drawn: true,
            sans: "Playball",
            serif: "Playball",
            display: "Splash",
            boost: 1.15,
            radius: [2.0, 2.0, 2.0],
            band: crate::skins::path(skin, "band").into(),
            band_filled: true,
            header_band: true,
            divider: String::new(),
            section_marks: crate::skins::section_marks(skin),
            section_box: 16.0,
            ring_selected: true,
            disc: true,
            turn: true,
            ..plain
        },
        "qinglu" => Art {
            flat: true,
            ornaments: true,
            drawn: true,
            band_ink_gold: true,
            sans: "Cormorant Upright",
            serif: "Charmonman",
            display: "Charmonman",
            boost: 1.18,
            radius: [4.0, 4.0, 4.0],
            band: tiled("M0 9.5H11.5V2.5H4.5V6.5H8 M11.5 9.5H16 M0 0.5H16 M0 11.5H16", 16.0),
            header_band: true,
            frame: true,
            header_bar: true,
            section_marks: crate::skins::section_marks(skin),
            section_box: 20.0,
            ring_selected: true,
            disc: true,
            disc_round: true,
            turn: true,
            ..plain
        },
        "zen" => Art {
            flat: true,
            ornaments: true,
            serif: "Palatino Linotype",
            radius: [8.0, 12.0, 16.0],
            band: tiled("M0 4C5 0 15 0 20 4C25 8 35 8 40 4 M0 8C5 4 15 4 20 8C25 12 35 12 40 8", 40.0),
            watermark: ZEN_WHEEL.into(),
            watermark_opacity: 0.07,
            grid_opacity: 0.07,
            halo: true,
            divider: "M24 2C28 5 28 10 24 14C20 10 20 5 24 2Z M24 14C25 9 30 6 35 6C35 11 30 15 24 14Z M24 14C23 9 18 6 13 6C13 11 18 15 24 14Z M2 14H10 M38 14H46".into(),
            cloud: "M6 12H16C10 12 10 4 17 6C18 1 27 1 28 6C34 3 37 12 30 12H42".into(),
            section_marks: std::array::from_fn(|_| ZEN_WHEEL.to_string()),
            section_box: 96.0,
            today_width: 3.0,
            ..plain
        },
        "bloc" => Art {
            flat: true,
            ornaments: true,
            serif: "Times New Roman",
            radius: [4.0, 4.0, 8.0],
            band: tiled("M0 1C0 5 3 6 8 6C13 6 16 5 16 1 M0 6C0 10 3 11 8 11C13 11 16 10 16 6 M8 6V11", 16.0),
            band_gold_in_dark: true,
            header_band: true,
            watermark: "M58 22C90 28 150 28 182 22 M58 22C51 21 48 14 53 11C58 9 62 15 57 17 M182 22C189 21 192 14 187 11C182 9 178 15 183 17 M120 11C124 11 127 14 127 18C127 22 124 25 120 25C116 25 113 22 113 18C113 14 116 11 120 11Z M106 25C107 19 113 18 113 24 M134 25C133 19 127 18 127 24 M58 22C50 40 36 52 14 53C9 53 5 50 4 44C9 57 22 64 40 62C90 57 150 57 200 62C218 64 231 57 236 44C235 50 231 53 226 53C204 52 190 40 182 22 M52 63V88 M80 60V88 M160 60V88 M188 63V88 M52 70H188 M34 88H206 M24 94H216".into(),
            watermark_box: [240.0, 96.0],
            watermark_size: [240.0, 96.0],
            watermark_opacity: 0.18,
            grid_opacity: 0.11,
            divider: "M24 2C28 6 28 10 24 13C20 10 20 6 24 2Z M24 13C24 9 28 6 33 6C33 10 29 13 24 13Z M24 13C24 9 20 6 15 6C15 10 19 13 24 13Z M24 13C28 10 33 10 38 11C34 15 28 15 24 13Z M24 13C20 10 15 10 10 11C14 15 20 15 24 13Z".into(),
            cloud: "M2 13H18C13 13 13 6 19 7C19 2 28 1 30 6C32 2 41 2 41 8C47 6 50 13 44 13H62 M24 10C23 7 28 6 28 9C28 11 25 11 25.5 9.5 M35 10C34 7.5 39 7 38.5 10C38 11.5 35.5 11 36 9.8".into(),
            cloud_width: 64.0,
            cloud_gold: true,
            nav_left: "M13 5L6 12L13 19 M12 12C13.5 8.5 19 9 19 12.2C19 15.3 15 15.3 15 13".into(),
            nav_right: "M11 5L18 12L11 19 M12 12C10.5 8.5 5 9 5 12.2C5 15.3 9 15.3 9 13".into(),
            section_marks: [
                "M3 11C7 11 9 8 10 5H14C15 8 17 11 21 11 M3 11C3 13 5 13 6 13H18C19 13 21 13 21 11 M7 13V20 M17 13V20 M4 20H20 M12 5V3".into(),
                "M12 3C16 7 16 12 12 15C8 12 8 7 12 3Z M12 15C13 11 16 9 20 9C20 13 17 16 12 15Z M12 15C11 11 8 9 4 9C4 13 7 16 12 15Z M12 15V21".into(),
                "M12 3C17 3 21 7 21 12C21 17 17 21 12 21C7 21 3 17 3 12C3 7 7 3 12 3Z M12 3C9 7 9 9 12 12C15 9 15 7 12 3Z M12 21C9 17 9 15 12 12C15 15 15 17 12 21Z M3 12C7 9 9 9 12 12C9 15 7 15 3 12Z M21 12C17 9 15 9 12 12C15 15 17 15 21 12Z".into(),
            ],
            corners: corners("M0.5 24V13C0.5 9 3 6.5 6.5 6.5C6.5 3 9 0.5 13 0.5H24 M6.5 6.5C10 6 12.5 9 11 11.5C9.5 14 5.5 13 6 10.5C6.3 9 8.5 9 8.5 10.5"),
            turn: true,
            ..plain
        },
        _ => plain,
    }
}

#[cfg(test)]
mod dinh_tests {
    use super::*;
    use crate::theme::*;

    const ACCENTS: [&str; 4] = ["#1f4e79", "#6b3e1f", "#2d6355", "#45382c"];

    #[test]
    fn every_dinh_text_pair_is_readable_over_any_wallpaper() {
        for mode in [Theme::Light, Theme::Dark, Theme::Glass] {
            for accent in ACCENTS {
                let c = skin_colors("bloc", mode, accent, None, None);
                for text in [c.ink, c.muted, c.accent, c.gold, c.red, c.green] {
                    assert!(
                        readable_on(text, &[c.paper, c.surface]),
                        "{mode:?} {accent} {text:?}"
                    );
                }
                assert!(readable_on(c.on_accent, &[c.accent]), "{mode:?} {accent}");
            }
        }
    }

    #[test]
    fn each_built_skin_has_its_own_art_and_the_simple_one_has_none() {
        let simple = skin_art("modern");
        assert!(!simple.flat && !simple.ornaments && simple.corners[0].is_empty());
        assert_eq!(skin_art("taoist"), simple);
        let dinh = skin_art("bloc");
        assert!(dinh.flat && dinh.header_band && dinh.turn);
        assert_ne!(dinh.watermark, skin_art("zen").watermark);
        assert_ne!(skin_marks("bloc"), skin_marks("zen"));
        assert_ne!(skin_marks("bloc"), simple_marks());
    }

    #[test]
    fn paths_are_mirrored_and_repeated_by_coordinate() {
        assert_eq!(
            map_path("M1 2C3 4 5 6 7 8H9V10Z", |x| 24.0 - x, |y| y),
            "M23 2C21 4 19 6 17 8H15V10Z"
        );
        assert_eq!(map_path("M.5 24", |x| x, |y| 24.0 - y), "M0.5 0");
        let band = tiled("M0 1H16", 170.0);
        assert!(band.starts_with("M0 1H16 M170 1H186 "), "{band}");
        // Đủ dài cho cửa sổ rộng nhất; `Band` cắt phần thừa.
        assert!(band.ends_with("M2550 1H2566"), "{band}");
    }
}

#[cfg(test)]
mod drawn_tests {
    use crate::theme::*;

    #[test]
    fn every_ink_and_mineral_text_pair_is_readable_over_any_wallpaper() {
        let skins = [
            ("inkwash", ["#2b4c66", "#080808", "#7a4a24", "#2f5d50"]),
            ("qinglu", ["#17508a", "#135c3d", "#a4231a", "#7a4a1e"]),
        ];
        for (skin, accents) in skins {
            for mode in [Theme::Light, Theme::Dark, Theme::Glass] {
                for accent in accents {
                    let c = skin_colors(skin, mode, accent, None, None);
                    for text in [c.ink, c.muted, c.gold, c.red, c.green, c.accent] {
                        for background in [c.paper, c.surface] {
                            for wall in [[0, 0, 0], [255, 255, 255]] {
                                let ratio = contrast(text, background, wall);
                                assert!(ratio >= 4.5, "{skin} {mode:?} {accent}: {ratio:.2}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_main_dialog_button_is_readable_in_every_theme_with_its_own_dialog() {
        for skin in ["zen", "bloc", "inkwash", "qinglu"] {
            for mode in [Theme::Light, Theme::Dark] {
                let colors = skin_colors(skin, mode, "#1f4e79", None, None);
                let (fill, text, _) = dialog_paint(skin, mode, &colors);
                for wall in [[0, 0, 0], [255, 255, 255]] {
                    let ratio = contrast(text, fill, wall);
                    assert!(ratio >= 4.5, "{skin} {mode:?}: {ratio:.2}");
                }
            }
        }
    }

    #[test]
    fn the_mineral_theme_keeps_its_bright_azure_in_the_dark() {
        let c = skin_colors("qinglu", Theme::Dark, "#17508a", None, None);
        assert_eq!(c.accent, rgb(0x8cccff));
    }
}
