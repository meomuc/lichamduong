//! Bóc tách trang ngày của xemngay.com. Chỉ lấy text, không giữ HTML.

use super::{Activity, DayDetail, Star};
use chrono::NaiveDate;
use scraper::{ElementRef, Html, Selector};

pub(super) fn selector(css: &str) -> Result<Selector, String> {
    Selector::parse(css).map_err(|e| format!("selector sai {css}: {e}"))
}

/// Gộp text của phần tử và chuẩn hóa khoảng trắng.
pub(super) fn clean(element: ElementRef) -> String {
    let joined: String = element.text().collect();
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn first_text(root: ElementRef, css: &str) -> Result<String, String> {
    Ok(root
        .select(&selector(css)?)
        .next()
        .map(clean)
        .unwrap_or_default())
}

/// Trang ASP.NET đặt id dạng `_ctl0_MainContent__ctl0_<tên>`.
pub(super) fn by_id(root: ElementRef, name: &str) -> Result<String, String> {
    first_text(root, &format!("[id$='__ctl0_{name}']"))
}

pub(super) fn required(value: String, field: &str) -> Result<String, String> {
    if value.is_empty() {
        Err(format!(
            "Không đọc được \"{field}\" từ xemngay.com (trang có thể đã đổi cấu trúc)"
        ))
    } else {
        Ok(value)
    }
}

fn number_in(text: &str) -> Option<f32> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .find_map(|part| part.parse().ok())
}

fn activities(root: ElementRef) -> Result<Vec<Activity>, String> {
    let label = selector(".rating-label")?;
    let score = selector(".rating-stars .visually-hidden")?;
    Ok(root
        .select(&selector(".danhgia-item")?)
        .filter_map(|item| {
            Some(Activity {
                name: clean(item.select(&label).next()?),
                score: number_in(&clean(item.select(&score).next()?))?,
            })
        })
        .collect())
}

fn stars(root: ElementRef, heading: &str) -> Result<Vec<Star>, String> {
    let title = selector("strong")?;
    let item = selector("details.day-star")?;
    let name = selector("summary")?;
    let note = selector("p")?;
    let group = root.select(&selector(".star-group")?).find(|g| {
        g.select(&title)
            .next()
            .is_some_and(|t| clean(t).contains(heading))
    });
    Ok(group.map_or_else(Vec::new, |g| {
        g.select(&item)
            .filter_map(|d| {
                Some(Star {
                    name: clean(d.select(&name).next()?),
                    note: d.select(&note).next().map(clean).unwrap_or_default(),
                })
            })
            .collect()
    }))
}

/// Phân loại việc "Có thể / Hạn chế / Không nên" do chính trang công bố trong JSON-LD.
fn article_body(root: ElementRef) -> Result<String, String> {
    Ok(root
        .select(&selector("script[type='application/ld+json']")?)
        .filter_map(|s| {
            serde_json::from_str::<serde_json::Value>(&s.text().collect::<String>()).ok()
        })
        .find_map(|v| v.get("articleBody")?.as_str().map(str::to_owned))
        .unwrap_or_default())
}

fn listed(body: &str, prefix: &str) -> Vec<String> {
    body.lines()
        .find_map(|line| line.trim().strip_prefix(prefix))
        .map(|rest| {
            rest.trim()
                .trim_end_matches('.')
                .split(';')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse(html: &str, date: NaiveDate) -> Result<DayDetail, String> {
    let document = Html::parse_document(html);
    let root = document.root_element();

    let page_date = root
        .select(&selector(".day-solar time")?)
        .next()
        .and_then(|t| t.value().attr("datetime"))
        .ok_or("Trang trả về không phải trang xem ngày")?;
    if page_date != date.format("%Y-%m-%d").to_string() {
        return Err(format!(
            "xemngay.com trả về ngày {page_date}, không phải {date}"
        ));
    }

    // "02/11/2026 - ngày:<b>Mậu Ngọ</b>, tháng:<b>Canh Tý</b>, năm:<b>Bính Ngọ</b>"
    let lunar_line = required(by_id(root, "lNhamNgay")?, "ngày âm")?;
    let can_chi: Vec<String> = root
        .select(&selector("[id$='__ctl0_lNhamNgay'] b")?)
        .map(clean)
        .collect();
    let [day_can_chi, month_can_chi, year_can_chi] = <[String; 3]>::try_from(can_chi)
        .map_err(|_| "Không đọc được Can Chi từ xemngay.com".to_string())?;

    let activities = activities(root)?;
    if activities.is_empty() {
        return Err("Không đọc được bảng đánh giá công việc từ xemngay.com".into());
    }
    let body = article_body(root)?;
    let by_score = |keep: fn(f32) -> bool| -> Vec<String> {
        activities
            .iter()
            .filter(|a| keep(a.score))
            .map(|a| a.name.clone())
            .collect()
    };
    let mut should_do = listed(&body, "Có thể:");
    let mut limit = listed(&body, "Hạn chế:");
    let mut avoid = listed(&body, "Không nên:");
    if should_do.is_empty() && limit.is_empty() && avoid.is_empty() {
        should_do = by_score(|s| s >= 2.5);
        limit = by_score(|s| s > 1.0 && s < 2.5);
        avoid = by_score(|s| s <= 1.0);
    }

    let duty_note = root
        .select(&selector("[id$='__ctl0_hypTruc']")?)
        .next()
        .and_then(|a| a.value().attr("title"))
        .unwrap_or_default()
        .to_string();

    Ok(DayDetail {
        date,
        lunar_date: lunar_line
            .split(" - ")
            .next()
            .unwrap_or_default()
            .to_string(),
        day_can_chi,
        month_can_chi,
        year_can_chi,
        day_kind: required(by_id(root, "lblHD")?, "Hoàng Đạo/Hắc Đạo")?,
        score: number_in(&by_id(root, "lDGiachung")?),
        verdict: by_id(root, "lChitiet")?,
        lucky_hours: required(by_id(root, "lHoangDao")?, "giờ hoàng đạo")?,
        should_do,
        limit,
        avoid,
        activities,
        duty: required(by_id(root, "hypTruc")?, "Trực")?,
        duty_note,
        nap_am: by_id(root, "lblNam")?,
        season: by_id(root, "lblMua")?,
        solar_term: by_id(root, "lblTiet")?,
        mansion: by_id(root, "lSao")?,
        mansion_element: by_id(root, "lHanh")?,
        mansion_animal: by_id(root, "lVat")?
            .trim_matches(|c| c == '(' || c == ')')
            .to_string(),
        wealth_direction: by_id(root, "lTai")?,
        love_direction: by_id(root, "lHy")?,
        bad_direction: by_id(root, "lAc")?,
        day_conflicts: by_id(root, "lblXKN")?,
        month_conflicts: by_id(root, "lblXKT")?,
        good_stars: stars(root, "tốt")?,
        bad_stars: stars(root, "xấu")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEC_10: &str = include_str!("../../tests/fixtures/xemngay-2026-12-10.html");
    const TET_2027: &str = include_str!("../../tests/fixtures/xemngay-2027-02-06.html");

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn extracts_every_field_from_a_real_page() {
        let d = parse(DEC_10, date(2026, 12, 10)).unwrap();
        assert_eq!(d.lunar_date, "02/11/2026");
        assert_eq!(d.day_can_chi, "Mậu Ngọ");
        assert_eq!(d.month_can_chi, "Canh Tý");
        assert_eq!(d.year_can_chi, "Bính Ngọ");
        assert_eq!(d.day_kind, "Tư Mệnh Hoàng Đạo");
        assert_eq!(d.score, Some(1.0));
        assert!(d.verdict.starts_with("Khá xấu: Ngày xấu"));
        assert!(d.lucky_hours.starts_with("Tý (23-1), Sửu (1-3)"));
        assert_eq!(d.duty, "Phá");
        assert!(d.duty_note.starts_with("Xấu với mọi việc"));
        assert_eq!(d.nap_am, "Thiên Thượng Hỏa");
        assert_eq!(d.season, "Đông");
        assert_eq!(d.solar_term, "Đại Tuyết");
        assert_eq!(d.mansion, "Giác");
        assert_eq!(d.mansion_element, "Hoả");
        assert_eq!(d.mansion_animal, "Giao long");
        assert_eq!(d.wealth_direction, "Bắc");
        assert_eq!(d.love_direction, "Đông Nam");
        assert_eq!(d.bad_direction, "Đông");
        assert_eq!(d.day_conflicts, "Giáp tý, Bính tý");
        assert!(d.month_conflicts.starts_with("Nhâm ngọ"));
    }

    #[test]
    fn extracts_activities_and_stars() {
        let d = parse(DEC_10, date(2026, 12, 10)).unwrap();
        assert_eq!(d.activities.len(), 16);
        assert_eq!(
            d.activities[0].name,
            "Hôn thú, giá thú (ngày cưới, đám hỏi)"
        );
        assert_eq!(d.activities[0].score, 1.5);
        assert!(d.should_do.contains(&"Giao dịch, ký hợp đồng".to_string()));
        assert!(d.limit.contains(&"Động thổ".to_string()));
        assert_eq!(d.avoid, ["Khai trương", "Tố tụng, giải oan"]);
        assert_eq!(d.good_stars.len(), 4);
        assert_eq!(d.good_stars[2].name, "Thiên quan");
        assert!(d.bad_stars.iter().any(|s| s.name == "Nguyệt phá"));
    }

    #[test]
    fn parses_a_second_real_page() {
        let d = parse(TET_2027, date(2027, 2, 6)).unwrap();
        assert_eq!(d.lunar_date, "01/01/2027");
        assert_eq!(d.day_can_chi, "Bính Thìn");
        assert_eq!(d.day_kind, "Kim Quỹ Hoàng Đạo");
        assert_eq!(d.score, Some(2.5));
        assert_eq!(d.activities.len(), 16);
    }

    #[test]
    fn rejects_a_page_for_another_day() {
        assert!(parse(DEC_10, date(2026, 12, 11)).is_err());
    }

    #[test]
    fn rejects_pages_with_missing_data_without_panicking() {
        for html in ["", "<html><body>Bảo trì</body></html>", &DEC_10[..2000]] {
            assert!(parse(html, date(2026, 12, 10)).is_err());
        }
    }
}
