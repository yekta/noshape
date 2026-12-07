//! Onshape's Measure panel (live part-studio/82, 190, 495; behaviours
//! "Measure & mass properties"): 220 px, docked at the bottom right, with
//! "Measure" and a close button, the "Select entities to measure" field,
//! Measure type, Length unit and Angle unit selects, the Reference coordinate
//! system checkbox, and one row per result (distances with signed X / Y / Z
//! sub-rows). The Assembly's (icons2 Round 14), drawn as the Part Studio's
//! own copy in part_studio/menus.rs, which adds the (x) variable buttons.

use crate::theme::p;
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::menu::DropdownMenu as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::regen::measure::Measurement;
use noshape_units::{AngleUnit, Dim, LengthUnit, Quantity, UnitPrefs};
use std::rc::Rc;

/// The Measure type select (bundle order).
pub const MEASURE_TYPES: [&str; 12] = ["Show all", "Position", "Center position", "Min distance", "Max distance", "Length", "Diameter", "Radius", "Angle", "Face tangent angle", "Curvature deviation", "Surface area"];

/// The Length unit choices (live order).
pub const LENGTH_UNITS: [(&str, LengthUnit); 6] = [
    ("Centimeter", LengthUnit::Centimeter),
    ("Foot", LengthUnit::Foot),
    ("Inch", LengthUnit::Inch),
    ("Meter", LengthUnit::Meter),
    ("Millimeter", LengthUnit::Millimeter),
    ("Yard", LengthUnit::Yard),
];

const ANGLE_UNITS: [(&str, AngleUnit); 2] = [("Degree", AngleUnit::Degree), ("Radian", AngleUnit::Radian)];

/// The panel's own choices: Measure type (None: Show all) and units (None:
/// the document's).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeasureSettings {
    pub kind: Option<&'static str>,
    pub length: Option<LengthUnit>,
    pub angle: Option<AngleUnit>,
}

impl MeasureSettings {
    pub fn units(&self, doc: &UnitPrefs) -> UnitPrefs {
        UnitPrefs { length: self.length.unwrap_or(doc.length), angle: self.angle.unwrap_or(doc.angle), ..*doc }
    }
}

/// One result row: label, value ("12.500 mm") and, for an X / Y / Z
/// sub-row, its axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub axis: Option<usize>,
}

/// A value as Onshape's panel writes it (bundle `formatValue`: "90.000 deg",
/// "11.902 in²"): the display precision with its trailing zeros.
pub fn format(q: Quantity, units: &UnitPrefs) -> String {
    let angle = q.dim == Dim::ANGLE;
    let decimals = if angle { units.angle_precision } else { units.length_precision };
    let mut num = noshape_units::to_fixed(q.value / units.si_factor(q.dim), decimals);
    if num.starts_with('-') && num[1..].chars().all(|c| c == '0' || c == '.') {
        num.remove(0);
    }
    let unit = if angle {
        units.angle.symbol().to_string()
    } else {
        let power = match q.dim.length {
            2 => "²",
            3 => "³",
            _ => "",
        };
        format!("{}{power}", units.length.symbol())
    };
    format!("{num} {unit}")
}

/// The rows for `results` with the panel's type filter and units.
pub fn rows(results: &[(String, Measurement)], settings: &MeasureSettings, doc_units: &UnitPrefs) -> Vec<Row> {
    let units = settings.units(doc_units);
    let f = |q: Quantity| format(q, &units);
    let l = |x: f64| f(Quantity::new(x, Dim::LENGTH));
    let mut out = Vec::new();
    // Live (part-studio/495): Min dist is listed before Max dist; a zero distance last, with no X / Y / Z (live2
    // asm-dialogs-1119 mpz: two touching faces read Max dist with its components, then "Min dist: 0.000 mm").
    let zero = |m: &Measurement| matches!(m, Measurement::Distance { distance, .. } if *distance == 0.0);
    let rank = |l: &str, m: &Measurement| match l {
        _ if zero(m) => 2,
        "Max dist" => 1,
        _ => 0,
    };
    let mut ordered: Vec<&(String, Measurement)> = results.iter().collect();
    ordered.sort_by_key(|(l, m)| rank(l, m));
    for (label, m) in ordered {
        if let Some(t) = settings.kind
            && noshape_model::regen::measure::row_type(label) != Some(t)
        {
            continue;
        }
        let value = match m {
            Measurement::Length(x) | Measurement::Radius(x) | Measurement::Diameter(x) => l(*x),
            Measurement::Area(x) => f(Quantity::new(*x, Dim { length: 2, angle: 0 })),
            Measurement::Volume(x) => f(Quantity::new(*x, Dim { length: 3, angle: 0 })),
            Measurement::Angle(x) => f(Quantity::new(*x, Dim::ANGLE)),
            Measurement::Percent(x) => format!("{} %", noshape_units::to_fixed(*x, 2)),
            // Live: "Point: 0.000 in 0.197 in 0.787 in".
            Measurement::Point(p) => format!("{} {} {}", l(p.x), l(p.y), l(p.z)),
            Measurement::Distance { distance, .. } => l(*distance),
        };
        out.push(Row { label: label.clone(), value, axis: None });
        if let Measurement::Distance { dx, dy, dz, .. } = m
            && !zero(m)
        {
            for (i, d) in [*dx, *dy, *dz].into_iter().enumerate() {
                out.push(Row { label: String::new(), value: l(d), axis: Some(i) });
            }
        }
    }
    out
}

type Set = Rc<dyn Fn(MeasureSettings, &mut App)>;
type Close = Rc<dyn Fn(&mut Window, &mut App)>;
type Remove = Rc<dyn Fn(usize, &mut App)>;

/// The panel as live's recorder reads it (asm-measure-face-cylinder-panel s4): its texts in order (a chip and its ×,
/// the select labels, the checkbox as "[ ] name" then its name, each row's label, number and unit; an X / Y / Z
/// letter is no text, a squared unit reads as its "2"), at most 30, and its fields. The recorder labels the selects
/// with the field above them.
pub fn ui_state(selected: &[String], rows: &[Row], settings: MeasureSettings, doc_units: &UnitPrefs) -> serde_json::Value {
    const FIELD: &str = "Select entities to measure";
    let (length_name, angle_name) = unit_names(&settings.units(doc_units));
    let mut text = vec![FIELD.to_string()];
    for c in selected {
        text.extend([c.clone(), "×".into()]);
    }
    text.extend(["Measure type:", "Length unit:", "Angle unit:", "[ ] Reference coordinate system", "Reference coordinate system"].map(String::from));
    for r in rows {
        if r.axis.is_none() {
            text.push(format!("{}:", r.label));
        }
        let (num, unit) = r.value.split_once(' ').unwrap_or((r.value.as_str(), ""));
        text.push(num.to_string());
        let unit = match unit.chars().last() {
            Some('²') => "2",
            Some('³') => "3",
            _ => unit,
        };
        if !unit.is_empty() {
            text.push(unit.to_string());
        }
    }
    text.truncate(30);
    let select = |value: &str| serde_json::json!({ "label": FIELD, "kind": "select", "value": value });
    serde_json::json!({
        "kind": "panel", "title": "Measure", "text": text,
        "fields": [select(settings.kind.unwrap_or("Show all")), select(&length_name), select(&angle_name), { "label": "Reference coordinate system", "kind": "checkbox", "value": false }],
    })
}

fn unit_names(units: &UnitPrefs) -> (String, String) {
    let length = LENGTH_UNITS.iter().find(|(_, u)| *u == units.length).map(|(n, _)| n.to_string()).unwrap_or_default();
    let angle = ANGLE_UNITS.iter().find(|(_, u)| *u == units.angle).map(|(n, _)| n.to_string()).unwrap_or_default();
    (length, angle)
}

/// The panel, docked by the caller as the Part Studio's (2 px over the graphics area's bottom, flush right, over
/// the evaluation tools). `selected`: the picked entities' names for the field; `set`: a choice changed;
/// `remove`: a chip's × (its index); `close`: the ×. Drawn as the Part Studio's (part_studio/menus.rs, live
/// part-studio/82 and 2244; chrome sweep ME2–ME9).
#[allow(clippy::too_many_arguments)]
pub fn panel(selected: Vec<String>, rows: Vec<Row>, settings: MeasureSettings, doc_units: UnitPrefs, set: Set, remove: Remove, close: Close, cx: &App) -> Stateful<Div> {
    let pal = p();
    let units = settings.units(&doc_units);
    let plain = |cx: &App| ButtonCustomVariant::new(cx).color(gpui_kit::transparent_white()).foreground(pal.text.into()).hover(pal.row_hover.into()).active(pal.accent_soft.into()).shadow(false);
    // Live (part-studio/82, at 1×): the select over the rest of the row, 14 px black text and a 7 px `#777` ▼ 7 px
    // in from the end of its `#d7d7d7` underline (5 px from the panel's edge).
    let select = |id: &'static str, value: String, items: Vec<(String, MeasureSettings)>, cx: &App| {
        let set = set.clone();
        Button::new(id)
            .custom(plain(cx))
            .child(h_flex().w_full().child(div().flex_1().text_size(px(14.)).text_color(rgb(0x000000)).child(value.clone())).child(crate::ui::glyph("ui-select-caret", 7., rgb(0x777777))))
            .w_full()
            .h(px(24.))
            .pl(px(4.))
            .pr(px(7.))
            .rounded(px(0.))
            .border_b_1()
            .border_color(pal.border)
            .map(|d| crate::ui_script::mark(d, || format!("dropdown:{value}")))
            .dropdown_menu(move |mut m, _, _| {
                for (name, next) in items.iter().cloned() {
                    let set = set.clone();
                    m = m.item(crate::ui::menu_text_item(name.clone()).checked(name == value).on_click(move |_, _, cx| set(next, cx)));
                }
                m
            })
            .into_any_element()
    };
    let current = settings.kind.unwrap_or("Show all");
    let type_items = MEASURE_TYPES.iter().map(|t| (t.to_string(), MeasureSettings { kind: (*t != "Show all").then_some(*t), ..settings })).collect();
    let length_items = LENGTH_UNITS.iter().map(|(n, u)| (n.to_string(), MeasureSettings { length: Some(*u), ..settings })).collect();
    let angle_items = ANGLE_UNITS.iter().map(|(n, u)| (n.to_string(), MeasureSettings { angle: Some(*u), ..settings })).collect();
    let (length_name, angle_name) = unit_names(&units);
    // A 12 px `#666` label, then the select.
    let select_row = |label: &'static str, menu: AnyElement| h_flex().h(px(26.)).px(px(5.)).gap(px(4.)).child(div().text_size(px(12.)).text_color(pal.text_muted).child(label)).child(div().flex_1().mt(px(2.)).child(menu));
    // Onshape's selection box: `#def1fb` with a 1 px blue border (active), the caption small on top once something
    // is listed; a 20 × 24 × cell per chip (`#666` ink, red on hover) that drops it; every second chip 35 % lighter.
    let nothing = rows.is_empty() && !selected.is_empty();
    let empty = selected.is_empty();
    let field = v_flex()
        .mx(px(3.))
        .mt(px(5.))
        .mb(px(5.))
        .rounded(px(2.))
        .border_1()
        .border_color(pal.accent)
        .bg(pal.row_hover)
        .child(div().px(px(6.)).flex().items_center().when(empty, |d| d.h(px(25.)).pt(px(2.)).text_size(px(12.))).when(!empty, |d| d.h(px(16.)).pt(px(2.)).text_size(px(10.))).text_color(rgb(0x555555)).child("Select entities to measure"))
        .children(selected.into_iter().enumerate().map(|(i, t)| {
            let remove = remove.clone();
            h_flex()
                .id(SharedString::from(format!("measure-chip-{i}")))
                .h(px(24.))
                .pl(px(6.))
                .pr(px(5.))
                .text_size(px(13.33))
                .text_color(rgb(0x555555))
                .when(i % 2 == 1, |d| d.bg(hsla(0., 0., 1., 0.35)))
                .child(div().flex_1().truncate().child(t))
                .child(
                    div()
                        .id("x")
                        .group("measure-x")
                        .w(px(20.))
                        .h(px(24.))
                        .pl(px(5.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .map(|d| crate::ui_script::mark(d, move || format!("button:x:measure:{i}")))
                        .child(crate::ui::glyph("ui-clear", 9., pal.icon_tertiary).group_hover("measure-x", |s| s.text_color(pal.error)))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            remove(i, cx);
                        }),
                )
        }));
    // The distance row an X / Y / Z row belongs to (picks its glyph).
    let mut parent = String::new();
    let result_rows: Vec<AnyElement> = rows
        .into_iter()
        .map(|r| {
            if r.axis.is_none() {
                parent = r.label.clone();
            }
            // "12.5 in" -> monospace number on an underline and the unit.
            let (num, unit) = r.value.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((r.value.clone(), String::new()));
            let value = h_flex().gap(px(2.)).child(crate::ui::measure_value(num)).child(div().text_size(px(12.)).child(unit));
            // Live (part-studio/82): labels, values and units all `#666`.
            let row = h_flex().min_h(px(26.)).pl(px(4.)).pr(px(9.)).gap(px(4.)).text_size(px(12.)).text_color(pal.text_muted);
            match r.axis {
                // Live (part-studio/495): the letter, then a glyph in the axis
                // colour: arrows under a distance, converging arrows under Min
                // dist, an I-beam under Max dist.
                Some(i) => {
                    let (name, color, arrow) = [("X", 0xbd3039, "axis-arrow-x"), ("Y", 0x009400, "axis-arrow-y"), ("Z", 0x1651b0, "axis-arrow-z")][i];
                    let glyph = if parent.starts_with("Min") {
                        crate::ui::glyph("measure-min-dist", 16., rgb(color))
                    } else if parent.starts_with("Max") {
                        crate::ui::glyph("measure-max-dist", 16., rgb(color))
                    } else {
                        crate::ui::glyph(arrow, 14., rgb(color))
                    };
                    row.pl(px(20.)).child(h_flex().child(div().text_size(px(15.)).text_color(rgb(0x999999)).child(name)).child(glyph)).child(value)
                }
                None => row.child(div().child(format!("{}:", r.label))).child(value),
            }
            .into_any_element()
        })
        .collect();
    let help = div().size(px(14.)).rounded_full().flex().items_center().justify_center().child(crate::ui::glyph("help-dot", 15.6, crate::theme::help_dot(0xaaaaaa)));
    v_flex()
        .id("measure-panel")
        .debug_selector(|| "measure-panel".into())
        .occlude()
        .w(px(220.))
        .bg(pal.dialog_bg)
        .shadow(vec![BoxShadow { color: hsla(0., 0., 0., 0.2), offset: point(px(0.), px(5.)), blur_radius: px(10.), spread_radius: px(0.), inset: false }])
        .text_color(pal.text)
        .child(
            h_flex().h(px(29.)).pl(px(6.)).border_b_1().border_color(pal.border).child(div().flex_1().text_size(px(13.)).font_weight(FontWeight::MEDIUM).child("Measure")).child(
                // Live (part-studio/82): a thin `#999` ×, not the dialogs' red ✕.
                div()
                    .id("measure-close")
                    .map(|d| crate::ui_script::mark(d, || "button:close:measure".into()))
                    .size(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor(CursorStyle::Arrow)
                    .hover(|d| d.bg(pal.panel_hover))
                    .child(crate::ui::glyph("panel-close", 20., rgb(0x999999)))
                    .on_click(move |_, window, cx| close(window, cx)),
            ),
        )
        .child(field)
        .child(select_row("Measure type:", select("measure-type", current.to_string(), type_items, cx)))
        .child(select_row("Length unit:", select("measure-length-unit", length_name, length_items, cx)))
        .child(select_row("Angle unit:", select("measure-angle-unit", angle_name, angle_items, cx)))
        .child(crate::ui::os_checkbox("measure-ref", "Reference coordinate system", false))
        .child(div().h(px(5.)))
        // Live (part-studio/2244): a selection with nothing to measure says so in a 202 px info box.
        .when(nothing, |d| {
            let (fill, outline, text) = crate::ui::alert_colors(crate::ui::AlertKind::Info);
            d.child(div().mt(px(6.)).mb(px(9.)).ml(px(5.)).w(px(202.)).rounded(px(2.)).border_1().border_color(outline).bg(fill).pt(px(4.)).pb(px(7.)).px(px(11.)).text_size(px(14.)).line_height(px(21.)).text_color(text).child("No measurements available for current selection."))
        })
        .children(result_rows)
        // Live: a 1 px `#d7d7d7` line over a 21 px `#eee` band with the ?.
        .child(div().h(px(6.)))
        .child(h_flex().h(px(22.)).px(px(4.)).justify_end().border_t_1().border_color(pal.border).bg(rgb(0xeeeeee)).child(help))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn rows_filter_and_convert() {
        let doc = UnitPrefs::default();
        let results = vec![("Min dist".to_string(), Measurement::Distance { distance: 0.01, dx: 0.01, dy: 0.0, dz: 0.0, a: Default::default(), b: Default::default() }), ("Area".to_string(), Measurement::Area(1e-4))];
        let all = rows(&results, &MeasureSettings::default(), &doc);
        assert_eq!(all.len(), 5, "distance + X/Y/Z + area");
        let areas = rows(&results, &MeasureSettings { kind: Some("Surface area"), ..Default::default() }, &doc);
        assert_eq!(areas.len(), 1);
        let mm = rows(&results, &MeasureSettings { length: Some(LengthUnit::Millimeter), ..Default::default() }, &doc);
        assert!(mm[0].value.ends_with("mm"), "{:?}", mm[0]);
        let both = vec![("Max dist".to_string(), Measurement::Distance { distance: 0.02, dx: 0.0, dy: 0.0, dz: 0.02, a: Default::default(), b: Default::default() }), results[0].clone()];
        let r = rows(&both, &MeasureSettings::default(), &doc);
        assert_eq!((r[0].label.as_str(), r[4].label.as_str()), ("Min dist", "Max dist"));
        // Touching (live2 asm-dialogs-1119 mpz): Max dist with its X / Y / Z, then Min dist 0 alone.
        let touching = vec![("Min dist".to_string(), Measurement::Distance { distance: 0.0, dx: 0.0, dy: 0.0, dz: 0.0, a: Default::default(), b: Default::default() }), both[0].clone()];
        let r = rows(&touching, &MeasureSettings::default(), &doc);
        assert_eq!(r.iter().map(|r| r.label.as_str()).collect::<Vec<_>>(), ["Max dist", "", "", "", "Min dist"]);
    }

    #[test]
    fn an_angle_reads_in_degrees_to_three_places() {
        let units = UnitPrefs { length: LengthUnit::Millimeter, ..UnitPrefs::default() };
        assert_eq!(format(Quantity::new(std::f64::consts::FRAC_PI_2, Dim::ANGLE), &units), "90.000 deg");
    }

    /// Live asm-measure-face-cylinder-panel s4: chips with their ×, the selects' labels, the checkbox, then each row's
    /// label, number and unit (no axis letter; a squared unit as its "2").
    #[test]
    fn the_panel_reads_as_live_recorder_reads_it() {
        let units = UnitPrefs { length: LengthUnit::Millimeter, ..UnitPrefs::default() };
        let row = |label: &str, value: &str, axis| Row { label: label.into(), value: value.into(), axis };
        let rows = [row("Min dist", "35.000 mm", None), row("Min dist", "-35.000 mm", Some(0)), row("Area", "1742.478 mm²", None)];
        let st = ui_state(&["Face of Part 1 <1>".into()], &rows, MeasureSettings::default(), &units);
        let text: Vec<&str> = st["text"].as_array().unwrap().iter().filter_map(|t| t.as_str()).collect();
        assert_eq!(
            text,
            ["Select entities to measure", "Face of Part 1 <1>", "×", "Measure type:", "Length unit:", "Angle unit:", "[ ] Reference coordinate system", "Reference coordinate system", "Min dist:", "35.000", "mm", "-35.000", "mm", "Area:", "1742.478", "2"]
        );
        assert_eq!(st["fields"][1]["value"], "Millimeter");
        assert_eq!(st["fields"][0]["value"], "Show all");
    }
}
