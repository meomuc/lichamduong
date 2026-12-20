//! Việc tải dữ liệu xemngay.com ở luồng nền: lõi nói cần gì (`Job`), việc xếp hàng rồi chạy tối đa
//! `RUNNING_MAX` luồng, kết quả về qua hộp thư rồi được hẹn giờ đưa vào lõi. Hẹn giờ chỉ chạy khi
//! còn việc.

use super::App;
use lunar_core::data::{run, Done, Job};
use std::{cell::RefCell, collections::VecDeque, rc::Rc, sync::mpsc, time::Duration};

/// Số việc tải chạy cùng lúc: đủ cho ngày đang xem mà không dồn dập vào trang nguồn.
const RUNNING_MAX: usize = 2;

pub struct Fetcher {
    // `None`: luồng tải chết giữa chừng, chỉ còn việc trả lại chỗ.
    tx: mpsc::Sender<Option<Done>>,
    rx: mpsc::Receiver<Option<Done>>,
    queue: RefCell<Queue<Job>>,
    timer: slint::Timer,
}

impl Default for Fetcher {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            queue: RefCell::default(),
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

    /// Xếp việc vào hàng rồi chạy trong giới hạn.
    pub(super) fn start_jobs(self: &Rc<Self>, jobs: Vec<Job>) {
        if jobs.is_empty() {
            return;
        }
        self.fetcher.queue.borrow_mut().push(jobs);
        self.launch_jobs();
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

    /// Mỗi việc đang chạy một luồng; luồng xong thì gửi kết quả về hộp thư.
    fn launch_jobs(&self) {
        let cache = self.session.borrow().cache_dir();
        let mut queue = self.fetcher.queue.borrow_mut();
        while let Some(job) = queue.next() {
            let (tx, cache) = (self.fetcher.tx.clone(), cache.clone());
            std::thread::spawn(move || {
                let done = std::panic::catch_unwind(|| run(job, &cache)).ok();
                // Giao diện đã thoát thì không còn ai nhận.
                let _ = tx.send(done);
            });
        }
    }

    fn pump_jobs(self: &Rc<Self>) {
        while let Ok(done) = self.fetcher.rx.try_recv() {
            self.fetcher.queue.borrow_mut().finish();
            if let Some(done) = done {
                let changes = self.session.borrow_mut().deliver(done);
                self.apply(changes);
            }
        }
        self.launch_jobs();
        if self.fetcher.queue.borrow().idle() {
            self.fetcher.timer.stop();
        }
    }
}

/// Việc đang chờ và số việc đang chạy.
struct Queue<T> {
    waiting: VecDeque<T>,
    running: usize,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            waiting: VecDeque::new(),
            running: 0,
        }
    }
}

impl<T> Queue<T> {
    /// Đợt vừa xin là thứ đang hiện nên lên đầu hàng, trong đợt vẫn giữ thứ tự.
    fn push(&mut self, batch: Vec<T>) {
        for job in batch.into_iter().rev() {
            self.waiting.push_front(job);
        }
    }

    /// Việc kế tiếp được chạy ngay, nếu còn chỗ.
    fn next(&mut self) -> Option<T> {
        if self.running >= RUNNING_MAX {
            return None;
        }
        let job = self.waiting.pop_front()?;
        self.running += 1;
        Some(job)
    }

    fn finish(&mut self) {
        self.running = self.running.saturating_sub(1);
    }

    fn idle(&self) -> bool {
        self.running == 0 && self.waiting.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::Queue;

    fn started(queue: &mut Queue<u8>) -> Vec<u8> {
        std::iter::from_fn(|| queue.next()).collect()
    }

    #[test]
    fn only_a_few_jobs_run_at_a_time() {
        let mut queue = Queue::default();
        queue.push(vec![1, 2, 3, 4, 5]);
        assert_eq!(started(&mut queue), [1, 2]);
        queue.finish();
        assert_eq!(started(&mut queue), [3]);
    }

    #[test]
    fn what_was_asked_last_is_loaded_first() {
        let mut queue = Queue::default();
        queue.push(vec![1, 2, 3]);
        assert_eq!(started(&mut queue), [1, 2]);
        queue.push(vec![7, 8]);
        queue.finish();
        queue.finish();
        assert_eq!(started(&mut queue), [7, 8]);
        queue.finish();
        assert_eq!(started(&mut queue), [3]);
    }

    #[test]
    fn the_queue_is_idle_once_nothing_runs_or_waits() {
        let mut queue = Queue::default();
        queue.push(vec![1]);
        assert!(!queue.idle());
        assert_eq!(started(&mut queue), [1]);
        assert!(!queue.idle());
        queue.finish();
        assert!(queue.idle());
    }
}
