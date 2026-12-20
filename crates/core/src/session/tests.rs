use super::*;
use crate::config::Theme;

fn at(y: i32, m: u32, d: u32, h: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(y, m, d)
        .unwrap()
        .and_hms_opt(h, 0, 0)
        .unwrap()
}

fn open(dir: &tempfile::TempDir) -> Session {
    Session::open(Env {
        now: at(2026, 12, 12, 9),
        data_dir: dir.path().to_path_buf(),
        scale: 1.0,
    })
}

#[test]
fn a_damaged_settings_file_still_lets_widgets_be_hidden_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("settings.json"), "{ hỏng").unwrap();
    let mut session = open(&dir);
    let changes = session.set_visible("tearoff", false).unwrap();
    assert!(changes.widgets);
    assert!(!session.config().widgets.tearoff.visible);
    assert!(session.config_error().is_some());
    let groups = session.settings_page(Tab::General, "tearoff", false);
    let note = &groups[0].rows[0];
    assert!(note.label.contains("settings.json"), "{}", note.label);
}

#[test]
fn changing_the_theme_or_dark_mode_refreshes_the_tray_marks() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.set_skin("zen").unwrap().tray);
    assert!(session.toggle_dark().unwrap().tray);
}

#[test]
fn opens_on_today_and_shows_its_sheet() {
    let dir = tempfile::tempdir().unwrap();
    let session = open(&dir);
    assert_eq!(session.selected(), session.today());
    let sheet = session.sheet();
    assert_eq!(sheet.day, "12");
    assert_eq!(sheet.weekday, "Thứ Bảy");
}

#[test]
fn stepping_a_day_reports_the_change_and_new_data() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let revision = session.revision();
    let changes = session.step_day(1);
    assert_eq!(
        changes,
        Changes {
            selection: true,
            ..Changes::default()
        }
    );
    assert_eq!(session.sheet().day, "13");
    assert!(session.revision() > revision);
    assert!(session.step_day(-1).selection);
    assert_eq!(session.sheet().day, "12");
}

#[test]
fn choosing_the_same_or_an_unsupported_day_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(!session.select(session.selected()).any());
    let too_late = NaiveDate::from_ymd_opt(2200, 1, 1).unwrap();
    assert!(!session.select(too_late).any());
    assert_eq!(session.selected(), session.today());
    assert_eq!(session.revision(), 0);
}

#[test]
fn the_first_day_cannot_be_stepped_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.select(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap());
    assert!(!session.sheet().can_step_back);
    assert!(!session.step_day(-1).any());
}

#[test]
fn removing_the_birth_date_by_hand_also_removes_its_cached_lookups() {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("settings.json");
    std::fs::write(&settings, r#"{"general":{"birthDate":"1985-06-15"}}"#).unwrap();
    let mut session = open(&dir);
    assert!(
        session.config().general.birth_date.is_some(),
        "dữ liệu test sai dạng"
    );
    let cached = session.cache_dir().join("age-1985-06-15.json");
    std::fs::create_dir_all(session.cache_dir()).unwrap();
    std::fs::write(&cached, "{}").unwrap();

    std::fs::write(&settings, "{}").unwrap();
    let changes = session.reload_config().unwrap();
    assert!(!cached.exists());
    assert!(changes.sheet);
}

#[test]
fn lookups_left_over_without_a_birth_date_are_removed_on_start() {
    let dir = tempfile::tempdir().unwrap();
    let cached = open(&dir).cache_dir().join("age-1985-06-15.json");
    std::fs::create_dir_all(cached.parent().unwrap()).unwrap();
    std::fs::write(&cached, "{}").unwrap();
    open(&dir);
    assert!(!cached.exists());
}

#[test]
fn midnight_moves_a_sheet_that_was_on_today() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(!session.tick(at(2026, 12, 12, 23)).any());
    let changes = session.tick(at(2026, 12, 13, 0));
    assert_eq!(
        changes,
        Changes {
            selection: true,
            today: true,
            tray: true,
            reminders: true,
            calendar: true,
            sheet: true,
            ..Changes::default()
        }
    );
    assert_eq!(session.sheet().day, "13");
}

#[test]
fn midnight_leaves_a_sheet_that_was_on_another_day() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.step_day(5);
    let changes = session.tick(at(2026, 12, 13, 0));
    assert_eq!(
        changes,
        Changes {
            today: true,
            tray: true,
            reminders: true,
            calendar: true,
            sheet: true,
            ..Changes::default()
        }
    );
    assert_eq!(session.sheet().day, "17");
}

#[test]
fn a_theme_that_is_not_built_yet_shows_as_simple_and_keeps_the_saved_choice() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"taoist","looks":{"modern":{"theme":"dark","accent":"#166534"}}}}"##,
    )
    .unwrap();
    let session = open(&dir);
    let look = session.look();
    assert_eq!((look.theme, look.accent.as_str()), (Theme::Dark, "#166534"));
    assert_eq!(session.config().appearance.skin, "taoist");
}

#[test]
fn appearance_edits_on_an_unavailable_theme_go_to_simple_and_keep_the_skin_and_widgets() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"vajrayana"},"widgets":{"clock":{"visible":true},"reminder":{"visible":true}}}"##,
    )
    .unwrap();
    let mut session = open(&dir);
    let (changes, _) = session
        .settings_change("calendar", "appearance.theme", "glass")
        .unwrap();
    assert!(changes.look);
    assert_eq!(session.look().theme, Theme::Glass);
    assert_eq!(session.config().appearance.skin, "vajrayana");
    // Vẻ của theme đang chọn (vajrayana) không bị đụng tới; chỉ lựa chọn của Đơn giản đổi.
    assert_eq!(session.config().appearance.theme, Theme::Light);
    assert_eq!(
        session.config().appearance.looks["modern"].theme,
        Theme::Glass
    );
    assert!(session.config().widget("clock").unwrap().visible);
    assert!(session.config().widget("reminder").unwrap().visible);
    session
        .settings_change("calendar", "appearance.accent", "#A62C21")
        .unwrap();
    assert_eq!(session.look().accent, "#a62c21");
}

#[test]
fn a_built_theme_shows_its_own_look_while_settings_stays_simple() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r##"{"version":1,"appearance":{"theme":"dark","accent":"#4a5d4e","skin":"zen","looks":{"modern":{"theme":"light","accent":"#166534"}}}}"##,
    )
    .unwrap();
    let session = open(&dir);
    let look = session.look();
    assert_eq!((look.theme, look.accent.as_str()), (Theme::Dark, "#4a5d4e"));
    let simple = session.config().simple_look();
    assert_eq!(
        (simple.theme, simple.accent.as_str()),
        (Theme::Light, "#166534")
    );
}

#[test]
fn the_tray_switches_the_theme_and_its_dark_mode() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.set_skin("zen").unwrap().look);
    assert_eq!(session.config().appearance.skin, "zen");
    assert_eq!(session.look().accent, "#9c3d63");
    assert!(session.toggle_dark().unwrap().look);
    assert_eq!(session.look().theme, Theme::Dark);
    assert!(session.set_skin("taoist").is_err());
    assert!(session.set_skin("bloc").unwrap().look);
    assert_eq!(session.look().accent, "#1f4e79");
    session.set_skin("modern").unwrap();
    assert_eq!(session.look().theme, Theme::Light);
    session.set_skin("zen").unwrap();
    assert_eq!(session.look().theme, Theme::Dark);
}

#[test]
fn an_unavailable_clock_face_is_kept_while_the_page_offers_only_existing_ones() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r##"{"version":1,"clock":{"face":"bagua"}}"##,
    )
    .unwrap();
    let mut session = open(&dir);
    assert_eq!(session.config().clock.face, "bagua");
    let groups = session.settings_page(Tab::Widget, "clock", false);
    let face = groups
        .iter()
        .flat_map(|g| &g.rows)
        .find(|r| r.id == "clock.face")
        .unwrap();
    assert_eq!(face.selected, "");
    assert_eq!(face.options.len(), 3);
    assert!(face.hint.contains("Tối giản"));
    assert!(session
        .settings_change("clock", "clock.face", "bagua")
        .is_err());
    assert_eq!(session.config().clock.face, "bagua");
}

#[test]
fn removing_the_birth_date_also_removes_the_saved_age_lookups() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let cache = session.cache_dir();
    std::fs::create_dir_all(&cache).unwrap();
    session
        .settings_change("calendar", "birth", "15/06/1985")
        .unwrap();
    assert_eq!(
        session.config().general.birth_date.as_deref(),
        Some("1985-06-15")
    );
    std::fs::write(cache.join("age-abc.json"), "{}").unwrap();
    std::fs::write(cache.join("keep.json"), "{}").unwrap();
    let (changes, _) = session.settings_change("calendar", "birth", "").unwrap();
    assert!(changes.sheet);
    assert_eq!(session.config().general.birth_date, None);
    assert!(!cache.join("age-abc.json").exists());
    assert!(cache.join("keep.json").exists());
    assert!(session
        .settings_change("calendar", "birth", "31/02/1985")
        .is_err());
}

#[test]
fn a_missing_settings_file_is_created_with_the_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let session = open(&dir);
    assert!(dir.path().join("settings.json").exists());
    assert_eq!(session.look().theme, Theme::Light);
    assert!(session.config_error().is_none());
}

#[test]
fn switching_a_widget_off_and_on_is_saved_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.is_visible("tearoff"));
    let changes = session.set_visible("tearoff", false).unwrap();
    assert!(changes.widgets && changes.tray);
    assert!(!session.is_visible("tearoff"));
    // Ghi xuống đĩa: mở lại vẫn tắt.
    assert!(!open(&dir).is_visible("tearoff"));
    assert!(session.set_visible("tearoff", true).unwrap().widgets);
    // Đặt lại đúng giá trị thì không có gì đổi.
    assert!(!session.set_visible("tearoff", true).unwrap().any());
    assert!(session.set_visible("khác", true).is_err());
}

#[test]
fn show_all_and_hide_all_cover_every_widget() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.set_all_visible(false).unwrap();
    assert!(WIDGET_KEYS.iter().all(|key| !session.is_visible(key)));
    assert!(session.tray(false).widgets.iter().all(|w| !w.checked));
    session.set_all_visible(true).unwrap();
    assert!(WIDGET_KEYS.iter().all(|key| session.is_visible(key)));
}

#[test]
fn click_through_flips_for_all_widgets_and_shows_in_the_menu() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(!session.tray(false).click_through.checked);
    session.toggle_click_through().unwrap();
    assert!(session.tray(false).click_through.checked);
    session.toggle_click_through().unwrap();
    assert!(!session.config().any_click_through());
}

#[test]
fn the_tray_follows_the_reminders_and_the_autostart_state() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("reminders.json"),
        r#"[{"id":"a-0","title":"Họp","date":"2026-12-12","time":"15:00","repeat":"none","note":"","doneDates":[],"warnings":[0],"notified":[],"updatedAt":"2026-12-01T08:00:00"}]"#,
    )
    .unwrap();
    let session = open(&dir);
    let menu = session.tray(true);
    assert_eq!(menu.next.title, "Nhắc kế tiếp: 15:00 Họp");
    assert_eq!(menu.today_title, "Nhắc hôm nay (1)");
    assert!(menu.autostart.checked);
}

fn screen() -> Rect {
    Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    }
}

fn card(x: i32, y: i32) -> Rect {
    Rect {
        x,
        y,
        w: 356,
        h: 400,
    }
}

#[test]
fn a_dropped_position_is_written_and_read_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .config
        .update(json!({ "general": { "snap": false } }))
        .unwrap();
    let placed = session
        .finish_move("tearoff", card(700, 300), &[], &[screen()], 1.0)
        .unwrap();
    assert_eq!(placed, (700, 300));
    let again = open(&dir);
    assert_eq!(
        again.restore_position("tearoff", (356, 400), &[screen()]),
        Some((700, 300))
    );
}

#[test]
fn a_widget_dropped_near_a_screen_edge_snaps_leaving_the_gap() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    // Viền trong suốt 8px: thẻ sát mép (cách 8px) khi cửa sổ ở 0,0.
    let placed = session
        .finish_move("tearoff", card(3, 2), &[], &[screen()], 1.0)
        .unwrap();
    assert_eq!(placed, (0, 0));
    // Xa mép hơn khoảng hút thì giữ nguyên.
    let far = session
        .finish_move("tearoff", card(60, 70), &[], &[screen()], 1.0)
        .unwrap();
    assert_eq!(far, (60, 70));
}

#[test]
fn snapping_can_be_turned_off_and_its_reach_changed() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .config
        .update(json!({ "general": { "snap": false } }))
        .unwrap();
    assert_eq!(
        session
            .finish_move("tearoff", card(3, 2), &[], &[screen()], 1.0)
            .unwrap(),
        (3, 2)
    );
    session
        .config
        .update(json!({ "general": { "snap": true, "snapDistance": 20 } }))
        .unwrap();
    assert_eq!(
        session
            .finish_move("tearoff", card(15, 12), &[], &[screen()], 1.0)
            .unwrap(),
        (0, 0)
    );
}

#[test]
fn a_widget_snaps_beside_another_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let other = card(0, 0);
    let placed = session
        .finish_move("tearoff", card(350, 4), &[other], &[screen()], 1.0)
        .unwrap();
    // Hai thẻ cách nhau đúng khoảng viền: 356 - 8 = 348.
    assert_eq!(placed, (348, 0));
}

#[test]
fn a_position_off_every_screen_is_brought_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .config
        .update(json!({ "general": { "snap": false } }))
        .unwrap();
    session
        .finish_move("tearoff", card(5000, 5000), &[], &[screen()], 1.0)
        .unwrap();
    assert_eq!(
        session.restore_position("tearoff", (356, 400), &[screen()]),
        Some((40, 40))
    );
}

#[test]
fn a_finished_resize_is_saved_and_a_dragged_height_stops_following_the_content() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let changes = session
        .finish_resize("tearoff", (10, 20), Some(500), None, None)
        .unwrap();
    assert!(changes.look);
    let w = session.config().widget("tearoff").unwrap().clone();
    assert_eq!(
        (w.x, w.y, w.user_width, w.user_height),
        (10, 20, Some(500), None)
    );
    assert!(w.auto_height);
    session
        .finish_resize("tearoff", (10, 20), None, Some(700), None)
        .unwrap();
    let w = session.config().widget("tearoff").unwrap().clone();
    assert_eq!((w.user_width, w.user_height), (Some(500), Some(700)));
    assert!(!w.auto_height);
    session
        .finish_resize("clock", (0, 0), None, None, Some(50))
        .unwrap();
    assert_eq!(session.zoom("clock"), 0.5);
}

#[test]
fn zoom_and_font_scale_come_from_the_widget_settings() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .patch_widgets(&["tearoff"], json!({ "scale": 150, "fontScale": 85 }))
        .unwrap();
    assert_eq!(session.zoom("tearoff"), 1.5);
    assert_eq!(session.font_scale("tearoff"), 0.85);
    // Ngoài giới hạn thì bị kéo về trong khoảng.
    session
        .patch_widgets(&["tearoff"], json!({ "scale": 500 }))
        .unwrap();
    assert_eq!(session.zoom("tearoff"), 1.5);
}

#[test]
fn lock_pin_and_layer_are_saved_and_reported_as_flag_changes() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(!session.is_locked("tearoff"));
    let changes = session.toggle_lock("tearoff").unwrap();
    assert!(changes.flags && !changes.widgets);
    assert!(open(&dir).is_locked("tearoff"));
    assert_eq!(session.layer("tearoff"), Layer::Normal);
    session.toggle_pin("tearoff").unwrap();
    assert_eq!(session.layer("tearoff"), Layer::Top);
    session.toggle_pin("tearoff").unwrap();
    assert_eq!(session.layer("tearoff"), Layer::Normal);
    session.set_layer("tearoff", Layer::Desktop).unwrap();
    assert_eq!(open(&dir).layer("tearoff"), Layer::Desktop);
}

#[test]
fn the_wanted_flags_follow_the_settings_alt_and_the_cursor() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .patch_widgets(
            &["tearoff"],
            json!({ "clickThrough": true, "opacity": 30, "hoverOpacity": 90 }),
        )
        .unwrap();
    let window = Rect {
        x: 100,
        y: 100,
        w: 356,
        h: 400,
    };
    let (seen, flags) = session.flags("tearoff", false, (10, 10), window).unwrap();
    assert!(seen.ignore && !seen.hovered && flags.ignore_mouse && flags.opacity == 30);
    // Con trỏ vào widget: rõ lên nhưng vẫn bỏ qua chuột.
    let (seen, flags) = session.flags("tearoff", false, (200, 200), window).unwrap();
    assert!(seen.hovered && seen.ignore && flags.opacity == 90);
    // Giữ Alt: nhận chuột.
    let (seen, flags) = session.flags("tearoff", true, (200, 200), window).unwrap();
    assert!(!seen.ignore && !flags.ignore_mouse);
    assert!(session.flags("khác", false, (0, 0), window).is_none());
}

#[test]
fn the_calendar_turns_to_a_day_chosen_elsewhere_and_keeps_manual_paging() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert_eq!(session.calendar().title, "Tháng 12, 2026");
    // Chọn một ngày ở tháng khác (như từ widget khác): lịch lật tới đó.
    session.select(NaiveDate::from_ymd_opt(2027, 3, 3).unwrap());
    assert_eq!(session.calendar().title, "Tháng 3, 2027");
    // Lật tay sang tháng khác, không có lần chọn mới thì giữ nguyên.
    assert!(session.shift_view(1).calendar);
    assert_eq!(session.calendar().title, "Tháng 4, 2027");
    assert_eq!(session.calendar().title, "Tháng 4, 2027");
    assert!(session.view_today().calendar);
    assert_eq!(session.calendar().title, "Tháng 12, 2026");
    assert_eq!(session.selected(), session.today());
}

#[test]
fn switching_the_mode_changes_the_title_and_stops_at_the_range() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.set_mode(Mode::Year).calendar);
    assert!(!session.set_mode(Mode::Year).any());
    assert_eq!(session.calendar().title, "Năm 2026");
    assert!(
        session
            .open_month(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap())
            .calendar
    );
    assert_eq!(session.calendar().title, "Tháng 3, 2026");
    session.select(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap());
    assert!(!session.shift_view(-1).any());
}

use crate::data::Done;
use crate::detail_view::good_row;
use crate::xemngay::month::GoodDay;

fn good_day(date: &str, rating: &str) -> GoodDay {
    GoodDay {
        date: date.parse().unwrap(),
        lunar: "5/11".into(),
        rating: rating.into(),
        can_chi: String::new(),
        duty: "Kiến".into(),
        kind: "Hoàng Đạo".into(),
        good_stars: String::new(),
        bad_stars: String::new(),
    }
}

fn good_jobs(jobs: &[Job]) -> Vec<crate::loader::Request<MonthKey>> {
    jobs.iter()
        .filter_map(|j| match j {
            Job::Good(r) => Some(r.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn good_days_are_requested_once_and_a_late_answer_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let first = good_jobs(&session.jobs());
    assert_eq!(first.len(), 1);
    assert!(good_jobs(&session.jobs()).is_empty());
    // Lỗi rồi thử lại: lần tải mới thay lần cũ.
    assert!(
        session
            .deliver(Done::Good(first[0].clone(), Err("mất mạng".into())))
            .calendar
    );
    let retry = good_jobs(&session.retry_good());
    assert_eq!(retry.len(), 1);
    // Kết quả của lần cũ đến muộn: bỏ, giao diện không phải vẽ lại.
    assert!(!session
        .deliver(Done::Good(first[0].clone(), Ok(Vec::new())))
        .any());
    assert!(
        session
            .deliver(Done::Good(retry[0].clone(), Ok(Vec::new())))
            .calendar
    );
    // Chế độ Năm không đánh dấu nên không tải gì cho Lịch tổng quan.
    session.set_mode(Mode::Year);
    assert!(good_jobs(&session.jobs()).is_empty());
}

#[test]
fn folding_the_fengshui_section_is_remembered_and_swaps_in_the_best_days() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.extras().best.is_none());
    assert!(session.set_open(Section::Fengshui, false).unwrap().sheet);
    assert!(!session.set_open(Section::Fengshui, false).unwrap().any());
    let best = session
        .extras()
        .best
        .expect("Phong thủy gập thì hiện Ngày tốt nhất");
    assert_eq!(best.title, "Ngày tốt nhất tháng 12/2026");
    // Khởi động lại: vẫn gập.
    let again = open(&dir);
    assert!(!again.ui_state().fengshui_open);
}

#[test]
fn a_best_day_row_selects_that_day_when_chosen() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.set_open(Section::Fengshui, false).unwrap();
    let request = good_jobs(&session.jobs()).remove(0);
    session.deliver(Done::Good(
        request,
        Ok(vec![good_day("2026-12-20", "Hoàn hảo")]),
    ));
    let row = session.extras().best.unwrap().rows.remove(0);
    assert_eq!(row.iso, "2026-12-20");
    assert!(session.select(row.iso.parse().unwrap()).selection);
    assert_eq!(
        session.selected(),
        NaiveDate::from_ymd_opt(2026, 12, 20).unwrap()
    );
    assert!(session.extras().best.unwrap().rows[0].selected);
    let _ = good_row;
}

#[test]
fn without_a_network_the_detail_falls_back_to_what_the_machine_can_compute() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(matches!(session.extras().detail, DetailPart::Loading));
    let request = session
        .jobs()
        .into_iter()
        .find_map(|j| match j {
            Job::Detail(r) => Some(r),
            _ => None,
        })
        .unwrap();
    session.deliver(Done::Detail(
        request,
        Err("Không tải được xemngay.com".into()),
    ));
    match session.extras().detail {
        DetailPart::Offline { text, error } => {
            assert!(text.contains("Tiết khí:") && text.contains("Giờ hoàng đạo:"));
            assert_eq!(error, "Không tải được xemngay.com");
        }
        other => panic!("cần Offline, nhận {other:?}"),
    }
    // Lịch âm vẫn đúng.
    assert_eq!(session.sheet().lunar_line, "Ngày 4 tháng 11 âm lịch");
    // Nút làm mới xin tải lại có ép bỏ cache.
    let refresh = session.refresh();
    assert!(matches!(&refresh[0], Job::Detail(r) if r.force));
}

#[test]
fn age_days_need_a_birth_date_and_follow_the_selected_month() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert_eq!(session.extras().age, AgePart::Unset);
    assert!(session.jobs().iter().all(|j| !matches!(j, Job::Age(_))));
    session
        .config
        .update(json!({ "general": { "birthDate": "1985-06-15" } }))
        .unwrap();
    assert_eq!(session.extras().age, AgePart::Loading);
    let ages: Vec<_> = session
        .jobs()
        .into_iter()
        .filter_map(|j| match j {
            Job::Age(r) => Some(r),
            _ => None,
        })
        .collect();
    assert_eq!(ages.len(), 1);
    let (birth, month) = ages[0].key;
    assert_eq!(birth, NaiveDate::from_ymd_opt(1985, 6, 15).unwrap());
    assert_eq!(month, (2026, 12));
    session.deliver(Done::Age(ages[0].clone(), Err("hết thời gian".into())));
    assert_eq!(session.extras().age, AgePart::Error("hết thời gian".into()));
    // Sang tháng khác thì tra tháng đó.
    session.select(NaiveDate::from_ymd_opt(2027, 2, 1).unwrap());
    assert!(session
        .jobs()
        .iter()
        .any(|j| matches!(j, Job::Age(r) if r.key.1 == (2027, 2))));
}

fn stored(dir: &tempfile::TempDir) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(dir.path().join("reminders.json")).unwrap()).unwrap()
}

#[test]
fn adding_a_reminder_saves_it_in_the_existing_format_and_lists_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let changes = session.submit_form("  Họp nhóm  ", "9:5", "Mang laptop");
    assert!(changes.reminders && changes.calendar && changes.tray);
    let file = stored(&dir);
    let item = &file[0];
    assert_eq!(item["title"], "Họp nhóm");
    assert_eq!(item["date"], "2026-12-12");
    assert_eq!(item["time"], "09:05");
    assert_eq!(item["repeat"], "none");
    assert_eq!(item["note"], "Mang laptop");
    assert_eq!(item["warnings"], serde_json::json!([0]));
    let view = session.reminders_view();
    assert_eq!(view.today.len(), 1);
    assert_eq!(view.today[0].title, "Họp nhóm");
    assert!(view.upcoming.is_empty());
    // Biểu mẫu trống lại và ô nhập được đẩy lại.
    assert!(view.title.is_empty() && view.epoch > 0);
}

#[test]
fn a_bad_form_shows_its_error_and_saves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.submit_form("  ", "08:00", "").reminders);
    assert!(session.reminders_view().form_error.contains("tiêu đề"));
    session.submit_form("Họp", "99", "");
    assert!(session.reminders_view().form_error.contains("HH:MM"));
    assert!(!dir.path().join("reminders.json").exists());
}

#[test]
fn editing_keeps_the_series_and_changing_the_date_cancels_the_edit() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.submit_form("Uống thuốc", "07:00", "");
    let row = session.reminders_view().today.remove(0);
    let occurs: NaiveDate = row.occurs.parse().unwrap();
    assert!(session.start_edit(&row.id, occurs).reminders);
    let view = session.reminders_view();
    assert!(view.editing && view.title == "Uống thuốc" && view.info.contains("Đang sửa"));
    session.submit_form("Uống thuốc sáng", "07:30", "");
    let file = stored(&dir);
    assert_eq!(file.as_array().unwrap().len(), 1);
    assert_eq!(file[0]["title"], "Uống thuốc sáng");
    assert_eq!(file[0]["time"], "07:30");
    // Bắt đầu sửa rồi chọn ngày khác: thoát chế độ sửa.
    session.start_edit(&row.id, occurs);
    let epoch = session.reminders_view().epoch;
    let changes = session.select(NaiveDate::from_ymd_opt(2026, 12, 20).unwrap());
    assert!(changes.selection && changes.reminders);
    let view = session.reminders_view();
    assert!(!view.editing && view.epoch > epoch && view.info.starts_with("Thêm cho"));
}

#[test]
fn done_is_recorded_per_occurrence_and_delete_removes_the_whole_series() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.submit_form("Giỗ", "08:00", "");
    let row = session.reminders_view().today.remove(0);
    let occurs: NaiveDate = row.occurs.parse().unwrap();
    assert!(session.set_reminder_done(&row.id, occurs, true).reminders);
    assert!(session.reminders_view().today[0].done);
    assert_eq!(
        stored(&dir)[0]["doneDates"],
        serde_json::json!(["2026-12-12"])
    );
    session.set_reminder_done(&row.id, occurs, false);
    assert!(!session.reminders_view().today[0].done);
    assert!(session.delete_reminder(&row.id).reminders);
    assert!(session.reminders_view().today.is_empty());
    assert_eq!(stored(&dir), serde_json::json!([]));
}

#[test]
fn a_broken_reminders_file_is_set_aside_and_never_overwritten_silently() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("reminders.json"), "không phải json").unwrap();
    let mut session = open(&dir);
    assert!(session.reminders_view().today.is_empty());
    session.submit_form("Họp", "08:00", "");
    assert_eq!(stored(&dir).as_array().unwrap().len(), 1);
    // File hỏng cũ được giữ lại bên cạnh để người dùng cứu dữ liệu.
    let kept = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| {
            e.file_name().to_string_lossy().starts_with("reminders")
                && e.file_name() != "reminders.json"
        })
        .count();
    assert_eq!(kept, 1);
}

#[test]
fn the_tray_new_reminder_shows_the_widget_with_a_blank_form() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(!session.is_visible("reminder"));
    let changes = session.new_reminder().unwrap();
    assert!(changes.widgets && changes.reminders);
    assert!(session.is_visible("reminder"));
}

fn add_with(session: &mut Session, repeat: crate::reminders::Repeat, title: &str) {
    let (cycle, calendar) = repeat_parts(repeat);
    session.set_form_repeat(cycle, calendar);
    session.submit_form(title, "08:00", "");
}

#[test]
fn each_repeat_kind_finds_its_next_occurrence() {
    use crate::lunar::solar_to_lunar;
    use crate::reminders::Repeat::*;
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let today = session.today();
    for repeat in [
        Daily,
        Weekly,
        SolarMonthly,
        SolarYearly,
        LunarMonthly,
        LunarYearly,
    ] {
        add_with(&mut session, repeat, &format!("{repeat:?}"));
    }
    add_with(&mut session, None, "Một lần");
    let view = session.reminders_view();
    // Cả bảy đều rơi vào hôm nay (ngày gốc là hôm nay).
    assert_eq!(view.today.len(), 7);
    let next = |name: &str| -> NaiveDate {
        view.upcoming
            .iter()
            .find(|r| r.title == name)
            .unwrap()
            .occurs
            .parse()
            .unwrap()
    };
    assert!(view.upcoming.iter().all(|r| r.title != "Một lần"));
    assert_eq!(
        next("Daily"),
        NaiveDate::from_ymd_opt(2026, 12, 13).unwrap()
    );
    assert_eq!(
        next("Weekly"),
        NaiveDate::from_ymd_opt(2026, 12, 19).unwrap()
    );
    assert_eq!(
        next("SolarMonthly"),
        NaiveDate::from_ymd_opt(2027, 1, 12).unwrap()
    );
    assert_eq!(
        next("SolarYearly"),
        NaiveDate::from_ymd_opt(2027, 12, 12).unwrap()
    );
    let origin = solar_to_lunar(today);
    let monthly = solar_to_lunar(next("LunarMonthly"));
    assert_eq!(
        (monthly.day, monthly.month),
        (origin.day, origin.month % 12 + 1)
    );
    let yearly = solar_to_lunar(next("LunarYearly"));
    assert_eq!(
        (yearly.day, yearly.month, yearly.year),
        (origin.day, origin.month, origin.year + 1)
    );
}

#[test]
fn the_repeat_and_warnings_chosen_in_the_form_are_saved_and_shown() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(!session.reminders_view().calendar_choice);
    session.set_form_repeat(Cycle::Yearly, CalendarKind::Lunar);
    let view = session.reminders_view();
    assert!(view.calendar_choice && view.lunar && view.cycle == 4);
    session.toggle_form_warning(1440);
    session.toggle_form_warning(30);
    assert!(
        session
            .reminders_view()
            .warning_choices
            .iter()
            .filter(|c| c.2)
            .count()
            == 3
    );
    session.submit_form("Giỗ", "08:00", "");
    let file = stored(&dir);
    assert_eq!(file[0]["repeat"], "lunarYearly");
    assert_eq!(file[0]["warnings"], serde_json::json!([0, 30, 1440]));
    let row = session.reminders_view().today.remove(0);
    assert_eq!(row.warnings, "đúng giờ, 30 phút, 1 ngày");
    assert!(row.lunar && row.repeat == "năm");
    // Biểu mẫu về mặc định sau khi lưu.
    assert_eq!(session.reminders_view().cycle, 0);
}

#[test]
fn a_daily_reminder_cannot_keep_warnings_measured_in_days() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.toggle_form_warning(1440);
    session.set_form_repeat(Cycle::Daily, CalendarKind::Solar);
    let view = session.reminders_view();
    assert!(view.warning_choices.iter().all(|c| c.0 < 1440));
    assert!(view
        .warning_choices
        .iter()
        .filter(|c| c.2)
        .all(|c| c.0 < 1440));
}

#[test]
fn the_tabs_follow_the_settings_and_the_choice_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert_eq!(session.reminder_tabs().len(), 3);
    assert!(
        session
            .set_reminder_tab(ReminderTab::Modern)
            .unwrap()
            .reminders
    );
    assert_eq!(session.active_tab(), ReminderTab::Modern);
    assert_eq!(open(&dir).active_tab(), ReminderTab::Modern);
    // Tắt danh sách Kỷ niệm trong Cài đặt: tab đã nhớ rơi về Cá nhân, tab đó biến mất.
    session
        .config
        .update(json!({ "general": { "observances": { "modern": { "list": false } } } }))
        .unwrap();
    assert_eq!(session.reminder_tabs().len(), 2);
    assert_eq!(session.active_tab(), ReminderTab::Personal);
}

#[test]
fn the_holiday_tabs_list_upcoming_days_and_picking_one_selects_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let rows = session.observance_rows(Group::Traditional);
    assert!(!rows.is_empty());
    // Theo thứ tự thời gian, mỗi ngày lễ một lần.
    assert!(rows.windows(2).all(|w| w[0].iso <= w[1].iso));
    let names: std::collections::HashSet<_> = rows.iter().map(|r| &r.short).collect();
    assert_eq!(names.len(), rows.len());
    let modern = session.observance_rows(Group::Modern);
    assert!(modern
        .iter()
        .all(|m| rows.iter().all(|r| r.short != m.short)));
    let pick = rows[0].iso.parse().unwrap();
    assert!(session.select(pick).selection);
    assert!(session.observance_rows(Group::Traditional)[0].selected);
}

static SAVED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn store_with(dir: &tempfile::TempDir, time: &str, warnings: Vec<u32>) -> String {
    let mut store = ReminderStore::load(dir.path().join("reminders.json"));
    store
        .add(
            crate::reminders::ReminderInput {
                title: "Họp nhóm".into(),
                date: "2026-12-12".into(),
                time: time.into(),
                repeat: crate::reminders::Repeat::None,
                note: String::new(),
                warnings,
            },
            at_min(8, SAVED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)),
        )
        .unwrap()
        .id
}

fn at_min(h: u32, m: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 12)
        .unwrap()
        .and_hms_opt(h, m, 0)
        .unwrap()
}

#[test]
fn a_due_reminder_raises_one_alarm_and_stays_until_dismissed() {
    let dir = tempfile::tempdir().unwrap();
    let id = store_with(&dir, "10:00", vec![0]);
    let mut session = open(&dir);
    assert!(!session.check_alarms(at_min(9, 59)).changes.alarm);
    let first = session.check_alarms(at_min(10, 0));
    assert!(first.changes.alarm && first.toasts.is_empty());
    assert_eq!(session.alarm_items().len(), 1);
    assert!(!session.check_alarms(at_min(10, 1)).changes.alarm);
    assert!(session.dismiss_alarm(Some(&id)).alarm);
    assert!(session.alarm_items().is_empty());
    assert!(!session.check_alarms(at_min(10, 2)).changes.alarm);
}

#[test]
fn an_alarm_left_open_comes_back_after_reopening_the_app() {
    let dir = tempfile::tempdir().unwrap();
    store_with(&dir, "10:00", vec![0]);
    let mut session = open(&dir);
    assert!(session.check_alarms(at_min(10, 0)).changes.alarm);
    drop(session);
    let mut reopened = open(&dir);
    assert!(reopened.check_alarms(at_min(10, 5)).changes.alarm);
    assert_eq!(reopened.alarm_items().len(), 1);
}

#[test]
fn snoozing_hides_the_alarm_for_five_minutes_then_brings_it_back() {
    let dir = tempfile::tempdir().unwrap();
    store_with(&dir, "10:00", vec![0]);
    let mut session = open(&dir);
    session.check_alarms(at_min(10, 0));
    assert!(session.snooze_alarm(at_min(10, 0)).alarm);
    assert!(session.alarm_items().is_empty());
    assert!(!session.check_alarms(at_min(10, 4)).changes.alarm);
    assert!(session.check_alarms(at_min(10, 5)).changes.alarm);
    assert_eq!(session.alarm_items().len(), 1);
}

#[test]
fn a_missed_appointment_alarms_once_for_the_nearest_level() {
    let dir = tempfile::tempdir().unwrap();
    store_with(&dir, "10:00", vec![0, 60, 1440]);
    let mut session = open(&dir);
    let late = session.check_alarms(at_min(10, 30));
    assert!(late.changes.alarm);
    assert_eq!(session.alarm_items().len(), 1);
    assert_eq!(session.alarm_items()[0].offset, 0);
}

#[test]
fn with_blocking_off_the_alarm_becomes_a_toast_and_is_not_repeated() {
    let dir = tempfile::tempdir().unwrap();
    store_with(&dir, "10:00", vec![0]);
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"general":{"blockingAlarm":false}}"#,
    )
    .unwrap();
    let mut session = open(&dir);
    let first = session.check_alarms(at_min(10, 0));
    assert_eq!(first.toasts.len(), 1);
    assert!(!first.changes.alarm && session.alarm_items().is_empty());
    assert!(session.check_alarms(at_min(10, 1)).toasts.is_empty());
    drop(session);
    assert!(open(&dir).check_alarms(at_min(10, 2)).toasts.is_empty());
}

#[test]
fn when_the_window_cannot_open_the_alarm_falls_back_to_a_toast() {
    let dir = tempfile::tempdir().unwrap();
    store_with(&dir, "10:00", vec![0]);
    let mut session = open(&dir);
    session.check_alarms(at_min(10, 0));
    let (toasts, changes) = session.alarms_to_toast();
    assert_eq!(toasts.len(), 1);
    assert!(changes.alarm && session.alarm_items().is_empty());
    assert!(!session.check_alarms(at_min(10, 1)).changes.alarm);
}

#[test]
fn dismissing_everything_clears_the_queue() {
    let dir = tempfile::tempdir().unwrap();
    store_with(&dir, "10:00", vec![0]);
    store_with(&dir, "10:00", vec![0]);
    let mut session = open(&dir);
    session.check_alarms(at_min(10, 0));
    assert_eq!(session.alarm_items().len(), 2);
    assert!(session.dismiss_alarm(None).alarm);
    assert!(session.alarm_items().is_empty());
}

fn on_day(date: (u32, u32), h: u32, m: u32) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, date.0, date.1)
        .unwrap()
        .and_hms_opt(h, m, 0)
        .unwrap()
}

#[test]
fn holiday_reminders_are_off_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    // Trung Thu 2026 (15/8 âm lịch) rơi vào 25/9.
    assert!(!session.check_alarms(on_day((9, 25), 7, 0)).changes.alarm);
}

#[test]
fn a_traditional_holiday_chimes_once_at_seven_on_the_day() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .settings_change("", "obs.traditional.remind", "on")
        .unwrap();
    assert!(!session.check_alarms(on_day((9, 25), 6, 59)).changes.alarm);
    let first = session.check_alarms(on_day((9, 25), 7, 0));
    assert!(first.changes.alarm && first.toasts.is_empty());
    let item = session.alarm_items()[0].clone();
    assert!(item.title.contains("Trung Thu") && item.time == "07:00");
    assert!(!session.check_alarms(on_day((9, 25), 7, 1)).changes.alarm);
    assert!(session.dismiss_alarm(Some(&item.id)).alarm);
    // Đã tắt thì không đổ lại trong phiên này.
    assert!(!session.check_alarms(on_day((9, 25), 9, 0)).changes.alarm);
}

#[test]
fn the_other_group_stays_quiet_when_only_one_is_on() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .settings_change("", "obs.traditional.remind", "on")
        .unwrap();
    // Nhà giáo Việt Nam 20/11 là ngày kỷ niệm, chưa bật.
    assert!(!session.check_alarms(on_day((11, 20), 7, 0)).changes.alarm);
}

#[test]
fn the_lead_time_moves_the_chime_to_the_day_before() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session
        .settings_change("", "obs.traditional.remind", "on")
        .unwrap();
    session
        .settings_change("", "obs.remindBefore", "1440")
        .unwrap();
    assert!(!session.check_alarms(on_day((9, 24), 6, 59)).changes.alarm);
    assert!(session.check_alarms(on_day((9, 24), 7, 0)).changes.alarm);
    assert_eq!(session.alarm_items()[0].lead, "còn 1 ngày");
}

#[test]
fn the_second_hand_can_be_switched_and_is_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.clock(session.now()).second_hand);
    let changes = session.set_second_hand(false).unwrap();
    assert_eq!(
        changes,
        Changes {
            clock: true,
            ..Changes::default()
        }
    );
    assert!(!session.clock(session.now()).second_hand);
    assert!(!open(&dir).clock(at(2026, 12, 12, 9)).second_hand);
    assert!(!session.set_second_hand(false).unwrap().any());
}

#[test]
fn a_face_the_app_cannot_draw_shows_minimal_and_keeps_the_saved_choice() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"clock":{"face":"mandala"}}"#,
    )
    .unwrap();
    let mut session = open(&dir);
    assert_eq!(
        session.clock(session.now()).face,
        crate::clock::Face::Minimal
    );
    session.set_second_hand(false).unwrap();
    assert_eq!(session.config().clock.face, "mandala");
}

#[test]
fn the_clock_carries_the_moon_age_of_the_given_time() {
    let dir = tempfile::tempdir().unwrap();
    let session = open(&dir);
    let first = session.clock(at(2026, 12, 12, 9)).moon_age;
    let later = session.clock(at(2026, 12, 15, 9)).moon_age;
    assert!((later - first - 3.0).abs() < 0.5, "{first} {later}");
}

#[test]
fn the_quick_settings_change_face_info_and_opacity_and_are_saved() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(session.set_clock_face("luopan").unwrap().clock);
    assert_eq!(
        session.clock(session.now()).face,
        crate::clock::Face::LuoPan
    );
    assert!(!session.set_clock_face("luopan").unwrap().any());
    assert!(session.set_clock_face("không có").is_err());
    assert!(session.set_show_info(true).unwrap().clock);
    assert!(session.clock(session.now()).show_info);
    let changes = session.set_opacity("clock", 55).unwrap();
    assert!(changes.flags);
    assert_eq!(session.opacity("clock"), 55);
    assert_eq!(
        session
            .set_opacity("clock", 3)
            .map(|_| session.opacity("clock")),
        Ok(10)
    );
    let again = open(&dir);
    assert_eq!(again.clock(again.now()).face, crate::clock::Face::LuoPan);
    assert!(again.clock(again.now()).show_info);
}

#[test]
fn a_settings_change_is_saved_and_keeps_edits_made_by_hand() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    session.set_second_hand(true).unwrap();
    // Người dùng sửa tay file trong lúc app đang chạy.
    let path = dir.path().join("settings.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    json["general"]["snapDistance"] = serde_json::json!(33);
    std::fs::write(&path, json.to_string()).unwrap();
    let (changes, _) = session
        .settings_change("tearoff", "w.opacity", "60")
        .unwrap();
    assert!(changes.flags);
    assert_eq!(session.opacity("tearoff"), 60);
    assert_eq!(session.config().general.snap_distance, 33);
    assert_eq!(open(&dir).config().general.snap_distance, 33);
}

#[test]
fn size_and_color_changes_ask_every_window_to_restyle() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    assert!(
        session
            .settings_change("calendar", "w.scale", "120")
            .unwrap()
            .0
            .look
    );
    assert!(
        session
            .settings_change("calendar", "w.textColor", "#112233")
            .unwrap()
            .0
            .look
    );
    assert!(
        !session
            .settings_change("calendar", "w.locked", "on")
            .unwrap()
            .0
            .look
    );
    assert!(
        session
            .settings_change("calendar", "w.visible", "off")
            .unwrap()
            .0
            .widgets
    );
    assert!(
        session
            .settings_change("tearoff", "obs.modern.sheet", "off")
            .unwrap()
            .0
            .sheet
    );
}

#[test]
fn reload_picks_up_a_hand_edit_and_a_broken_file_reports_the_error() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = open(&dir);
    let path = dir.path().join("settings.json");
    let mut json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    json["widgets"]["calendar"]["scale"] = serde_json::json!(140);
    std::fs::write(&path, json.to_string()).unwrap();
    let changes = session.settings_change("", "file.reload", "").unwrap().0;
    assert!(changes.look);
    assert_eq!(session.zoom("calendar"), 1.4);
    std::fs::write(&path, "{ hỏng").unwrap();
    assert!(session.reload_config().is_err());
}
