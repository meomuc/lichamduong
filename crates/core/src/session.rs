//! Trạng thái của app native: một đối tượng giữ trên luồng giao diện, thay cho IPC của Tauri.
//!
//! Giờ hiện tại, thư mục dữ liệu và tỉ lệ màn hình do app truyền vào; lõi không đọc đồng hồ máy.
//! Mỗi thao tác trả về `Changes` (đã đổi gì) để app chỉ đổ lại phần bị ảnh hưởng.

use crate::config::{Config, ConfigStore, Look, Theme, SKINS};
use crate::sheet::{sheet_of, SheetView};
use crate::state::AppState;
use chrono::{NaiveDate, NaiveDateTime};
use std::path::PathBuf;

/// Những gì app cung cấp cho lõi.
#[derive(Debug, Clone)]
pub struct Env {
    pub now: NaiveDateTime,
    /// Thư mục chứa `settings.json`, `reminders.json`, cache.
    pub data_dir: PathBuf,
    /// Tỉ lệ màn hình đang dùng (1.0 = 100%).
    pub scale: f32,
}

/// Đã đổi gì sau một thao tác.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changes {
    /// Ngày đang chọn đổi: Tờ lịch phải vẽ lại.
    pub selection: bool,
    /// Qua nửa đêm: "hôm nay" đổi.
    pub today: bool,
}

impl Changes {
    pub fn any(self) -> bool {
        self.selection || self.today
    }
}

pub struct Session {
    env: Env,
    config: ConfigStore,
    state: AppState,
}

impl Session {
    pub fn open(env: Env) -> Self {
        let config = ConfigStore::load(env.data_dir.join("settings.json"), Config::default);
        let state = AppState::new(env.now.date());
        Self { env, config, state }
    }

    pub fn today(&self) -> NaiveDate {
        self.env.now.date()
    }

    pub fn selected(&self) -> NaiveDate {
        self.state.selected_date
    }

    pub fn scale(&self) -> f32 {
        self.env.scale
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.env.scale = scale;
    }

    /// Số lần chọn ngày; kết quả đến muộn mang số cũ thì bỏ.
    pub fn revision(&self) -> u64 {
        self.state.revision
    }

    pub fn config(&self) -> &Config {
        self.config.current()
    }

    /// Lỗi đọc `settings.json` (file hỏng), nếu có.
    pub fn config_error(&self) -> Option<&str> {
        self.config.error()
    }

    /// Vẻ đang hiển thị. Bản đầu chỉ có theme Đơn giản: theme khác được hiển thị như Đơn giản,
    /// dùng lựa chọn đã nhớ của Đơn giản; `appearance.skin` giữ nguyên trong file.
    pub fn look(&self) -> Look {
        let simple = SKINS[0];
        let appearance = &self.config().appearance;
        if appearance.skin == simple {
            return Look {
                theme: appearance.theme,
                accent: appearance.accent.clone(),
            };
        }
        appearance.looks.get(simple).cloned().unwrap_or(Look {
            theme: Theme::Light,
            accent: "#1e3a8a".into(),
        })
    }

    /// Chọn một ngày; ngoài khoảng hỗ trợ hay không đổi thì không có gì thay đổi.
    pub fn select(&mut self, date: NaiveDate) -> Changes {
        use chrono::Datelike;
        let supported = crate::state::MIN_YEAR..=crate::state::MAX_YEAR;
        if date == self.state.selected_date || !supported.contains(&date.year()) {
            return Changes::default();
        }
        self.state.select(date);
        Changes {
            selection: true,
            today: false,
        }
    }

    /// Lùi hay tiến `days` ngày từ ngày đang chọn.
    pub fn step_day(&mut self, days: i64) -> Changes {
        match self
            .selected()
            .checked_add_signed(chrono::Duration::days(days))
        {
            Some(date) => self.select(date),
            None => Changes::default(),
        }
    }

    /// Giờ trôi qua. Qua nửa đêm mà đang xem "hôm nay" thì chuyển sang ngày mới.
    pub fn tick(&mut self, now: NaiveDateTime) -> Changes {
        let previous = self.today();
        self.env.now = now;
        if now.date() == previous {
            return Changes::default();
        }
        let followed = self.selected() == previous;
        let mut changes = Changes {
            selection: false,
            today: true,
        };
        if followed {
            changes.selection = self.select(now.date()).selection;
        }
        changes
    }

    pub fn sheet(&self) -> SheetView {
        sheet_of(self.selected(), &self.config().general.observances)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i32, m: u32, d: u32, h: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(h, 0, 0)
            .unwrap()
    }

    fn open(dir: &tempfile::TempDir) -> Session {
        Session::open(Env {
            now: at(2026, 12, 12, 9),
            data_dir: dir.path().to_path_buf(),
            scale: 1.0,
        })
    }

    #[test]
    fn opens_on_today_and_shows_its_sheet() {
        let dir = tempfile::tempdir().unwrap();
        let session = open(&dir);
        assert_eq!(session.selected(), session.today());
        let sheet = session.sheet();
        assert_eq!(sheet.day, "12");
        assert_eq!(sheet.weekday, "Thứ Bảy");
    }

    #[test]
    fn stepping_a_day_reports_the_change_and_new_data() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        let revision = session.revision();
        let changes = session.step_day(1);
        assert_eq!(
            changes,
            Changes {
                selection: true,
                today: false
            }
        );
        assert_eq!(session.sheet().day, "13");
        assert!(session.revision() > revision);
        assert!(session.step_day(-1).selection);
        assert_eq!(session.sheet().day, "12");
    }

    #[test]
    fn choosing_the_same_or_an_unsupported_day_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.select(session.selected()).any());
        let too_late = NaiveDate::from_ymd_opt(2200, 1, 1).unwrap();
        assert!(!session.select(too_late).any());
        assert_eq!(session.selected(), session.today());
        assert_eq!(session.revision(), 0);
    }

    #[test]
    fn the_first_day_cannot_be_stepped_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.select(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap());
        assert!(!session.sheet().can_step_back);
        assert!(!session.step_day(-1).any());
    }

    #[test]
    fn midnight_moves_a_sheet_that_was_on_today() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        assert!(!session.tick(at(2026, 12, 12, 23)).any());
        let changes = session.tick(at(2026, 12, 13, 0));
        assert_eq!(
            changes,
            Changes {
                selection: true,
                today: true
            }
        );
        assert_eq!(session.sheet().day, "13");
    }

    #[test]
    fn midnight_leaves_a_sheet_that_was_on_another_day() {
        let dir = tempfile::tempdir().unwrap();
        let mut session = open(&dir);
        session.step_day(5);
        let changes = session.tick(at(2026, 12, 13, 0));
        assert_eq!(
            changes,
            Changes {
                selection: false,
                today: true
            }
        );
        assert_eq!(session.sheet().day, "17");
    }

    #[test]
    fn a_theme_that_is_not_built_yet_shows_as_simple_and_keeps_the_saved_choice() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"zen","looks":{"modern":{"theme":"dark","accent":"#166534"}}}}"##,
        )
        .unwrap();
        let session = open(&dir);
        let look = session.look();
        assert_eq!((look.theme, look.accent.as_str()), (Theme::Dark, "#166534"));
        assert_eq!(session.config().appearance.skin, "zen");
    }

    #[test]
    fn a_missing_settings_file_is_created_with_the_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let session = open(&dir);
        assert!(dir.path().join("settings.json").exists());
        assert_eq!(session.look().theme, Theme::Light);
        assert!(session.config_error().is_none());
    }
}
