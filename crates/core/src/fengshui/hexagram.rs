//! 64 quẻ theo thứ tự Văn Vương và cách lập quẻ theo thời gian (Mai Hoa Dịch Số).

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hexagram {
    pub number: u8,
    pub name: &'static str,
    pub meaning: &'static str,
    /// Từ hào 1 (dưới cùng) tới hào 6; `true` là hào dương.
    pub lines: [bool; 6],
    pub moving_line: u8,
}

/// (quẻ trên, quẻ dưới, tên, câu luận); số quái theo Tiên Thiên:
/// 1 Càn, 2 Đoài, 3 Ly, 4 Chấn, 5 Tốn, 6 Khảm, 7 Cấn, 8 Khôn.
pub const HEXAGRAMS: [(u8, u8, &str, &str); 64] = [
    (1, 1, "Bát Thuần Càn", "Mạnh mẽ tiến lên"),
    (8, 8, "Bát Thuần Khôn", "Nhu thuận chở che"),
    (6, 4, "Thủy Lôi Truân", "Vạn sự khởi đầu nan"),
    (7, 6, "Sơn Thủy Mông", "Chưa rõ, nên học"),
    (6, 1, "Thủy Thiên Nhu", "Kiên nhẫn chờ thời"),
    (1, 6, "Thiên Thủy Tụng", "Tránh tranh cãi hơn thua"),
    (8, 6, "Địa Thủy Sư", "Kỷ luật mới thắng"),
    (6, 8, "Thủy Địa Tỷ", "Gần gũi cùng giúp"),
    (5, 1, "Phong Thiên Tiểu Súc", "Tích nhỏ, đợi thời"),
    (1, 2, "Thiên Trạch Lý", "Cẩn trọng từng bước"),
    (8, 1, "Địa Thiên Thái", "Hanh thông thuận lợi"),
    (1, 8, "Thiên Địa Bĩ", "Bế tắc, nên giữ mình"),
    (1, 3, "Thiên Hỏa Đồng Nhân", "Đồng lòng cùng tiến"),
    (3, 1, "Hỏa Thiên Đại Hữu", "Thịnh vượng sung túc"),
    (8, 7, "Địa Sơn Khiêm", "Khiêm nhường được lợi"),
    (4, 8, "Lôi Địa Dự", "Vui vẻ, chớ chủ quan"),
    (2, 4, "Trạch Lôi Tùy", "Thuận theo thời thế"),
    (7, 5, "Sơn Phong Cổ", "Sửa cũ đổ nát"),
    (8, 2, "Địa Trạch Lâm", "Đến gần, đang lên"),
    (5, 8, "Phong Địa Quan", "Quan sát rồi làm"),
    (3, 4, "Hỏa Lôi Phệ Hạp", "Dứt khoát gỡ vướng"),
    (7, 3, "Sơn Hỏa Bí", "Trau chuốt vừa phải"),
    (7, 8, "Sơn Địa Bác", "Suy mòn, chớ vội"),
    (8, 4, "Địa Lôi Phục", "Quay lại, khởi sắc"),
    (1, 4, "Thiên Lôi Vô Vọng", "Chân thành, không vọng động"),
    (7, 1, "Sơn Thiên Đại Súc", "Tích lũy lớn mạnh"),
    (7, 4, "Sơn Lôi Di", "Nuôi dưỡng đúng cách"),
    (2, 5, "Trạch Phong Đại Quá", "Quá sức, cần chống đỡ"),
    (6, 6, "Bát Thuần Khảm", "Hiểm trở, giữ lòng tin"),
    (3, 3, "Bát Thuần Ly", "Sáng suốt, nương chính đạo"),
    (2, 7, "Trạch Sơn Hàm", "Cảm ứng, hợp lòng"),
    (4, 5, "Lôi Phong Hằng", "Bền lòng giữ nếp"),
    (1, 7, "Thiên Sơn Độn", "Lui đúng lúc"),
    (4, 1, "Lôi Thiên Đại Tráng", "Sức mạnh cần chừng mực"),
    (3, 8, "Hỏa Địa Tấn", "Tiến lên rạng rỡ"),
    (8, 3, "Địa Hỏa Minh Di", "Ẩn sáng giữ mình"),
    (5, 3, "Phong Hỏa Gia Nhân", "Trong ấm ngoài êm"),
    (3, 2, "Hỏa Trạch Khuê", "Bất đồng, cầu việc nhỏ"),
    (6, 7, "Thủy Sơn Kiển", "Gian nan, nên dừng"),
    (4, 6, "Lôi Thủy Giải", "Tháo gỡ khó khăn"),
    (7, 2, "Sơn Trạch Tổn", "Bớt đi để được"),
    (5, 4, "Phong Lôi Ích", "Thêm lợi, nên làm"),
    (2, 1, "Trạch Thiên Quải", "Quyết đoán trừ xấu"),
    (1, 5, "Thiên Phong Cấu", "Gặp gỡ bất ngờ"),
    (2, 8, "Trạch Địa Tụy", "Tụ hội đông vui"),
    (8, 5, "Địa Phong Thăng", "Thăng tiến từng bậc"),
    (2, 6, "Trạch Thủy Khốn", "Khốn khó, giữ chí"),
    (6, 5, "Thủy Phong Tỉnh", "Nguồn nuôi không cạn"),
    (2, 3, "Trạch Hỏa Cách", "Đổi mới đúng thời"),
    (3, 5, "Hỏa Phong Đỉnh", "Vững vàng lập mới"),
    (4, 4, "Bát Thuần Chấn", "Chấn động, giữ bình tĩnh"),
    (7, 7, "Bát Thuần Cấn", "Dừng đúng chỗ"),
    (5, 7, "Phong Sơn Tiệm", "Tiến dần vững chắc"),
    (4, 2, "Lôi Trạch Quy Muội", "Vội vàng dễ lỗi"),
    (4, 3, "Lôi Hỏa Phong", "Cực thịnh, lo suy"),
    (3, 7, "Hỏa Sơn Lữ", "Đất khách, nên mềm mỏng"),
    (5, 5, "Bát Thuần Tốn", "Mềm mỏng thấm sâu"),
    (2, 2, "Bát Thuần Đoài", "Vui hòa trao đổi"),
    (5, 6, "Phong Thủy Hoán", "Tan rã rồi thông"),
    (6, 2, "Thủy Trạch Tiết", "Tiết chế có chừng"),
    (5, 2, "Phong Trạch Trung Phu", "Thành tín cảm người"),
    (4, 7, "Lôi Sơn Tiểu Quá", "Việc nhỏ thì nên"),
    (6, 3, "Thủy Hỏa Ký Tế", "Đã thành, phải giữ"),
    (3, 6, "Hỏa Thủy Vị Tế", "Chưa xong, gắng tiếp"),
];

/// Ba hào của một quái, từ dưới lên.
pub fn trigram_lines(number: u8) -> [bool; 3] {
    // Thứ tự Tiên Thiên: số 1..8 đếm ngược từ ba hào dương, hào dưới là bit cao.
    let bits = 8 - number.clamp(1, 8);
    [bits & 4 != 0, bits & 2 != 0, bits & 1 != 0]
}

pub fn hexagram(upper: u8, lower: u8, moving_line: u8) -> Hexagram {
    let (index, (_, _, name, meaning)) = HEXAGRAMS
        .iter()
        .enumerate()
        .find(|(_, entry)| entry.0 == upper && entry.1 == lower)
        .unwrap_or((0, &HEXAGRAMS[0]));
    let [a, b, c] = trigram_lines(lower);
    let [d, e, f] = trigram_lines(upper);
    Hexagram {
        number: index as u8 + 1,
        name,
        meaning,
        lines: [a, b, c, d, e, f],
        moving_line,
    }
}

/// Lập quẻ từ số chi năm (Tý = 1), tháng và ngày âm, số chi giờ (Tý = 1).
pub fn cast(year: u32, month: u32, day: u32, hour: u32) -> Hexagram {
    // Chia dư theo vòng 1..=n: dư 0 tính là n.
    let wrap = |value: u32, n: u32| ((value + n - 1) % n + 1) as u8;
    let base = year + month + day;
    hexagram(wrap(base, 8), wrap(base + hour, 8), wrap(base + hour, 6))
}
