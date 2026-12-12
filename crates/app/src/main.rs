//! Widget Lịch Âm Dương, giao diện native: Tờ lịch (ticket 05).

mod theme;
mod win;

use chrono::Local;
use lunar_core::session::{Env, Session};
use lunar_core::sheet::SheetView;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

slint::include_modules!();

/// Thư mục dữ liệu riêng của bản native, để chạy cạnh app đã cài.
fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LUNAR_NATIVE_DATA") {
        return PathBuf::from(dir);
    }
    let base = std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    base.join("vn.lunarwidget.native")
}

fn color(c: theme::Rgba) -> slint::Color {
    slint::Color::from_argb_u8(c[3], c[0], c[1], c[2])
}

fn push_theme(window: &TearoffWindow, session: &Session) {
    let look = session.look();
    let c = theme::colors(look.theme, &look.accent);
    let theme = window.global::<Theme>();
    theme.set_colors(Palette {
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

fn main() -> Result<(), slint::PlatformError> {
    let dir = data_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("không tạo được thư mục dữ liệu: {e}");
    }
    let window = TearoffWindow::new()?;
    let session = Rc::new(RefCell::new(Session::open(Env {
        now: Local::now().naive_local(),
        data_dir: dir,
        scale: window.window().scale_factor(),
    })));
    push_theme(&window, &session.borrow());
    push_sheet(&window, &session.borrow().sheet());

    window.on_step_day({
        let (session, weak) = (session.clone(), window.as_weak());
        move |by| {
            let Some(window) = weak.upgrade() else { return };
            let changes = session.borrow_mut().step_day(i64::from(by));
            if changes.selection {
                push_sheet(&window, &session.borrow().sheet());
            }
        }
    });

    // Qua nửa đêm thì Tờ lịch đang xem "hôm nay" tự sang ngày mới.
    let clock = slint::Timer::default();
    clock.start(slint::TimerMode::Repeated, Duration::from_secs(30), {
        let (session, weak) = (session.clone(), window.as_weak());
        move || {
            let Some(window) = weak.upgrade() else { return };
            let changes = session.borrow_mut().tick(Local::now().naive_local());
            if changes.selection {
                push_sheet(&window, &session.borrow().sheet());
            }
        }
    });

    window.show()?;
    win::hide_from_taskbar(window.window());
    window.run()
}
