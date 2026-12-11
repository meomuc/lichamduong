//! PROTOTYPE BỎ ĐI: ticket wayfinder 07.
//! `cargo run --release` mở hai Widget và cửa sổ điều khiển.
//! Tham số (để chụp tự động): `--mode N --font N --fade N --windows --tick --backdrop --closed`.

// Ngày âm lấy từ mã thật của app, để số liệu trên prototype đúng.
#[path = "../../../../../src-tauri/src/lunar.rs"]
#[allow(dead_code)]
mod lunar;
#[path = "../../../../../src-tauri/src/observances.rs"]
#[allow(dead_code)]
mod observances;

use chrono::{Datelike, Days, NaiveDate};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, rc::Rc, time::Duration};

mod layer;

slint::include_modules!();

const WEEKDAYS: [&str; 7] = ["Thứ Hai", "Thứ Ba", "Thứ Tư", "Thứ Năm", "Thứ Sáu", "Thứ Bảy", "Chủ Nhật"];

fn rgb(hex: u32) -> slint::Color {
    slint::Color::from_rgb_u8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn alpha(hex: u32, a: u8) -> slint::Color {
    slint::Color::from_argb_u8(a, (hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Bảng màu Đơn giản theo MASTER.md. Theme mới = thêm một bảng như thế này.
fn palette(mode: i32) -> Palette {
    let light = Palette {
        paper: rgb(0xfffdf8),
        surface: rgb(0xf5f1e8),
        line: rgb(0xe5dfd2),
        edge: rgb(0x857d6d),
        ink: rgb(0x0f172a),
        muted: rgb(0x475569),
        accent: rgb(0x1e3a8a),
        on_accent: rgb(0xffffff),
        gold: rgb(0x8a5406),
        red: rgb(0xb91c1c),
        green: rgb(0x166534),
        band: rgb(0xb91c1c),
        ring: alpha(0x0f172a, 82),
    };
    match mode {
        1 => Palette {
            paper: rgb(0x16181d),
            surface: rgb(0x1f232b),
            line: rgb(0x333945),
            edge: rgb(0x8b93a3),
            ink: rgb(0xeef1f6),
            muted: rgb(0xb4bccb),
            // Bản web tự tính màu nhấn cho nền tối; prototype đặt sẵn.
            accent: rgb(0x8ea2e0),
            on_accent: rgb(0x16181d),
            gold: rgb(0xe0a94a),
            red: rgb(0xff8a80),
            green: rgb(0x6fd08c),
            band: rgb(0x8f2d2d),
            ring: alpha(0xffffff, 71),
        },
        2 => Palette { paper: alpha(0xfffdf8, 230), surface: alpha(0xf5f1e8, 240), ..light },
        _ => light,
    }
}

/// Cung tròn đứt trong khung 40×40: Slint không có `stroke-dasharray`.
fn dashed_circle() -> String {
    let (c, r, count) = (20.0_f64, 19.0_f64, 18);
    let step = std::f64::consts::TAU / count as f64;
    (0..count)
        .map(|i| {
            let (a, b) = (i as f64 * step, (i as f64 + 0.57) * step);
            format!(
                "M {:.2} {:.2} A {r} {r} 0 0 1 {:.2} {:.2} ",
                c + r * a.cos(),
                c + r * a.sin(),
                c + r * b.cos(),
                c + r * b.sin()
            )
        })
        .collect()
}

fn marks() -> Marks {
    Marks {
        selected: "M 20 1 A 19 19 0 1 1 20 39 A 19 19 0 1 1 20 1 Z".into(),
        today: dashed_circle().into(),
        good: "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z".into(),
        bad: "M18 6L6 18 M6 6l12 12".into(),
    }
}

struct State {
    today: NaiveDate,
    selected: NaiveDate,
    shown: NaiveDate,
}

fn grid_start(shown: NaiveDate) -> NaiveDate {
    let first = shown.with_day(1).unwrap();
    first - Days::new(first.weekday().num_days_from_monday() as u64)
}

fn cells(state: &State) -> Vec<Vec<Cell>> {
    let start = grid_start(state.shown);
    (0..6)
        .map(|week| {
            (0..7)
                .map(|weekday| {
                    let index = week * 7 + weekday;
                    let date = start + Days::new(index as u64);
                    let info = lunar::day_info(date);
                    let l = info.lunar;
                    let inside = date.month() == state.shown.month();
                    Cell {
                        index,
                        solar: date.day().to_string().into(),
                        lunar: if l.day == 1 { format!("{}/{}", l.day, l.month) } else { l.day.to_string() }.into(),
                        outside: !inside,
                        red: weekday == 6 || info.holiday.is_some(),
                        lunar_red: l.day == 1 || l.day == 15,
                        selected: date == state.selected,
                        today: date == state.today,
                        // Dữ liệu mẫu: bản thật lấy từ xemngay.com.
                        good: if !inside { 0 } else if date.day() % 9 == 4 { 2 } else if date.day() % 5 == 2 { 1 } else { 0 },
                        bad: inside && matches!(l.day, 3 | 5 | 7 | 13 | 14 | 18 | 22 | 23 | 27),
                        reminder: inside && matches!(date.day(), 6 | 19),
                        label: format!("{}, âm lịch {} tháng {}", date.format("%d/%m/%Y"), l.day, l.month).into(),
                    }
                })
                .collect()
        })
        .collect()
}

fn sheet(date: NaiveDate) -> (Sheet, Vec<Observance>) {
    let info = lunar::day_info(date);
    let l = info.lunar;
    let weekday = date.weekday().num_days_from_monday() as usize;
    let hours: Vec<&str> = info.lucky_hours.iter().filter_map(|h| h.split(' ').next()).collect();
    let items = info
        .observances
        .iter()
        .take(2)
        .map(|o| Observance { name: o.short.to_string().into(), off: o.day_off })
        .collect();
    let sheet = Sheet {
        title: format!("Tháng {} · {}", date.month(), date.year()).into(),
        weekday: WEEKDAYS[weekday].into(),
        day: date.day().to_string().into(),
        red: weekday == 6 || info.holiday.is_some(),
        lunar: format!("Ngày {} tháng {} âm lịch", l.day, l.month).into(),
        can_chi: format!("Ngày {} · Tháng {} · Năm {}", info.day_can_chi, info.month_can_chi, info.year_can_chi).into(),
        quote: "Một cây làm chẳng nên non, ba cây chụm lại nên hòn núi cao.".into(),
        summary: format!("{} · Âm {}/{} {}", date.format("%d/%m/%Y"), l.day, l.month, info.year_can_chi).into(),
        summary_good: "Ngày rất đẹp · Trực Định · Hoàng Đạo (mẫu)".into(),
        summary_term: format!("Ngày {} · Tháng {} · Tiết {}", info.day_can_chi, info.month_can_chi, info.solar_term).into(),
        summary_hours: SharedString::from(format!("Giờ hoàng đạo: {}", hours.join(", "))),
    };
    (sheet, items)
}

fn refresh(state: &State, calendar: &CalendarWidget, tearoff: &TearoffWidget) {
    let weeks: Vec<ModelRc<Cell>> = cells(state).into_iter().map(|w| ModelRc::new(VecModel::from(w))).collect();
    calendar.set_weeks(ModelRc::new(VecModel::from(weeks)));
    calendar.set_month_title(format!("Tháng {}, {}", state.shown.month(), state.shown.year()).into());
    let (info, items) = sheet(state.selected);
    calendar.set_info(info.clone());
    tearoff.set_info(info);
    tearoff.set_observances(ModelRc::new(VecModel::from(items)));
}

const TITLES: [&str; 2] = ["Prototype07 Lich", "Prototype07 To lich"];

/// Đưa hai Widget lên trên cửa sổ nền.
fn raise() {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    for title in TITLES {
        let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
        // SAFETY: chuỗi kết thúc bằng 0; HWND vừa tìm.
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
            if !hwnd.is_null() {
                SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }
}

/// Độ đậm kiểu cửa sổ layered của Windows (gộp cả cửa sổ rồi mới làm mờ).
fn layered_alpha(percent: i32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    for title in TITLES {
        let wide: Vec<u16> = title.encode_utf16().chain([0]).collect();
        // SAFETY: chuỗi kết thúc bằng 0; HWND vừa tìm.
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
            if hwnd.is_null() {
                continue;
            }
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED as i32);
            SetLayeredWindowAttributes(hwnd, 0, (percent * 255 / 100) as u8, LWA_ALPHA);
        }
    }
}

#[derive(Clone, Copy)]
struct Look {
    mode: i32, // 0 Sáng, 1 Tối, 2 Trong mờ
    font: i32,
    fade: i32,
    windows: bool,
}

fn apply(look: Look, calendar: &CalendarWidget, tearoff: &TearoffWidget) {
    // Mỗi cửa sổ có bản `Theme` riêng, hợp với màu riêng của từng widget.
    for theme in [calendar.global::<Theme>(), tearoff.global::<Theme>()] {
        theme.set_colors(palette(look.mode));
        theme.set_marks(marks());
        theme.set_scale(look.font as f32 / 100.0);
    }
    let fade = if look.windows { 1.0 } else { look.fade as f32 / 100.0 };
    calendar.set_fade(fade);
    tearoff.set_fade(fade);
    if look.windows {
        layered_alpha(look.fade);
    }
}

fn describe(look: Look) -> SharedString {
    format!(
        "Đang xem: {} · chữ {}% · đậm {}% · cách {}",
        ["Sáng", "Tối", "Trong mờ"][look.mode as usize],
        look.font,
        look.fade,
        if look.windows { "B (Windows)" } else { "A (Slint)" }
    )
    .into()
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let number = |name: &str, default: i32| {
        args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
    };
    let look = Rc::new(RefCell::new(Look {
        mode: number("--mode", 0).clamp(0, 2),
        font: number("--font", 100),
        fade: number("--fade", 100),
        windows: flag("--windows"),
    }));

    let _backdrop = if flag("--backdrop") {
        let backdrop = Backdrop::new()?;
        backdrop.show()?;
        backdrop.window().set_position(slint::PhysicalPosition::new(0, 0));
        Some(backdrop)
    } else {
        None
    };

    let calendar = CalendarWidget::new()?;
    let tearoff = TearoffWidget::new()?;
    let today = chrono::Local::now().date_naive();
    let day = number("--day", 0);
    let selected = today + Days::new(day.max(0) as u64);
    let state = Rc::new(RefCell::new(State { today, selected, shown: selected }));
    tearoff.set_open(!flag("--closed"));
    refresh(&state.borrow(), &calendar, &tearoff);
    apply(*look.borrow(), &calendar, &tearoff);
    calendar.show()?;
    tearoff.show()?;
    calendar.window().set_position(slint::LogicalPosition::new(0.0, 0.0));
    tearoff.window().set_position(slint::LogicalPosition::new(450.0, 0.0));

    // Đổi ngày chọn ở widget này thì widget kia đổi theo.
    let update = {
        let (state, calendar, tearoff) = (state.clone(), calendar.as_weak(), tearoff.as_weak());
        Rc::new(move |change: &dyn Fn(&mut State)| {
            let (Some(calendar), Some(tearoff)) = (calendar.upgrade(), tearoff.upgrade()) else { return };
            change(&mut state.borrow_mut());
            refresh(&state.borrow(), &calendar, &tearoff);
        })
    };
    calendar.on_pick({
        let update = update.clone();
        move |index| {
            update(&|s| {
                s.selected = grid_start(s.shown) + Days::new(index as u64);
                s.shown = s.selected;
            })
        }
    });
    calendar.on_step_month({
        let update = update.clone();
        move |by| {
            update(&|s| {
                let first = s.shown.with_day(1).unwrap();
                s.shown = if by < 0 {
                    first.checked_sub_months(chrono::Months::new(1)).unwrap()
                } else {
                    first.checked_add_months(chrono::Months::new(1)).unwrap()
                };
            })
        }
    });
    calendar.on_today({
        let update = update.clone();
        move || {
            update(&|s| {
                s.selected = s.today;
                s.shown = s.today;
            })
        }
    });
    tearoff.on_step_day({
        let update = update.clone();
        move |by| {
            update(&|s| {
                s.selected = if by < 0 { s.selected - Days::new(1) } else { s.selected + Days::new(1) };
                s.shown = s.selected;
            })
        }
    });

    let ticker = Rc::new(slint::Timer::default());
    let start_ticking = {
        let (ticker, calendar, tearoff) = (ticker.clone(), calendar.as_weak(), tearoff.as_weak());
        Rc::new(move || {
            if ticker.running() {
                ticker.stop();
                return;
            }
            let (calendar, tearoff) = (calendar.clone(), tearoff.clone());
            let mut count = 0u32;
            ticker.start(slint::TimerMode::Repeated, Duration::from_millis(50), move || {
                count += 1;
                let text: SharedString = format!("{count}").into();
                if let (Some(c), Some(t)) = (calendar.upgrade(), tearoff.upgrade()) {
                    c.set_tick(text.clone());
                    t.set_tick(text);
                }
            });
        })
    };
    if flag("--tick") {
        start_ticking();
    }

    // Cửa sổ layered cần HWND đã tạo: áp lại sau khi vòng lặp chạy.
    let late = slint::Timer::default();
    late.start(slint::TimerMode::SingleShot, Duration::from_millis(500), {
        let (look, calendar, tearoff) = (look.clone(), calendar.as_weak(), tearoff.as_weak());
        move || {
            if let (Some(c), Some(t)) = (calendar.upgrade(), tearoff.upgrade()) {
                apply(*look.borrow(), &c, &t);
                raise();
            }
        }
    });

    let controls = Controls::new()?;
    controls.set_status(describe(*look.borrow()));
    let change = {
        let (look, calendar, tearoff, controls) = (look.clone(), calendar.as_weak(), tearoff.as_weak(), controls.as_weak());
        Rc::new(move |edit: &dyn Fn(&mut Look)| {
            let (Some(c), Some(t), Some(panel)) = (calendar.upgrade(), tearoff.upgrade(), controls.upgrade()) else { return };
            let was_windows = look.borrow().windows;
            edit(&mut look.borrow_mut());
            let now = *look.borrow();
            if was_windows && !now.windows {
                layered_alpha(100);
            }
            apply(now, &c, &t);
            panel.set_status(describe(now));
        })
    };
    controls.on_mode({
        let change = change.clone();
        move |v| change(&|l| l.mode = v)
    });
    controls.on_font({
        let change = change.clone();
        move |v| change(&|l| l.font = v)
    });
    controls.on_fade({
        let change = change.clone();
        move |v| change(&|l| l.fade = v)
    });
    controls.on_method({
        let change = change.clone();
        move |v| change(&|l| l.windows = v)
    });
    let flags = Rc::new(std::cell::Cell::new((false, false))); // (bấm xuyên, gắn desktop)
    let layers = {
        let (flags, look, calendar, tearoff) = (flags.clone(), look.clone(), calendar.as_weak(), tearoff.as_weak());
        Rc::new(move |through: bool, desktop: bool| {
            let (Some(c), Some(t)) = (calendar.upgrade(), tearoff.upgrade()) else { return };
            let before = flags.replace((through, desktop));
            if before.0 != through {
                layer::click_through(c.window(), through);
                layer::click_through(t.window(), through);
            }
            if before.1 != desktop {
                TITLES.iter().for_each(|title| layer::attach_desktop(title, desktop));
            }
            // winit ghi đè GWL_EXSTYLE khi đổi cờ: đặt lại Độ đậm sau cùng.
            let look = *look.borrow();
            if look.windows && std::env::var_os("NO_REAPPLY").is_none() {
                layered_alpha(look.fade);
            }
        })
    };
    controls.on_through({
        let (flags, layers) = (flags.clone(), layers.clone());
        move || layers(!flags.get().0, flags.get().1)
    });
    controls.on_desktop({
        let (flags, layers) = (flags.clone(), layers.clone());
        move || layers(flags.get().0, !flags.get().1)
    });
    let probe = slint::Timer::default();
    let (want_through, want_desktop) = (flag("--through"), flag("--desktop"));
    let report = args.iter().position(|a| a == "--report").and_then(|i| args.get(i + 1)).cloned();
    probe.start(slint::TimerMode::SingleShot, Duration::from_millis(1200), move || {
        layers(want_through, want_desktop);
        // TOGGLE_OFF: bật rồi tắt Bấm xuyên, xem Độ đậm còn không.
        if std::env::var_os("TOGGLE_OFF").is_some() {
            layers(false, want_desktop);
        }
        if std::env::var_os("PROBE_TOP").is_some() {
            raise();
        }
        if let Some(path) = &report {
            let text: Vec<String> = TITLES.iter().map(|t| layer::describe(t)).collect();
            if let Err(e) = std::fs::write(path, text.join("\n")) {
                eprintln!("report: {e}");
            }
        }
    });

    controls.on_ticking(move || start_ticking());
    controls.on_fold({
        let tearoff = tearoff.as_weak();
        move || {
            if let Some(t) = tearoff.upgrade() {
                t.set_open(!t.get_open());
            }
        }
    });
    controls.window().on_close_requested(|| {
        let _ = slint::quit_event_loop();
        slint::CloseRequestResponse::HideWindow
    });
    controls.show()?;
    controls.window().set_position(slint::LogicalPosition::new(850.0, 10.0));

    slint::run_event_loop_until_quit()
}
