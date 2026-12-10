//! Ghi file an toàn: ghi ra file tạm rồi đổi tên, tránh file dở dang.

use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("đường dẫn không có thư mục cha"))?;
    std::fs::create_dir_all(parent)?;
    // Tên tạm riêng cho mỗi lần ghi: hai tác vụ có thể cùng ghi một ngày cache.
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let temp = path.with_extension(format!("{}.tmp", SEQUENCE.fetch_add(1, Ordering::Relaxed)));
    let mut file = std::fs::File::create(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temp, path)
}
