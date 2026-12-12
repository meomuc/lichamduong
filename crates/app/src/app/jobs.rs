//! Việc tải dữ liệu xemngay.com ở luồng nền: lõi nói cần gì (`Job`), mỗi việc chạy ở một luồng,
//! kết quả về qua hộp thư rồi được hẹn giờ đưa vào lõi. Hẹn giờ chỉ chạy khi còn việc đang đi.

use super::App;
use lunar_core::data::{run, Done, Job};
use std::{cell::Cell, rc::Rc, sync::mpsc, time::Duration};

pub struct Fetcher {
    tx: mpsc::Sender<Done>,
    rx: mpsc::Receiver<Done>,
    in_flight: Cell<usize>,
    timer: slint::Timer,
}

impl Default for Fetcher {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            in_flight: Cell::new(0),
            timer: slint::Timer::default(),
        }
    }
}

impl App {
    /// Xin lõi các việc còn thiếu cho những gì đang hiện rồi chạy chúng.
    pub(super) fn sync_jobs(self: &Rc<Self>) {
        let jobs = self.session.borrow_mut().jobs();
        self.start_jobs(jobs);
    }

    /// Mỗi việc một luồng; luồng xong thì gửi kết quả về hộp thư.
    pub(super) fn start_jobs(self: &Rc<Self>, jobs: Vec<Job>) {
        if jobs.is_empty() {
            return;
        }
        let cache = self.session.borrow().cache_dir();
        for job in jobs {
            let (tx, cache) = (self.fetcher.tx.clone(), cache.clone());
            self.fetcher.in_flight.set(self.fetcher.in_flight.get() + 1);
            std::thread::spawn(move || {
                // Giao diện đã thoát thì không còn ai nhận.
                let _ = tx.send(run(job, &cache));
            });
        }
        let app = Rc::downgrade(self);
        self.fetcher.timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(200),
            move || {
                if let Some(app) = app.upgrade() {
                    app.pump_jobs();
                }
            },
        );
    }

    fn pump_jobs(self: &Rc<Self>) {
        while let Ok(done) = self.fetcher.rx.try_recv() {
            self.fetcher
                .in_flight
                .set(self.fetcher.in_flight.get().saturating_sub(1));
            let changes = self.session.borrow_mut().deliver(done);
            self.apply(changes);
        }
        if self.fetcher.in_flight.get() == 0 {
            self.fetcher.timer.stop();
        }
    }
}
