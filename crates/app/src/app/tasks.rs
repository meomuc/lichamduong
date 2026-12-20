//! Công việc: widget danh sách việc hôm nay và cửa sổ quản lý. Lõi giữ dữ liệu; ở đây chỉ đổi sang giao diện.

use super::{push_theme, App, Shell};
use crate::{
    CountedData, SubtaskData, TaskDetailData, TaskRowData, TaskSectionData, TaskWidgetWindow,
    TasksWindow, Theme,
};
use chrono::NaiveDate;
use lunar_core::config::Layer;
use lunar_core::session::{Counted, ManagerView, TaskDetail, TaskFilter, TaskRow, TaskSection};
use lunar_core::tasks::{TaskInput, TaskRepeat, DEFAULT_LIST, REMIND_MINUTES};
use slint::{ComponentHandle, ModelRc, PlatformError, VecModel};
use std::rc::Rc;

fn filter_key(filter: &TaskFilter) -> String {
    match filter {
        TaskFilter::Today => "today".into(),
        TaskFilter::Upcoming => "upcoming".into(),
        TaskFilter::Overdue => "overdue".into(),
        TaskFilter::All => "all".into(),
        TaskFilter::Reminded => "reminded".into(),
        TaskFilter::Repeating => "repeating".into(),
        TaskFilter::List(name) => format!("list:{name}"),
        TaskFilter::Tag(tag) => format!("tag:{tag}"),
    }
}

fn parse_filter(key: &str) -> Option<TaskFilter> {
    Some(match key {
        "today" => TaskFilter::Today,
        "upcoming" => TaskFilter::Upcoming,
        "overdue" => TaskFilter::Overdue,
        "all" => TaskFilter::All,
        "reminded" => TaskFilter::Reminded,
        "repeating" => TaskFilter::Repeating,
        _ => match (key.strip_prefix("list:"), key.strip_prefix("tag:")) {
            (Some(name), _) => TaskFilter::List(name.into()),
            (None, Some(tag)) => TaskFilter::Tag(tag.into()),
            (None, None) => return None,
        },
    })
}

fn filter_title(filter: &TaskFilter) -> String {
    match filter {
        TaskFilter::Today => "Hôm nay".into(),
        TaskFilter::Upcoming => "Sắp tới".into(),
        TaskFilter::Overdue => "Quá hạn".into(),
        TaskFilter::All => "Tất cả".into(),
        TaskFilter::Reminded => "Có nhắc nhở".into(),
        TaskFilter::Repeating => "Lặp lại".into(),
        TaskFilter::List(name) => name.clone(),
        TaskFilter::Tag(tag) => format!("#{tag}"),
    }
}

/// Chỉ số nút Lặp lại trên cửa sổ quản lý: 0 không, 1 ngày, 2 tuần, 3 tháng.
fn repeat_index(repeat: TaskRepeat) -> i32 {
    match repeat {
        TaskRepeat::None => 0,
        TaskRepeat::Daily => 1,
        TaskRepeat::Weekly => 2,
        TaskRepeat::Monthly => 3,
    }
}

fn repeat_of(index: i32) -> TaskRepeat {
    match index {
        1 => TaskRepeat::Daily,
        2 => TaskRepeat::Weekly,
        3 => TaskRepeat::Monthly,
        _ => TaskRepeat::None,
    }
}

fn row(item: &TaskRow) -> TaskRowData {
    TaskRowData {
        id: item.id.as_str().into(),
        title: item.title.as_str().into(),
        meta: item.meta.as_str().into(),
        done: item.done,
        overdue: item.overdue,
        selected: item.selected,
    }
}

fn rows_model(rows: &[TaskRow]) -> ModelRc<TaskRowData> {
    ModelRc::new(VecModel::from(rows.iter().map(row).collect::<Vec<_>>()))
}

fn section_model(sections: &[TaskSection]) -> ModelRc<TaskSectionData> {
    ModelRc::new(VecModel::from(
        sections
            .iter()
            .map(|section| TaskSectionData {
                title: section.title.as_str().into(),
                rows: rows_model(&section.rows),
            })
            .collect::<Vec<_>>(),
    ))
}

fn counted_model(items: &[Counted], prefix: &str) -> ModelRc<CountedData> {
    ModelRc::new(VecModel::from(
        items
            .iter()
            .map(|item| CountedData {
                key: format!("{prefix}{}", item.name).into(),
                name: item.name.as_str().into(),
                count: item.count as i32,
            })
            .collect::<Vec<_>>(),
    ))
}

fn empty_detail() -> TaskDetailData {
    TaskDetailData {
        id: "".into(),
        title: "".into(),
        note: "".into(),
        list: "".into(),
        tags: "".into(),
        due: "".into(),
        time: "".into(),
        repeat: 0,
        warnings: "".into(),
        subtasks: ModelRc::new(VecModel::from(Vec::<SubtaskData>::new())),
        done: false,
        done_today: false,
    }
}

fn detail_data(detail: &TaskDetail) -> TaskDetailData {
    TaskDetailData {
        id: detail.id.as_str().into(),
        title: detail.title.as_str().into(),
        note: detail.note.as_str().into(),
        list: detail.list.as_str().into(),
        tags: detail.tags.as_str().into(),
        due: detail.due.as_str().into(),
        time: detail.time.as_str().into(),
        repeat: repeat_index(detail.repeat),
        warnings: detail
            .warnings
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",")
            .into(),
        subtasks: ModelRc::new(VecModel::from(
            detail
                .subtasks
                .iter()
                .map(|sub| SubtaskData {
                    id: sub.id.as_str().into(),
                    title: sub.title.as_str().into(),
                    done: sub.done,
                })
                .collect::<Vec<_>>(),
        )),
        done: detail.done,
        done_today: detail.done_today,
    }
}

/// Đổ các ô nhập của chi tiết. Không chọn việc nào thì điền sẵn: ngày là hôm nay.
fn push_form(window: &TasksWindow, detail: Option<&TaskDetail>, today: NaiveDate) {
    let (title, note, list, tags, due, time, repeat, warnings, subtasks) = match detail {
        Some(d) => (
            d.title.clone(),
            d.note.clone(),
            d.list.clone(),
            d.tags.clone(),
            d.due.clone(),
            d.time.clone(),
            repeat_index(d.repeat),
            d.warnings.clone(),
            d.subtasks
                .iter()
                .map(|sub| sub.title.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        ),
        None => (
            String::new(),
            String::new(),
            DEFAULT_LIST.to_string(),
            String::new(),
            today.format("%Y-%m-%d").to_string(),
            String::new(),
            0,
            Vec::new(),
            String::new(),
        ),
    };
    let on = |minutes: u32| warnings.contains(&minutes);
    window.set_f_title(title.into());
    window.set_f_note(note.into());
    window.set_f_list(list.into());
    window.set_f_tags(tags.into());
    window.set_f_due(due.into());
    window.set_f_time(time.into());
    window.set_f_subtasks(subtasks.into());
    window.set_f_repeat(repeat);
    window.set_f_w0(on(REMIND_MINUTES[0]));
    window.set_f_w1(on(REMIND_MINUTES[1]));
    window.set_f_w2(on(REMIND_MINUTES[2]));
    window.set_f_w3(on(REMIND_MINUTES[3]));
    window.set_f_w4(on(REMIND_MINUTES[4]));
}

/// Từ các ô nhập sang dữ liệu thô của lõi; kiểm tra là việc của lõi.
fn task_input(
    [title, note, list, tags, due, time]: [&str; 6],
    repeat: i32,
    warnings: &str,
    subtasks: &str,
) -> TaskInput {
    TaskInput {
        title: title.into(),
        note: note.into(),
        list: list.into(),
        tags: tags.into(),
        due: due.into(),
        time: time.into(),
        repeat: repeat_of(repeat),
        warnings: warnings
            .split(',')
            .filter_map(|part| part.trim().parse().ok())
            .collect(),
        subtasks: subtasks.lines().map(str::to_string).collect(),
    }
}

impl App {
    /// Mở hoặc đóng widget Công việc theo công tắc.
    pub(super) fn reconcile_tasks(self: &Rc<Self>) {
        let wanted = self.session.borrow().is_visible("tasks");
        let open = self.task_widget.borrow().is_some();
        match (wanted, open) {
            (true, false) => match self.open_task_widget() {
                Ok(shell) => *self.task_widget.borrow_mut() = Some(shell),
                Err(e) => eprintln!("không mở được Công việc: {e}"),
            },
            (false, true) => {
                if let Some(shell) = self.task_widget.borrow_mut().take() {
                    if let Err(e) = shell.window.hide() {
                        eprintln!("không ẩn được Công việc: {e}");
                    }
                }
            }
            _ => {}
        }
    }

    fn open_task_widget(self: &Rc<Self>) -> Result<Shell<TaskWidgetWindow>, PlatformError> {
        let window = TaskWidgetWindow::new()?;
        push_theme(&window.global::<Theme>(), &self.session.borrow(), "tasks");
        let theme = window.global::<Theme>();
        theme.set_scale(self.session.borrow().font_scale("tasks") as f32);
        theme.set_zoom(self.session.borrow().zoom("tasks") as f32);
        wire_frame!(self, window, "tasks");
        window.on_toggle({
            let app = Rc::downgrade(self);
            move |id, done| {
                let Some(app) = app.upgrade() else { return };
                let result = app.session.borrow_mut().set_task_done(&id, done);
                app.finish(result);
            }
        });
        window.on_open_task({
            let app = Rc::downgrade(self);
            move |id| {
                let Some(app) = app.upgrade() else { return };
                app.open_tasks();
                let changes = app.session.borrow_mut().select_task(Some(&id));
                app.apply(changes);
            }
        });
        window.on_open_manager({
            let app = Rc::downgrade(self);
            move || {
                if let Some(app) = app.upgrade() {
                    app.open_tasks();
                }
            }
        });
        self.push_task_widget(&window);
        self.push_task_widget_state(&window);
        window.show()?;
        Ok(self.attach("tasks", window, |w, height| w.set_screen_limit(height)))
    }

    fn push_task_widget(&self, window: &TaskWidgetWindow) {
        let session = self.session.borrow();
        window.set_sections(section_model(&session.widget_sections()));
        window.set_error(session.task_error().unwrap_or("").into());
    }

    fn push_task_widget_state(&self, window: &TaskWidgetWindow) {
        let session = self.session.borrow();
        window.set_pinned(session.layer("tasks") == Layer::Top);
        window.set_locked(session.is_locked("tasks"));
    }

    pub(super) fn push_tasks_state(&self) {
        if let Some(shell) = &*self.task_widget.borrow() {
            self.push_task_widget_state(&shell.window);
        }
    }

    /// Mở cửa sổ quản lý (hoặc đưa cửa sổ đang mở lên trước).
    pub(super) fn open_tasks(self: &Rc<Self>) {
        if self.task_manager.borrow().is_none() {
            match self.open_manager_window() {
                Ok(window) => *self.task_manager.borrow_mut() = Some(window),
                Err(e) => {
                    eprintln!("không mở được Quản lý công việc: {e}");
                    return;
                }
            }
        }
        if let Some(window) = &*self.task_manager.borrow() {
            self.push_manager(window);
            if let Err(e) = window.show() {
                eprintln!("không hiện được Quản lý công việc: {e}");
            }
        }
    }

    fn open_manager_window(self: &Rc<Self>) -> Result<TasksWindow, PlatformError> {
        let window = TasksWindow::new()?;
        push_theme(&window.global::<Theme>(), &self.session.borrow(), "tasks");
        window.on_set_filter({
            let app = Rc::downgrade(self);
            move |key| {
                let (Some(app), Some(filter)) = (app.upgrade(), parse_filter(&key)) else {
                    return;
                };
                let changes = app.session.borrow_mut().set_task_filter(filter);
                app.apply(changes);
            }
        });
        window.on_select({
            let app = Rc::downgrade(self);
            move |id| {
                let Some(app) = app.upgrade() else { return };
                let changes = app.session.borrow_mut().select_task(Some(&id));
                app.apply(changes);
            }
        });
        window.on_new_task({
            let app = Rc::downgrade(self);
            move || {
                let Some(app) = app.upgrade() else { return };
                // Việc mới luôn đổ lại ô nhập, kể cả khi đã đang ở chế độ việc mới.
                *app.task_form_for.borrow_mut() = None;
                let changes = app.session.borrow_mut().select_task(None);
                app.apply(changes);
                app.refresh_tasks();
            }
        });
        window.on_toggle({
            let app = Rc::downgrade(self);
            move |id, done| {
                let Some(app) = app.upgrade() else { return };
                let result = app.session.borrow_mut().set_task_done(&id, done);
                app.finish(result);
            }
        });
        window.on_toggle_subtask({
            let app = Rc::downgrade(self);
            move |task, subtask, done| {
                let Some(app) = app.upgrade() else { return };
                let result = app
                    .session
                    .borrow_mut()
                    .set_subtask_done(&task, &subtask, done);
                app.finish(result);
            }
        });
        window.on_save({
            let app = Rc::downgrade(self);
            move |id, title, note, list, tags, due, time, repeat, warnings, subtasks| {
                let Some(app) = app.upgrade() else { return };
                let input = task_input(
                    [
                        title.as_str(),
                        note.as_str(),
                        list.as_str(),
                        tags.as_str(),
                        due.as_str(),
                        time.as_str(),
                    ],
                    repeat,
                    &warnings,
                    &subtasks,
                );
                let result = if id.is_empty() {
                    app.session.borrow_mut().add_task(input)
                } else {
                    app.session.borrow_mut().update_task(&id, input)
                };
                match result {
                    Ok(changes) => {
                        if let Some(window) = &*app.task_manager.borrow() {
                            window.set_form_error("".into());
                        }
                        app.apply(changes);
                    }
                    Err(e) => {
                        if let Some(window) = &*app.task_manager.borrow() {
                            window.set_form_error(e.into());
                        }
                    }
                }
            }
        });
        window.on_delete({
            let app = Rc::downgrade(self);
            move |id| {
                let Some(app) = app.upgrade() else { return };
                let result = app.session.borrow_mut().delete_task(&id);
                app.finish(result);
            }
        });
        Ok(window)
    }

    /// Đổ toàn bộ cửa sổ quản lý. Ô nhập chỉ được thay khi chọn việc khác (hoặc bấm Việc mới).
    fn push_manager(&self, window: &TasksWindow) {
        let (view, today): (ManagerView, NaiveDate) = {
            let session = self.session.borrow();
            (session.manager_view(), session.today())
        };
        window.set_filter_key(filter_key(&view.filter).into());
        window.set_filter_title(filter_title(&view.filter).into());
        window.set_lists(counted_model(&view.lists, "list:"));
        window.set_tags(counted_model(&view.tags, "tag:"));
        window.set_rows(rows_model(&view.rows));
        window.set_error(view.error.clone().unwrap_or_default().into());
        window.set_has_detail(view.detail.is_some());
        window.set_detail(view.detail.as_ref().map_or_else(empty_detail, detail_data));
        let key = view
            .detail
            .as_ref()
            .map(|detail| detail.id.clone())
            .unwrap_or_default();
        let mut pushed = self.task_form_for.borrow_mut();
        if pushed.as_deref() != Some(key.as_str()) {
            push_form(window, view.detail.as_ref(), today);
            *pushed = Some(key);
        }
    }

    /// Vẽ lại widget và cửa sổ quản lý sau khi việc đổi.
    pub(super) fn refresh_tasks(&self) {
        if let Some(shell) = &*self.task_widget.borrow() {
            self.push_task_widget(&shell.window);
        }
        if let Some(window) = &*self.task_manager.borrow() {
            self.push_manager(window);
        }
    }
}
