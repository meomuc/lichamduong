//! Hai file dữ liệu của bản 1.3.0 phải đọc ra đúng, và ghi lại không đổi ý nghĩa.

use lunar_core::config::{Config, ConfigStore};
use lunar_core::reminders::{ReminderStore, Repeat};

fn copy_into(dir: &tempfile::TempDir, name: &str, text: &str) -> std::path::PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn settings_saved_by_1_3_0_load_with_their_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy_into(
        &dir,
        "settings.json",
        include_str!("fixtures/settings-1.3.0.json"),
    );
    let store = ConfigStore::load(path, Config::default);
    let config = store.current();
    assert_eq!(store.error(), None);
    assert_eq!(config.general.birth_date.as_deref(), Some("1990-01-02"));
    assert_eq!(config.appearance.skin, "zen");
    assert_eq!(config.appearance.accent, "#4a5d4e");
    assert!(config.widgets.calendar.visible);
    assert_eq!(config.widgets.calendar.x, 1598);
    assert_eq!(config.widgets.calendar.opacity, 90);
}

#[test]
fn reminders_saved_by_1_3_0_load_with_their_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = copy_into(
        &dir,
        "reminders.json",
        include_str!("fixtures/reminders-1.3.0.json"),
    );
    let store = ReminderStore::load(path);
    let items = store.items();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].title, "Giỗ");
    assert_eq!(items[0].repeat, Repeat::LunarYearly);
    assert_eq!(items[0].warnings, [0]);
    assert_eq!(items[1].repeat, Repeat::SolarYearly);
    assert_eq!(items[1].note, "ghi chú");
    assert_eq!(items[1].done_dates.len(), 1);
}
