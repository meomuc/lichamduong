//! Kho dữ liệu tải ở luồng nền, dùng chung cho Ngày tốt, Chi tiết ngày và Xem ngày theo tuổi.
//! Lõi chỉ giữ trạng thái: app tải rồi trả kết quả về qua `deliver`. Mỗi lần xin tải có một số phiếu;
//! kết quả mang phiếu cũ (đã có lần tải mới hơn) thì bị bỏ.

use std::collections::HashMap;
use std::hash::Hash;

/// Một lần xin tải. App tải rồi gọi `deliver` với đúng bản này.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request<K> {
    pub key: K,
    pub ticket: u64,
    /// Bỏ qua cache trên đĩa.
    pub force: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Loading,
    Error(String),
    Ready,
}

#[derive(Debug)]
struct Slot<V> {
    value: Option<V>,
    error: Option<String>,
    /// Phiếu của lần tải đang chạy.
    pending: Option<u64>,
}

impl<V> Default for Slot<V> {
    fn default() -> Self {
        Self {
            value: None,
            error: None,
            pending: None,
        }
    }
}

#[derive(Debug)]
pub struct Loader<K, V> {
    slots: HashMap<K, Slot<V>>,
    last_ticket: u64,
}

impl<K, V> Default for Loader<K, V> {
    fn default() -> Self {
        Self {
            slots: HashMap::new(),
            last_ticket: 0,
        }
    }
}

impl<K: Eq + Hash + Clone, V> Loader<K, V> {
    /// Các khóa chưa có dữ liệu và chưa đang tải; đánh dấu đang tải rồi trả để app đi tải.
    /// Khóa đã lỗi không tự tải lại: người dùng bấm thử lại (`retry`). `force` tải lại cả khóa đã có.
    pub fn request(&mut self, keys: &[K], force: bool) -> Vec<Request<K>> {
        let mut requests = Vec::new();
        for key in keys {
            let slot = self.slots.entry(key.clone()).or_default();
            let settled = slot.value.is_some() || slot.error.is_some();
            if slot.pending.is_some() || (settled && !force) {
                continue;
            }
            self.last_ticket += 1;
            slot.pending = Some(self.last_ticket);
            requests.push(Request {
                key: key.clone(),
                ticket: self.last_ticket,
                force,
            });
        }
        requests
    }

    /// Thử lại các khóa đang lỗi (kể cả khi còn dữ liệu cũ), không ép bỏ cache.
    pub fn retry(&mut self, keys: &[K]) -> Vec<Request<K>> {
        let mut requests = Vec::new();
        for key in keys {
            let Some(slot) = self.slots.get_mut(key) else {
                continue;
            };
            if slot.pending.is_some() || slot.error.is_none() {
                continue;
            }
            slot.error = None;
            self.last_ticket += 1;
            slot.pending = Some(self.last_ticket);
            requests.push(Request {
                key: key.clone(),
                ticket: self.last_ticket,
                force: false,
            });
        }
        requests
    }

    /// Nhận kết quả. `false` nếu phiếu đã cũ: kết quả bị bỏ.
    pub fn deliver(&mut self, request: &Request<K>, result: Result<V, String>) -> bool {
        let Some(slot) = self.slots.get_mut(&request.key) else {
            return false;
        };
        if slot.pending != Some(request.ticket) {
            return false;
        }
        slot.pending = None;
        match result {
            Ok(value) => {
                slot.value = Some(value);
                slot.error = None;
            }
            // Giữ dữ liệu cũ nếu có, chỉ ghi lỗi.
            Err(error) => slot.error = Some(error),
        }
        true
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.slots.get(key)?.value.as_ref()
    }

    pub fn error(&self, key: &K) -> Option<&str> {
        self.slots.get(key)?.error.as_deref()
    }

    /// Đang có lần tải chạy cho khóa này (kể cả khi vẫn hiện dữ liệu cũ).
    pub fn is_pending(&self, key: &K) -> bool {
        self.slots.get(key).is_some_and(|s| s.pending.is_some())
    }

    pub fn status(&self, keys: &[K]) -> Status {
        if keys.iter().any(|k| {
            self.slots
                .get(k)
                .is_none_or(|s| s.value.is_none() && s.error.is_none())
        }) {
            return Status::Loading;
        }
        keys.iter()
            .find_map(|k| self.error(k).map(str::to_string))
            .map_or(Status::Ready, Status::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_requested_once_until_it_answers() {
        let mut loader: Loader<u32, String> = Loader::default();
        assert_eq!(loader.request(&[1], false).len(), 1);
        assert!(loader.request(&[1], false).is_empty());
        assert_eq!(loader.status(&[1]), Status::Loading);
    }

    #[test]
    fn an_answer_is_kept_and_not_asked_again_unless_forced() {
        let mut loader: Loader<u32, String> = Loader::default();
        let request = loader.request(&[1], false).remove(0);
        assert!(loader.deliver(&request, Ok("a".into())));
        assert_eq!(loader.get(&1).map(String::as_str), Some("a"));
        assert!(loader.request(&[1], false).is_empty());
        let forced = loader.request(&[1], true);
        assert_eq!(forced.len(), 1);
        // Đang làm mới vẫn giữ dữ liệu cũ.
        assert!(loader.is_pending(&1));
        assert_eq!(loader.get(&1).map(String::as_str), Some("a"));
    }

    #[test]
    fn a_late_answer_from_an_older_ticket_is_dropped() {
        let mut loader: Loader<u32, String> = Loader::default();
        let old = loader.request(&[1], false).remove(0);
        loader.deliver(&old, Err("mất mạng".into()));
        let newer = loader.retry(&[1]).remove(0);
        assert!(newer.ticket > old.ticket);
        assert!(!loader.deliver(&old, Ok("muộn".into())));
        assert_eq!(loader.status(&[1]), Status::Loading);
        assert!(loader.deliver(&newer, Ok("mới".into())));
        assert_eq!(loader.get(&1).map(String::as_str), Some("mới"));
    }

    #[test]
    fn an_error_waits_for_retry_and_keeps_old_data() {
        let mut loader: Loader<u32, String> = Loader::default();
        let first = loader.request(&[1], false).remove(0);
        loader.deliver(&first, Ok("cũ".into()));
        let again = loader.request(&[1], true).remove(0);
        loader.deliver(&again, Err("hết thời gian".into()));
        assert_eq!(loader.get(&1).map(String::as_str), Some("cũ"));
        assert_eq!(loader.status(&[1]), Status::Error("hết thời gian".into()));
        assert!(loader.request(&[1], false).is_empty());
        assert_eq!(loader.retry(&[1]).len(), 1);
    }
}
