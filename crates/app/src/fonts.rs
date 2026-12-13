//! Phông cho chữ trong mặt đồng hồ do `resvg` dựng: phông Windows (Segoe UI, Cambria) và khải thư
//! TW-Kai đóng kèm cho chữ Hán (OFL 1.1, xem `assets/kai-license.txt`).
//! Cơ sở dữ liệu phông chỉ nạp khi có chữ cần vẽ lần đầu.

use resvg::usvg;
use std::sync::{Arc, OnceLock};

/// Khải thư đã cắt gọn còn các chữ Hán app dùng.
pub const KAI: &[u8] = include_bytes!("../assets/kai.ttf");
/// Số giờ trên mặt đồng hồ Công bút (OFL 1.1, xem `assets/charmonman-license.txt`).
const CHARMONMAN: &[u8] = include_bytes!("../assets/charmonman-bold.ttf");
/// Palatino và Times cho số giờ trên mặt đồng hồ Thiền, Đình Làng.
const WINDOWS_FONTS: [&str; 6] = [
    "segoeui.ttf",
    "segoeuib.ttf",
    "cambria.ttc",
    "cambriab.ttf",
    "palab.ttf",
    "timesbd.ttf",
];

fn database() -> usvg::fontdb::Database {
    let mut db = usvg::fontdb::Database::new();
    db.load_font_data(KAI.to_vec());
    db.load_font_data(CHARMONMAN.to_vec());
    let dir =
        std::env::var_os("WINDIR").map_or_else(|| "C:/Windows".into(), std::path::PathBuf::from);
    for file in WINDOWS_FONTS {
        // Máy thiếu phông nào thì chữ rơi về phông khác, không phải lỗi.
        let _ = db.load_font_file(dir.join("Fonts").join(file));
    }
    db
}

pub fn resolver() -> Arc<usvg::FontdbResolver> {
    static RESOLVER: OnceLock<Arc<usvg::FontdbResolver>> = OnceLock::new();
    RESOLVER
        .get_or_init(|| Arc::new(usvg::FontdbResolver::new(database)))
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tên họ phông trong bảng `name` của file đóng kèm.
    const KAI_FAMILY: &str = "TW-Kai";

    /// Mọi chữ Hán nằm trong mã nguồn của app và lõi.
    fn han_in_sources() -> std::collections::BTreeSet<char> {
        fn walk(dir: &std::path::Path, found: &mut std::collections::BTreeSet<char>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if matches!(
                    path.extension().and_then(|e| e.to_str()),
                    Some("rs" | "slint")
                ) {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    found.extend(
                        text.chars()
                            .filter(|c| ('\u{3400}'..='\u{9fff}').contains(c)),
                    );
                }
            }
        }
        let mut found = std::collections::BTreeSet::new();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        walk(&root.join("src"), &mut found);
        walk(&root.join("ui"), &mut found);
        walk(&root.join("../core/src"), &mut found);
        found
    }

    #[test]
    fn every_han_character_the_app_uses_is_in_the_bundled_font() {
        let font = ttf_parser::Face::parse(KAI, 0).unwrap();
        let missing: Vec<char> = han_in_sources()
            .into_iter()
            .filter(|c| font.glyph_index(*c).is_none())
            .collect();
        assert!(missing.is_empty(), "phông thiếu chữ: {missing:?}");
    }

    #[test]
    fn the_bundled_font_keeps_its_copyright_and_license_notice() {
        let font = ttf_parser::Face::parse(KAI, 0).unwrap();
        let names: Vec<String> = font
            .names()
            .into_iter()
            .filter_map(|n| n.to_string())
            .collect();
        assert!(names
            .iter()
            .any(|n| n.contains("Ministry of Digital Affairs")));
        assert!(names.iter().any(|n| n == KAI_FAMILY));
        let license = include_str!("../assets/kai-license.txt");
        assert!(license.contains("SIL OPEN FONT LICENSE Version 1.1"));
        assert!(license.contains("https://www.cns11643.gov.tw"));
    }

    #[test]
    fn the_theme_clock_numerals_have_their_font() {
        let db = database();
        assert!(db
            .faces()
            .any(|face| face.families.iter().any(|(name, _)| name == "Charmonman")));
        for family in ["Palatino Linotype", "Times New Roman"] {
            assert!(
                db.faces()
                    .any(|face| face.families.iter().any(|(name, _)| name == family)),
                "{family}"
            );
        }
        let svg = crate::skins::svg(
            "qinglu",
            lunar_core::config::Theme::Light,
            crate::skins::Picture::Clock,
        )
        .unwrap();
        for numeral in [">12</text>", ">3</text>", ">6</text>", ">9</text>"] {
            assert!(svg.contains(numeral), "thiếu số {numeral}");
        }
    }

    #[test]
    fn han_text_is_drawn_by_resvg_with_the_bundled_font() {
        use resvg::{tiny_skia, usvg};
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><text x="32" y="32" font-family="{KAI_FAMILY}" font-size="40" text-anchor="middle" dominant-baseline="central" fill="#000">春</text></svg>"##
        );
        let fonts = resolver();
        let resolvers = usvg::Resolvers {
            font: fonts.as_ref(),
            ..usvg::Resolvers::default()
        };
        let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &resolvers).unwrap();
        let mut pixmap = tiny_skia::Pixmap::new(64, 64).unwrap();
        resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
        let inked = pixmap.pixels().iter().filter(|p| p.alpha() > 0).count();
        assert!(inked > 100, "chữ Hán không được vẽ ({inked} điểm ảnh)");
    }
}
