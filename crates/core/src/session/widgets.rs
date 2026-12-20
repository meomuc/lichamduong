//! Cửa sổ widget: ẩn hiện, khay, chỗ đứng, cỡ, khóa và lớp hiển thị.

use super::*;

impl Session {
    /// Widget có đang bật không.
    pub fn is_visible(&self, key: &str) -> bool {
        self.config().widget(key).is_some_and(|w| w.visible)
    }

    /// Bật hay tắt một widget và ghi vào `settings.json`.
    pub fn set_visible(&mut self, key: &str, visible: bool) -> Result<Changes, String> {
        if !WIDGET_KEYS.contains(&key) {
            return Err(format!("Widget không có: {key}"));
        }
        self.patch_widgets(&[key], json!({ "visible": visible }))
    }

    /// Hiện hoặc ẩn cả bốn widget.
    pub fn set_all_visible(&mut self, visible: bool) -> Result<Changes, String> {
        self.patch_widgets(&WIDGET_KEYS, json!({ "visible": visible }))
    }

    /// Bấm xuyên: đang bật ở widget nào thì tắt hết, chưa bật thì bật cho cả bốn.
    pub fn toggle_click_through(&mut self) -> Result<Changes, String> {
        let on = !self.config().any_click_through();
        self.patch_widgets(&WIDGET_KEYS, json!({ "clickThrough": on }))
    }

    pub(super) fn patch_widgets(
        &mut self,
        keys: &[&str],
        change: Value,
    ) -> Result<Changes, String> {
        let widgets: Map<String, Value> = keys
            .iter()
            .map(|key| (key.to_string(), change.clone()))
            .collect();
        let before = self.config().clone();
        self.update_config(json!({ "widgets": widgets }))?;
        let after = self.config();
        let visibility = |c: &Config| WIDGET_KEYS.map(|key| c.widget(key).map(|w| w.visible));
        let moved = visibility(&before) != visibility(after);
        Ok(Changes {
            widgets: moved,
            tray: before.widgets != after.widgets,
            flags: before.widgets != after.widgets,
            ..Changes::default()
        })
    }

    /// Menu và chú thích khay. `autostart` là trạng thái thật của Windows, do app hỏi.
    pub fn tray(&self, autostart: bool) -> TrayMenu {
        let config = self.config();
        let summary = summarize(
            &agenda(self.reminders.items(), self.today()),
            self.env.now.time(),
        );
        tray_menu(&TrayState {
            summary: &summary,
            visible: WIDGET_KEYS.map(|key| config.widget(key).is_some_and(|w| w.visible)),
            click_through: config.any_click_through(),
            skin: &config.appearance.skin,
            dark: self.look().theme == Theme::Dark,
            autostart,
        })
    }

    /// Kích thước (Kích thước 75–150%) của widget, 1.0 là 100%.
    pub fn zoom(&self, key: &str) -> f64 {
        self.config()
            .widget(key)
            .map_or(1.0, |w| f64::from(w.scale) / 100.0)
    }

    /// Cỡ chữ (85–130%) của widget, 1.0 là 100%, độc lập với Kích thước.
    pub fn font_scale(&self, key: &str) -> f64 {
        self.config()
            .widget(key)
            .map_or(1.0, |w| f64::from(w.font_scale) / 100.0)
    }

    /// Chỗ đặt widget khi mở: chỗ đã lưu, hoặc góc màn hình đầu nếu chỗ đó không còn
    /// (rút màn hình phụ, đổi độ phân giải). `size` và `screens` tính bằng pixel vật lý.
    pub fn restore_position(
        &self,
        key: &str,
        size: (i32, i32),
        screens: &[Rect],
    ) -> Option<(i32, i32)> {
        let widget = self.config().widget(key)?;
        let wanted = Rect {
            x: widget.x,
            y: widget.y,
            w: size.0,
            h: size.1,
        };
        Some(keep_on_screen(wanted, screens).unwrap_or((widget.x, widget.y)))
    }

    /// Kéo xong: hít mép nếu đang bật rồi ghi chỗ mới. `window` là cả cửa sổ (kể cả viền trong suốt),
    /// `others` là cửa sổ các widget khác đang hiện, `dpi` là tỉ lệ của màn hình đang đứng.
    /// Trả về vị trí cuối cùng của cửa sổ để app đặt lại.
    pub fn finish_move(
        &mut self,
        key: &str,
        window: Rect,
        others: &[Rect],
        screens: &[Rect],
        dpi: f64,
    ) -> Result<(i32, i32), String> {
        let general = self.config().general.clone();
        let zoom = self.zoom(key);
        let (mut x, mut y) = (window.x, window.y);
        if general.snap {
            let physical = |logical: f64| (logical * dpi).round() as i32;
            let gutter = physical(GUTTER * zoom);
            let card_of = |r: Rect| Rect {
                x: r.x + gutter,
                y: r.y + gutter,
                w: r.w - 2 * gutter,
                h: r.h - 2 * gutter,
            };
            let others: Vec<Rect> = others.iter().map(|r| card_of(*r)).collect();
            let (dx, dy) = snap(
                card_of(window),
                &others,
                screens,
                physical(f64::from(general.snap_distance)),
                gutter,
            );
            (x, y) = (x + dx, y + dy);
        }
        if self
            .config()
            .widget(key)
            .is_some_and(|w| (w.x, w.y) != (x, y))
        {
            self.patch_widgets(&[key], json!({ "x": x, "y": y }))?;
        }
        Ok((x, y))
    }

    /// Kéo cạnh xong: ghi chỗ và cỡ mới. Đã kéo chiều cao thì thôi bám theo nội dung.
    pub fn finish_resize(
        &mut self,
        key: &str,
        position: (i32, i32),
        width: Option<u32>,
        height: Option<u32>,
        scale: Option<u32>,
    ) -> Result<Changes, String> {
        let mut change = Map::new();
        change.insert("x".into(), json!(position.0));
        change.insert("y".into(), json!(position.1));
        if let Some(width) = width {
            change.insert("userWidth".into(), json!(width));
        }
        if let Some(height) = height {
            change.insert("userHeight".into(), json!(height));
            change.insert("autoHeight".into(), json!(false));
        }
        if let Some(scale) = scale {
            change.insert("scale".into(), json!(scale));
        }
        let before = self.config().clone();
        self.patch_widgets(&[key], Value::Object(change))?;
        Ok(diff(&before, self.config()))
    }

    /// Chuột đang ở đâu so với widget và các cờ cửa sổ mong muốn lúc này.
    /// `cursor` và `window` tính bằng pixel vật lý, `alt` là phím Alt đang giữ.
    pub fn flags(
        &self,
        key: &str,
        alt: bool,
        cursor: (i32, i32),
        window: Rect,
    ) -> Option<(Pointer, WindowFlags)> {
        let widget = self.config().widget(key)?;
        let seen = pointer(widget.click_through, alt, cursor, window);
        Some((seen, window_flags(widget, alt, seen.hovered)))
    }

    pub fn is_locked(&self, key: &str) -> bool {
        self.config().widget(key).is_some_and(|w| w.locked)
    }

    /// Khóa hay mở khóa vị trí.
    pub fn toggle_lock(&mut self, key: &str) -> Result<Changes, String> {
        let locked = !self.is_locked(key);
        self.patch_widgets(&[key], json!({ "locked": locked }))
    }

    pub fn layer(&self, key: &str) -> Layer {
        self.config().widget(key).map_or(Layer::Normal, |w| w.layer)
    }

    pub fn set_layer(&mut self, key: &str, layer: Layer) -> Result<Changes, String> {
        self.patch_widgets(&[key], json!({ "layer": layer }))
    }

    /// Ghim: đưa lên trên cùng, hoặc trả về lớp bình thường.
    pub fn toggle_pin(&mut self, key: &str) -> Result<Changes, String> {
        let next = if self.layer(key) == Layer::Top {
            Layer::Normal
        } else {
            Layer::Top
        };
        self.set_layer(key, next)
    }
}
