//! PROTOTYPE BỎ ĐI: ticket wayfinder 04.
//! Mặc định mở 4 Widget trong suốt và cửa sổ gõ thử. `--measure` chỉ mở 4 Widget để đo bộ nhớ.

slint::slint! {
    #[edition = "1.19"]
    import { LineEdit, TextEdit } from "std-widgets.slint";

    component Seal inherits Rectangle {
        in property <[string]> chars;
        in property <string> family;
        width: 44px;
        height: 44px;
        background: #a93223;
        border-radius: 3px;
        Rectangle {
            width: parent.width - 4px;
            height: parent.height - 4px;
            border-width: 1px;
            border-color: #fbf6ee;
            VerticalLayout {
                alignment: center;
                for c in root.chars: Text {
                    text: c;
                    color: #fbf6ee;
                    font-family: root.family;
                    font-size: root.chars.length > 1 ? 15px : 24px;
                    horizontal-alignment: center;
                }
            }
        }
    }

    component SealRow inherits HorizontalLayout {
        in property <string> family;
        spacing: 8px;
        alignment: start;
        Seal { chars: ["望"]; family: root.family; }
        Seal { chars: ["朔"]; family: root.family; }
        Seal { chars: ["春", "分"]; family: root.family; }
        Seal { chars: ["驚", "蟄"]; family: root.family; }
        Seal { chars: ["穀", "雨"]; family: root.family; }
    }

    component Sample inherits Text {
        color: #1d1e1f;
        wrap: word-wrap;
        font-family: "Segoe UI Variable Text";
        font-size: 13px;
    }

    export component Widget inherits Window {
        in property <int> kind;
        title: "Prototype 04 Widget";
        no-frame: true;
        always-on-top: true;
        background: transparent;
        width: 330px;
        height: 300px;

        Rectangle {
            background: #f6f4eef2;
            border-radius: 12px;
            VerticalLayout {
                padding: 14px;
                spacing: 6px;
                alignment: start;

                // 0: phông giao diện ở các cỡ chữ của app.
                if root.kind == 0: Sample { text: "11 · Ất Tỵ, tháng Mười, Đại Tuyết — nghỉ lễ"; font-size: 11px; }
                if root.kind == 0: Sample { text: "13 · Giỗ ông nội, nhớ mua hương hoa quả"; }
                if root.kind == 0: Sample { text: "15 · Đường xuống thuyền, nghĩa vợ chồng"; font-size: 15px; font-weight: 600; }
                if root.kind == 0: Sample { text: "17 · Ẳ Ẵ Ặ Ể Ễ Ệ Ỗ Ộ Ỡ Ợ Ữ Ự ỷ ỹ ỵ"; font-size: 17px; }
                if root.kind == 0: Sample { text: "11 28 30"; font-size: 96px; font-family: "Cambria"; color: #a93223; wrap: no-wrap; }
                if root.kind == 0: Sample { text: "Cambria · Thứ Sáu, Nguyệt Đức Hoàng Đạo"; font-family: "Cambria"; font-size: 15px; }

                // 1: ấn chương và chữ dọc, so ba phông Hán.
                if root.kind == 1: Sample { text: "SimSun"; }
                if root.kind == 1: SealRow { family: "SimSun"; }
                if root.kind == 1: Sample { text: "DFKai-SB (khải thư)"; }
                if root.kind == 1: SealRow { family: "DFKai-SB"; }
                if root.kind == 1: Sample { text: "Microsoft YaHei"; }
                if root.kind == 1: SealRow { family: "Microsoft YaHei"; }

                // 2: 24 tiết khí (gồm chữ phồn thể) và can chi.
                if root.kind == 2: Sample { text: "春分 清明 穀雨 立夏 小滿 芒種 夏至 小暑 大暑 立秋 處暑 白露 秋分 寒露 霜降 立冬 小雪 大雪 冬至 小寒 大寒 立春 雨水 驚蟄"; font-family: "SimSun"; font-size: 19px; }
                if root.kind == 2: Sample { text: "甲乙丙丁戊己庚辛壬癸 子丑寅卯辰巳午未申酉戌亥"; font-family: "SimSun"; font-size: 19px; }
                if root.kind == 2: Sample { text: "Không chỉ định phông Hán (Slint tự chọn):"; }
                if root.kind == 2: Sample { text: "節 望 朔 驚蟄 鼠牛虎兔龍蛇馬羊猴雞狗豬"; font-size: 19px; }

                // 3: chữ trộn Việt + Hán trên một dòng.
                if root.kind == 3: Sample { text: "Ngày Rằm 望 · tiết Đại Tuyết 大雪"; font-size: 15px; }
                if root.kind == 3: Sample { text: "乙巳 Ất Tỵ · 丁亥 Đinh Hợi"; font-size: 17px; }
                if root.kind == 3: HorizontalLayout {
                    spacing: 10px;
                    alignment: start;
                    for c in ["子", "丑", "寅", "卯"]: Sample { text: c; font-size: 44px; font-family: "DFKai-SB"; }
                }
            }
        }
    }

    export component Typing inherits Window {
        in property <string> target;
        callback inspect(string) -> string;
        property <string> line-report: "(chưa gõ)";
        property <string> area-report: "(chưa gõ)";
        property <string> raw-report: "(chưa gõ)";

        title: "Prototype 04: gõ thử (đóng cửa sổ này để thoát)";
        preferred-width: 640px;
        preferred-height: 620px;
        default-font-family: "Segoe UI Variable Text";
        default-font-size: 14px;

        VerticalLayout {
            padding: 16px;
            spacing: 8px;
            Text { text: "Gõ lại câu mẫu bằng bộ gõ bạn đang dùng (gõ tay, đừng dán):"; }
            Text { text: root.target; wrap: word-wrap; font-size: 17px; font-weight: 600; }

            Text { text: "1. Ô một dòng"; }
            LineEdit { edited(t) => { root.line-report = root.inspect(t); } }
            Text { text: root.line-report; wrap: word-wrap; }

            Text { text: "2. Ô nhiều dòng: thử thêm bôi đen, sửa giữa câu, Home/End, dán"; wrap: word-wrap; }
            TextEdit { height: 100px; wrap: word-wrap; edited(t) => { root.area-report = root.inspect(t); } }
            Text { text: root.area-report; wrap: word-wrap; }

            Text { text: "3. Ô tự vẽ (kiểu app sẽ dùng cho theme)"; }
            Rectangle {
                height: 34px;
                border-width: 1px;
                border-color: raw.has-focus ? #a93223 : #bcb8ac;
                border-radius: 6px;
                raw := TextInput {
                    x: 8px;
                    width: parent.width - 16px;
                    height: parent.height;
                    vertical-alignment: center;
                    single-line: true;
                    edited => { root.raw-report = root.inspect(self.text); }
                }
            }
            Text { text: root.raw-report; wrap: word-wrap; }
            Rectangle { vertical-stretch: 1; }
        }
    }
}

const TARGET: &str = "Giỗ ông nội ở quê: Hoàng, Quỳnh, Khuyến đừng quên đường xuống thuyền, nghiêng nghĩa vợ chồng.";

/// Báo khớp câu mẫu hay lệch ở đâu, có dấu tổ hợp không, và mã của vài ký tự cuối.
fn describe(text: &str) -> String {
    let typed: Vec<char> = text.chars().collect();
    let wanted: Vec<char> = TARGET.chars().collect();
    let verdict = if typed == wanted {
        "KHỚP câu mẫu".to_string()
    } else if wanted.starts_with(&typed) {
        "đang khớp".to_string()
    } else {
        let at = typed.iter().zip(&wanted).take_while(|(a, b)| a == b).count();
        format!("LỆCH từ ký tự thứ {}", at + 1)
    };
    let combining = typed.iter().filter(|c| ('\u{300}'..='\u{36f}').contains(*c)).count();
    let tail: Vec<String> = typed.iter().skip(typed.len().saturating_sub(6)).map(|c| format!("{:04X}", *c as u32)).collect();
    format!("{verdict} · {} ký tự · {combining} dấu tổ hợp · mã cuối: {}", typed.len(), tail.join(" "))
}

fn main() -> Result<(), slint::PlatformError> {
    let measure = std::env::args().any(|a| a == "--measure");

    let mut widgets = Vec::new();
    for kind in 0..4 {
        let widget = Widget::new()?;
        widget.set_kind(kind);
        widget.show()?;
        let (column, row) = (kind % 2, kind / 2);
        widget.window().set_position(slint::LogicalPosition::new(20.0 + 340.0 * column as f32, 20.0 + 310.0 * row as f32));
        widgets.push(widget);
    }

    let _typing = if measure {
        None
    } else {
        let typing = Typing::new()?;
        typing.set_target(TARGET.into());
        typing.on_inspect(|text| describe(&text).into());
        typing.window().on_close_requested(|| {
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
        typing.show()?;
        typing.window().set_position(slint::LogicalPosition::new(720.0, 20.0));
        Some(typing)
    };

    slint::run_event_loop_until_quit()
}
