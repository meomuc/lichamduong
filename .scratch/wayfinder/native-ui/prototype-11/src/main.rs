//! PROTOTYPE BỎ ĐI: ticket wayfinder 11. Hiện phông đã cắt qua Slint và qua resvg.
use resvg::{tiny_skia, usvg};

slint::include_modules!();

const KAI: &[u8] = include_bytes!("../kai.ttf");
const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="600" height="125">
<text x="0" y="52" font-family="TW-Kai" font-size="44" fill="#0f172a">子丑寅卯辰巳午未申酉戌亥</text>
<text x="0" y="110" font-family="TW-Kai" font-size="44" fill="#8a5406">驚蟄 穀雨 霜降 望 朔</text></svg>"##;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Chỉ nạp phông đóng kèm: chữ nào hiện được là do nó.
    let fonts = usvg::FontdbResolver::new(|| {
        let mut db = usvg::fontdb::Database::new();
        db.load_font_data(KAI.to_vec());
        db
    });
    let resolvers = usvg::Resolvers { font: &fonts, ..Default::default() };
    let tree = usvg::Tree::from_str(SVG, &usvg::Options::default(), &resolvers)?;
    let mut pixmap = tiny_skia::Pixmap::new(600, 125).ok_or("pixmap")?;
    resvg::render(&tree, tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(pixmap.data(), 600, 125);

    let ui = Main::new()?;
    ui.set_from_resvg(slint::Image::from_rgba8_premultiplied(buffer));
    ui.show()?;
    ui.window().set_position(slint::LogicalPosition::new(0.0, 0.0));
    ui.run()?;
    Ok(())
}
