//! Công việc: danh sách cho widget và cửa sổ quản lý. Việc lưu ở `tasks.json`.

use super::*;
use crate::tasks::{Task, TaskInput, TaskRepeat};
use std::collections::BTreeMap;

/// Mã báo chuông của việc có tiền tố này, để không lẫn với nhắc nhở và ngày lễ.
pub(super) const TASK_ALARM_PREFIX: &str = "cong-viec:";
/// Bộ lọc "Sắp tới" nhìn trước bấy nhiêu ngày.
const UPCOMING_DAYS: u64 = 60;
/// Giờ đặt cho việc không có giờ, để sắp xếp đẩy xuống cuối ngày.
const NO_TIME: &str = "99:99";

/// Bộ lọc đang chọn trong cửa sổ quản lý.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TaskFilter {
    #[default]
    Today,
    Upcoming,
    Overdue,
    All,
    Reminded,
    Repeating,
    List(String),
    Tag(String),
}

/// Một dòng việc, chữ đã dựng sẵn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRow {
    pub id: String,
    pub title: String,
    /// Ngày, giờ, lặp lại, tiến độ việc con; ngăn bằng " · ".
    pub meta: String,
    /// Đã xong vào ngày đang xem.
    pub done: bool,
    /// Quá hạn và chưa xong.
    pub overdue: bool,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSection {
    pub title: String,
    pub rows: Vec<TaskRow>,
}

/// Một danh sách hay thẻ kèm số việc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counted {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtaskRow {
    pub id: String,
    pub title: String,
    pub done: bool,
}

/// Chi tiết một việc để sửa, dạng chữ thô để đổ vào ô nhập.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDetail {
    pub id: String,
    pub title: String,
    pub note: String,
    pub list: String,
    /// Thẻ dạng `#a #b`.
    pub tags: String,
    /// `YYYY-MM-DD`, rỗng là không có ngày.
    pub due: String,
    /// `HH:MM`, rỗng là không có giờ.
    pub time: String,
    pub repeat: TaskRepeat,
    pub warnings: Vec<u32>,
    pub subtasks: Vec<SubtaskRow>,
    pub done: bool,
    pub done_today: bool,
}

/// Toàn bộ cửa sổ quản lý.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerView {
    pub filter: TaskFilter,
    pub lists: Vec<Counted>,
    pub tags: Vec<Counted>,
    pub rows: Vec<TaskRow>,
    pub detail: Option<TaskDetail>,
    /// `tasks.json` không đọc hay ghi được: danh sách chỉ xem, không sửa.
    pub error: Option<String>,
}

fn tasks_changed() -> Changes {
    Changes {
        tasks: true,
        ..Changes::default()
    }
}

fn is_overdue(task: &Task, today: NaiveDate) -> bool {
    task.repeat == TaskRepeat::None && !task.done && task.due.is_some_and(|due| due < today)
}

fn in_filter(task: &Task, filter: &TaskFilter, today: NaiveDate) -> bool {
    match filter {
        TaskFilter::Today => task.occurs_on(today),
        TaskFilter::Upcoming => {
            let ahead = (1..=UPCOMING_DAYS).any(|days| {
                today
                    .checked_add_days(Days::new(days))
                    .is_some_and(|day| task.occurs_on(day))
            });
            ahead && (task.repeat != TaskRepeat::None || !task.done)
        }
        TaskFilter::Overdue => is_overdue(task, today),
        TaskFilter::All => true,
        TaskFilter::Reminded => !task.warnings.is_empty(),
        TaskFilter::Repeating => task.repeat != TaskRepeat::None,
        TaskFilter::List(name) => task.list == *name,
        TaskFilter::Tag(tag) => task.tags.contains(tag),
    }
}

fn order_key(task: &Task) -> (NaiveDate, String, String) {
    (
        task.due.unwrap_or(NaiveDate::MAX),
        task.time.clone().unwrap_or_else(|| NO_TIME.into()),
        task.title.to_lowercase(),
    )
}

fn sorted(mut tasks: Vec<&Task>) -> Vec<&Task> {
    tasks.sort_by_cached_key(|task| order_key(task));
    tasks
}

fn day_label(due: NaiveDate, today: NaiveDate) -> String {
    if due == today {
        "Hôm nay".into()
    } else if today.succ_opt() == Some(due) {
        "Ngày mai".into()
    } else if today.pred_opt() == Some(due) {
        "Hôm qua".into()
    } else {
        due.format("%d/%m").to_string()
    }
}

fn repeat_label(repeat: TaskRepeat) -> Option<&'static str> {
    match repeat {
        TaskRepeat::None => None,
        TaskRepeat::Daily => Some("Lặp hằng ngày"),
        TaskRepeat::Weekly => Some("Lặp hằng tuần"),
        TaskRepeat::Monthly => Some("Lặp hằng tháng"),
    }
}

fn meta(task: &Task, today: NaiveDate) -> String {
    let mut parts = Vec::new();
    if let Some(due) = task.due {
        parts.push(day_label(due, today));
    }
    if let Some(time) = &task.time {
        parts.push(time.clone());
    }
    parts.extend(repeat_label(task.repeat).map(str::to_string));
    if !task.subtasks.is_empty() {
        let done = task.subtasks.iter().filter(|s| s.done).count();
        parts.push(format!("{done}/{} việc con", task.subtasks.len()));
    }
    parts.join(" · ")
}

fn row(task: &Task, today: NaiveDate, selected: bool) -> TaskRow {
    TaskRow {
        id: task.id.clone(),
        title: task.title.clone(),
        meta: meta(task, today),
        done: task.done_on(today),
        overdue: is_overdue(task, today),
        selected,
    }
}

fn detail(task: &Task, today: NaiveDate) -> TaskDetail {
    TaskDetail {
        id: task.id.clone(),
        title: task.title.clone(),
        note: task.note.clone(),
        list: task.list.clone(),
        tags: task
            .tags
            .iter()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>()
            .join(" "),
        due: task
            .due
            .map(|due| due.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        time: task.time.clone().unwrap_or_default(),
        repeat: task.repeat,
        warnings: task.warnings.clone(),
        subtasks: task
            .subtasks
            .iter()
            .map(|s| SubtaskRow {
                id: s.id.clone(),
                title: s.title.clone(),
                done: s.done,
            })
            .collect(),
        done: task.done,
        done_today: task.done_on(today),
    }
}

fn counted(names: impl Iterator<Item = String>) -> Vec<Counted> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for name in names {
        *counts.entry(name).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(name, count)| Counted { name, count })
        .collect()
}

impl Session {
    /// `tasks.json` không đọc hay ghi được: lý do, nếu có.
    pub fn task_error(&self) -> Option<&str> {
        self.tasks.blocked()
    }

    pub fn task_filter(&self) -> &TaskFilter {
        &self.task_filter
    }

    pub fn set_task_filter(&mut self, filter: TaskFilter) -> Changes {
        if self.task_filter == filter {
            return Changes::default();
        }
        self.task_filter = filter;
        tasks_changed()
    }

    /// Chọn một việc để sửa; `None` hoặc mã lạ thì bỏ chọn.
    pub fn select_task(&mut self, id: Option<&str>) -> Changes {
        let next = id
            .filter(|id| self.tasks.items().iter().any(|task| task.id == *id))
            .map(str::to_string);
        if next == self.task_selected {
            return Changes::default();
        }
        self.task_selected = next;
        tasks_changed()
    }

    /// Việc của widget: quá hạn (nếu có) rồi việc hôm nay.
    pub fn widget_sections(&self) -> Vec<TaskSection> {
        let today = self.today();
        let items = self.tasks.items();
        let mut sections = Vec::new();
        let overdue: Vec<&Task> = items.iter().filter(|t| is_overdue(t, today)).collect();
        if !overdue.is_empty() {
            sections.push(TaskSection {
                title: "Quá hạn".into(),
                rows: sorted(overdue)
                    .into_iter()
                    .map(|t| row(t, today, false))
                    .collect(),
            });
        }
        let todays: Vec<&Task> = items.iter().filter(|t| t.occurs_on(today)).collect();
        sections.push(TaskSection {
            title: "Hôm nay".into(),
            rows: sorted(todays)
                .into_iter()
                .map(|t| row(t, today, false))
                .collect(),
        });
        sections
    }

    pub fn manager_view(&self) -> ManagerView {
        let today = self.today();
        let items = self.tasks.items();
        let selected = self.task_selected.as_deref();
        let rows = sorted(
            items
                .iter()
                .filter(|t| in_filter(t, &self.task_filter, today))
                .collect(),
        )
        .into_iter()
        .map(|t| row(t, today, selected == Some(t.id.as_str())))
        .collect();
        ManagerView {
            filter: self.task_filter.clone(),
            lists: counted(items.iter().map(|t| t.list.clone())),
            tags: counted(items.iter().flat_map(|t| t.tags.iter().cloned())),
            rows,
            detail: selected
                .and_then(|id| items.iter().find(|t| t.id == id))
                .map(|t| detail(t, today)),
            error: self.tasks.blocked().map(str::to_string),
        }
    }

    pub fn add_task(&mut self, input: TaskInput) -> Result<Changes, String> {
        let task = self.tasks.add(input, self.env.now)?;
        self.task_selected = Some(task.id);
        Ok(tasks_changed())
    }

    pub fn update_task(&mut self, id: &str, input: TaskInput) -> Result<Changes, String> {
        self.tasks.update(id, input, self.env.now)?;
        Ok(tasks_changed())
    }

    pub fn delete_task(&mut self, id: &str) -> Result<Changes, String> {
        self.tasks.delete(id)?;
        if self.task_selected.as_deref() == Some(id) {
            self.task_selected = None;
        }
        Ok(tasks_changed())
    }

    /// Đánh dấu xong hôm nay. Việc lặp lại chỉ đổi lần hôm nay.
    pub fn set_task_done(&mut self, id: &str, done: bool) -> Result<Changes, String> {
        let today = self.today();
        self.tasks.set_done(id, today, done, self.env.now)?;
        Ok(tasks_changed())
    }

    pub fn set_subtask_done(
        &mut self,
        id: &str,
        subtask: &str,
        done: bool,
    ) -> Result<Changes, String> {
        self.tasks.set_subtask(id, subtask, done, self.env.now)?;
        Ok(tasks_changed())
    }

    /// Việc đến giờ báo, theo mức nhắc. Mã có tiền tố `TASK_ALARM_PREFIX`.
    pub(super) fn task_alarms(&self, now: NaiveDateTime) -> Vec<AlarmItem> {
        let mut items = Vec::new();
        for task in self.tasks.items() {
            let clock = task.alarm_time().format("%H:%M").to_string();
            for (date, offset) in task.alarms_due(now) {
                let info = day_info(date);
                items.push(AlarmItem {
                    id: format!("{TASK_ALARM_PREFIX}{}", task.id),
                    date,
                    offset,
                    lead: lead(date, &clock, now),
                    title: task.title.clone(),
                    time: clock.clone(),
                    note: task.note.clone(),
                    lunar_day: info.lunar.day,
                    lunar_month: info.lunar.month,
                    lunar_leap: info.lunar.leap,
                });
            }
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::{TaskInput, TaskRepeat, DEFAULT_LIST};

    fn open() -> (tempfile::TempDir, Session) {
        let dir = tempfile::tempdir().unwrap();
        let session = Session::open(Env {
            now: NaiveDate::from_ymd_opt(2026, 12, 12)
                .unwrap()
                .and_hms_opt(9, 0, 0)
                .unwrap(),
            data_dir: dir.path().to_path_buf(),
            scale: 1.0,
        });
        (dir, session)
    }

    fn input(title: &str) -> TaskInput {
        TaskInput {
            title: title.into(),
            list: DEFAULT_LIST.into(),
            ..TaskInput::default()
        }
    }

    fn on(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn a_task_added_from_the_manager_is_selected_and_shows_today() {
        let (_dir, mut session) = open();
        let mut today = input("Gọi mẹ");
        today.due = "2026-12-12".into();
        today.time = "18:30".into();
        let changes = session.add_task(today).unwrap();
        assert!(changes.tasks);
        let view = session.manager_view();
        assert!(view
            .rows
            .iter()
            .any(|row| row.title == "Gọi mẹ" && row.selected));
        assert_eq!(view.detail.as_ref().map(|d| d.time.as_str()), Some("18:30"));
        let sections = session.widget_sections();
        let last = sections.last().unwrap();
        assert_eq!(last.title, "Hôm nay");
        assert_eq!(last.rows.len(), 1);
    }

    #[test]
    fn an_overdue_task_leaves_the_overdue_section_once_done() {
        let (_dir, mut session) = open();
        let mut late = input("Nộp thuế");
        late.due = "2026-12-10".into();
        session.add_task(late).unwrap();
        let id = session.manager_view().detail.unwrap().id;
        assert_eq!(session.widget_sections()[0].title, "Quá hạn");
        session.set_task_done(&id, true).unwrap();
        assert!(session
            .widget_sections()
            .iter()
            .all(|s| s.title != "Quá hạn"));
    }

    #[test]
    fn finishing_a_repeat_today_checks_only_today() {
        let (_dir, mut session) = open();
        let mut daily = input("Uống thuốc");
        daily.due = "2026-12-01".into();
        daily.repeat = TaskRepeat::Daily;
        session.add_task(daily).unwrap();
        let id = session.manager_view().detail.unwrap().id;
        session.set_task_done(&id, true).unwrap();
        let today = &session.widget_sections()[0].rows[0];
        assert!(today.done);
        assert!(session.task_error().is_none());
    }

    #[test]
    fn choosing_the_same_filter_or_no_selection_changes_nothing() {
        let (_dir, mut session) = open();
        assert_eq!(
            session.set_task_filter(TaskFilter::Today),
            Changes::default()
        );
        assert_eq!(session.select_task(None), Changes::default());
        assert!(session.set_task_filter(TaskFilter::Overdue).tasks);
    }

    #[test]
    fn a_task_reminder_is_handed_over_once_when_alarms_are_not_blocking() {
        let (_dir, mut session) = open();
        session
            .update_config(serde_json::json!({ "general": { "blockingAlarm": false } }))
            .unwrap();
        let mut timed = input("Đi chợ");
        timed.due = "2026-12-12".into();
        timed.time = "18:30".into();
        timed.warnings = vec![30];
        session.add_task(timed).unwrap();
        let at = |hour, minute| on(12).and_hms_opt(hour, minute, 0).unwrap();
        let first = session.check_alarms(at(18, 0));
        let ours: Vec<_> = first
            .toasts
            .iter()
            .filter(|item| item.id.starts_with("cong-viec:"))
            .collect();
        assert_eq!(ours.len(), 1);
        assert_eq!(ours[0].offset, 30);
        let again = session.check_alarms(at(18, 5));
        assert!(again
            .toasts
            .iter()
            .all(|item| !item.id.starts_with("cong-viec:")));
    }

    #[test]
    fn a_day_label_names_today_and_its_neighbours() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        assert_eq!(day_label(today, today), "Hôm nay");
        assert_eq!(day_label(today.succ_opt().unwrap(), today), "Ngày mai");
        assert_eq!(day_label(today.pred_opt().unwrap(), today), "Hôm qua");
        assert_eq!(
            day_label(NaiveDate::from_ymd_opt(2026, 12, 25).unwrap(), today),
            "25/12"
        );
    }
}
