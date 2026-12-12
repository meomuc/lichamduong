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

/// Bảng màu của một widget có màu nền hay màu chữ riêng: suy cả bảng từ màu nền, rồi kéo mọi màu chữ
/// về cực cho tới khi đọc được (4.5:1 trên giấy và vùng phụ).
pub fn colors_for(
    theme: Theme,
    accent: &str,
    background: Option<&str>,
    text: Option<&str>,
) -> Colors {
    let base = colors(theme, accent);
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
        colors(if dark { Theme::Dark } else { Theme::Light }, accent)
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
