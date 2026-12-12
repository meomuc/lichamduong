//! Thông báo Windows (toast) cho nhắc nhở khi không dùng Cửa sổ báo.
//!
//! Dùng AUMID `vn.lunarwidget.desktop`. Windows chỉ hiện toast của app máy tính để bàn khi có lối tắt
//! Start Menu mang đúng `System.AppUserModel.ID` này (bộ cài NSIS tạo lối tắt, ticket 19). Chạy thẳng
//! từ `cargo run` hoặc `target\` thì chưa có lối tắt nên toast không hiện; Cửa sổ báo vẫn chạy bình thường.

use lunar_core::alarm_queue::AlarmItem;
use tauri_winrt_notification::Toast;

const APP_ID: &str = "vn.lunarwidget.desktop";

/// Nội dung toast: (tiêu đề, dòng thứ hai).
fn text_of(item: &AlarmItem) -> (String, String) {
    let when = if item.lead.is_empty() {
        format!("Đến giờ nhắc • {}", item.time)
    } else {
        format!("Sắp đến giờ • {} ({})", item.time, item.lead)
    };
    let lunar = format!("Âm lịch {}/{}", item.lunar_day, item.lunar_month);
    let second = if item.note.is_empty() {
        lunar
    } else {
        format!("{lunar} • {}", item.note)
    };
    (format!("{} — {when}", item.title), second)
}

pub fn show(item: &AlarmItem) {
    let (title, body) = text_of(item);
    if let Err(e) = Toast::new(APP_ID)
        .title(&title)
        .text1(&body)
        .sound(None)
        .show()
    {
        eprintln!("không gửi được thông báo Windows: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn item(lead: &str, note: &str) -> AlarmItem {
        AlarmItem {
            id: "a".into(),
            date: NaiveDate::from_ymd_opt(2026, 12, 12).unwrap(),
            offset: 0,
            lead: lead.into(),
            title: "Họp nhóm".into(),
            time: "10:00".into(),
            note: note.into(),
            lunar_day: 4,
            lunar_month: 11,
            lunar_leap: false,
        }
    }

    #[test]
    fn toast_text_says_when_and_the_lunar_date() {
        let (title, body) = text_of(&item("", ""));
        assert_eq!(title, "Họp nhóm — Đến giờ nhắc • 10:00");
        assert_eq!(body, "Âm lịch 4/11");
        let (title, body) = text_of(&item("còn 30 phút", "Mang laptop"));
        assert_eq!(title, "Họp nhóm — Sắp đến giờ • 10:00 (còn 30 phút)");
        assert_eq!(body, "Âm lịch 4/11 • Mang laptop");
    }
}
