//! Bảng màu theme Đơn giản (theo `design-system/MASTER.md`), tính ở Rust rồi đẩy vào `global Theme`.

use lunar_core::config::Theme;

pub type Rgba = [u8; 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub paper: Rgba,
    pub surface: Rgba,
    pub line: Rgba,
    pub edge: Rgba,
    pub ink: Rgba,
    pub muted: Rgba,
    pub accent: Rgba,
    pub on_accent: Rgba,
    pub gold: Rgba,
    pub red: Rgba,
    pub green: Rgba,
    pub band: Rgba,
    pub ring: Rgba,
}

const DEFAULT_ACCENT: [u8; 3] = [0x1e, 0x3a, 0x8a];

const fn rgb(hex: u32) -> Rgba {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255]
}

const fn with_alpha(color: Rgba, alpha: u8) -> Rgba {
    [color[0], color[1], color[2], alpha]
}

/// `#rrggbb` hoặc `#rgb`; sai định dạng thì `None`.
pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    let expanded: String = match digits.len() {
        3 => digits.chars().flat_map(|c| [c, c]).collect(),
        6 => digits.to_string(),
        _ => return None,
    };
    let value = u32::from_str_radix(&expanded, 16).ok()?;
    Some([(value >> 16) as u8, (value >> 8) as u8, value as u8])
}

fn luminance([r, g, b]: [f64; 3]) -> f64 {
    let channel = |v: f64| {
        let s = v / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// Phủ màu có độ trong lên nền.
fn over(color: Rgba, under: [f64; 3]) -> [f64; 3] {
    let a = f64::from(color[3]) / 255.0;
    [0, 1, 2].map(|i| f64::from(color[i]) * a + under[i] * (1.0 - a))
}

/// Tương phản WCAG của chữ trên nền, khi nền nằm trên một hình nền đặc `wallpaper`.
pub fn contrast(foreground: Rgba, background: Rgba, wallpaper: [u8; 3]) -> f64 {
    let wall = wallpaper.map(f64::from);
    let bg = over(background, wall);
    let fg = over(foreground, bg);
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn mix(from: Rgba, to: Rgba, amount: f64) -> Rgba {
    let blend = |i: usize| {
        (f64::from(from[i]) + (f64::from(to[i]) - f64::from(from[i])) * amount).round() as u8
    };
    [blend(0), blend(1), blend(2), 255]
}

/// Đạt 4.5:1 trên mọi nền ở cả hai hình nền đen và trắng.
fn readable_on(color: Rgba, backgrounds: &[Rgba]) -> bool {
    backgrounds.iter().all(|&bg| {
        [[0, 0, 0], [255, 255, 255]]
            .iter()
            .all(|&wall| contrast(color, bg, wall) >= 4.5)
    })
}

/// Kéo màu nhấn về cực (đen trên nền sáng, trắng trên nền tối) tới khi đọc được.
fn fitted_accent(accent: [u8; 3], pole: Rgba, backgrounds: &[Rgba]) -> Rgba {
    let start = [accent[0], accent[1], accent[2], 255];
    (0..=20)
        .map(|step| mix(start, pole, f64::from(step) / 20.0))
        .find(|candidate| readable_on(*candidate, backgrounds))
        .unwrap_or(pole)
}

pub fn colors(theme: Theme, accent: &str) -> Colors {
    let accent = parse_hex(accent).unwrap_or(DEFAULT_ACCENT);
    let (base, pole, ring) = match theme {
        Theme::Dark => (
            Colors {
                paper: rgb(0x16181d),
                surface: rgb(0x1f232b),
                line: rgb(0x333945),
                edge: rgb(0x8b93a3),
                ink: rgb(0xeef1f6),
                muted: rgb(0xb4bccb),
                accent: rgb(0),
                on_accent: rgb(0x16181d),
                gold: rgb(0xe0a94a),
                red: rgb(0xff8a80),
                green: rgb(0x6fd08c),
                band: rgb(0x8f2d2d),
                ring: rgb(0),
            },
            rgb(0xffffff),
            with_alpha(rgb(0xffffff), 71),
        ),
        Theme::Light | Theme::Glass => (
            Colors {
                paper: rgb(0xfffdf8),
                surface: rgb(0xf5f1e8),
                line: rgb(0xe5dfd2),
                edge: rgb(0x857d6d),
                ink: rgb(0x0f172a),
                muted: rgb(0x475569),
                accent: rgb(0),
                on_accent: rgb(0xffffff),
                gold: rgb(0x8a5406),
                red: rgb(0xb91c1c),
                green: rgb(0x166534),
                band: rgb(0xb91c1c),
                ring: rgb(0),
            },
            rgb(0x000000),
            with_alpha(rgb(0x0f172a), 82),
        ),
    };
    let accent = fitted_accent(accent, pole, &[base.paper, base.surface]);
    let mut colors = Colors {
        accent,
        ring,
        ..base
    };
    if theme == Theme::Glass {
        // Trong mờ nhưng đủ đục để chữ đạt 4.5:1 trên mọi hình nền.
        colors.paper = with_alpha(colors.paper, 230);
        colors.surface = with_alpha(colors.surface, 240);
    }
    colors
}

fn is_dark_background(background: Rgba) -> bool {
    let wall = [0, 0, 0];
    let white = contrast(rgb(0xffffff), background, wall);
    let black = contrast(rgb(0x000000), background, wall);
    white > black
}

/// Bảng màu theme Đơn giản của một widget có màu nền hay màu chữ riêng.
#[cfg(test)]
fn colors_for(theme: Theme, accent: &str, background: Option<&str>, text: Option<&str>) -> Colors {
    customize(colors, theme, accent, background, text)
}

/// Áp màu nền, màu chữ riêng lên bảng màu `palette` của theme: suy cả bảng từ màu nền, rồi kéo mọi
/// màu chữ về cực cho tới khi đọc được (4.5:1 trên giấy và vùng phụ).
fn customize(
    palette: fn(Theme, &str) -> Colors,
    theme: Theme,
    accent: &str,
    background: Option<&str>,
    text: Option<&str>,
) -> Colors {
    let base = palette(theme, accent);
    let background = background.and_then(parse_hex);
    let text = text.and_then(parse_hex);
    if background.is_none() && text.is_none() {
        return base;
    }
    let paper = background.map_or(base.paper, |[r, g, b]| [r, g, b, 255]);
    let dark = background.map_or(theme == Theme::Dark, |_| is_dark_background(paper));
    let (pole, away) = if dark {
        (rgb(0xffffff), rgb(0x000000))
    } else {
        (rgb(0x000000), rgb(0xffffff))
    };
    // Bảng màu mượn từ chế độ sáng hay tối hợp với nền.
    let tone = if background.is_some() {
        palette(if dark { Theme::Dark } else { Theme::Light }, accent)
    } else {
        base
    };
    let mut c = Colors { paper, ..tone };
    if background.is_some() {
        // Vùng phụ ngả về phía chữ; nếu thế làm chữ khó đọc thì ngả ngược lại.
        let toward = mix(paper, pole, 0.05);
        c.surface = if contrast(pole, toward, [0, 0, 0]) >= 4.5
            && contrast(pole, toward, [255, 255, 255]) >= 4.5
        {
            toward
        } else {
            mix(paper, away, 0.05)
        };
        c.line = mix(paper, pole, 0.14);
        c.edge = (0..=20)
            .map(|step| mix(mix(paper, pole, 0.5), pole, f64::from(step) / 20.0))
            .find(|candidate| {
                [c.paper, c.surface].iter().all(|&bg| {
                    contrast(*candidate, bg, [0, 0, 0]) >= 3.0
                        && contrast(*candidate, bg, [255, 255, 255]) >= 3.0
                })
            })
            .unwrap_or(pole);
    }
    let backgrounds = [c.paper, c.surface];
    let fit = |color: Rgba| fitted_accent([color[0], color[1], color[2]], pole, &backgrounds);
    c.ink = match text {
        Some([r, g, b]) => fit([r, g, b, 255]),
        None => fit(c.ink),
    };
    c.muted = match text {
        // Chữ phụ đi theo màu chữ đã chọn, nhạt hơn một bậc.
        Some(_) => fit(mix(c.ink, c.paper, 0.25)),
        None => fit(c.muted),
    };
    c.gold = fit(c.gold);
    c.red = fit(c.red);
    c.green = fit(c.green);
    let wanted = parse_hex(accent).unwrap_or(DEFAULT_ACCENT);
    c.accent = fit([wanted[0], wanted[1], wanted[2], 255]);
    c.on_accent = if contrast(rgb(0xffffff), c.accent, [0, 0, 0])
        >= contrast(rgb(0x000000), c.accent, [0, 0, 0])
    {
        rgb(0xffffff)
    } else {
        rgb(0x000000)
    };
    c
}

#[cfg(test)]
mod custom_tests {
    use super::*;

    fn readable(c: &Colors) -> bool {
        [c.ink, c.muted, c.accent, c.gold, c.red, c.green]
            .iter()
            .all(|&text| {
                [c.paper, c.surface].iter().all(|&bg| {
                    [[0, 0, 0], [255, 255, 255]]
                        .iter()
                        .all(|&wall| contrast(text, bg, wall) >= 4.5)
                })
            })
    }

    #[test]
    fn without_custom_colors_the_theme_is_untouched() {
        assert_eq!(
            colors_for(Theme::Light, "#1e3a8a", None, None),
            colors(Theme::Light, "#1e3a8a")
        );
    }

    #[test]
    fn a_hard_to_read_text_color_is_adjusted_until_it_reads() {
        // Trắng trên nền sáng: không đọc được.
        let c = colors_for(Theme::Light, "#1e3a8a", None, Some("#ffffff"));
        assert!(readable(&c), "{c:?}");
        assert_ne!(c.ink, rgb(0xffffff));
        // Màu dễ đọc được giữ nguyên.
        let ok = colors_for(Theme::Light, "#1e3a8a", None, Some("#0f172a"));
        assert_eq!(ok.ink, rgb(0x0f172a));
    }

    #[test]
    fn any_background_gives_a_readable_palette_light_or_dark() {
        for bg in [
            "#fce7f3", "#172554", "#1f2937", "#808080", "#ffff00", "#000000", "#ffffff",
        ] {
            for theme in [Theme::Light, Theme::Dark] {
                let c = colors_for(theme, "#1e3a8a", Some(bg), None);
                assert_eq!(c.paper[..3], parse_hex(bg).unwrap(), "{bg}");
                assert!(readable(&c), "{bg} {theme:?} {c:?}");
            }
        }
    }

    #[test]
    fn a_dark_background_gets_light_text() {
        let c = colors_for(Theme::Light, "#1e3a8a", Some("#172554"), None);
        assert!(c.ink[0] > 200 && c.ink[1] > 200);
    }

    #[test]
    fn a_bad_hex_is_ignored() {
        assert_eq!(
            colors_for(Theme::Light, "#1e3a8a", Some("xanh"), Some("đỏ")),
            colors(Theme::Light, "#1e3a8a")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALLPAPERS: [[u8; 3]; 2] = [[0, 0, 0], [255, 255, 255]];
    const MODES: [Theme; 3] = [Theme::Light, Theme::Dark, Theme::Glass];

    fn texts(c: &Colors) -> [(&'static str, Rgba); 6] {
        [
            ("ink", c.ink),
            ("muted", c.muted),
            ("gold", c.gold),
            ("red", c.red),
            ("green", c.green),
            ("accent", c.accent),
        ]
    }

    #[test]
    fn every_text_colour_reaches_aa_on_paper_and_surface_in_every_mode() {
        for mode in MODES {
            let c = colors(mode, "#1e3a8a");
            for (name, text) in texts(&c) {
                for background in [c.paper, c.surface] {
                    for wall in WALLPAPERS {
                        let ratio = contrast(text, background, wall);
                        assert!(ratio >= 4.5, "{mode:?} {name}: {ratio:.2}");
                    }
                }
            }
        }
    }

    #[test]
    fn text_on_the_accent_and_on_the_band_is_readable() {
        for mode in MODES {
            let c = colors(mode, "#1e3a8a");
            assert!(
                contrast(c.on_accent, c.accent, [255, 255, 255]) >= 4.5,
                "{mode:?}"
            );
        }
        let light = colors(Theme::Light, "#1e3a8a");
        assert!(contrast(rgb(0xffffff), light.band, [255, 255, 255]) >= 4.5);
    }

    #[test]
    fn the_edge_of_controls_reaches_three_to_one() {
        for mode in [Theme::Light, Theme::Dark] {
            let c = colors(mode, "#1e3a8a");
            assert!(
                contrast(c.edge, c.paper, [255, 255, 255]) >= 3.0,
                "{mode:?}"
            );
        }
    }

    #[test]
    fn a_pale_accent_is_pulled_until_it_can_be_read() {
        let c = colors(Theme::Light, "#ffe066");
        assert!(contrast(c.accent, c.paper, [255, 255, 255]) >= 4.5);
        // Nền tối kéo về phía trắng, nền sáng kéo về phía đen.
        let dark = colors(Theme::Dark, "#1e3a8a");
        assert!(dark.accent[2] > 0x8a);
    }

    #[test]
    fn a_bad_accent_falls_back_to_the_default() {
        assert_eq!(
            colors(Theme::Light, "xanh"),
            colors(Theme::Light, "#1e3a8a")
        );
        assert_eq!(parse_hex("#abc"), Some([0xaa, 0xbb, 0xcc]));
        assert_eq!(parse_hex("#12345"), None);
    }
}

/// Đường vẽ các ký hiệu của theme Đơn giản (xem `design-system/MASTER.md`, mục Bộ ký hiệu).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkPaths {
    pub selected: String,
    pub today: String,
    pub good: String,
    pub bad: String,
    pub reminder: String,
}

/// Vòng đứt: 16 cung, mỗi cung 14° cách nhau 8,5°, trong khung 40×40.
fn dashed_ring() -> String {
    let point = |degrees: f64| {
        let radian = degrees.to_radians();
        (20.0 + 19.0 * radian.cos(), 20.0 + 19.0 * radian.sin())
    };
    (0..16)
        .map(|i| {
            let start = f64::from(i) * 22.5;
            let (x0, y0) = point(start);
            let (x1, y1) = point(start + 14.0);
            format!("M{x0:.2} {y0:.2}A19 19 0 0 1 {x1:.2} {y1:.2}")
        })
        .collect()
}

pub fn simple_marks() -> MarkPaths {
    MarkPaths {
        selected: "M1 20A19 19 0 1 1 39 20A19 19 0 1 1 1 20Z".into(),
        today: dashed_ring(),
        good: "M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z".into(),
        bad: "M18 6 6 18 M6 6l12 12".into(),
        reminder: "M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8z".into(),
    }
}

#[cfg(test)]
mod mark_tests {
    use super::*;

    #[test]
    fn the_four_marks_differ_in_shape_not_only_in_color() {
        let m = simple_marks();
        let shapes = [&m.selected, &m.today, &m.good, &m.bad, &m.reminder];
        for (i, a) in shapes.iter().enumerate() {
            assert!(!a.is_empty());
            for b in &shapes[i + 1..] {
                assert_ne!(a, b);
            }
        }
        // Vòng hôm nay là các cung rời, vòng chọn là một nét liền.
        assert_eq!(m.today.matches('M').count(), 16);
        assert_eq!(m.selected.matches('M').count(), 1);
    }
}

/// Bảng màu gốc của theme Thiền (`.scratch/specs/themes/zen.theme.json`); `accent` được kéo riêng.
fn zen_colors(theme: Theme, accent: &str) -> Colors {
    let (base, pole) = match theme {
        Theme::Dark => (
            Colors {
                paper: rgb(0x141b1c),
                surface: rgb(0x1c2527),
                line: rgb(0x324245),
                edge: rgb(0x7f9396),
                ink: rgb(0xecebe0),
                muted: rgb(0xabbbb6),
                accent: rgb(0),
                on_accent: rgb(0x141b1c),
                gold: rgb(0xe3b45c),
                red: rgb(0xff968c),
                green: rgb(0x7ccb97),
                band: rgb(0x5e2a43),
                ring: with_alpha(rgb(0xffffff), 0x47),
            },
            rgb(0xffffff),
        ),
        Theme::Light | Theme::Glass => (
            Colors {
                paper: rgb(0xfbf7ec),
                surface: rgb(0xf2ecdb),
                line: rgb(0xddd4ba),
                edge: rgb(0x7e775b),
                ink: rgb(0x23291f),
                muted: rgb(0x525d4c),
                accent: rgb(0),
                on_accent: rgb(0xffffff),
                gold: rgb(0x7a5205),
                red: rgb(0xa4262c),
                green: rgb(0x2c6640),
                band: rgb(0x7e3552),
                ring: with_alpha(rgb(0x23291f), 0x52),
            },
            rgb(0x000000),
        ),
    };
    finish(base, pole, theme, accent, [0x9c, 0x3d, 0x63])
}

/// Bảng màu của theme đọc từ file (Thủy Mặc, Công Bút).
fn drawn_colors(skin: &str, theme: Theme, accent: &str, fallback: [u8; 3]) -> Colors {
    let c = |key| crate::skins::palette_color(skin, theme, key);
    let pole = if theme == Theme::Dark {
        rgb(0xffffff)
    } else {
        rgb(0x000000)
    };
    let base = Colors {
        paper: c("paper"),
        surface: c("surface"),
        line: c("line"),
        edge: c("edge"),
        ink: c("ink"),
        muted: c("muted"),
        accent: rgb(0),
        on_accent: c("on-accent"),
        gold: c("gold"),
        red: c("red"),
        green: c("green"),
        band: c("band"),
        ring: c("ring"),
    };
    finish(base, pole, theme, accent, fallback)
}

fn inkwash_colors(theme: Theme, accent: &str) -> Colors {
    drawn_colors("inkwash", theme, accent, [0x2b, 0x4c, 0x66])
}

fn qinglu_colors(theme: Theme, accent: &str) -> Colors {
    // Thạch thanh kéo về trắng thì bạc màu: nền tối dùng lam sáng riêng của bản vẽ.
    let accent = if theme == Theme::Dark && accent.eq_ignore_ascii_case("#17508a") {
        "#8cccff"
    } else {
        accent
    };
    drawn_colors("qinglu", theme, accent, [0x17, 0x50, 0x8a])
}

/// Bảng màu của một widget theo theme. Màu nền hay màu chữ riêng vẫn được ưu tiên.
pub fn skin_colors(
    skin: &str,
    theme: Theme,
    accent: &str,
    background: Option<&str>,
    text: Option<&str>,
) -> Colors {
    let palette = match skin {
        "zen" => zen_colors,
        "bloc" => dinh_colors,
        "inkwash" => inkwash_colors,
        "qinglu" => qinglu_colors,
        _ => colors,
    };
    customize(palette, theme, accent, background, text)
}

/// Màu nét dải gáy. Nền riêng có thể làm nét chìm vào dải: khi đó dùng màu sáng.
pub fn band_ink(colors: &Colors, gold: bool, custom_background: bool) -> Rgba {
    let ink = if gold { colors.gold } else { colors.paper };
    if custom_background && contrast(ink, colors.band, [0, 0, 0]) < 3.0 {
        rgb(0xfff8e8)
    } else {
        ink
    }
}

pub fn skin_marks(skin: &str) -> MarkPaths {
    if crate::skins::is_drawn(skin) {
        let own = |key: &str| crate::skins::mark(skin, key).to_string();
        let mut marks = simple_marks();
        if skin == "inkwash" {
            marks = MarkPaths {
                selected: own("selected"),
                today: own("today"),
                good: own("good"),
                bad: own("bad"),
                reminder: own("reminder"),
            };
        } else {
            marks.selected = "M20 1A19 19 0 1 1 19.9 1Z M20 4A16 16 0 1 1 19.9 4Z".into();
            marks.today = "M20 1C25 1 26 6 29 7C33 7 34 11 33 13C37 15 39 18 39 20C39 23 37 26 33 27C34 31 32 34 29 33C27 35 24 39 20 39C16 39 13 35 11 33C7 34 6 30 7 27C3 26 1 23 1 20C1 17 3 14 7 13C6 9 9 6 11 7C13 5 16 1 20 1Z".into();
            marks.good = "M12 12C8 9 8.5 3.5 12 3.5C15.5 3.5 16 9 12 12Z M12 12C13.5 7.2 18.6 5 20 8.4C21 11.6 16 14 12 12Z M12 12C17 12 20.5 16.3 17.6 18.5C14.8 20.6 11.5 16 12 12Z M12 12C12.5 16 9.2 20.6 6.4 18.5C3.5 16.3 7 12 12 12Z M12 12C8 14 3 11.6 4 8.4C5.4 5 10.5 7.2 12 12Z".into();
            marks.bad =
                "M5 5C11 6 17 12 19 19C13 17 7 12 5 5Z M19 5C17 12 11 18 5 19C7 12 13 7 19 5Z"
                    .into();
            marks.reminder =
                "M12 2C13 8 19 11 19 15.5C19 19.4 16 22 12 22C8 22 5 19.4 5 15.5C5 11 11 8 12 2Z"
                    .into();
        }
        return marks;
    }
    if skin == "bloc" {
        return MarkPaths {
            selected: simple_marks().selected,
            today: "M20 2C30 2 38 10 38 20C38 30 30 38 20 38C10 38 2 30 2 20C2 10 10 2 20 2Z M20 5.5C28 5.5 34.5 12 34.5 20C34.5 28 28 34.5 20 34.5C12 34.5 5.5 28 5.5 20C5.5 12 12 5.5 20 5.5Z".into(),
            good: "M12 3C16 7 16 12 12 16C8 12 8 7 12 3Z M12 16C13 12 16 10 21 10C21 14 17 17 12 16Z M12 16C11 12 8 10 3 10C3 14 7 17 12 16Z M5 20H19".into(),
            bad: "M5 11C2 11 2 6 7 7C7 2 15 2 16 6C20 4 23 11 18 11Z M12 13L9 17H14L11 22".into(),
            reminder: "M7 17C8 14 7 8 12 6C17 8 16 14 17 17Z M12 6V3 M5 17H19 M10 20.5H14".into(),
        };
    }
    if skin != "zen" {
        return simple_marks();
    }
    MarkPaths {
        selected: "M20 1C23 5 27 6 31 5C31 9 34 12 39 13C37 17 37 23 39 27C34 28 31 31 31 35C27 34 23 35 20 39C17 35 13 34 9 35C9 31 6 28 1 27C3 23 3 17 1 13C6 12 9 9 9 5C13 6 17 5 20 1Z".into(),
        today: "M20.00 1.50h.01M29.25 3.98h.01M36.02 10.75h.01M38.50 20.00h.01M36.02 29.25h.01M29.25 36.02h.01M20.00 38.50h.01M10.75 36.02h.01M3.98 29.25h.01M1.50 20.00h.01M3.98 10.75h.01M10.75 3.98h.01".into(),
        good: "M12 4C15 7 15 12 12 16C9 12 9 7 12 4Z M12 16C13 11 17 9 21 9C21 14 17 17 12 16Z M12 16C11 11 7 9 3 9C3 14 7 17 12 16Z M4 20H20".into(),
        bad: "M3 9C6 6 9 6 12 9C15 12 18 12 21 9 M3 16C6 13 9 13 12 16C15 19 18 19 21 16".into(),
        reminder: "M6 17V11C6 7 9 5 12 5C15 5 18 7 18 11V17Z M4 17H20 M12 5V3 M10 20C11 21.5 13 21.5 14 20".into(),
    }
}

#[cfg(test)]
mod zen_tests {
    use super::*;

    const ACCENTS: [&str; 4] = ["#9c3d63", "#4a5d4e", "#7a5205", "#2c5a78"];

    #[test]
    fn every_zen_text_pair_is_readable_over_any_wallpaper() {
        for mode in [Theme::Light, Theme::Dark, Theme::Glass] {
            for accent in ACCENTS {
                let c = skin_colors("zen", mode, accent, None, None);
                let texts = [c.ink, c.muted, c.accent, c.gold, c.red, c.green];
                for text in texts {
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
    fn zen_has_its_own_palette_and_marks_while_other_skins_stay_simple() {
        let zen = skin_colors("zen", Theme::Light, "#9c3d63", None, None);
        let simple = colors(Theme::Light, "#9c3d63");
        assert_ne!(zen.paper, simple.paper);
        assert_eq!(
            skin_colors("modern", Theme::Light, "#9c3d63", None, None),
            simple
        );
        assert_eq!(
            skin_colors("taoist", Theme::Light, "#9c3d63", None, None),
            simple
        );
        let marks = skin_marks("zen");
        let shapes = [
            &marks.selected,
            &marks.today,
            &marks.good,
            &marks.bad,
            &marks.reminder,
        ];
        for (i, a) in shapes.iter().enumerate() {
            assert!(shapes.iter().skip(i + 1).all(|b| a != b));
        }
        assert_ne!(marks.good, simple_marks().good);
    }

    #[test]
    fn a_custom_text_colour_keeps_the_skin_palette() {
        for skin in ["zen", "bloc"] {
            let stock = skin_colors(skin, Theme::Light, "#9c3d63", None, None);
            let c = skin_colors(skin, Theme::Light, "#9c3d63", None, Some("#112233"));
            assert_eq!(
                (c.paper, c.surface, c.band),
                (stock.paper, stock.surface, stock.band)
            );
            assert_eq!(c.ink, rgb(0x112233), "{skin}");
        }
    }

    #[test]
    fn a_custom_background_keeps_the_skin_band_and_stays_readable() {
        for skin in ["zen", "bloc"] {
            for background in ["#fce7f3", "#172554", "#808080"] {
                let c = skin_colors(skin, Theme::Light, "#9c3d63", Some(background), None);
                assert_eq!(c.paper[..3], parse_hex(background).unwrap());
                let dark = is_dark_background(c.paper);
                let mode = if dark { Theme::Dark } else { Theme::Light };
                let stock = skin_colors(skin, mode, "#9c3d63", None, None);
                assert_eq!(c.band, stock.band, "{skin} {background}");
                for text in [c.ink, c.muted, c.accent, c.gold, c.red, c.green] {
                    assert!(
                        readable_on(text, &[c.paper, c.surface]),
                        "{skin} {background}"
                    );
                }
                let ink = band_ink(&c, false, true);
                assert!(
                    contrast(ink, c.band, [0, 0, 0]) >= 3.0,
                    "{skin} {background}"
                );
            }
        }
    }

    #[test]
    fn stock_palettes_keep_their_designed_band_ink() {
        let c = skin_colors("zen", Theme::Dark, "#9c3d63", None, None);
        assert_eq!(band_ink(&c, false, false), c.paper);
        assert_eq!(band_ink(&c, true, false), c.gold);
    }
}

/// Bảng màu gốc của theme Đình Làng (`.scratch/specs/themes/dinh.theme.json`).
fn dinh_colors(theme: Theme, accent: &str) -> Colors {
    let (base, pole) = match theme {
        Theme::Dark => (
            Colors {
                paper: rgb(0x1a1210),
                surface: rgb(0x271b17),
                line: rgb(0x48332a),
                edge: rgb(0x9c806a),
                ink: rgb(0xf3e7d0),
                muted: rgb(0xc4ae92),
                accent: rgb(0),
                on_accent: rgb(0x1a1210),
                gold: rgb(0xe2b04e),
                red: rgb(0xff9384),
                green: rgb(0x8cc98a),
                band: rgb(0x521a13),
                ring: with_alpha(rgb(0xffffff), 0x47),
            },
            rgb(0xffffff),
        ),
        Theme::Light | Theme::Glass => (
            Colors {
                paper: rgb(0xf9f1de),
                surface: rgb(0xf0e3c6),
                line: rgb(0xd9c39a),
                edge: rgb(0x86704a),
                ink: rgb(0x2b1d14),
                muted: rgb(0x5e4b38),
                accent: rgb(0),
                on_accent: rgb(0xffffff),
                gold: rgb(0x795100),
                red: rgb(0xa3221b),
                green: rgb(0x2f6434),
                band: rgb(0x7a2618),
                ring: with_alpha(rgb(0x2b1d14), 0x52),
            },
            rgb(0x000000),
        ),
    };
    finish(base, pole, theme, accent, [0x1f, 0x4e, 0x79])
}

/// Kéo màu nhấn cho đọc được và làm trong nền ở chế độ Glass.
fn finish(base: Colors, pole: Rgba, theme: Theme, accent: &str, fallback: [u8; 3]) -> Colors {
    let wanted = parse_hex(accent).unwrap_or(fallback);
    let mut colors = Colors {
        accent: fitted_accent(wanted, pole, &[base.paper, base.surface]),
        ..base
    };
    if theme == Theme::Glass {
        colors.paper = with_alpha(colors.paper, 230);
        colors.surface = with_alpha(colors.surface, 240);
    }
    colors
}

/// Màu riêng của theme vẽ từ file; theme khác không dùng nên để trong suốt.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DrawnPaint {
    pub header_top: Rgba,
    pub header_bottom: Rgba,
    pub header_ink: Rgba,
    pub icon_gold: Rgba,
    pub today_fill: Rgba,
    pub today_line: Rgba,
    pub today_text: Rgba,
    pub selected_tint: Rgba,
    pub discs: [Rgba; 3],
    pub disc_ink: Rgba,
}

pub fn drawn_paint(skin: &str, mode: Theme, colors: &Colors) -> DrawnPaint {
    let deco = |key| crate::skins::deco(skin, mode, key);
    match skin {
        "inkwash" => DrawnPaint {
            icon_gold: colors.gold,
            today_fill: colors.red,
            selected_tint: colors.accent,
            discs: [colors.red; 3],
            disc_ink: colors.paper,
            ..DrawnPaint::default()
        },
        "qinglu" => DrawnPaint {
            header_top: deco("bar1"),
            header_bottom: deco("bar2"),
            header_ink: deco("bartext"),
            icon_gold: deco("leaf-light"),
            today_fill: deco("cinnabar"),
            today_line: deco("leaf"),
            today_text: rgb(0xfdf6e3),
            selected_tint: deco("leaf"),
            discs: [deco("azure"), deco("cinnabar"), deco("mala")],
            disc_ink: deco("leaf-light"),
        },
        _ => DrawnPaint::default(),
    }
}

/// Nút chính của Hộp thoại nhắc nhở không nền: màu tô, màu chữ, nét viền trong.
pub fn dialog_paint(skin: &str, mode: Theme, colors: &Colors) -> (Rgba, Rgba, Rgba) {
    let drawn = drawn_paint(skin, mode, colors);
    match skin {
        "inkwash" => (drawn.today_fill, colors.paper, drawn.today_line),
        "qinglu" => (drawn.today_fill, drawn.today_text, drawn.today_line),
        // Biển son viền vàng của đình làng.
        "bloc" => (colors.band, rgb(0xfbebc4), rgb(0xc39a3e)),
        _ => (colors.accent, colors.on_accent, [0; 4]),
    }
}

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
    use super::*;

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
