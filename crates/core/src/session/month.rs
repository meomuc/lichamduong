//! Lịch tổng quan và việc tải dữ liệu.

use super::*;

impl Session {
    /// Dữ liệu Lịch tổng quan; lịch lật theo ngày vừa được chọn.
    pub fn calendar(&mut self) -> CalendarView {
        self.view.follow(self.state.revision, self.selected());
        calendar::build(
            self.view.mode,
            self.view.anchor,
            &Context {
                selected: self.selected(),
                today: self.today(),
                reminders: self.reminders.items(),
                good: &self.good,
            },
        )
    }

    pub fn set_mode(&mut self, mode: Mode) -> Changes {
        self.view.follow(self.state.revision, self.selected());
        if self.view.mode == mode {
            return Changes::default();
        }
        self.view.mode = mode;
        Changes {
            calendar: true,
            ..Changes::default()
        }
    }

    /// Lùi hay tiến một Tuần, Tháng hoặc Năm.
    pub fn shift_view(&mut self, step: i32) -> Changes {
        self.view.follow(self.state.revision, self.selected());
        let next = calendar::shift_view(self.view.mode, self.view.anchor, step);
        if next == self.view.anchor {
            return Changes::default();
        }
        self.view.go_to(next);
        Changes {
            calendar: true,
            ..Changes::default()
        }
    }

    /// Nút "Hôm nay": lật tới hôm nay và chọn nó.
    pub fn view_today(&mut self) -> Changes {
        let mut changes = self.select(self.today());
        self.view.follow(self.state.revision, self.selected());
        self.view.go_to(self.today());
        changes.calendar = true;
        changes
    }

    /// Bấm một tháng ở chế độ Năm: sang chế độ Tháng của tháng đó.
    pub fn open_month(&mut self, date: NaiveDate) -> Changes {
        self.view.follow(self.state.revision, self.selected());
        self.view.mode = Mode::Month;
        self.view.go_to(date);
        Changes {
            calendar: true,
            ..Changes::default()
        }
    }

    /// Những tháng cần Ngày tốt: các tháng Lịch tổng quan đang hiện, và tháng của ngày đang chọn
    /// khi Tờ lịch gập mục Phong thủy (lúc đó nó hiện Ngày tốt nhất).
    fn good_months(&mut self) -> Vec<MonthKey> {
        self.view.follow(self.state.revision, self.selected());
        let mut months = Vec::new();
        if self.is_visible("calendar") {
            months.extend(calendar::months_needed(
                self.view.mode,
                self.view.anchor,
                self.selected(),
            ));
        }
        if self.is_visible("tearoff") && !self.ui.state().fengshui_open {
            months.push((self.selected().year(), self.selected().month()));
        }
        months.sort_unstable();
        months.dedup();
        months
    }

    /// Khóa Xem ngày theo tuổi: ngày sinh đã nhập và tháng của ngày đang chọn.
    pub(super) fn age_key(&self) -> Option<AgeKey> {
        let birth = crate::config::birth_date(self.config().general.birth_date.as_deref()?)?;
        let selected = self.selected();
        Some((birth, (selected.year(), selected.month())))
    }

    /// Mọi việc tải còn thiếu cho những gì đang hiện. App chạy rồi gọi `deliver`.
    pub fn jobs(&mut self) -> Vec<Job> {
        let months = self.good_months();
        let mut jobs: Vec<Job> = self
            .good
            .request(&months, false)
            .into_iter()
            .map(Job::Good)
            .collect();
        if self.is_visible("tearoff") {
            let ui = self.ui.state();
            if ui.fengshui_open {
                let day = self.selected();
                jobs.extend(
                    self.details
                        .request(&[day], false)
                        .into_iter()
                        .map(Job::Detail),
                );
            }
            if ui.age_open {
                if let Some(key) = self.age_key() {
                    jobs.extend(self.ages.request(&[key], false).into_iter().map(Job::Age));
                }
            }
        }
        jobs
    }

    /// Nút thử lại Ngày tốt của Lịch tổng quan.
    pub fn retry_good(&mut self) -> Vec<Job> {
        let months = self.good_months();
        self.good
            .retry(&months)
            .into_iter()
            .map(Job::Good)
            .collect()
    }

    /// Nút thử lại ở mục Ngày tốt nhất.
    pub fn retry_best(&mut self) -> Vec<Job> {
        let selected = self.selected();
        let key = (selected.year(), selected.month());
        self.good.retry(&[key]).into_iter().map(Job::Good).collect()
    }

    /// Nút thử lại ở mục Xem ngày theo tuổi.
    pub fn retry_age(&mut self) -> Vec<Job> {
        let Some(key) = self.age_key() else {
            return Vec::new();
        };
        self.ages.retry(&[key]).into_iter().map(Job::Age).collect()
    }

    /// Nút làm mới: tải lại phần đang hiển thị (Chi tiết ngày, hoặc Ngày tốt nhất khi Phong thủy gập).
    pub fn refresh(&mut self) -> Vec<Job> {
        let selected = self.selected();
        if self.ui.state().fengshui_open {
            self.details
                .request(&[selected], true)
                .into_iter()
                .map(Job::Detail)
                .collect()
        } else {
            let key = (selected.year(), selected.month());
            self.good
                .request(&[key], true)
                .into_iter()
                .map(Job::Good)
                .collect()
        }
    }

    /// Kết quả một việc tải. Kết quả mang phiếu cũ bị bỏ, giao diện không phải vẽ lại.
    pub fn deliver(&mut self, done: Done) -> Changes {
        let accepted = match done {
            Done::Good(request, result) => self.good.deliver(&request, result),
            Done::Detail(request, result) => self.details.deliver(&request, result.map(|d| *d)),
            Done::Age(request, result) => self.ages.deliver(&request, result),
        };
        Changes {
            calendar: accepted,
            sheet: accepted,
            ..Changes::default()
        }
    }

    /// Gập hay mở một mục của Tờ lịch và nhớ vào `ui-state.json`.
    pub fn set_open(&mut self, section: Section, open: bool) -> Result<Changes, String> {
        let changed = self.ui.set(section, open)?;
        Ok(Changes {
            sheet: changed,
            ..Changes::default()
        })
    }

    pub fn ui_state(&self) -> UiState {
        self.ui.state()
    }
}
