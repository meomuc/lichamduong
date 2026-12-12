//! Trạng thái chuột trên cửa sổ widget và khi nào cửa sổ được ngủ.

use crate::snap::Rect;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pointer {
    /// Cửa sổ bỏ qua chuột.
    pub ignore: bool,
    /// Con trỏ đang nằm trên cửa sổ.
    pub hovered: bool,
}

pub fn pointer(click_through: bool, alt: bool, cursor: (i32, i32), window: Rect) -> Pointer {
    let (x, y) = cursor;
    Pointer {
        ignore: click_through && !alt,
        hovered: x >= window.x
            && x < window.x + window.w
            && y >= window.y
            && y < window.y + window.h,
    }
}

/// Cửa sổ không ai nhìn thấy: đã tắt, hoặc bị cửa sổ đang làm việc phủ kín.
pub fn asleep(visible: bool, topmost: bool, cover: Option<Rect>, window: Rect) -> bool {
    let covers = |c: Rect| {
        c.x <= window.x
            && c.y <= window.y
            && c.x + c.w >= window.x + window.w
            && c.y + c.h >= window.y + window.h
    };
    !visible || (!topmost && cover.is_some_and(covers))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect {
        x: 100,
        y: 100,
        w: 200,
        h: 300,
    };

    #[test]
    fn a_hidden_or_fully_covered_window_sleeps() {
        let around = Rect {
            x: 0,
            y: 0,
            w: 1920,
            h: 1080,
        };
        let partly = Rect { w: 200, ..around };
        assert!(asleep(false, false, None, WINDOW));
        assert!(asleep(true, false, Some(around), WINDOW));
        assert!(asleep(true, false, Some(WINDOW), WINDOW));
        assert!(!asleep(true, false, Some(partly), WINDOW));
        assert!(!asleep(true, false, None, WINDOW));
        // Widget ghim trên cùng nằm trên cửa sổ đang làm việc.
        assert!(!asleep(true, true, Some(around), WINDOW));
    }

    #[test]
    fn click_through_ignores_the_mouse_until_alt_is_held() {
        assert!(pointer(true, false, (0, 0), WINDOW).ignore);
        assert!(!pointer(true, true, (0, 0), WINDOW).ignore);
        assert!(!pointer(false, false, (0, 0), WINDOW).ignore);
    }

    #[test]
    fn hover_covers_the_window_but_not_its_far_edge() {
        assert!(pointer(false, false, (100, 100), WINDOW).hovered);
        assert!(pointer(true, false, (299, 399), WINDOW).hovered);
        assert!(!pointer(false, false, (300, 200), WINDOW).hovered);
        assert!(!pointer(false, false, (99, 200), WINDOW).hovered);
    }
}
