//! Dữ liệu hiển thị của Tờ lịch, viết sẵn bằng chuỗi tiếng Việt: giao diện chỉ việc chép.

use crate::config::Observances as Switches;
use crate::lunar::{day_info, han_can_chi, DayInfo};
use crate::observances::{Group, Observance};
use crate::state::{MAX_YEAR, MIN_YEAR};
use chrono::{Datelike, NaiveDate};

/// Số ngày lễ hiện tên ngay dưới số ngày; phần còn lại gộp thành "+N".
const SHOWN: usize = 2;

const WEEKDAYS: [&str; 7] = [
    "Thứ Hai",
    "Thứ Ba",
    "Thứ Tư",
    "Thứ Năm",
    "Thứ Sáu",
    "Thứ Bảy",
    "Chủ Nhật",
];

/// Tục ngữ, ca dao Việt Nam (thuộc phạm vi công cộng).
const QUOTES: [&str; 31] = [
    "Có công mài sắt, có ngày nên kim.",
    "Một cây làm chẳng nên non, ba cây chụm lại nên hòn núi cao.",
    "Ăn quả nhớ kẻ trồng cây.",
    "Uống nước nhớ nguồn.",
    "Đi một ngày đàng, học một sàng khôn.",
    "Thất bại là mẹ thành công.",
    "Lời nói chẳng mất tiền mua, lựa lời mà nói cho vừa lòng nhau.",
    "Lá lành đùm lá rách.",
    "Không thầy đố mày làm nên.",
    "Học thầy không tày học bạn.",
    "Kiến tha lâu cũng đầy tổ.",
    "Giấy rách phải giữ lấy lề.",
    "Đói cho sạch, rách cho thơm.",
    "Gần mực thì đen, gần đèn thì rạng.",
    "Thuận vợ thuận chồng, tát bể Đông cũng cạn.",
    "Chớ thấy sóng cả mà ngã tay chèo.",
    "Tốt gỗ hơn tốt nước sơn.",
    "Một điều nhịn là chín điều lành.",
    "Nhiễu điều phủ lấy giá gương, người trong một nước phải thương nhau cùng.",
    "Công cha như núi Thái Sơn, nghĩa mẹ như nước trong nguồn chảy ra.",
    "Bầu ơi thương lấy bí cùng, tuy rằng khác giống nhưng chung một giàn.",
    "Muốn biết phải hỏi, muốn giỏi phải học.",
    "Nước chảy đá mòn.",
    "Có chí thì nên.",
    "Việc hôm nay chớ để ngày mai.",
    "Ăn có nhai, nói có nghĩ.",
    "Một giọt máu đào hơn ao nước lã.",
    "Cái nết đánh chết cái đẹp.",
    "Chị ngã em nâng.",
    "Năng nhặt chặt bị.",
    "Tấc đất tấc vàng.",
];

/// Tên thứ trong tuần của một ngày.
pub fn weekday_name(date: NaiveDate) -> &'static str {
    WEEKDAYS[date.weekday().num_days_from_monday() as usize]
}

pub fn is_sunday(date: NaiveDate) -> bool {
    date.weekday().num_days_from_monday() == 6
}

/// Câu tục ngữ của ngày: đổi theo ngày trong năm, lệch theo năm.
pub fn quote_for(date: NaiveDate) -> &'static str {
    let index =
        (i64::from(date.ordinal0()) + i64::from(date.year())).rem_euclid(QUOTES.len() as i64);
    QUOTES[index as usize]
}

/// Một ngày lễ dưới số ngày.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservanceView {
    /// Tên ngắn hiện trên Tờ lịch.
    pub short: String,
    /// Tên đầy đủ và mô tả, hiện khi bấm.
    pub full: String,
    /// Ngày nghỉ: hiện chữ "Nghỉ lễ" chứ không chỉ dựa vào màu đỏ.
    pub day_off: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetView {
    /// Tiêu đề thanh đầu: "Tháng 12 · 2026".
    pub title: String,
    pub weekday: String,
    pub day: String,
    /// Chủ Nhật hay ngày lễ: số ngày màu đỏ.
    pub red: bool,
    pub observances: Vec<ObservanceView>,
    /// Số ngày lễ không hiện tên, gộp thành "+N".
    pub more: usize,
    pub more_names: String,
    pub lunar_line: String,
    pub can_chi_line: String,
    /// Can chi của ngày viết bằng chữ Hán, cho ấn trên tờ lịch.
    pub seal: String,
    pub quote: String,
    pub can_step_back: bool,
    pub can_step_forward: bool,
    /// Nhãn đọc to cho trình đọc màn hình.
    pub label: String,
}

fn is_listed(item: &Observance, switches: &Switches) -> bool {
    match item.group {
        Group::Traditional => switches.traditional.sheet,
        Group::Modern => switches.modern.sheet,
    }
}

pub fn sheet_view(info: &DayInfo, switches: &Switches) -> SheetView {
    let date = info.date;
    let lunar = info.lunar;
    let listed: Vec<&Observance> = info
        .observances
        .iter()
        .filter(|item| is_listed(item, switches))
        .collect();
    let weekday = weekday_name(date);
    let leap = if lunar.leap { " nhuận" } else { "" };
    SheetView {
        title: format!("Tháng {} · {}", date.month(), date.year()),
        weekday: weekday.to_string(),
        day: date.day().to_string(),
        red: is_sunday(date) || info.holiday.is_some(),
        observances: listed
            .iter()
            .take(SHOWN)
            .map(|item| ObservanceView {
                short: item.short.to_string(),
                full: format!("{}. {}", item.name, item.description),
                day_off: item.day_off,
            })
            .collect(),
        more: listed.len().saturating_sub(SHOWN),
        more_names: listed
            .iter()
            .skip(SHOWN)
            .map(|item| item.name)
            .collect::<Vec<_>>()
            .join(", "),
        lunar_line: format!("Ngày {} tháng {}{leap} âm lịch", lunar.day, lunar.month),
        can_chi_line: format!(
            "Ngày {} · Tháng {} · Năm {}",
            info.day_can_chi, info.month_can_chi, info.year_can_chi
        ),
        seal: han_can_chi(&info.day_can_chi),
        quote: quote_for(date).to_string(),
        can_step_back: date.year() > MIN_YEAR || (date.month(), date.day()) > (1, 1),
        can_step_forward: date.year() < MAX_YEAR || (date.month(), date.day()) < (12, 31),
        label: format!(
            "{weekday}, {}, âm lịch ngày {} tháng {}{leap}",
            date.format("%d/%m/%Y"),
            lunar.day,
            lunar.month
        ),
    }
}

/// Dữ liệu Tờ lịch của một ngày.
pub fn sheet_of(date: NaiveDate, switches: &Switches) -> SheetView {
    sheet_view(&day_info(date), switches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, Shown};

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn all_on() -> Switches {
        Config::default().general.observances
    }

    #[test]
    fn describes_a_plain_sunday() {
        let view = sheet_of(date(2026, 12, 13), &all_on());
        assert_eq!(view.title, "Tháng 12 · 2026");
        assert_eq!(view.weekday, "Chủ Nhật");
        assert_eq!(view.day, "13");
        assert!(view.red);
        assert_eq!(view.lunar_line, "Ngày 5 tháng 11 âm lịch");
        assert!(view.can_chi_line.starts_with("Ngày "));
        assert_eq!(view.seal, "辛酉");
        assert!(view
            .label
            .starts_with("Chủ Nhật, 13/12/2026, âm lịch ngày 5 tháng 11"));
    }

    #[test]
    fn a_weekday_without_a_holiday_is_not_red() {
        let view = sheet_of(date(2026, 12, 10), &all_on());
        assert_eq!(view.weekday, "Thứ Năm");
        assert!(!view.red);
    }

    #[test]
    fn a_day_off_says_so_in_words_and_is_red() {
        // Quốc khánh 2/9: ngày nghỉ.
        let view = sheet_of(date(2026, 9, 2), &all_on());
        assert!(view.red);
        let national = view
            .observances
            .iter()
            .find(|o| o.day_off)
            .expect("có ngày nghỉ");
        assert!(!national.short.is_empty());
        assert!(national.full.contains(". "));
    }

    #[test]
    fn only_two_names_show_and_the_rest_fold_into_a_count() {
        let info = day_info(date(2026, 9, 2));
        let total = info.observances.len();
        let view = sheet_view(&info, &all_on());
        assert_eq!(view.observances.len(), total.min(2));
        assert_eq!(view.more, total.saturating_sub(2));
        assert_eq!(view.more == 0, view.more_names.is_empty());
    }

    #[test]
    fn turning_a_group_off_hides_its_days_from_the_sheet() {
        let mut off = all_on();
        off.traditional = Shown {
            sheet: false,
            list: true,
            remind: false,
        };
        off.modern = Shown {
            sheet: false,
            list: true,
            remind: false,
        };
        let view = sheet_of(date(2026, 9, 2), &off);
        assert!(view.observances.is_empty());
        assert_eq!(view.more, 0);
    }

    #[test]
    fn the_leap_month_is_named() {
        // Tháng 6 nhuận năm 2025 (Ất Tỵ): 25/7/2025 là mùng 1 tháng 6 nhuận.
        let view = sheet_of(date(2025, 8, 5), &all_on());
        assert!(view.lunar_line.contains("nhuận"), "{}", view.lunar_line);
    }

    #[test]
    fn stepping_stops_at_the_ends_of_the_supported_range() {
        let first = sheet_of(date(1900, 1, 1), &all_on());
        assert!(!first.can_step_back && first.can_step_forward);
        let last = sheet_of(date(2199, 12, 31), &all_on());
        assert!(last.can_step_back && !last.can_step_forward);
    }

    #[test]
    fn the_quote_changes_with_the_day_and_never_runs_out() {
        // Giá trị tính tay: ngày 10/12/2026 là ngày thứ 344 (số 343 từ 0), (343 + 2026) % 31 = 13.
        assert_eq!(
            quote_for(date(2026, 12, 10)),
            "Gần mực thì đen, gần đèn thì rạng."
        );
        assert_ne!(quote_for(date(2026, 12, 10)), quote_for(date(2026, 12, 11)));
        for year in [1900, 2000, 2199] {
            assert!(!quote_for(date(year, 6, 15)).is_empty());
        }
    }
}
