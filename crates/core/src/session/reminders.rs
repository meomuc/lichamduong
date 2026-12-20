//! Nhắc nhở, biểu mẫu, ngày lễ và các mục phụ của Tờ lịch.

use super::*;

impl Session {
    /// Các mục dưới Tờ lịch, dựng từ dữ liệu đã có.
    pub fn extras(&self) -> Extras {
        let selected = self.selected();
        let today = self.today();
        let open = self.ui.state();
        let detail = match (self.details.get(&selected), self.details.error(&selected)) {
            (Some(detail), error) => DetailPart::Ready {
                view: Box::new(detail_view(detail)),
                error: error.map(str::to_string),
            },
            (None, Some(error)) => DetailPart::Offline {
                text: offline_text(&crate::lunar::day_info(selected)),
                error: error.to_string(),
            },
            (None, None) => DetailPart::Loading,
        };
        let month_key = (selected.year(), selected.month());
        let best = (!open.fengshui_open).then(|| BestPart {
            title: format!(
                "Ngày tốt nhất tháng {}/{}",
                selected.month(),
                selected.year()
            ),
            status: self.good.status(&[month_key]),
            rows: self
                .good
                .month(month_key)
                .iter()
                .map(|d| good_row(d, selected, today))
                .collect(),
        });
        let age = match self.age_key() {
            None => AgePart::Unset,
            Some(key) => match (self.ages.get(&key), self.ages.error(&key)) {
                (Some(age), _) => AgePart::Ready(Box::new(age_view(age, selected, today))),
                (None, Some(error)) => AgePart::Error(error.to_string()),
                (None, None) => AgePart::Loading,
            },
        };
        let refreshing = if open.fengshui_open {
            self.details.is_pending(&selected)
        } else {
            self.good.is_pending(&month_key)
        };
        Extras {
            open,
            detail,
            refreshing,
            best,
            age,
        }
    }

    fn occurrence(&self, id: &str, occurs: NaiveDate) -> Option<Occurrence> {
        let today = self.today();
        let list = agenda(self.reminders.items(), today);
        list.today
            .into_iter()
            .chain(list.upcoming)
            .find(|o| o.reminder.id == id && o.occurs == occurs)
    }

    fn reminders_changed(&mut self) -> Changes {
        Changes {
            reminders: true,
            calendar: true,
            tray: true,
            ..Changes::default()
        }
    }

    /// Bắt đầu sửa một lần xảy ra của nhắc nhở.
    pub fn start_edit(&mut self, id: &str, occurs: NaiveDate) -> Changes {
        let Some(item) = self.occurrence(id, occurs) else {
            return Changes::default();
        };
        self.form = draft_for(&item);
        self.form_error.clear();
        self.form_epoch += 1;
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Hủy sửa, hoặc xóa biểu mẫu đang gõ dở.
    pub fn cancel_edit(&mut self) -> Changes {
        self.form = Draft::default();
        self.form_error.clear();
        self.form_epoch += 1;
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Menu khay "Thêm nhắc nhở…": biểu mẫu trắng, hướng vào ngày đang chọn.
    pub fn new_reminder(&mut self) -> Result<Changes, String> {
        let mut changes = self.set_visible("reminder", true)?;
        self.form = Draft::default();
        self.form_error.clear();
        self.form_epoch += 1;
        changes.reminders = true;
        Ok(changes)
    }

    /// Lưu biểu mẫu: thêm mới cho ngày đang chọn, hoặc sửa nhắc nhở đang sửa. Lỗi hiện ngay dưới biểu mẫu.
    pub fn submit_form(&mut self, title: &str, time: &str, note: &str) -> Changes {
        self.form.title = title.to_string();
        self.form.time = time.to_string();
        self.form.note = note.to_string();
        if let Some(error) = validate(&self.form) {
            self.form_error = error.to_string();
            return Changes {
                reminders: true,
                ..Changes::default()
            };
        }
        let input = to_input(&self.form, self.selected());
        let now = self.env.now;
        let result = match &self.form.editing {
            Some(editing) => self.reminders.update(&editing.id, input, now),
            None => self.reminders.add(input, now),
        };
        match result {
            Ok(_) => {
                self.form = Draft::default();
                self.form_error.clear();
                self.form_epoch += 1;
                self.reminders_changed()
            }
            Err(error) => {
                self.form_error = error;
                Changes {
                    reminders: true,
                    ..Changes::default()
                }
            }
        }
    }

    /// Xóa cả chuỗi nhắc nhở (người dùng đã xác nhận).
    pub fn delete_reminder(&mut self, id: &str) -> Changes {
        match self.reminders.delete(id) {
            Ok(()) => {
                if self.form.editing.as_ref().is_some_and(|e| e.id == id) {
                    self.form = Draft::default();
                    self.form_epoch += 1;
                }
                self.form_error.clear();
                self.reminders_changed()
            }
            Err(error) => {
                self.form_error = error;
                Changes {
                    reminders: true,
                    ..Changes::default()
                }
            }
        }
    }

    /// Đánh dấu hoàn thành đúng một lần xảy ra.
    pub fn set_reminder_done(&mut self, id: &str, occurs: NaiveDate, done: bool) -> Changes {
        match self.reminders.set_done(id, occurs, done) {
            Ok(()) => {
                self.form_error.clear();
                self.reminders_changed()
            }
            Err(error) => {
                self.form_error = error;
                Changes {
                    reminders: true,
                    ..Changes::default()
                }
            }
        }
    }

    /// Đổi kiểu lặp ở biểu mẫu; mức báo trước không hợp với kiểu mới bị bỏ.
    pub fn set_form_repeat(&mut self, cycle: Cycle, calendar: CalendarKind) -> Changes {
        self.form.repeat = repeat_of(cycle, calendar);
        self.form.warnings = warnings_for(self.form.repeat, &self.form.warnings);
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Bật hoặc tắt một mức báo trước ở biểu mẫu.
    pub fn toggle_form_warning(&mut self, value: u32) -> Changes {
        let next = toggle_warning(&self.form.warnings, value);
        self.form.warnings = warnings_for(self.form.repeat, &next);
        Changes {
            reminders: true,
            ..Changes::default()
        }
    }

    /// Các tab hiện được: Cá nhân luôn có, hai nhóm ngày lễ theo công tắc "danh sách" ở Cài đặt.
    pub fn reminder_tabs(&self) -> Vec<(ReminderTab, &'static str)> {
        let shown = &self.config().general.observances;
        let mut tabs = vec![(ReminderTab::Personal, "Cá nhân")];
        if shown.traditional.list {
            tabs.push((ReminderTab::Traditional, "Truyền thống"));
        }
        if shown.modern.list {
            tabs.push((ReminderTab::Modern, "Kỷ niệm"));
        }
        tabs
    }

    /// Tab đang mở; tab đã nhớ mà vừa bị tắt trong Cài đặt thì về Cá nhân.
    pub fn active_tab(&self) -> ReminderTab {
        let wanted = self.ui.state().reminder_tab;
        if self.reminder_tabs().iter().any(|(tab, _)| *tab == wanted) {
            wanted
        } else {
            ReminderTab::Personal
        }
    }

    pub fn set_reminder_tab(&mut self, tab: ReminderTab) -> Result<Changes, String> {
        let changed = self.ui.set_tab(tab)?;
        Ok(Changes {
            reminders: changed,
            ..Changes::default()
        })
    }

    /// Ngày lễ sắp tới của nhóm, theo thứ tự thời gian. Tính lại khi sang ngày mới.
    pub fn observance_rows(&mut self, group: Group) -> Vec<ObservanceRow> {
        let today = self.today();
        if self.observance_cache.as_ref().map(|(day, _)| *day) != Some(today) {
            self.observance_cache = Some((today, upcoming_observances(today)));
        }
        let selected = self.selected();
        self.observance_cache
            .iter()
            .flat_map(|(_, list)| list.iter())
            .filter(|u| u.observance.group == group)
            .map(|u| ObservanceRow {
                iso: u.date.format("%Y-%m-%d").to_string(),
                short_date: u.date.format("%d/%m").to_string(),
                short: u.observance.short.to_string(),
                tip: format!("{}. {}", u.observance.name, u.observance.description),
                day_off: u.observance.day_off,
                sub: format!(
                    "{} · âm {}/{}",
                    crate::sheet::weekday_name(u.date),
                    u.lunar.day,
                    u.lunar.month
                ),
                when: if u.date == today {
                    "Hôm nay".to_string()
                } else {
                    due_label(today, u.date)
                },
                selected: u.date == selected,
            })
            .collect()
    }

    /// Widget Nhắc nhở: danh sách Hôm nay và Sắp tới, cùng trạng thái biểu mẫu.
    pub fn reminders_view(&self) -> RemindersView {
        let today = self.today();
        let list = agenda(self.reminders.items(), today);
        let row = |o: &Occurrence, upcoming: bool| {
            let r = &o.reminder;
            let (cycle, _) = repeat_parts(r.repeat);
            let short = CYCLES
                .iter()
                .find(|(c, _, _)| *c == cycle && cycle != Cycle::None)
                .map_or("", |(_, _, short)| *short);
            let when = if upcoming {
                format!(
                    "{}, {} · {}",
                    crate::sheet::weekday_name(o.occurs),
                    o.occurs.format("%d/%m/%Y"),
                    due_label(today, o.occurs)
                )
            } else {
                String::new()
            };
            ReminderRow {
                id: r.id.clone(),
                occurs: o.occurs.format("%Y-%m-%d").to_string(),
                time: r.time.clone(),
                title: r.title.clone(),
                repeat: if short.is_empty() {
                    String::new()
                } else {
                    short.to_string()
                },
                repeat_label: repeat_label(r.repeat).to_string(),
                lunar: matches!(
                    r.repeat,
                    crate::reminders::Repeat::LunarMonthly | crate::reminders::Repeat::LunarYearly
                ),
                warnings: warning_summary(&r.warnings).unwrap_or_default(),
                when,
                note: r.note.clone(),
                done: o.done,
            }
        };
        let selected = self.selected();
        let info = match &self.form.editing {
            Some(editing) => format!(
                "Đang sửa nhắc nhở ngày {}",
                editing.occurs.format("%d/%m/%Y")
            ),
            None => {
                let lunar = crate::lunar::solar_to_lunar(selected);
                format!(
                    "Thêm cho {}, {} · âm {}/{}{}",
                    crate::sheet::weekday_name(selected),
                    selected.format("%d/%m/%Y"),
                    lunar.day,
                    lunar.month,
                    if lunar.leap { " nhuận" } else { "" }
                )
            }
        };
        RemindersView {
            today: list.today.iter().map(|o| row(o, false)).collect(),
            upcoming: list.upcoming.iter().map(|o| row(o, true)).collect(),
            info,
            editing: self.form.editing.is_some(),
            form_error: self.form_error.clone(),
            store_error: self
                .reminders
                .health()
                .err()
                .or_else(|| self.reminders.notice().map(String::from)),
            tabs: self
                .reminder_tabs()
                .into_iter()
                .map(|(tab, label)| (tab, label.to_string()))
                .collect(),
            active_tab: self.active_tab(),
            cycle: CYCLES
                .iter()
                .position(|(c, _, _)| *c == repeat_parts(self.form.repeat).0)
                .unwrap_or(0),
            lunar: repeat_parts(self.form.repeat).1 == CalendarKind::Lunar,
            calendar_choice: has_calendar_choice(repeat_parts(self.form.repeat).0),
            warning_choices: warning_choices(&self.form.warnings, self.form.repeat)
                .into_iter()
                .map(|(value, label)| {
                    (
                        value,
                        label.to_string(),
                        self.form.warnings.contains(&value),
                    )
                })
                .collect(),
            epoch: self.form_epoch,
            title: self.form.title.clone(),
            time: self.form.time.clone(),
            note: self.form.note.clone(),
        }
    }

    /// Thư mục cache (Ngày tốt theo tháng).
    pub fn cache_dir(&self) -> PathBuf {
        self.env.data_dir.join("cache")
    }

    pub fn sheet(&self) -> SheetView {
        sheet_of(self.selected(), &self.config().general.observances)
    }
}

/// Một dòng nhắc nhở trong danh sách.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReminderRow {
    pub id: String,
    /// Ngày của lần xảy ra này, `YYYY-MM-DD`.
    pub occurs: String,
    pub time: String,
    pub title: String,
    /// "ngày", "tuần"...; rỗng nếu không lặp.
    pub repeat: String,
    pub repeat_label: String,
    pub lunar: bool,
    /// Rỗng nếu chỉ báo đúng giờ.
    pub warnings: String,
    /// Chỉ ở danh sách sắp tới: "Thứ Hai, 14/12/2026 · Còn 2 ngày".
    pub when: String,
    pub note: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemindersView {
    pub today: Vec<ReminderRow>,
    pub upcoming: Vec<ReminderRow>,
    pub info: String,
    pub editing: bool,
    pub form_error: String,
    /// `reminders.json` không đọc hoặc ghi được: phải báo, không để danh sách trống lặng lẽ.
    pub store_error: Option<String>,
    pub epoch: u64,
    pub title: String,
    pub time: String,
    pub note: String,
    pub tabs: Vec<(ReminderTab, String)>,
    pub active_tab: ReminderTab,
    /// Chỉ số trong `CYCLES`: Không lặp, Ngày, Tuần, Tháng, Năm.
    pub cycle: usize,
    pub lunar: bool,
    /// Tháng và năm mới chọn được dương hay âm.
    pub calendar_choice: bool,
    /// (phút, nhãn, đang chọn)
    pub warning_choices: Vec<(u32, String, bool)>,
}

/// Một ngày lễ ở tab Truyền thống hoặc Kỷ niệm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservanceRow {
    pub iso: String,
    /// "20/11"
    pub short_date: String,
    pub short: String,
    /// Tên đầy đủ và mô tả.
    pub tip: String,
    pub day_off: bool,
    /// "Thứ Sáu · âm 12/10"
    pub sub: String,
    pub when: String,
    pub selected: bool,
}

/// Mục Phong thủy (Chi tiết ngày).
#[derive(Debug, Clone, PartialEq)]
pub enum DetailPart {
    Loading,
    /// Có dữ liệu; `error` là lỗi của lần làm mới gần nhất (vẫn hiện dữ liệu cũ).
    Ready {
        view: Box<DetailView>,
        error: Option<String>,
    },
    /// Chưa có dữ liệu và tải lỗi: hiện phần tính được trên máy cùng lỗi.
    Offline {
        text: String,
        error: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct BestPart {
    pub title: String,
    pub status: Status,
    pub rows: Vec<GoodRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AgePart {
    /// Chưa nhập ngày sinh.
    Unset,
    Loading,
    Error(String),
    Ready(Box<AgeView>),
}

/// Ba mục dưới Tờ lịch.
#[derive(Debug, Clone, PartialEq)]
pub struct Extras {
    pub open: UiState,
    pub detail: DetailPart,
    /// Nút làm mới đang quay.
    pub refreshing: bool,
    /// Chỉ có khi Phong thủy gập.
    pub best: Option<BestPart>,
    pub age: AgePart,
}
