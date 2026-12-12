//! Nối lõi với cửa sổ: giữ `Session`, tạo hoặc hủy cửa sổ widget theo cài đặt, đổ dữ liệu lên giao diện.

use crate::theme;
use crate::win;
use crate::{AppTray, Observance, Palette, Sheet, TearoffWindow, Theme, TrayItem};
use chrono::Local;
use lunar_core::menu_action::{parse_action, Action};
use lunar_core::session::{Changes, Session};
use lunar_core::sheet::SheetView;
use lunar_core::tray_menu::{TrayItem as CoreItem, TrayMenu};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::{cell::RefCell, rc::Rc};

pub struct App {
    session: RefCell<Session>,
    sheet: RefCell<Option<TearoffWindow>>,
    tray: AppTray,
}

fn color(c: theme::Rgba) -> slint::Color {
    slint::Color::from_argb_u8(c[3], c[0], c[1], c[2])
}

fn tray_item(item: &CoreItem) -> TrayItem {
    TrayItem {
        id: item.id.as_str().into(),
        title: item.title.as_str().into(),
        checked: item.checked,
        enabled: item.enabled,
    }
}

fn tray_items(items: &[CoreItem]) -> ModelRc<TrayItem> {
    ModelRc::new(VecModel::from(
        items.iter().map(tray_item).collect::<Vec<_>>(),
    ))
}

fn push_theme(window: &TearoffWindow, session: &Session) {
    let look = session.look();
    let c = theme::colors(look.theme, &look.accent);
    window.global::<Theme>().set_colors(Palette {
        paper: color(c.paper),
        surface: color(c.surface),
        line: color(c.line),
        edge: color(c.edge),
        ink: color(c.ink),
        muted: color(c.muted),
        accent: color(c.accent),
        on_accent: color(c.on_accent),
        gold: color(c.gold),
        red: color(c.red),
        green: color(c.green),
        band: color(c.band),
        ring: color(c.ring),
    });
}

fn push_sheet(window: &TearoffWindow, view: &SheetView) {
    window.set_sheet(Sheet {
        title: view.title.as_str().into(),
        weekday: view.weekday.as_str().into(),
        day: view.day.as_str().into(),
        red: view.red,
        more: view.more as i32,
        more_names: view.more_names.as_str().into(),
        lunar: view.lunar_line.as_str().into(),
        can_chi: view.can_chi_line.as_str().into(),
        quote: view.quote.as_str().into(),
        can_back: view.can_step_back,
        can_forward: view.can_step_forward,
        label: view.label.as_str().into(),
    });
    let items: Vec<Observance> = view
        .observances
        .iter()
        .map(|o| Observance {
            short: o.short.as_str().into(),
            full: o.full.as_str().into(),
            off: o.day_off,
        })
        .collect();
    window.set_observances(ModelRc::new(VecModel::from(items)));
    window.set_open_observance(-1);
}

impl App {
    pub fn new(session: Session) -> Result<Rc<Self>, slint::PlatformError> {
        let app = Rc::new(Self {
            session: RefCell::new(session),
            sheet: RefCell::new(None),
            tray: AppTray::new()?,
        });
        app.tray.on_chosen({
            let weak = Rc::downgrade(&app);
            move |id| {
                if let Some(app) = weak.upgrade() {
                    app.choose(&id);
                }
            }
        });
        app.reconcile();
        app.refresh_tray();
        Ok(app)
    }

    /// Mở hoặc đóng cửa sổ để khớp với widget nào đang bật; widget tắt không giữ cửa sổ nào.
    pub fn reconcile(self: &Rc<Self>) {
        let wanted = self.session.borrow().is_visible("tearoff");
        let open = self.sheet.borrow().is_some();
        match (wanted, open) {
            (true, false) => match self.open_sheet() {
                Ok(window) => *self.sheet.borrow_mut() = Some(window),
                Err(e) => eprintln!("không mở được Tờ lịch: {e}"),
            },
            (false, true) => {
                if let Some(window) = self.sheet.borrow_mut().take() {
                    if let Err(e) = window.hide() {
                        eprintln!("không ẩn được Tờ lịch: {e}");
                    }
                }
            }
            _ => {}
        }
    }

    fn open_sheet(self: &Rc<Self>) -> Result<TearoffWindow, slint::PlatformError> {
        let window = TearoffWindow::new()?;
        push_theme(&window, &self.session.borrow());
        push_sheet(&window, &self.session.borrow().sheet());
        window.on_step_day({
            let weak = Rc::downgrade(self);
            move |by| {
                if let Some(app) = weak.upgrade() {
                    let changes = app.session.borrow_mut().step_day(i64::from(by));
                    app.apply(changes);
                }
            }
        });
        window.show()?;
        // Cửa sổ hệ điều hành chỉ có sau khi vòng lặp chạy: đặt Bấm xuyên ở lượt sau.
        let (weak, through) = (
            window.as_weak(),
            self.session.borrow().config().any_click_through(),
        );
        slint::Timer::single_shot(std::time::Duration::from_millis(0), move || {
            if let Some(window) = weak.upgrade() {
                win::set_click_through(window.window(), through);
            }
        });
        Ok(window)
    }

    /// Hàm duy nhất đổ lại giao diện sau mỗi thay đổi của lõi.
    pub fn apply(self: &Rc<Self>, changes: Changes) {
        if changes.widgets {
            self.reconcile();
            let through = self.session.borrow().config().any_click_through();
            if let Some(window) = &*self.sheet.borrow() {
                win::set_click_through(window.window(), through);
            }
        }
        if changes.selection {
            if let Some(window) = &*self.sheet.borrow() {
                push_sheet(window, &self.session.borrow().sheet());
            }
        }
        if changes.tray || changes.today {
            self.refresh_tray();
        }
    }

    pub fn tick(self: &Rc<Self>) {
        let changes = self.session.borrow_mut().tick(Local::now().naive_local());
        self.apply(changes);
    }

    /// Hiện lại mọi widget (bản chạy thứ hai nhắn tới, hoặc mục "Hiện tất cả").
    pub fn show_all(self: &Rc<Self>) {
        let result = self.session.borrow_mut().set_all_visible(true);
        match result {
            Ok(changes) => self.apply(changes),
            Err(e) => eprintln!("{e}"),
        }
    }

    fn refresh_tray(&self) {
        let enabled = win::autostart_enabled(win::AUTOSTART_VALUE);
        let menu: TrayMenu = self.session.borrow().tray(enabled);
        let tray = &self.tray;
        tray.set_tip(menu.tooltip.as_str().into());
        tray.set_next(tray_item(&menu.next));
        tray.set_today_title(menu.today_title.as_str().into());
        tray.set_today_enabled(menu.today_enabled);
        tray.set_today(tray_items(&menu.today));
        tray.set_new_reminder(tray_item(&menu.new_reminder));
        tray.set_widgets(tray_items(&menu.widgets));
        tray.set_show_all(tray_item(&menu.show_all));
        tray.set_hide_all(tray_item(&menu.hide_all));
        tray.set_click_through(tray_item(&menu.click_through));
        tray.set_autostart(tray_item(&menu.autostart));
        tray.set_settings(tray_item(&menu.settings));
        tray.set_about(tray_item(&menu.about));
        tray.set_donate(tray_item(&menu.donate));
        tray.set_quit(tray_item(&menu.quit));
    }

    /// Một mục menu khay được chọn.
    pub fn choose(self: &Rc<Self>, id: &str) {
        let Some(action) = parse_action(id) else {
            return;
        };
        let result = match action {
            Action::ToggleVisible(key) => {
                let visible = !self.session.borrow().is_visible(key);
                self.session.borrow_mut().set_visible(key, visible)
            }
            Action::ShowAll => self.session.borrow_mut().set_all_visible(true),
            Action::HideAll => self.session.borrow_mut().set_all_visible(false),
            Action::ToggleClickThrough => self.session.borrow_mut().toggle_click_through(),
            Action::ToggleAutostart => {
                let now = win::autostart_enabled(win::AUTOSTART_VALUE);
                if let Err(e) = win::set_autostart(win::AUTOSTART_VALUE, !now) {
                    eprintln!("{e}");
                }
                self.refresh_tray();
                return;
            }
            Action::Quit => {
                let _ = slint::quit_event_loop();
                return;
            }
            // Các cửa sổ này chưa có: nối ở các ticket nhắc nhở, Cài đặt, Giới thiệu.
            Action::Settings(_)
            | Action::OpenAgenda
            | Action::NewAppointment
            | Action::Skin(_)
            | Action::Hide(_)
            | Action::ToggleLock(_) => return,
        };
        match result {
            Ok(changes) => self.apply(changes),
            Err(e) => eprintln!("{e}"),
        }
    }
}
