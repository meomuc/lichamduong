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
    let written = std::fs::File::create(&temp)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&temp, path));
    if written.is_err() {
        // Bản dở có thể chứa dữ liệu riêng. Không xóa được thì vẫn báo lỗi ghi ban đầu.
        let _ = std::fs::remove_file(&temp);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_write_leaves_no_temporary_copy_behind() {
        let dir = tempfile::tempdir().unwrap();
        // Đích là thư mục có nội dung nên đổi tên chắc chắn lỗi.
        let target = dir.path().join("data.json");
        std::fs::create_dir_all(target.join("child")).unwrap();
        assert!(write_atomic(&target, b"secret").is_err());
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["data.json"]);
    }
}
