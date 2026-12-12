//! Mặt đồng hồ: Rust sinh SVG trong khung 320×320, `resvg` dựng thành ảnh đúng cỡ điểm ảnh thật.
//! Kim và chữ số giờ do Slint vẽ đè lên (xem `ui/clock.slint`).

use crate::theme::{Colors, Rgba};
use std::f64::consts::PI;
use std::fmt::Write;

/// Cạnh khung vẽ của mặt đồng hồ.
pub const SIZE: f64 = 320.0;
const CENTER: f64 = SIZE / 2.0;
const SYNODIC_MONTH: f64 = 29.530_588_853;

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

/// Mặt Tối giản theo màu theme: một vòng mảnh, chấm nhấn ở 12 giờ, 12 vạch giờ và pha trăng.
pub fn minimal_svg(colors: &Colors, moon_age: f64) -> String {
    let (dial, rim, ink, accent, line) = (
        hex(colors.paper),
        hex(colors.edge),
        hex(colors.ink),
        hex(colors.accent),
        hex(colors.line),
    );
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" width="{SIZE}" height="{SIZE}">"#
    );
    let _ = write!(
        svg,
        r#"<circle cx="{CENTER}" cy="{CENTER}" r="159" fill="{dial}" stroke="{rim}" stroke-width="2"/>"#
    );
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
    for hour in 0..12 {
        let degrees = f64::from(hour) * 30.0;
        let ((x1, y1), (x2, y2)) = (point(degrees, 96.0), point(degrees, 105.0));
        let _ = write!(
            svg,
            r#"<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{ink}" stroke-width="1.8" opacity="0.75"/>"#
        );
    }
    svg.push_str("</svg>");
    svg
}

/// Dựng SVG thành ảnh vuông `pixels` điểm ảnh.
pub fn render(svg: &str, pixels: u32) -> Result<slint::Image, String> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())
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
    use lunar_core::config::Theme;

    #[test]
    fn points_run_clockwise_from_twelve() {
        assert_eq!(point(0.0, 100.0), (160.0, 60.0));
        assert_eq!(point(90.0, 100.0), (260.0, 160.0));
        assert_eq!(point(180.0, 100.0), (160.0, 260.0));
        assert_eq!(point(270.0, 100.0), (60.0, 160.0));
    }

    #[test]
    fn the_moon_is_full_at_mid_month_and_a_sliver_at_the_start() {
        // Trăng tròn: nửa độ rộng của đường ranh bằng bán kính.
        let full = moon_path(SYNODIC_MONTH / 2.0 - 0.001, 160.0, 104.0, 10.0);
        assert!(full.contains("A10 10 0 0 1 160 114A10 10"), "{full}");
        // Mới trăng: đường ranh gần như thẳng.
        let new = moon_path(0.05, 160.0, 104.0, 10.0);
        assert!(new.contains("A10 10 0 0 1 160 114A10 10 0 0 0"), "{new}");
    }

    #[test]
    fn the_minimal_face_has_twelve_hour_ticks_and_uses_the_theme_colors() {
        let palette = colors(Theme::Light, "#1e3a8a");
        let svg = minimal_svg(&palette, 4.0);
        assert_eq!(svg.matches("<line").count(), 12);
        assert!(svg.contains(&hex(palette.paper)) && svg.contains(&hex(palette.accent)));
        // Đổi theme thì màu mặt đổi theo.
        let dark = minimal_svg(&colors(Theme::Dark, "#1e3a8a"), 4.0);
        assert_ne!(svg, dark);
    }

    #[test]
    fn the_face_renders_at_any_pixel_size_and_the_dial_is_opaque() {
        for pixels in [150, 300, 375, 600] {
            let image =
                render(&minimal_svg(&colors(Theme::Light, "#1e3a8a"), 4.0), pixels).unwrap();
            assert_eq!(image.size().width, pixels);
            let buffer = image.to_rgba8().unwrap();
            let centre = (pixels / 2 * pixels + pixels / 2) as usize;
            assert_eq!(
                buffer.as_slice()[centre].a,
                255,
                "tâm mặt phải đặc ở {pixels}px"
            );
            assert_eq!(
                buffer.as_slice()[0].a,
                0,
                "góc ngoài vòng tròn phải trong suốt"
            );
        }
    }
}
