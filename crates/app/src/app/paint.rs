//! Đổ bảng màu, hoa văn, icon và hộp thoại của theme vào global `Theme` của một cửa sổ.

use super::{color, ALARM_THEME, SETTINGS_THEME};
use crate::{theme, AlarmLook, Art, IconSet, IconShape, Marks, Palette, Theme};
use lunar_core::config::{Look, Theme as ConfigTheme};
use lunar_core::session::Session;
use slint::SharedString;

/// Cửa sổ Cài đặt luôn mặc theme này.
const SETTINGS_SKIN: &str = "bloc";

/// Theme và chế độ màu của cửa sổ `key`.
fn look_for<'a>(session: &'a Session, key: &str) -> (&'a str, Look) {
    let current = session.config().appearance.skin.as_str();
    let own = session.config().widget(key).is_some()
        || (key == ALARM_THEME && crate::skins::dialog(current).is_some());
    if own {
        (current, session.look())
    } else if key == SETTINGS_THEME {
        let mut look = session.config().look_of(SETTINGS_SKIN);
        // Cài đặt sáng hay tối theo theme đang chọn; Trong mờ không dùng cho cửa sổ thường.
        look.theme = match session.look().theme {
            ConfigTheme::Dark => ConfigTheme::Dark,
            _ => ConfigTheme::Light,
        };
        (SETTINGS_SKIN, look)
    } else {
        ("modern", session.config().simple_look())
    }
}

/// Đẩy bảng màu, Kích thước và Cỡ chữ của widget `key` (rỗng là cửa sổ không có màu riêng) vào `Theme`.
pub(super) fn push_theme(theme: &Theme<'_>, session: &Session, key: &str) {
    let custom = session.config().widget(key);
    let (skin, look) = look_for(session, key);
    let c = theme::skin_colors(
        skin,
        look.theme,
        &look.accent,
        custom.and_then(|w| w.background.as_deref()),
        custom.and_then(|w| w.text_color.as_deref()),
    );
    if let Some(widget) = custom {
        theme.set_scale(session.font_scale(key) as f32);
        theme.set_zoom(session.zoom(key) as f32);
        theme.set_user_width(widget.user_width.unwrap_or(0) as f32);
        let height = widget.user_height.filter(|_| !widget.auto_height);
        theme.set_user_height(height.unwrap_or(0) as f32);
    }
    let custom_background = custom.is_some_and(|w| w.background.is_some());
    push_art(theme, skin, look.theme, &c, custom_background);
    // Tranh chỉ dựng cho widget dùng tới, để không tốn bộ nhớ vô ích.
    let picture = |wanted: &str, picture| {
        if key == wanted {
            crate::skins::image(skin, look.theme, picture, session.zoom(key))
        } else {
            slint::Image::default()
        }
    };
    theme.set_scene(picture("tearoff", crate::skins::Picture::Scene));
    theme.set_hills(picture("calendar", crate::skins::Picture::Hills));
    if key == ALARM_THEME {
        push_alarm(theme, session, skin, look.theme, &c);
    }
    push_icons(theme, skin);
    push_marks(theme, skin);
    push_palette(theme, &c);
}

/// Hộp thoại nhắc nhở riêng của theme; theme không có thì giữ hộp thoại chung.
fn push_alarm(
    theme: &Theme<'_>,
    session: &Session,
    skin: &str,
    mode: ConfigTheme,
    c: &theme::Colors,
) {
    let Some(dialog) = crate::skins::dialog(skin) else {
        return;
    };
    let picture = |picture| crate::skins::image(skin, mode, picture, session.zoom(ALARM_THEME));
    let (primary, on_primary, frame) = theme::dialog_paint(skin, mode, c);
    theme.set_alarm(AlarmLook {
        frameless: true,
        plaque: dialog.plaque,
        banner: picture(crate::skins::Picture::AlarmBanner),
        banner_height: dialog.banner_height,
        dial: picture(crate::skins::Picture::AlarmDial),
        dial_width: dialog.dial.0,
        dial_height: dialog.dial.1,
        time_at: dialog.time_at,
        time_size: dialog.time_size,
        primary: color(primary),
        on_primary: color(on_primary),
        frame: color(frame),
    });
}

fn push_marks(theme: &Theme<'_>, skin: &str) {
    let marks = theme::skin_marks(skin);
    theme.set_marks(Marks {
        selected: marks.selected.as_str().into(),
        today: marks.today.as_str().into(),
        good: marks.good.as_str().into(),
        bad: marks.bad.as_str().into(),
        reminder: marks.reminder.as_str().into(),
    });
}

fn push_palette(theme: &Theme<'_>, c: &theme::Colors) {
    theme.set_colors(Palette {
        paper: color(c.paper),
        surface: color(c.surface),
        line: color(c.line),
        edge: color(c.edge),
        ink: color(c.ink),
        muted: color(c.muted),
        accent: color(c.accent),
        on_accent: color(c.on_accent),
        gold: color(c.gold),
        red: color(c.red),
        green: color(c.green),
        band: color(c.band),
        ring: color(c.ring),
    });
}

/// Hình dạng và hoa văn của theme; màu nét gáy lấy từ bảng màu đang dùng.
fn push_art(
    theme: &Theme<'_>,
    skin: &str,
    mode: ConfigTheme,
    colors: &theme::Colors,
    custom_background: bool,
) {
    let art = theme::skin_art(skin);
    theme.set_flat(art.flat);
    theme.set_ornaments(art.ornaments);
    theme.set_serif(art.serif.into());
    theme.set_sans(art.sans.into());
    theme.set_display_font(art.display.into());
    theme.set_boost(art.boost);
    let [sm, md, lg] = art.radius;
    theme.set_radius_base_sm(sm);
    theme.set_radius_base_md(md);
    theme.set_radius_base_lg(lg);
    let gold = art.band_gold_in_dark && mode == ConfigTheme::Dark;
    let own = theme::drawn_paint(skin, mode, colors);
    let [mark_detail, mark_best, mark_age] = art.section_marks.map(SharedString::from);
    let [corner_tl, corner_tr, corner_bl, corner_br] = art.corners.map(SharedString::from);
    theme.set_art(Art {
        band: art.band.into(),
        band_ink: color(if art.band_ink_gold {
            own.icon_gold
        } else {
            theme::band_ink(colors, gold, custom_background)
        }),
        header_band: art.header_band,
        watermark: art.watermark.into(),
        watermark_box_w: art.watermark_box[0],
        watermark_box_h: art.watermark_box[1],
        watermark_w: art.watermark_size[0],
        watermark_h: art.watermark_size[1],
        watermark_opacity: art.watermark_opacity,
        grid_opacity: art.grid_opacity,
        halo: art.halo,
        divider: art.divider.into(),
        cloud: art.cloud.into(),
        cloud_width: art.cloud_width,
        cloud_gold: art.cloud_gold,
        nav_left: art.nav_left.into(),
        nav_right: art.nav_right.into(),
        mark_detail,
        mark_best,
        mark_age,
        section_box: art.section_box,
        drawn: art.drawn,
        band_filled: art.band_filled,
        frame: art.frame,
        header_bar: art.header_bar,
        header_top: color(own.header_top),
        header_bottom: color(own.header_bottom),
        header_ink: color(own.header_ink),
        icon_gold: color(own.icon_gold),
        today_fill: color(own.today_fill),
        today_line: color(own.today_line),
        today_text: color(own.today_text),
        ring_selected: art.ring_selected,
        selected_tint: color(own.selected_tint),
        disc: art.disc,
        disc_detail: color(own.discs[0]),
        disc_best: color(own.discs[1]),
        disc_age: color(own.discs[2]),
        disc_ink: color(own.disc_ink),
        disc_round: art.disc_round,
        corner_tl,
        corner_tr,
        corner_bl,
        corner_br,
        today_width: art.today_width,
        turn: art.turn && crate::win::animations_enabled(),
    });
}
/// Bộ icon riêng của theme; theme khác nhận bộ rỗng, tức là dùng Lucide.
fn push_icons(theme: &Theme<'_>, skin: &str) {
    let shape = |name| {
        let icon = crate::skins::icon(skin, name);
        IconShape {
            line: icon.line.into(),
            solid: icon.solid.into(),
            gold: icon.gold.into(),
        }
    };
    theme.set_icons(IconSet {
        pin: shape("pin"),
        minus: shape("minus"),
        plus: shape("plus"),
        x: shape("x"),
        down: shape("down"),
        right: shape("right"),
        refresh: shape("refresh"),
        bell: shape("bell"),
        bell_off: shape("bell-off"),
        clock: shape("clock"),
        nav_left: shape("nav-left"),
        nav_right: shape("nav-right"),
    });
}
