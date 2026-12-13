//! Widget Lịch Âm Dương, giao diện native.

// Bản phát hành không mở kèm cửa sổ console; bản dev giữ console để đọc `eprintln!`.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod face;
mod fonts;
mod notify;
mod skins;
mod theme;
mod win;

use chrono::Local;
use lunar_core::session::{Env, Session};
use std::{path::PathBuf, time::Duration};

slint::include_modules!();

/// Thư mục dữ liệu: cùng chỗ với bản 1.3.0 (`identifier` cũ) để nâng cấp giữ nguyên dữ liệu.
/// `LUNAR_NATIVE_DATA` cho bản đang phát triển và kiểm thử chạy với dữ liệu riêng.
fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("LUNAR_NATIVE_DATA") {
        return PathBuf::from(dir);
    }
    let base = std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    base.join("vn.lunarwidget.desktop")
}

fn main() -> Result<(), slint::PlatformError> {
    // Mở lần hai chỉ nhắn bản đang chạy hiện lại widget rồi thoát.
    let args: Vec<String> = std::env::args().collect();
    let action = args
        .iter()
        .position(|a| a == "--do")
        .and_then(|i| args.get(i + 1))
        .map(String::as_str);
    let dir = data_dir();
    let win::Claim::First(_instance) = win::claim_single_instance(&dir, action) else {
        return Ok(());
    };
    win::select_backend()?;
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("không tạo được thư mục dữ liệu: {e}");
    }
    let session = Session::open(Env {
        now: Local::now().naive_local(),
        data_dir: dir.clone(),
        scale: 1.0,
    });
    let app = app::App::new(session)?;
    win::listen(
        &dir,
        {
            let app = app.clone();
            move || app.show_all()
        },
        {
            let app = app.clone();
            move |id| app.choose(id)
        },
    );

    // Lịch đã đến hạn lúc app tắt thì báo ngay khi mở lại.
    app.check_alarms();

    // Qua nửa đêm thì Tờ lịch đang xem "hôm nay" tự sang ngày mới.
    let clock = slint::Timer::default();
    clock.start(slint::TimerMode::Repeated, Duration::from_secs(30), {
        let app = app.clone();
        move || app.tick()
    });

    slint::run_event_loop_until_quit()
}
