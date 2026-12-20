//! Cửa sổ Cài đặt: lõi dựng các dòng, đây chỉ chuyển sang giao diện và nhận lại thay đổi.
//! Đóng cửa sổ thì giải phóng hẳn.

use super::{push_theme, App, SETTINGS_THEME};
use crate::{theme, win, Choice, SettingRow, SettingsWindow, Theme, ThemeCard};
use lunar_core::config::{Config, BUILT_SKINS};
use lunar_core::settings_view::{Effect, Group, Kind, Tab, WIDGETS};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

const PICKER_POLL: Duration = Duration::from_millis(100);

pub struct Settings {
    pub window: SettingsWindow,
    tab: RefCell<Tab>,
    widget: RefCell<String>,
    rows: Rc<VecModel<SettingRow>>,
    /// Ảnh thẻ theme theo thứ tự `BUILT_SKINS`, dựng một lần khi mở cửa sổ.
    pictures: Vec<slint::Image>,
    /// Chờ kết quả hộp chọn màu đang mở ở luồng khác.
    picker: slint::Timer,
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Toggle => "toggle",
        Kind::Choice => "choice",
        Kind::Themes => "themes",
        Kind::Slider => "slider",
        Kind::Color => "color",
        Kind::Action => "action",
        Kind::Note => "note",
        Kind::Text => "text",
    }
}

fn choices(list: &[(&str, &str)]) -> ModelRc<Choice> {
    ModelRc::new(VecModel::from(
        list.iter()
            .map(|(id, label)| Choice {
                id: (*id).into(),
                label: (*label).into(),
                tint: slint::Color::default(),
            })
            .collect::<Vec<_>>(),
    ))
}

/// Thẻ của các theme đã dựng, mỗi thẻ tô bằng vẻ theme đó đang nhớ.
fn theme_cards(config: &Config, pictures: &[slint::Image]) -> ModelRc<ThemeCard> {
    let color = |[r, g, b, a]: theme::Rgba| slint::Color::from_argb_u8(a, r, g, b);
    ModelRc::new(VecModel::from(
        BUILT_SKINS
            .iter()
            .zip(pictures)
            .map(|(&(id, name), picture)| {
                let look = config.look_of(id);
                let c = theme::skin_colors(id, look.theme, &look.accent, None, None);
                let blurb = match id {
                    "zen" => "Hoa sen, pháp luân, sóng nước.",
                    "bloc" => "Mái ngói, mây cổ, giấy dó.",
                    "inkwash" => "Bút lông, mực loang, lưu bạch.",
                    "qinglu" => "Núi xanh ngọc, son và vàng.",
                    _ => "Giấy lịch ấm, gọn nhẹ.",
                };
                ThemeCard {
                    id: id.into(),
                    name: name.into(),
                    blurb: blurb.into(),
                    serif: theme::skin_art(id).serif.into(),
                    paper: color(c.paper),
                    band: color(c.band),
                    ink: color(c.accent),
                    muted: color(c.muted),
                    picture: picture.clone(),
                }
            })
            .collect::<Vec<_>>(),
    ))
}

/// Phẳng hóa các nhóm: mỗi nhóm mở bằng một dòng tiêu đề, để cập nhật tại chỗ khi kéo thanh trượt.
fn flatten(groups: &[Group]) -> Vec<SettingRow> {
    let mut rows = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        rows.push(SettingRow {
            value: index as i32,
            id: format!("heading:{}", group.title).into(),
            kind: "heading".into(),
            label: group.title.as_str().into(),
            ..SettingRow::default()
        });
        for row in &group.rows {
            let options: Vec<Choice> = row
                .options
                .iter()
                .map(|(id, label)| Choice {
                    id: id.as_str().into(),
                    label: label.as_str().into(),
                    tint: theme::parse_hex(id).map_or(slint::Color::default(), |[r, g, b]| {
                        slint::Color::from_rgb_u8(r, g, b)
                    }),
                })
                .collect();
            rows.push(SettingRow {
                id: row.id.as_str().into(),
                kind: kind_name(row.kind).into(),
                label: row.label.as_str().into(),
                hint: row.hint.as_str().into(),
                on: row.on,
                value: row.value,
                min: row.min,
                max: row.max,
                step: row.step,
                unit: row.unit.into(),
                selected: row.selected.as_str().into(),
                options: ModelRc::new(VecModel::from(options)),
                error: row.error.as_str().into(),
            });
        }
    }
    rows
}

impl App {
    /// Mở Cài đặt (hoặc đưa lên trước nếu đang mở). `focus` là widget của menu chuột phải.
    pub(super) fn open_settings(self: &Rc<Self>, focus: Option<&str>) {
        let existing = self.settings.borrow().is_some();
        if !existing {
            match self.build_settings() {
                Ok(settings) => *self.settings.borrow_mut() = Some(settings),
                Err(e) => {
                    eprintln!("không mở được Cài đặt: {e}");
                    return;
                }
            }
        }
        if let Some(settings) = &*self.settings.borrow() {
            if let Some(key) = focus.filter(|k| WIDGETS.iter().any(|(w, _)| w == k)) {
                *settings.tab.borrow_mut() = Tab::Widget;
                *settings.widget.borrow_mut() = key.to_string();
            }
            // Mục "Giới thiệu" và "Ủng hộ" của khay: Ủng hộ mở sẵn mã QR.
            if matches!(focus, Some("about" | "donate")) {
                *settings.tab.borrow_mut() = Tab::About;
                settings.window.set_coffee(focus == Some("donate"));
            }
            if let Err(e) = settings.window.show() {
                eprintln!("không hiện được Cài đặt: {e}");
            }
        }
        self.refresh_settings();
    }

    fn build_settings(self: &Rc<Self>) -> Result<Settings, slint::PlatformError> {
        let window = SettingsWindow::new()?;
        push_theme(
            &window.global::<Theme>(),
            &self.session.borrow(),
            SETTINGS_THEME,
        );
        window.set_tabs(choices(&[
            ("general", "Chung"),
            ("appearance", "Giao diện"),
            ("widget", "Từng widget"),
            ("about", "Giới thiệu"),
        ]));
        window.set_version(env!("CARGO_PKG_VERSION").into());
        window.set_widgets(choices(&WIDGETS));
        let rows = Rc::new(VecModel::default());
        window.set_rows(ModelRc::from(rows.clone()));
        window.on_select_tab({
            let app = Rc::downgrade(self);
            move |id| {
                let Some(app) = app.upgrade() else { return };
                if let Some(s) = &*app.settings.borrow() {
                    *s.tab.borrow_mut() = match id.as_str() {
                        "widget" => Tab::Widget,
                        "appearance" => Tab::Appearance,
                        "about" => Tab::About,
                        _ => Tab::General,
                    };
                }
                app.refresh_settings();
            }
        });
        window.on_select_widget({
            let app = Rc::downgrade(self);
            move |id| {
                let Some(app) = app.upgrade() else { return };
                if let Some(s) = &*app.settings.borrow() {
                    *s.widget.borrow_mut() = id.to_string();
                }
                app.refresh_settings();
            }
        });
        window.on_changed({
            let app = Rc::downgrade(self);
            move |id, value| {
                if let Some(app) = app.upgrade() {
                    app.settings_changed(&id, &value);
                }
            }
        });
        window.window().on_close_requested({
            let app = Rc::downgrade(self);
            move || {
                // Giải phóng sau khi hàm gọi lại này xong, không hủy cửa sổ ngay trong chính nó.
                slint::Timer::single_shot(std::time::Duration::ZERO, {
                    let app = app.clone();
                    move || {
                        if let Some(app) = app.upgrade() {
                            app.settings.borrow_mut().take();
                        }
                    }
                });
                slint::CloseRequestResponse::HideWindow
            }
        });
        Ok(Settings {
            window,
            tab: RefCell::new(Tab::General),
            widget: RefCell::new("calendar".into()),
            rows,
            pictures: BUILT_SKINS
                .iter()
                .map(|&(id, _)| crate::skins::card_image(id))
                .collect(),
            picker: slint::Timer::default(),
        })
    }

    /// Dựng lại các dòng từ lõi; cùng bố cục thì cập nhật tại chỗ để thanh trượt đang kéo không bị hủy.
    pub(super) fn refresh_settings(&self) {
        let guard = self.settings.borrow();
        let Some(settings) = guard.as_ref() else {
            return;
        };
        let (tab, widget) = (*settings.tab.borrow(), settings.widget.borrow().clone());
        let autostart = win::autostart_enabled(win::AUTOSTART_VALUE);
        let groups = self.session.borrow().settings_page(tab, &widget, autostart);
        let next = flatten(&groups);
        let same_layout = settings.rows.row_count() == next.len()
            && next.iter().enumerate().all(|(i, row)| {
                settings
                    .rows
                    .row_data(i)
                    .is_some_and(|old| old.id == row.id)
            });
        if same_layout {
            for (i, row) in next.into_iter().enumerate() {
                settings.rows.set_row_data(i, row);
            }
        } else {
            settings.rows.set_vec(next);
        }
        settings.window.set_themes(theme_cards(
            self.session.borrow().config(),
            &settings.pictures,
        ));
        settings.window.set_tab(
            match tab {
                Tab::General => "general",
                Tab::Appearance => "appearance",
                Tab::Widget => "widget",
                Tab::About => "about",
            }
            .into(),
        );
        settings.window.set_widget(widget.as_str().into());
    }

    fn settings_widget(&self) -> String {
        self.settings
            .borrow()
            .as_ref()
            .map_or_else(String::new, |s| s.widget.borrow().clone())
    }

    fn show_settings_message(&self, message: &str) {
        if let Some(s) = &*self.settings.borrow() {
            s.window.set_message(message.into());
        }
    }

    /// Bản phát hành không có console: lỗi phải hiện trong Cài đặt, mở ra nếu đang đóng.
    pub(super) fn report_autostart(self: &Rc<Self>, error: &str) {
        self.open_settings(None);
        self.show_settings_message(&format!("Không đổi được khởi động cùng Windows: {error}"));
    }

    fn settings_changed(self: &Rc<Self>, id: &str, value: &str) {
        let widget = self.settings_widget();
        let result = self
            .session
            .borrow_mut()
            .settings_change(&widget, id, value);
        match result {
            Ok((changes, effect)) => {
                self.show_settings_message("");
                self.apply(changes);
                self.run_effect(&widget, effect);
            }
            Err(e) => {
                self.show_settings_message(&e);
                self.refresh_settings();
            }
        }
    }

    fn run_effect(self: &Rc<Self>, widget: &str, effect: Effect) {
        match effect {
            Effect::None | Effect::Reload => {}
            Effect::Autostart(on) => {
                if let Err(e) = win::set_autostart(win::AUTOSTART_VALUE, on) {
                    self.report_autostart(&e);
                }
                self.refresh_tray();
                self.refresh_settings();
            }
            Effect::OpenFile => {
                let path = self.session.borrow().config_path();
                if let Err(e) = std::process::Command::new("explorer").arg(&path).spawn() {
                    self.show_settings_message(&format!("Không mở được file cấu hình: {e}"));
                }
            }
            Effect::PickColor(id) => {
                let current = if id == "appearance.accent" {
                    Some(self.session.borrow().look().accent)
                } else {
                    self.session.borrow().config().widget(widget).and_then(|w| {
                        if id == "w.textColor" {
                            w.text_color.clone()
                        } else {
                            w.background.clone()
                        }
                    })
                };
                let initial = current
                    .as_deref()
                    .and_then(theme::parse_hex)
                    .unwrap_or([128, 128, 128]);
                self.pick_color(id, initial);
            }
        }
    }

    fn pick_color(self: &Rc<Self>, id: String, initial: [u8; 3]) {
        let settings = self.settings.borrow();
        let Some(settings) = settings.as_ref() else {
            return;
        };
        let picked = win::choose_color(settings.window.window(), initial);
        let app = Rc::downgrade(self);
        settings
            .picker
            .start(slint::TimerMode::Repeated, PICKER_POLL, move || {
                let answer = match picked.try_recv() {
                    Err(TryRecvError::Empty) => return,
                    answer => answer.ok().flatten(),
                };
                let Some(app) = app.upgrade() else { return };
                if let Some(settings) = app.settings.borrow().as_ref() {
                    settings.picker.stop();
                }
                if let Some([r, g, b]) = answer {
                    app.settings_changed(&id, &format!("#{r:02x}{g:02x}{b:02x}"));
                }
            });
    }
}
