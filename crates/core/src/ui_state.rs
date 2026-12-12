//! Trạng thái gập, mở của các mục trên Tờ lịch, nhớ trong `ui-state.json`.
//! File hỏng hay thiếu thì mọi mục mở (mặc định cũ: chỉ gập khi người dùng đã gập).

use crate::storage::write_atomic;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Fengshui,
    BestDays,
    Age,
}

/// Tab của widget Nhắc nhở.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReminderTab {
    #[default]
    Personal,
    Traditional,
    Modern,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UiState {
    pub reminder_tab: ReminderTab,
    pub fengshui_open: bool,
    pub best_days_open: bool,
    pub age_open: bool,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            reminder_tab: ReminderTab::Personal,
            fengshui_open: true,
            best_days_open: true,
            age_open: true,
        }
    }
}

impl UiState {
    pub fn is_open(&self, section: Section) -> bool {
        match section {
            Section::Fengshui => self.fengshui_open,
            Section::BestDays => self.best_days_open,
            Section::Age => self.age_open,
        }
    }
}

#[derive(Debug)]
pub struct UiStore {
    path: PathBuf,
    state: UiState,
}

impl UiStore {
    pub fn load(path: PathBuf) -> Self {
        let state = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { path, state }
    }

    pub fn state(&self) -> UiState {
        self.state
    }

    /// Chọn tab của widget Nhắc nhở và ghi lại. Trả về `true` nếu có đổi.
    pub fn set_tab(&mut self, tab: ReminderTab) -> Result<bool, String> {
        if self.state.reminder_tab == tab {
            return Ok(false);
        }
        let next = UiState {
            reminder_tab: tab,
            ..self.state
        };
        let bytes = serde_json::to_vec(&next).map_err(|e| e.to_string())?;
        write_atomic(&self.path, &bytes)
            .map_err(|e| format!("Không ghi được ui-state.json: {e}"))?;
        self.state = next;
        Ok(true)
    }

    /// Gập hay mở một mục và ghi lại. Trả về `true` nếu có đổi.
    pub fn set(&mut self, section: Section, open: bool) -> Result<bool, String> {
        if self.state.is_open(section) == open {
            return Ok(false);
        }
        let mut next = self.state;
        match section {
            Section::Fengshui => next.fengshui_open = open,
            Section::BestDays => next.best_days_open = open,
            Section::Age => next.age_open = open,
        }
        let bytes = serde_json::to_vec(&next).map_err(|e| e.to_string())?;
        write_atomic(&self.path, &bytes)
            .map_err(|e| format!("Không ghi được ui-state.json: {e}"))?;
        self.state = next;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_starts_open() {
        let dir = tempfile::tempdir().unwrap();
        let store = UiStore::load(dir.path().join("ui-state.json"));
        assert_eq!(store.state(), UiState::default());
        assert!(store.state().is_open(Section::Age));
    }

    #[test]
    fn a_folded_section_is_remembered_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ui-state.json");
        let mut store = UiStore::load(path.clone());
        assert!(store.set(Section::Fengshui, false).unwrap());
        assert!(!store.set(Section::Fengshui, false).unwrap());
        let reopened = UiStore::load(path);
        assert!(!reopened.state().fengshui_open);
        assert!(reopened.state().best_days_open && reopened.state().age_open);
    }

    #[test]
    fn the_reminder_tab_is_remembered() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ui-state.json");
        let mut store = UiStore::load(path.clone());
        assert_eq!(store.state().reminder_tab, ReminderTab::Personal);
        assert!(store.set_tab(ReminderTab::Modern).unwrap());
        assert!(!store.set_tab(ReminderTab::Modern).unwrap());
        assert_eq!(
            UiStore::load(path).state().reminder_tab,
            ReminderTab::Modern
        );
    }

    #[test]
    fn a_broken_file_falls_back_to_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ui-state.json");
        std::fs::write(&path, "{ không phải json").unwrap();
        assert_eq!(UiStore::load(path).state(), UiState::default());
    }
}
