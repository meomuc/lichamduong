//! PROTOTYPE BỎ ĐI: ticket wayfinder 05. Ba cách vẽ mặt La Kinh:
//! A = resvg dựng ảnh, B = đường nét đổ vào `Path` của Slint, C = chỉ `Path` + `Text` của Slint.
//!
//! Không tham số: mở cả ba cạnh nhau (Esc để thoát). `a` | `b` | `c`: chỉ mở một cái (để đo).
//! `--fast`: thời gian trôi nhanh 600 lần để xem hai vòng quay.

use std::f64::consts::PI;
use std::fmt::Write;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use resvg::{tiny_skia, usvg};
use slint::{Model, ModelRc, VecModel};

type Fonts = Arc<usvg::FontdbResolver>;

slint::slint! {
    #[edition = "1.19"]
    export struct Shape { commands: string, fill: color, line: color, width: float }
    export struct Label { x: float, y: float, text: string, tint: color, size: float, bold: bool, serif: bool }

    // Kim: đa giác tính góc ngay trong Slint, khung chỉ rộng bằng cây kim để vùng vẽ lại nhỏ.
    component Hand inherits Path {
        in property <float> turn;
        in property <float> tip;
        in property <float> tail;
        in property <float> half;
        in property <length> unit;
        property <float> sin: Math.sin(root.turn * 1deg);
        property <float> cos: Math.cos(root.turn * 1deg);
        property <float> x1: 160 + root.tip * root.sin;
        property <float> y1: 160 - root.tip * root.cos;
        property <float> x2: 160 - root.tail * root.sin;
        property <float> y2: 160 + root.tail * root.cos;
        property <float> left: min(root.x1, root.x2) - 4;
        property <float> top: min(root.y1, root.y2) - 4;
        property <float> wide: abs(root.x1 - root.x2) + 8;
        property <float> high: abs(root.y1 - root.y2) + 8;
        x: root.left * root.unit;
        y: root.top * root.unit;
        width: root.wide * root.unit;
        height: root.high * root.unit;
        viewbox-x: root.left;
        viewbox-y: root.top;
        viewbox-width: root.wide;
        viewbox-height: root.high;
        MoveTo { x: root.x1; y: root.y1; }
        LineTo { x: 160 + root.half * root.cos; y: 160 + root.half * root.sin; }
        LineTo { x: root.x2 + root.half * root.cos; y: root.y2 + root.half * root.sin; }
        LineTo { x: root.x2 - root.half * root.cos; y: root.y2 - root.half * root.sin; }
        LineTo { x: 160 - root.half * root.cos; y: 160 - root.half * root.sin; }
        Close {}
    }

    export component Clock inherits Window {
        in property <string> caption;
        in property <image> picture;
        in property <[Shape]> shapes;
        in property <[Label]> labels;
        in property <string> time;
        in property <float> hour;
        in property <float> minute;
        in property <float> second;
        callback quit();

        title: "Prototype 05";
        no-frame: true;
        always-on-top: true;
        background: transparent;
        width: 316px;
        height: 346px;
        forward-focus: keys;
        property <length> unit: 300px / 320;

        WindowMoveArea { }
        keys := FocusScope {
            key-pressed(event) => {
                if (event.text == Key.Escape) { root.quit(); }
                accept
            }
        }

        Rectangle {
            x: 8px;
            y: 8px;
            width: 300px;
            height: 300px;

            Image { width: parent.width; height: parent.height; source: root.picture; }

            for shape in root.shapes: Path {
                width: parent.width;
                height: parent.height;
                viewbox-width: 320;
                viewbox-height: 320;
                commands: shape.commands;
                fill: shape.fill;
                stroke: shape.line;
                stroke-width: shape.width * root.unit;
            }

            for label in root.labels: Text {
                x: label.x * root.unit - 30px;
                y: label.y * root.unit - 8px;
                width: 60px;
                height: 16px;
                text: label.text;
                color: label.tint;
                font-size: label.size * root.unit;
                font-weight: label.bold ? 700 : 400;
                font-family: label.serif ? "Cambria" : "Segoe UI";
                horizontal-alignment: center;
                vertical-alignment: center;
            }

            Text {
                y: parent.height * 0.63;
                width: parent.width;
                text: root.time;
                color: #eef0ea;
                font-family: "Bahnschrift";
                font-size: 26px;
                horizontal-alignment: center;
            }

            Hand { turn: root.hour; tip: 70; tail: 12; half: 3.5; unit: root.unit; fill: #eef0ea; }
            Hand { turn: root.minute; tip: 101; tail: 16; half: 2.4; unit: root.unit; fill: #eef0ea; }
            Hand { turn: root.second; tip: 106; tail: 30; half: 0.6; unit: root.unit; fill: #ef6a55; }
            Rectangle {
                width: 10 * root.unit;
                height: self.width;
                border-radius: self.width / 2;
                x: (parent.width - self.width) / 2;
                y: (parent.height - self.height) / 2;
                background: #ef6a55;
            }
        }

        Rectangle {
            y: 314px;
            x: 8px;
            width: 300px;
            height: 24px;
            border-radius: 6px;
            background: #f6f4ee;
            Text { text: root.caption; color: #1d1e1f; font-size: 12px; }
        }
    }
}

const DIAL: &str = "#101417";
const RIM: &str = "#7d6a43";
const INK: &str = "#eef0ea";
const ACCENT: &str = "#e5be6b";
const SECOND: &str = "#ef6a55";
const BRANCHES: [&str; 12] = ["Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi", "Thân", "Dậu", "Tuất", "Hợi"];
const TERMS: [&str; 24] = [
    "Xuân Phân", "Thanh Minh", "Cốc Vũ", "Lập Hạ", "Tiểu Mãn", "Mang Chủng", "Hạ Chí", "Tiểu Thử",
    "Đại Thử", "Lập Thu", "Xử Thử", "Bạch Lộ", "Thu Phân", "Hàn Lộ", "Sương Giáng", "Lập Đông",
    "Tiểu Tuyết", "Đại Tuyết", "Đông Chí", "Tiểu Hàn", "Đại Hàn", "Lập Xuân", "Vũ Thủy", "Kinh Trập",
];

/// Dữ liệu giả của một thời điểm: hoàng kinh Mặt Trời và giờ trong ngày.
#[derive(Clone, Copy)]
struct Moment {
    sun: f64,
    hours: f64,
}

impl Moment {
    fn term(&self) -> usize {
        (self.sun / 15.0) as usize % 24
    }
    fn branch(&self) -> usize {
        ((self.hours + 1.0) / 2.0) as usize % 12
    }
    fn branch_turn(&self) -> f64 {
        -self.hours * 15.0
    }
}

fn point(degrees: f64, radius: f64) -> (f64, f64) {
    let a = degrees * PI / 180.0;
    (160.0 + radius * a.sin(), 160.0 - radius * a.cos())
}

/// Cùng hình với `LuoPan.tsx` + `Ticks` của `Dial.tsx`.
fn face_svg(m: Moment) -> String {
    let mut s = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320" width="320" height="320" text-anchor="middle" font-family="Segoe UI">"#);
    let _ = write!(s, r#"<circle cx="160" cy="160" r="159" fill="{DIAL}" stroke="{RIM}" stroke-width="2"/>"#);
    let _ = write!(s, r#"<g transform="rotate({} 160 160)">"#, -m.sun);
    for (i, name) in TERMS.iter().enumerate() {
        let current = i == m.term();
        let ((x1, y1), (x2, y2)) = (point(i as f64 * 15.0, 130.0), point(i as f64 * 15.0, 157.0));
        let _ = write!(s, r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{RIM}" stroke-width="0.6" opacity="0.6"/>"#);
        let (opacity, fill, weight) = if current { (1.0, ACCENT, 700) } else { (0.45, INK, 400) };
        let _ = write!(s, r#"<g transform="rotate({} 160 160)" opacity="{opacity}" fill="{fill}">"#, i as f64 * 15.0 + 7.5);
        for (line, word) in name.split(' ').enumerate() {
            let _ = write!(s, r#"<text x="160" y="{}" font-size="8.5" font-weight="{weight}" dominant-baseline="central">{word}</text>"#, 12 + line * 10);
        }
        s.push_str("</g>");
    }
    s.push_str("</g>");
    let _ = write!(s, r#"<circle cx="160" cy="160" r="130" fill="none" stroke="{RIM}" stroke-width="0.75"/>"#);
    let _ = write!(s, r#"<g transform="rotate({} 160 160)" font-family="Cambria">"#, m.branch_turn());
    for (i, name) in BRANCHES.iter().enumerate() {
        let current = i == m.branch();
        if current {
            let ((x1, y1), (x2, y2)) = (point(i as f64 * 30.0 - 14.0, 119.0), point(i as f64 * 30.0 + 14.0, 119.0));
            let _ = write!(s, r#"<path d="M{x1:.2} {y1:.2}A119 119 0 0 1 {x2:.2} {y2:.2}" fill="none" stroke="{ACCENT}" stroke-width="20" opacity="0.18"/>"#);
        }
        let (opacity, size, weight, fill) = if current { (1.0, 13, 700, ACCENT) } else { (0.55, 11, 400, INK) };
        let _ = write!(s, r#"<g transform="rotate({} 160 160)" opacity="{opacity}"><text x="160" y="41" font-size="{size}" font-weight="{weight}" fill="{fill}" dominant-baseline="central">{name}</text></g>"#, i * 30);
    }
    s.push_str("</g>");
    let _ = write!(s, r#"<circle cx="160" cy="160" r="108" fill="none" stroke="{RIM}" stroke-width="0.75" opacity="0.8"/>"#);
    let _ = write!(s, r#"<path d="M154 0H166L160 10Z" fill="{SECOND}"/>"#);
    let _ = write!(s, r#"<text x="160" y="106" font-size="13" fill="{ACCENT}" font-family="Cambria" dominant-baseline="central">Hoàng Đạo</text>"#);
    for minute in 0..60 {
        let hour = minute % 5 == 0;
        let ((x1, y1), (x2, y2)) = (point(minute as f64 * 6.0, if hour { 96.0 } else { 101.0 }), point(minute as f64 * 6.0, 105.0));
        let (width, opacity) = if hour { (1.8, 0.75) } else { (0.7, 0.4) };
        let _ = write!(s, r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{INK}" stroke-width="{width}" opacity="{opacity}"/>"#);
    }
    s.push_str("</svg>");
    s
}

fn fonts() -> Fonts {
    Arc::new(usvg::FontdbResolver::new(|| {
        let mut db = usvg::fontdb::Database::new();
        for file in ["segoeui.ttf", "segoeuib.ttf", "cambria.ttc", "cambriab.ttf"] {
            let _ = db.load_font_file(format!("C:/Windows/Fonts/{file}"));
        }
        db
    }))
}

fn parse(m: Moment, db: Option<&Fonts>) -> usvg::Tree {
    let mut resolvers = usvg::Resolvers::default();
    if let Some(db) = db {
        resolvers.font = db.as_ref();
    }
    usvg::Tree::from_str(&face_svg(m), &usvg::Options::default(), &resolvers).expect("SVG của prototype")
}

/// A: dựng ảnh đúng cỡ điểm ảnh thật.
fn picture(m: Moment, db: &Fonts, pixels: u32) -> slint::Image {
    let tree = parse(m, Some(db));
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(pixels, pixels);
    let mut target = tiny_skia::PixmapMut::from_bytes(buffer.make_mut_bytes(), pixels, pixels).expect("cỡ ảnh");
    let scale = pixels as f32 / 320.0;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut target);
    slint::Image::from_rgba8_premultiplied(buffer)
}

fn tint(paint: &usvg::Paint, alpha: f32) -> slint::Color {
    match paint {
        usvg::Paint::Color(c) => slint::Color::from_argb_u8((alpha * 255.0).round() as u8, c.red, c.green, c.blue),
        _ => slint::Color::default(),
    }
}

/// B: duyệt cây SVG, gom các nét liền nhau cùng màu vào một `Path`.
fn collect(group: &usvg::Group, alpha: f32, out: &mut Vec<Shape>) {
    let alpha = alpha * group.opacity().get();
    for node in group.children() {
        match node {
            usvg::Node::Group(inner) => collect(inner, alpha, out),
            usvg::Node::Text(text) => collect(text.flattened(), alpha, out),
            usvg::Node::Path(path) => {
                let Some(data) = path.data().clone().transform(path.abs_transform()) else { continue };
                let mut shape = Shape::default();
                if let Some(fill) = path.fill() {
                    shape.fill = tint(fill.paint(), alpha * fill.opacity().get());
                }
                if let Some(stroke) = path.stroke() {
                    shape.line = tint(stroke.paint(), alpha * stroke.opacity().get());
                    shape.width = stroke.width().get();
                }
                let mut commands = String::new();
                for segment in data.segments() {
                    use tiny_skia::PathSegment::*;
                    let _ = match segment {
                        MoveTo(p) => write!(commands, "M{:.2} {:.2}", p.x, p.y),
                        LineTo(p) => write!(commands, "L{:.2} {:.2}", p.x, p.y),
                        QuadTo(a, p) => write!(commands, "Q{:.2} {:.2} {:.2} {:.2}", a.x, a.y, p.x, p.y),
                        CubicTo(a, b, p) => write!(commands, "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}", a.x, a.y, b.x, b.y, p.x, p.y),
                        Close => write!(commands, "Z"),
                    };
                }
                match out.last_mut() {
                    Some(last) if last.fill == shape.fill && last.line == shape.line && last.width == shape.width => {
                        last.commands = format!("{}{commands}", last.commands).into();
                    }
                    _ => {
                        shape.commands = commands.into();
                        out.push(shape);
                    }
                }
            }
            usvg::Node::Image(_) => {}
        }
    }
}

fn shapes(m: Moment, db: Option<&Fonts>) -> Vec<Shape> {
    let mut out = Vec::new();
    collect(parse(m, db).root(), 1.0, &mut out);
    out
}

/// C: nét vẽ lấy từ SVG đã bỏ chữ, chữ là `Text` đứng thẳng đặt quanh vòng.
fn upright(m: Moment) -> (Vec<Shape>, Vec<Label>) {
    // Không nạp phông nên usvg bỏ qua chữ, chỉ còn nét.
    let strokes = shapes(m, None);
    let rgb = |hex: &str, alpha: f32| {
        let v = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
        slint::Color::from_argb_u8((alpha * 255.0) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8)
    };
    let label = |degrees: f64, radius: f64, text: &str, tint, size, bold, serif| {
        let (x, y) = point(degrees, radius);
        Label { x: x as f32, y: y as f32, text: text.into(), tint, size, bold, serif }
    };
    let mut labels = Vec::new();
    for (i, name) in TERMS.iter().enumerate() {
        let current = i == m.term();
        let color = if current { rgb(ACCENT, 1.0) } else { rgb(INK, 0.45) };
        let degrees = i as f64 * 15.0 + 7.5 - m.sun;
        for (line, word) in name.split(' ').enumerate() {
            // Hai chữ xếp trên dưới theo màn hình, không theo bán kính.
            let mut item = label(degrees, 143.0, word, color, 8.0, current, false);
            item.y += line as f32 * 8.5 - 4.25;
            labels.push(item);
        }
    }
    for (i, name) in BRANCHES.iter().enumerate() {
        let current = i == m.branch();
        let color = if current { rgb(ACCENT, 1.0) } else { rgb(INK, 0.55) };
        labels.push(label(i as f64 * 30.0 + m.branch_turn(), 119.0, name, color, if current { 13.0 } else { 11.0 }, current, true));
    }
    labels.push(label(0.0, 54.0, "Hoàng Đạo", rgb(ACCENT, 1.0), 13.0, false, true));
    (strokes, labels)
}

/// Giờ địa phương giả lập (UTC+7) tính bằng giây trong ngày.
fn local_seconds() -> f64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    (since.as_secs_f64() + 7.0 * 3600.0) % 86400.0
}

fn rebuild(clock: &Clock, variant: char, m: Moment, db: &Fonts) {
    let start = Instant::now();
    let name = match variant {
        'a' => {
            let pixels = (300.0 * clock.window().scale_factor()).round() as u32;
            clock.set_picture(picture(m, db, pixels));
            "A · ảnh resvg"
        }
        'b' => {
            clock.set_shapes(ModelRc::new(VecModel::from(shapes(m, Some(db)))));
            "B · đường nét → Path"
        }
        _ => {
            let (strokes, labels) = upright(m);
            clock.set_shapes(ModelRc::new(VecModel::from(strokes)));
            clock.set_labels(ModelRc::new(VecModel::from(labels)));
            "C · chữ đứng thẳng"
        }
    };
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    println!("{variant}: dựng mặt {ms:.1}ms, {} Path, {} Text", clock.get_shapes().row_count(), clock.get_labels().row_count());
    clock.set_caption(format!("{name} · dựng {ms:.1}ms").into());
}

fn main() -> Result<(), slint::PlatformError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let speed = if args.iter().any(|a| a == "--fast") { 600.0 } else { 1.0 };
    let only: Vec<char> = args.iter().filter_map(|a| a.chars().next()).filter(|c| "abc".contains(*c)).collect();
    let variants = if only.is_empty() { vec!['a', 'b', 'c'] } else { only };

    let db = fonts();
    let mut clocks = Vec::new();
    for (index, &variant) in variants.iter().enumerate() {
        let clock = Clock::new()?;
        clock.on_quit(|| {
            let _ = slint::quit_event_loop();
        });
        clock.show()?;
        clock.window().set_position(slint::LogicalPosition::new(40.0 + 330.0 * index as f32, 120.0));
        clocks.push((variant, clock));
    }

    let start = local_seconds();
    let began = Instant::now();
    let mut built = i64::MIN;
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(16), move || {
        let seconds = start + began.elapsed().as_secs_f64() * speed;
        let minute = (seconds / 60.0) as i64;
        let tick = (seconds / speed * 60.0).floor() / 60.0;
        for (variant, clock) in &clocks {
            // Mặt chỉ đổi theo phút, như bản web.
            if minute != built {
                let m = Moment { sun: 259.0 + (seconds - start) / 86400.0, hours: (seconds / 3600.0) % 24.0 };
                rebuild(clock, *variant, m, &db);
            }
            clock.set_second((tick % 60.0 * 6.0) as f32);
            clock.set_minute(((seconds % 3600.0 / 3600.0 * 720.0).floor() / 2.0) as f32);
            clock.set_hour(((seconds % 43200.0 / 43200.0 * 720.0).floor() / 2.0) as f32);
            let whole = seconds as u64 % 86400;
            clock.set_time(format!("{:02}:{:02}:{:02}", whole / 3600, whole / 60 % 60, whole % 60).into());
        }
        built = minute;
    });

    slint::run_event_loop_until_quit()
}
