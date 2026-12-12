//! Ba mục dưới Tờ lịch: Phong thủy (Chi tiết ngày), Ngày tốt nhất, Xem ngày theo tuổi.

use super::App;
use crate::{Chip, Extras, GoodItem, Line, Score, TearoffWindow};
use chrono::NaiveDate;
use lunar_core::detail_view::{GoodRow, Row};
use lunar_core::good_days::Tier;
use lunar_core::loader::Status;
use lunar_core::session::{AgePart, BestPart, Changes, DetailPart, Extras as CoreExtras};
use lunar_core::ui_state::Section;
use slint::{ModelRc, VecModel};
use std::rc::Rc;

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn lines(rows: &[Row]) -> ModelRc<Line> {
    model(
        rows.iter()
            .map(|r| Line {
                label: r.label.as_str().into(),
                value: r.value.as_str().into(),
            })
            .collect(),
    )
}

fn items(rows: &[GoodRow]) -> ModelRc<GoodItem> {
    model(
        rows.iter()
            .map(|r| GoodItem {
                iso: r.iso.as_str().into(),
                day: r.day.as_str().into(),
                rating: r.rating.as_str().into(),
                sub: r.sub.as_str().into(),
                tier: match r.tier {
                    Tier::None => 0,
                    Tier::Top => 1,
                    Tier::Good => 2,
                },
                selected: r.selected,
                stars: r.stars.as_str().into(),
                label: r.label.as_str().into(),
            })
            .collect(),
    )
}

fn convert(data: &CoreExtras) -> Extras {
    let mut out = Extras {
        fengshui_open: data.open.fengshui_open,
        best_open: data.open.best_days_open,
        age_open: data.open.age_open,
        refreshing: data.refreshing,
        detail_state: 0,
        detail_error: "".into(),
        offline_text: "".into(),
        kind: "".into(),
        hoang_dao: false,
        verdict: "".into(),
        should_do: "".into(),
        avoid: "".into(),
        rows: model(Vec::new()),
        scores: model(Vec::new()),
        good_stars: model(Vec::new()),
        bad_stars: model(Vec::new()),
        has_best: false,
        best_title: "".into(),
        best_state: 0,
        best_error: "".into(),
        best_rows: model(Vec::new()),
        age_state: 0,
        age_error: "".into(),
        birth: "".into(),
        can_chi: "".into(),
        clash: model(Vec::new()),
        age_days: model(Vec::new()),
        clash_months: "".into(),
        clash_years: "".into(),
    };
    match &data.detail {
        DetailPart::Loading => out.detail_state = 0,
        DetailPart::Offline { text, error } => {
            out.detail_state = 2;
            out.offline_text = text.as_str().into();
            out.detail_error = error.as_str().into();
        }
        DetailPart::Ready { view, error } => {
            out.detail_state = 1;
            out.detail_error = error.as_deref().unwrap_or("").into();
            out.kind = view.kind.as_str().into();
            out.hoang_dao = view.hoang_dao;
            out.verdict = view.verdict.as_str().into();
            out.should_do = view.should_do.as_str().into();
            out.avoid = view.avoid.as_str().into();
            out.rows = lines(&view.rows);
            out.good_stars = lines(&view.good_stars);
            out.bad_stars = lines(&view.bad_stars);
            out.scores = model(
                view.scores
                    .iter()
                    .map(|s| Score {
                        name: s.name.as_str().into(),
                        score: s.score.as_str().into(),
                        good: s.good,
                    })
                    .collect(),
            );
        }
    }
    if let Some(BestPart {
        title,
        status,
        rows,
    }) = &data.best
    {
        out.has_best = true;
        out.best_title = title.as_str().into();
        out.best_rows = items(rows);
        match status {
            Status::Ready => out.best_state = 0,
            Status::Loading => out.best_state = 1,
            Status::Error(message) => {
                out.best_state = 2;
                out.best_error = message.as_str().into();
            }
        }
    }
    match &data.age {
        AgePart::Unset => out.age_state = 0,
        AgePart::Loading => out.age_state = 1,
        AgePart::Error(message) => {
            out.age_state = 2;
            out.age_error = message.as_str().into();
        }
        AgePart::Ready(view) => {
            out.age_state = 3;
            out.birth = view.birth.as_str().into();
            out.can_chi = view.can_chi.as_str().into();
            out.clash = model(
                view.clash
                    .iter()
                    .map(|c| Chip {
                        iso: c.iso.as_str().into(),
                        text: c.text.as_str().into(),
                        selected: c.selected,
                    })
                    .collect(),
            );
            out.age_days = items(&view.days);
            out.clash_months = view.clash_months.as_str().into();
            out.clash_years = view.clash_years.as_str().into();
        }
    }
    out
}

fn section_of(index: i32) -> Section {
    match index {
        0 => Section::Fengshui,
        1 => Section::BestDays,
        _ => Section::Age,
    }
}

impl App {
    /// Đổ lại ba mục dưới Tờ lịch từ dữ liệu của lõi.
    pub(super) fn refresh_extras(&self) {
        if let Some(shell) = &*self.sheet.borrow() {
            shell
                .window
                .set_extras(convert(&self.session.borrow().extras()));
        }
    }

    pub(super) fn wire_extras(self: &Rc<Self>, window: &TearoffWindow) {
        window.on_toggle_section({
            let app = Rc::downgrade(self);
            move |index| {
                let Some(app) = app.upgrade() else { return };
                let section = section_of(index);
                let open = !app.session.borrow().ui_state().is_open(section);
                let result = app.session.borrow_mut().set_open(section, open);
                app.finish(result);
            }
        });
        window.on_refresh({
            let app = Rc::downgrade(self);
            move || {
                let Some(app) = app.upgrade() else { return };
                let jobs = app.session.borrow_mut().refresh();
                app.start_jobs(jobs);
                app.apply(Changes {
                    sheet: true,
                    ..Changes::default()
                });
            }
        });
        window.on_retry({
            let app = Rc::downgrade(self);
            move |index| {
                let Some(app) = app.upgrade() else { return };
                let jobs = match index {
                    0 => app.session.borrow_mut().refresh(),
                    1 => app.session.borrow_mut().retry_best(),
                    _ => app.session.borrow_mut().retry_age(),
                };
                app.start_jobs(jobs);
                app.apply(Changes {
                    sheet: true,
                    ..Changes::default()
                });
            }
        });
        window.on_pick({
            let app = Rc::downgrade(self);
            move |iso| {
                let (Some(app), Ok(date)) = (app.upgrade(), iso.parse::<NaiveDate>()) else {
                    return;
                };
                let changes = app.session.borrow_mut().select(date);
                app.apply(changes);
            }
        });
    }
}

pub(super) fn extras_of(session: &lunar_core::session::Session) -> Extras {
    convert(&session.extras())
}
