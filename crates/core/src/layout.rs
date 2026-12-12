//! Quy tắc bố trí cửa sổ widget: lớp hiển thị, cỡ lưu, chiều cao vừa nội dung.

use crate::config::{Layer, WIDGET_KEYS};

/// Viền trong suốt quanh thẻ widget, tính theo pixel logic ở scale 100%.
pub const GUTTER: f64 = 8.0;
const MIN_FITTED: f64 = 120.0;

#[derive(Debug, PartialEq, Eq)]
pub struct LayerFlags {
    pub top: bool,
    pub bottom: bool,
    /// Gắn vào desktop (Progman) để Win+D không che.
    pub desktop_owner: bool,
}

pub fn layer_flags(layer: Layer) -> LayerFlags {
    LayerFlags {
        top: layer == Layer::Top,
        bottom: layer == Layer::Desktop,
        desktop_owner: layer == Layer::Desktop,
    }
}

/// Kích thước logic ở scale 100% suy ra từ kích thước vật lý. Giữ giá trị cũ khi
/// chỉ lệch do làm tròn, để file cấu hình không trôi dần.
pub fn stored_size(physical: u32, dpi: f64, scale: u32, previous: u32) -> u32 {
    let factor = dpi * f64::from(scale) / 100.0;
    let expected = f64::from(previous) * factor;
    if (f64::from(physical) - expected).abs() <= 1.5 {
        previous
    } else {
        (f64::from(physical) / factor).round() as u32
    }
}

/// Chiều cao cửa sổ (pixel logic) cho nội dung cao `css`, không vượt quá `room`
/// là khoảng còn lại tới đáy vùng làm việc. `None` khi giá trị gửi lên vô nghĩa.
pub fn fitted_height(css: f64, zoom: f64, room: f64) -> Option<f64> {
    if !css.is_finite() || css <= 0.0 {
        return None;
    }
    let minimum = MIN_FITTED * zoom;
    Some((css * zoom).min(room).max(minimum))
}

pub fn label(key: &str) -> String {
    format!("widget-{key}")
}

/// Khóa widget (`calendar`...) ứng với label cửa sổ.
pub fn key_of(label: &str) -> Option<&'static str> {
    let name = label.strip_prefix("widget-")?;
    WIDGET_KEYS.into_iter().find(|key| *key == name)
}

/// Mép trên (pixel vật lý) để cửa sổ cao `height` nằm trọn trong vùng làm việc
/// `top..bottom`, bắt đầu từ chỗ người dùng đặt là `home`.
pub fn lifted_top(home: i32, height: i32, gutter: i32, top: i32, bottom: i32) -> i32 {
    home.min(bottom + gutter - height)
        .max((top - gutter).min(home))
}

/// Cỡ (ở scale 100%) để mở cửa sổ: cửa sổ không kéo được luôn theo cỡ khai báo,
/// cửa sổ kéo được giữ cỡ đã lưu nhưng không nhỏ hơn mức tối thiểu (file sửa tay).
pub fn starting_size(stored: u32, minimum: f64, resizable: bool) -> f64 {
    if resizable {
        f64::from(stored).max(minimum)
    } else {
        minimum
    }
}

/// Việc cần làm với cửa sổ của một widget.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Create,
    Apply,
    Destroy,
    Nothing,
}

/// Widget tắt không giữ trang web nào, để không tốn bộ nhớ.
pub fn step(visible: bool, exists: bool) -> Step {
    match (visible, exists) {
        (true, false) => Step::Create,
        (true, true) => Step::Apply,
        (false, true) => Step::Destroy,
        (false, false) => Step::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_widget_has_a_window_only_while_it_is_switched_on() {
        assert_eq!(step(true, false), Step::Create);
        assert_eq!(step(true, true), Step::Apply);
        assert_eq!(step(false, true), Step::Destroy);
        assert_eq!(step(false, false), Step::Nothing);
    }

    #[test]
    fn only_the_desktop_layer_is_owned_by_the_desktop() {
        let flags = |top, bottom, desktop_owner| LayerFlags {
            top,
            bottom,
            desktop_owner,
        };
        assert_eq!(layer_flags(Layer::Normal), flags(false, false, false));
        assert_eq!(layer_flags(Layer::Top), flags(true, false, false));
        assert_eq!(layer_flags(Layer::Desktop), flags(false, true, true));
    }

    #[test]
    fn a_fixed_widget_ignores_the_size_saved_by_an_older_version() {
        assert_eq!(starting_size(336, 316.0, false), 316.0);
        assert_eq!(starting_size(436, 316.0, true), 436.0);
        assert_eq!(starting_size(200, 316.0, true), 316.0);
    }

    #[test]
    fn stored_size_removes_dpi_and_scale() {
        assert_eq!(stored_size(668, 1.25, 150, 300), 356);
        assert_eq!(stored_size(800, 1.0, 100, 356), 800);
    }

    #[test]
    fn content_height_follows_zoom_and_stays_on_screen() {
        assert_eq!(fitted_height(500.0, 1.0, 900.0), Some(500.0));
        assert_eq!(fitted_height(500.0, 1.5, 900.0), Some(750.0));
        assert_eq!(fitted_height(1400.0, 1.0, 900.0), Some(900.0));
        // Widget nằm sát đáy vẫn giữ chiều cao tối thiểu.
        assert_eq!(fitted_height(500.0, 1.0, 40.0), Some(120.0));
        assert_eq!(fitted_height(10.0, 1.0, 900.0), Some(120.0));
        assert_eq!(fitted_height(f64::NAN, 1.0, 900.0), None);
        assert_eq!(fitted_height(f64::INFINITY, 1.0, 900.0), None);
        assert_eq!(fitted_height(-5.0, 1.0, 900.0), None);
    }

    #[test]
    fn a_window_near_the_bottom_moves_up_and_returns_when_it_shrinks() {
        // Vùng làm việc 0..1040, lề trong suốt 8 px.
        let top = |home, height| lifted_top(home, height, 8, 0, 1040);
        assert_eq!(top(100, 500), 100);
        assert_eq!(top(712, 500), 548);
        assert_eq!(top(712, 336), 712);
        // Nội dung cao hơn màn hình: dừng ở mép trên.
        assert_eq!(top(712, 2000), -8);
        // Người dùng cố ý đặt lấp ló phía trên thì giữ nguyên.
        assert_eq!(top(-50, 336), -50);
    }

    #[test]
    fn rounding_noise_keeps_the_previous_size() {
        // 357 * 0.75 * 1.25 làm tròn thành 335, đảo ngược ra 357.33
        assert_eq!(stored_size(335, 1.25, 75, 357), 357);
        assert_eq!(stored_size(334, 1.25, 75, 357), 357);
    }
}
