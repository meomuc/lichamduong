//! Bảng màu riêng của từng theme.

use super::*;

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
