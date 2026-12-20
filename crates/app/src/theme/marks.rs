//! Nét đánh dấu ngày trên lưới, theo theme.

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
