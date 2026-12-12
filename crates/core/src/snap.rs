//! Hít mép và giữ cửa sổ trong màn hình (hàm thuần, đơn vị pixel vật lý).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Độ dịch (dx, dy) để thẻ widget hít vào mép màn hình hoặc widget khác.
pub fn snap(card: Rect, others: &[Rect], screens: &[Rect], threshold: i32, gap: i32) -> (i32, i32) {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for s in screens {
        xs.extend([s.x + gap, s.x + s.w - gap - card.w]);
        ys.extend([s.y + gap, s.y + s.h - gap - card.h]);
    }
    // Widget khác chỉ hút khi hai thẻ gần nhau theo trục còn lại.
    let reach = threshold + gap;
    let near =
        |a: i32, a_len: i32, b: i32, b_len: i32| a < b + b_len + reach && b < a + a_len + reach;
    for o in others {
        if near(card.y, card.h, o.y, o.h) {
            xs.extend([o.x + o.w + gap, o.x - gap - card.w, o.x, o.x + o.w - card.w]);
        }
        if near(card.x, card.w, o.x, o.w) {
            ys.extend([o.y + o.h + gap, o.y - gap - card.h, o.y, o.y + o.h - card.h]);
        }
    }
    let nearest = |from: i32, targets: Vec<i32>| {
        targets
            .into_iter()
            .map(|t| t - from)
            .filter(|d| d.abs() <= threshold)
            .min_by_key(|d| d.abs())
            .unwrap_or(0)
    };
    (nearest(card.x, xs), nearest(card.y, ys))
}

/// Vị trí mới nếu thanh tiêu đề không còn nằm trong màn hình nào.
pub fn keep_on_screen(window: Rect, screens: &[Rect]) -> Option<(i32, i32)> {
    let (px, py) = (window.x + window.w / 2, window.y + 20);
    let visible = screens
        .iter()
        .any(|s| px >= s.x && px < s.x + s.w && py >= s.y && py < s.y + s.h);
    if visible {
        return None;
    }
    screens.first().map(|s| (s.x + 40, s.y + 40))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };

    fn card(x: i32, y: i32) -> Rect {
        Rect {
            x,
            y,
            w: 400,
            h: 500,
        }
    }

    #[test]
    fn snaps_to_screen_edges_keeping_the_gap() {
        assert_eq!(snap(card(14, 3), &[], &[SCREEN], 12, 8), (-6, 5));
        assert_eq!(snap(card(1505, 535), &[], &[SCREEN], 12, 8), (7, -3));
    }

    #[test]
    fn ignores_edges_beyond_the_threshold() {
        assert_eq!(snap(card(100, 100), &[], &[SCREEN], 12, 8), (0, 0));
    }

    #[test]
    fn sits_beside_another_widget_and_aligns_tops() {
        let other = card(100, 100);
        assert_eq!(snap(card(515, 106), &[other], &[SCREEN], 12, 8), (-7, -6));
    }

    #[test]
    fn a_widget_far_away_on_the_other_axis_does_not_attract() {
        let other = card(100, 100);
        assert_eq!(snap(card(512, 700), &[other], &[SCREEN], 12, 8), (0, 0));
    }

    #[test]
    fn uses_edges_of_a_second_monitor() {
        let second = Rect {
            x: 1920,
            y: 0,
            w: 1280,
            h: 1000,
        };
        assert_eq!(
            snap(card(1930, 200), &[], &[SCREEN, second], 12, 8),
            (-2, 0)
        );
    }

    #[test]
    fn windows_lost_off_screen_come_back() {
        assert_eq!(keep_on_screen(card(100, 100), &[SCREEN]), None);
        assert_eq!(keep_on_screen(card(5000, 100), &[SCREEN]), Some((40, 40)));
        assert_eq!(keep_on_screen(card(100, -300), &[SCREEN]), Some((40, 40)));
    }
}
