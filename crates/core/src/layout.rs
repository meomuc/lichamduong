//! Quy tắc bố trí cửa sổ widget: lớp hiển thị, cỡ lưu, chiều cao vừa nội dung.

use crate::config::{Layer, Widget};
use crate::snap::Rect;

/// Viền trong suốt quanh thẻ widget, tính theo pixel logic ở scale 100%.
pub const GUTTER: f64 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Mọi cờ cửa sổ mong muốn của một widget tại một thời điểm. App đặt đủ các cờ này
/// ở MỘT chỗ và luôn đặt lại Độ đậm sau cùng (winit ghi đè cờ kiểu cửa sổ mỗi lần đổi).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowFlags {
    pub layer: LayerFlags,
    /// Cửa sổ bỏ qua chuột (Bấm xuyên đang bật và không giữ Alt).
    pub ignore_mouse: bool,
    /// Độ đậm 10–100%; rõ hơn khi con trỏ nằm trên widget nếu có Độ đậm khi di chuột.
    pub opacity: u32,
}

/// Cờ mong muốn cho widget `widget` khi chuột `hovered` và phím Alt `alt`.
pub fn window_flags(widget: &Widget, alt: bool, hovered: bool) -> WindowFlags {
    let opacity = if hovered {
        widget.hover_opacity.unwrap_or(widget.opacity)
    } else {
        widget.opacity
    };
    WindowFlags {
        layer: layer_flags(widget.layer),
        ignore_mouse: widget.click_through && !alt,
        opacity: opacity.clamp(10, 100),
    }
}

/// Cạnh hoặc góc đang được kéo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Edge {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Edge {
    /// Mã dùng ở giao diện: 1 trái, 2 phải, 4 trên, 8 dưới; góc là tổng hai cạnh.
    pub fn from_bits(bits: i32) -> Self {
        Self {
            left: bits & 1 != 0,
            right: bits & 2 != 0,
            top: bits & 4 != 0,
            bottom: bits & 8 != 0,
        }
    }

    pub fn horizontal(self) -> bool {
        self.left || self.right
    }

    pub fn vertical(self) -> bool {
        self.top || self.bottom
    }
}

/// Khung khi đổi tỷ lệ từ `from` sang `to` (phần trăm) lúc kéo `edge`: cạnh đối diện đứng yên.
pub fn scaled_about(start: Rect, edge: Edge, from: u32, to: u32) -> Rect {
    let side = |v: i32| (f64::from(v) * f64::from(to) / f64::from(from.max(1))) as i32;
    let (w, h) = (side(start.w), side(start.h));
    Rect {
        x: if edge.left {
            start.x + start.w - w
        } else {
            start.x
        },
        y: if edge.top {
            start.y + start.h - h
        } else {
            start.y
        },
        w,
        h,
    }
}

/// Khung cửa sổ sau khi kéo `edge` đi `delta` (pixel vật lý), trong giới hạn `min`..`max` (ngang, cao).
/// Cạnh đối diện đứng yên.
pub fn dragged(
    start: Rect,
    edge: Edge,
    delta: (i32, i32),
    min: (i32, i32),
    max: (i32, i32),
) -> Rect {
    let size = |from: i32, grow: bool, shrink: bool, by: i32, min: i32, max: i32| {
        let by = if grow {
            by
        } else if shrink {
            -by
        } else {
            return from;
        };
        from.saturating_add(by).clamp(min, max.max(min))
    };
    let w = size(start.w, edge.right, edge.left, delta.0, min.0, max.0);
    let h = size(start.h, edge.bottom, edge.top, delta.1, min.1, max.1);
    Rect {
        x: if edge.left {
            start.x + start.w - w
        } else {
            start.x
        },
        y: if edge.top {
            start.y + start.h - h
        } else {
            start.y
        },
        w,
        h,
    }
}

/// Kích thước mới của Đồng hồ khi kéo cạnh: mặt tròn nên chỉ đổi tỷ lệ, theo chiều kéo nhiều hơn.
pub fn dragged_scale(scale: u32, width: i32, edge: Edge, delta: (i32, i32)) -> u32 {
    let outward = |plus: bool, minus: bool, by: i32| match (plus, minus) {
        (true, _) => by,
        (_, true) => -by,
        _ => 0,
    };
    let x = outward(edge.right, edge.left, delta.0);
    let y = outward(edge.bottom, edge.top, delta.1);
    let grow = if x.abs() >= y.abs() { x } else { y };
    let factor = 1.0 + f64::from(grow) / f64::from(width.max(1));
    (f64::from(scale) * factor).round().clamp(50.0, 150.0) as u32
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
    use crate::config::Config;

    fn widget(f: impl FnOnce(&mut Widget)) -> Widget {
        let mut w = Config::default().widgets.tearoff;
        f(&mut w);
        w
    }

    #[test]
    fn dragging_an_edge_keeps_the_opposite_edge_still() {
        let start = Rect {
            x: 100,
            y: 100,
            w: 400,
            h: 500,
        };
        let drag =
            |bits, delta| dragged(start, Edge::from_bits(bits), delta, (300, 200), (800, 900));
        // Kéo mép phải, mép dưới: chỉ cỡ đổi.
        assert_eq!(drag(2, (50, 999)), Rect { w: 450, ..start });
        assert_eq!(drag(8, (999, -40)), Rect { h: 460, ..start });
        // Kéo mép trái, mép trên: mép đối diện đứng yên.
        assert_eq!(
            drag(1, (-50, 0)),
            Rect {
                x: 50,
                w: 450,
                ..start
            }
        );
        assert_eq!(
            drag(4, (0, 30)),
            Rect {
                y: 130,
                h: 470,
                ..start
            }
        );
        // Góc đổi cả hai chiều, và không vượt giới hạn.
        assert_eq!(
            drag(2 | 8, (9999, -9999)),
            Rect {
                w: 800,
                h: 200,
                ..start
            }
        );
        assert_eq!(
            drag(1, (9999, 0)),
            Rect {
                x: 200,
                w: 300,
                ..start
            }
        );
    }

    #[test]
    fn dragging_the_clock_changes_its_scale_within_half_to_one_and_a_half() {
        let scale = |bits, delta| dragged_scale(100, 400, Edge::from_bits(bits), delta);
        assert_eq!(scale(2, (100, 0)), 125);
        assert_eq!(scale(1, (100, 0)), 75);
        assert_eq!(scale(8, (0, -100)), 75);
        assert_eq!(scale(2 | 8, (40, 100)), 125);
        assert_eq!(scale(2, (-9999, 0)), 50);
        assert_eq!(scale(2, (9999, 0)), 150);
    }

    #[test]
    fn flags_follow_the_layer_click_through_alt_and_hover() {
        let w = widget(|w| {
            w.layer = Layer::Desktop;
            w.click_through = true;
            w.opacity = 40;
            w.hover_opacity = Some(100);
        });
        let idle = window_flags(&w, false, false);
        assert_eq!(idle.layer, layer_flags(Layer::Desktop));
        assert!(idle.ignore_mouse);
        assert_eq!(idle.opacity, 40);
        // Giữ Alt: chuột vào được để thao tác.
        assert!(!window_flags(&w, true, false).ignore_mouse);
        // Chuột nằm trên widget: rõ lên.
        assert_eq!(window_flags(&w, false, true).opacity, 100);
    }

    #[test]
    fn without_a_hover_opacity_the_opacity_stays_the_same() {
        let w = widget(|w| w.opacity = 55);
        assert_eq!(window_flags(&w, false, true).opacity, 55);
        assert!(!window_flags(&w, false, false).ignore_mouse);
    }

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
    fn scaling_keeps_the_side_opposite_the_dragged_one_still() {
        let start = Rect {
            x: 100,
            y: 200,
            w: 300,
            h: 400,
        };
        let top_left = scaled_about(start, Edge::from_bits(5), 100, 50);
        assert_eq!((top_left.x, top_left.y), (250, 400));
        assert_eq!((top_left.w, top_left.h), (150, 200));
        let bottom_right = scaled_about(start, Edge::from_bits(10), 100, 150);
        assert_eq!((bottom_right.x, bottom_right.y), (100, 200));
        assert_eq!((bottom_right.w, bottom_right.h), (450, 600));
    }
}
