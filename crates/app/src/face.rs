//! Mặt đồng hồ: Rust sinh SVG trong khung 320×320, `resvg` dựng thành ảnh đúng cỡ điểm ảnh thật.
//! Kim và chữ số giờ do Slint vẽ đè lên (xem `ui/clock.slint`).

use crate::fonts;
use crate::theme::{Colors, Rgba};
use lunar_core::clock::{branch_turn, Face};
use lunar_core::fengshui::ClockInfo;
use std::f64::consts::PI;
use std::fmt::Write;

/// Cạnh khung vẽ của mặt đồng hồ.
pub const SIZE: f64 = 320.0;
const CENTER: f64 = SIZE / 2.0;
const SYNODIC_MONTH: f64 = 29.530_588_853;
const SERIF: &str = "Cambria, TW-Kai, serif";
const SANS: &str = "Segoe UI, sans-serif";

const TERMS: [&str; 24] = [
    "Xuân Phân",
    "Thanh Minh",
    "Cốc Vũ",
    "Lập Hạ",
    "Tiểu Mãn",
    "Mang Chủng",
    "Hạ Chí",
    "Tiểu Thử",
    "Đại Thử",
    "Lập Thu",
    "Xử Thử",
    "Bạch Lộ",
    "Thu Phân",
    "Hàn Lộ",
    "Sương Giáng",
    "Lập Đông",
    "Tiểu Tuyết",
    "Đại Tuyết",
    "Đông Chí",
    "Tiểu Hàn",
    "Đại Hàn",
    "Lập Xuân",
    "Vũ Thủy",
    "Kinh Trập",
];
const BRANCHES: [&str; 12] = [
    "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi",
];

/// Màu của một mặt, dạng `#rrggbb`. `ink` còn là màu kim giờ và phút, `second` là màu kim giây.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    pub dial: Rgba,
    pub rim: Rgba,
    pub ink: Rgba,
    pub accent: Rgba,
    pub second: Rgba,
    pub line: Rgba,
}

const fn rgb(value: u32) -> Rgba {
    [(value >> 16) as u8, (value >> 8) as u8, value as u8, 255]
}

/// Mặt Tối giản theo theme; La Kinh và Pháp luân dùng bộ màu riêng của mặt (chọn tay).
pub fn tokens(face: Face, colors: &Colors) -> Tokens {
    match face {
        Face::Minimal => Tokens {
            dial: colors.paper,
            rim: colors.edge,
            ink: colors.ink,
            accent: colors.accent,
            second: colors.accent,
            line: colors.line,
        },
        Face::LuoPan => Tokens {
            dial: rgb(0x101417),
            rim: rgb(0x7d6a43),
            ink: rgb(0xeef0ea),
            accent: rgb(0xe5be6b),
            second: rgb(0xef6a55),
            line: rgb(0x39454a),
        },
        Face::Dharma => Tokens {
            dial: rgb(0x1c1917),
            rim: rgb(0xd4af37),
            ink: rgb(0xefece6),
            accent: rgb(0xd4af37),
            second: rgb(0xe2705f),
            line: rgb(0x3b352f),
        },
    }
}

/// Mặt "Theo theme": theme có tranh đồng hồ thì kim giây tô son; mặt chọn tay giữ màu riêng.
pub fn styled(
    face: Face,
    skin: &str,
    theme: lunar_core::config::Theme,
    accent: &str,
) -> (Face, Tokens) {
    let colors = crate::theme::skin_colors(skin, theme, accent, None, None);
    let mut plain = tokens(face, &colors);
    if face == Face::Minimal && crate::skins::dialog(skin).is_some() {
        plain.second = colors.red;
    }
    (face, plain)
}

/// Nền tranh thay cho mặt "Theo theme" của theme vẽ từ file; số giờ và kim vẫn do Slint vẽ.
pub fn themed_dial(face: Face, skin: &str, theme: lunar_core::config::Theme) -> Option<String> {
    (face == Face::Minimal)
        .then(|| crate::skins::svg(skin, theme, crate::skins::Picture::Clock))
        .flatten()
}

fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Điểm cách tâm `radius`, góc tính theo chiều kim đồng hồ từ đỉnh.
pub fn point(degrees: f64, radius: f64) -> (f64, f64) {
    let radians = degrees * PI / 180.0;
    (
        round(CENTER + radius * radians.sin()),
        round(CENTER - radius * radians.cos()),
    )
}

fn arc_path(from: f64, to: f64, radius: f64) -> String {
    let ((x1, y1), (x2, y2)) = (point(from, radius), point(to, radius));
    let large = u8::from(to - from > 180.0);
    format!("M{x1} {y1}A{radius} {radius} 0 {large} 1 {x2} {y2}")
}

/// Phần sáng của Mặt Trăng; `age` là số ngày từ đầu tháng âm.
pub fn moon_path(age: f64, x: f64, y: f64, radius: f64) -> String {
    let angle = 2.0 * PI * age / SYNODIC_MONTH;
    let waxing = age < SYNODIC_MONTH / 2.0;
    let is_crescent = angle.cos() > 0.0;
    let outer = u8::from(waxing);
    // Đường ranh phồng về cùng phía sáng khi trăng khuyết mỏng, ngược lại khi gần tròn.
    let edge = u8::from(is_crescent != waxing);
    let width = round(radius * angle.cos().abs());
    format!(
        "M{x} {top}A{radius} {radius} 0 0 {outer} {x} {bottom}A{width} {radius} 0 0 {edge} {x} {top}Z",
        top = y - radius,
        bottom = y + radius,
    )
}

fn hex([r, g, b, _]: Rgba) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn open(tokens: &Tokens) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" width="{SIZE}" height="{SIZE}"><circle cx="{CENTER}" cy="{CENTER}" r="159" fill="{}" stroke="{}" stroke-width="2"/>"#,
        hex(tokens.dial),
        hex(tokens.rim)
    )
}

/// Vạch giờ; mặt thoáng (`quiet`) chỉ giữ 12 vạch.
fn ticks(svg: &mut String, tokens: &Tokens, quiet: bool) {
    let ink = hex(tokens.ink);
    for minute in 0..60 {
        let is_hour = minute % 5 == 0;
        if quiet && !is_hour {
            continue;
        }
        let degrees = f64::from(minute) * 6.0;
        let ((x1, y1), (x2, y2)) = (
            point(degrees, if is_hour { 96.0 } else { 101.0 }),
            point(degrees, 105.0),
        );
        let (width, opacity) = if is_hour { (1.8, 0.75) } else { (0.7, 0.4) };
        let _ = write!(
            svg,
            r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{ink}" stroke-width="{width}" opacity="{opacity}"/>"#
        );
    }
}

fn minimal(svg: &mut String, tokens: &Tokens, moon_age: f64) {
    let (ink, accent, line) = (hex(tokens.ink), hex(tokens.accent), hex(tokens.line));
    let _ = write!(
        svg,
        r#"<circle cx="{CENTER}" cy="{CENTER}" r="142" fill="none" stroke="{line}" stroke-width="1.5"/>"#
    );
    let (x, y) = point(0.0, 116.0);
    let _ = write!(
        svg,
        r#"<circle cx="{x}" cy="{y}" r="3.5" fill="{accent}"/>"#
    );
    let _ = write!(
        svg,
        r#"<circle cx="160" cy="104" r="10" fill="none" stroke="{ink}" stroke-width="1" opacity="0.5"/><path d="{}" fill="{ink}"/>"#,
        moon_path(moon_age, 160.0, 104.0, 10.0)
    );
}

/// La Kinh: vòng tiết khí xoay theo kinh độ Mặt Trời, vòng 12 chi xoay một vòng mỗi ngày.
fn luopan(svg: &mut String, tokens: &Tokens, info: &ClockInfo, turn: f32) {
    let (rim, ink, accent, second) = (
        hex(tokens.rim),
        hex(tokens.ink),
        hex(tokens.accent),
        hex(tokens.second),
    );
    let _ = write!(
        svg,
        r#"<g text-anchor="middle" dominant-baseline="central" font-family="{SANS}"><g transform="rotate({} {CENTER} {CENTER})">"#,
        round(-info.sun_degrees)
    );
    for (index, name) in TERMS.iter().enumerate() {
        let current = index == info.term_index;
        let ((x1, y1), (x2, y2)) = (
            point(index as f64 * 15.0, 130.0),
            point(index as f64 * 15.0, 157.0),
        );
        let (opacity, fill, weight) = if current {
            (1.0, &accent, 700)
        } else {
            (0.45, &ink, 400)
        };
        let _ = write!(
            svg,
            r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{rim}" stroke-width="0.6" opacity="0.6"/><g transform="rotate({} {CENTER} {CENTER})" opacity="{opacity}" fill="{fill}">"#,
            index as f64 * 15.0 + 7.5
        );
        for (line, word) in name.split(' ').enumerate() {
            let _ = write!(
                svg,
                r#"<text x="{CENTER}" y="{}" font-size="8.5" font-weight="{weight}">{word}</text>"#,
                12 + line * 10
            );
        }
        svg.push_str("</g>");
    }
    let _ = write!(
        svg,
        r#"</g><circle cx="{CENTER}" cy="{CENTER}" r="130" fill="none" stroke="{rim}" stroke-width="0.75"/><g transform="rotate({} {CENTER} {CENTER})" font-family="{SERIF}">"#,
        round(f64::from(turn))
    );
    for (index, name) in BRANCHES.iter().enumerate() {
        let current = index == info.hour.branch;
        let degrees = index as f64 * 30.0;
        if current {
            let _ = write!(
                svg,
                r#"<path d="{}" fill="none" stroke="{accent}" stroke-width="20" opacity="0.18"/>"#,
                arc_path(degrees - 14.0, degrees + 14.0, 119.0)
            );
        }
        let (opacity, size, weight, fill) = if current {
            (1.0, 13, 700, &accent)
        } else {
            (0.55, 11, 400, &ink)
        };
        let _ = write!(
            svg,
            r#"<g transform="rotate({degrees} {CENTER} {CENTER})" opacity="{opacity}"><text x="{CENTER}" y="{}" font-size="{size}" font-weight="{weight}" fill="{fill}">{name}</text></g>"#,
            CENTER - 119.0
        );
    }
    let _ = write!(
        svg,
        r#"</g><circle cx="{CENTER}" cy="{CENTER}" r="108" fill="none" stroke="{rim}" stroke-width="0.75" opacity="0.8"/><path d="M{} 0H{}L{CENTER} 10Z" fill="{second}"/><text x="{CENTER}" y="106" font-size="13" fill="{accent}" font-family="{SERIF}">{}</text></g>"#,
        CENTER - 6.0,
        CENTER + 6.0,
        if info.hour.lucky {
            "Hoàng Đạo"
        } else {
            "Hắc Đạo"
        }
    );
}

/// Phần đứng yên của Pháp luân: một đóa sen nét đơn phía trên tâm (khung 24×24 phóng lên 40).
fn dharma(svg: &mut String, tokens: &Tokens) {
    let rim = hex(tokens.rim);
    let _ = write!(
        svg,
        r#"<g transform="translate({} 80) scale({})" fill="none" stroke="{rim}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4C14.8 7 15.8 10 15 13C14.4 15.4 13.3 17 12 18C10.7 17 9.6 15.4 9 13C8.2 10 9.2 7 12 4Z"/><path d="M9 13C7.2 10.6 5.6 9.6 4 9.4C4 14 6.8 17.6 12 18"/><path d="M15 13C16.8 10.6 18.4 9.6 20 9.4C20 14 17.2 17.6 12 18"/><path d="M5.4 14.4C4.2 14.1 3.1 14.2 2 14.6C3.6 18 7 19.6 12 18C17 19.6 20.4 18 22 14.6C20.9 14.2 19.8 14.1 18.6 14.4"/></g>"#,
        CENTER - 20.0,
        40.0 / 24.0,
        1.25 * 24.0 / 40.0
    );
}

/// SVG cả mặt đồng hồ: nền, hoa văn của mặt và vạch giờ. `time` quyết định vòng 12 chi của La Kinh.
pub fn face_svg(face: Face, tokens: &Tokens, info: &ClockInfo, time: chrono::NaiveTime) -> String {
    let mut svg = open(tokens);
    match face {
        Face::Minimal => minimal(&mut svg, tokens, info.moon.age),
        Face::LuoPan => luopan(&mut svg, tokens, info, branch_turn(time)),
        Face::Dharma => dharma(&mut svg, tokens),
    }
    ticks(&mut svg, tokens, face != Face::LuoPan);
    svg.push_str("</svg>");
    svg
}

/// Vành Pháp luân tám nan (quay `angle` độ), nằm ngoài vòng vạch giờ nên không cắt qua số.
pub fn wheel_svg(tokens: &Tokens, angle: f32) -> String {
    let rim = hex(tokens.rim);
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" width="{SIZE}" height="{SIZE}"><g transform="rotate({angle} {CENTER} {CENTER})" fill="none" stroke="{rim}" stroke-width="1.5" stroke-linecap="round"><circle cx="{CENTER}" cy="{CENTER}" r="144"/><circle cx="{CENTER}" cy="{CENTER}" r="134" opacity="0.5"/><circle cx="{CENTER}" cy="{CENTER}" r="112" opacity="0.5"/>"#
    );
    for spoke in 0..8 {
        // Lệch nửa nan để không nan nào chạm đúng số 12.
        let degrees = f64::from(spoke) * 45.0 + 22.5;
        let ((x1, y1), (x2, y2), (kx, ky)) = (
            point(degrees, 112.0),
            point(degrees, 134.0),
            point(degrees, 150.0),
        );
        let _ = write!(
            svg,
            r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"/><circle cx="{kx}" cy="{ky}" r="4"/>"#
        );
    }
    svg.push_str("</g></svg>");
    svg
}

/// Dựng SVG thành ảnh vuông `pixels` điểm ảnh.
pub fn render(svg: &str, pixels: u32) -> Result<slint::Image, String> {
    use resvg::{tiny_skia, usvg};
    let fonts = fonts::resolver();
    let resolvers = usvg::Resolvers {
        font: fonts.as_ref(),
        ..usvg::Resolvers::default()
    };
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
        .map_err(|e| format!("SVG của mặt đồng hồ hỏng: {e}"))?;
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(pixels, pixels);
    let mut target = tiny_skia::PixmapMut::from_bytes(buffer.make_mut_bytes(), pixels, pixels)
        .ok_or("cỡ ảnh mặt đồng hồ không hợp lệ")?;
    let scale = pixels as f32 / SIZE as f32;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut target,
    );
    Ok(slint::Image::from_rgba8_premultiplied(buffer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::colors;

    #[test]
    fn drawn_themes_paint_their_own_theme_face_with_a_vermilion_second_hand() {
        for skin in ["inkwash", "qinglu"] {
            let (face, tokens) = styled(Face::Minimal, skin, Theme::Light, "#17508a");
            assert_eq!(face, Face::Minimal);
            let colors = crate::theme::skin_colors(skin, Theme::Light, "#17508a", None, None);
            assert_eq!(tokens.second, colors.red, "{skin}");
            assert!(themed_dial(face, skin, Theme::Light).is_some(), "{skin}");
            // Mặt chọn tay giữ hình của nó.
            assert!(themed_dial(Face::LuoPan, skin, Theme::Light).is_none());
        }
        assert!(themed_dial(Face::Minimal, "modern", Theme::Light).is_none());
    }

    #[test]
    fn theme_face_drawings_stay_inside_the_round_dial() {
        use lunar_core::config::Theme;
        for skin in ["zen", "bloc", "inkwash", "qinglu"] {
            let svg = themed_dial(Face::Minimal, skin, Theme::Light).unwrap();
            let image = render(&svg, SIZE as u32).unwrap();
            let pixels = image.to_rgba8_premultiplied().unwrap();
            let alpha = |x: usize, y: usize| pixels.as_slice()[y * SIZE as usize + x].a;
            // Bốn điểm gần góc, cách tâm hơn bán kính mặt: phải trong suốt.
            for (x, y) in [(30, 30), (290, 30), (30, 290), (290, 290)] {
                assert_eq!(alpha(x, y), 0, "{skin}: tranh tràn ra ở ({x}, {y})");
            }
        }
    }

    #[test]
    fn the_lotus_and_communal_house_theme_faces_are_their_drawings() {
        use lunar_core::config::Theme;
        for (skin, numeral) in [("zen", ">XII</text>"), ("bloc", ">12</text>")] {
            let (face, tokens) = styled(Face::Minimal, skin, Theme::Light, "#9c3d63");
            assert_eq!(face, Face::Minimal, "{skin}");
            let colors = crate::theme::skin_colors(skin, Theme::Light, "#9c3d63", None, None);
            assert_eq!(tokens.second, colors.red, "{skin}");
            let svg = themed_dial(face, skin, Theme::Light).unwrap_or_else(|| panic!("{skin}"));
            assert!(svg.contains(numeral), "{skin}");
        }
        assert_eq!(
            styled(Face::LuoPan, "zen", Theme::Light, "#9c3d63").0,
            Face::LuoPan
        );
    }
    use chrono::NaiveDate;
    use lunar_core::config::Theme;
    use lunar_core::fengshui::clock_info;

    fn noon() -> chrono::NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 12)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
    }

    fn svg(face: Face) -> String {
        let palette = colors(Theme::Light, "#1e3a8a");
        face_svg(
            face,
            &tokens(face, &palette),
            &clock_info(noon()),
            noon().time(),
        )
    }

    #[test]
    fn points_run_clockwise_from_twelve() {
        assert_eq!(point(0.0, 100.0), (160.0, 60.0));
        assert_eq!(point(90.0, 100.0), (260.0, 160.0));
        assert_eq!(point(180.0, 100.0), (160.0, 260.0));
        assert_eq!(point(270.0, 100.0), (60.0, 160.0));
    }

    #[test]
    fn the_moon_is_full_at_mid_month_and_a_sliver_at_the_start() {
        let full = moon_path(SYNODIC_MONTH / 2.0 - 0.001, 160.0, 104.0, 10.0);
        assert!(full.contains("A10 10 0 0 1 160 114A10 10"), "{full}");
        let new = moon_path(0.05, 160.0, 104.0, 10.0);
        assert!(new.contains("A10 10 0 0 1 160 114A10 10 0 0 0"), "{new}");
    }

    #[test]
    fn the_minimal_face_has_twelve_hour_ticks_and_uses_the_theme_colors() {
        let palette = colors(Theme::Light, "#1e3a8a");
        let plain = svg(Face::Minimal);
        assert_eq!(plain.matches("<line").count(), 12);
        assert!(plain.contains(&hex(palette.paper)) && plain.contains(&hex(palette.accent)));
        let dark = face_svg(
            Face::Minimal,
            &tokens(Face::Minimal, &colors(Theme::Dark, "#1e3a8a")),
            &clock_info(noon()),
            noon().time(),
        );
        assert_ne!(plain, dark);
    }

    #[test]
    fn luopan_has_sixty_ticks_all_terms_and_all_branches() {
        let svg = svg(Face::LuoPan);
        // 24 vạch tiết khí + 60 vạch phút và giờ.
        assert_eq!(svg.matches("<line").count(), 24 + 60);
        for name in TERMS.iter().flat_map(|t| t.split(' ')).chain(BRANCHES) {
            assert!(svg.contains(&format!(">{name}</text>")), "thiếu {name}");
        }
        assert!(svg.contains("Hoàng Đạo") || svg.contains("Hắc Đạo"));
        // Đúng một chi và các chữ của một tiết đang chọn (đậm).
        let info = clock_info(noon());
        let current_term_words = TERMS[info.term_index].split(' ').count();
        assert_eq!(
            svg.matches(r#"font-weight="700""#).count(),
            1 + current_term_words
        );
    }

    #[test]
    fn luopan_marks_the_current_branch_and_term() {
        let info = clock_info(noon());
        let svg = svg(Face::LuoPan);
        let branch = BRANCHES[info.hour.branch];
        assert!(svg.contains(&format!(
            r#"font-weight="700" fill="{}">{branch}</text>"#,
            hex(tokens(Face::LuoPan, &colors(Theme::Light, "#1e3a8a")).accent)
        )));
    }

    #[test]
    fn dharma_has_the_lotus_and_hour_ticks_and_the_wheel_turns() {
        let svg = svg(Face::Dharma);
        assert_eq!(svg.matches("<line").count(), 12);
        assert!(svg.contains("scale(1.6666"));
        let still = wheel_svg(&tokens(Face::Dharma, &colors(Theme::Light, "#1e3a8a")), 0.0);
        let turned = wheel_svg(&tokens(Face::Dharma, &colors(Theme::Light, "#1e3a8a")), 3.0);
        assert_eq!(still.matches("<line").count(), 8);
        assert_ne!(still, turned);
    }

    #[test]
    fn every_face_renders_at_any_pixel_size_and_the_dial_is_opaque() {
        for face in [Face::Minimal, Face::LuoPan, Face::Dharma] {
            for pixels in [150, 300, 375, 600] {
                let image = render(&svg(face), pixels).unwrap();
                assert_eq!(image.size().width, pixels);
                let buffer = image.to_rgba8().unwrap();
                let centre = (pixels / 2 * pixels + pixels / 2) as usize;
                assert_eq!(buffer.as_slice()[centre].a, 255, "{face:?} {pixels}px");
                assert_eq!(buffer.as_slice()[0].a, 0, "góc ngoài phải trong suốt");
            }
        }
        let wheel = render(
            &wheel_svg(
                &tokens(Face::Dharma, &colors(Theme::Light, "#1e3a8a")),
                30.0,
            ),
            300,
        )
        .unwrap();
        assert_eq!(wheel.size().width, 300);
    }

    #[test]
    fn luopan_text_is_actually_drawn_by_resvg() {
        // Không có chữ thì La Kinh chỉ còn vạch: so với ảnh cùng mặt nhưng bỏ hết thẻ chữ.
        let with = svg(Face::LuoPan);
        let without = with.replace("<text", "<text visibility=\"hidden\"");
        let ink = |s: &str| {
            render(s, 320)
                .unwrap()
                .to_rgba8()
                .unwrap()
                .as_slice()
                .iter()
                .map(|p| u64::from(p.r) + u64::from(p.g) + u64::from(p.b))
                .sum::<u64>()
        };
        assert_ne!(ink(&with), ink(&without), "chữ La Kinh không hiện");
    }
}
