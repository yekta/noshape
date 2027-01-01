//! Onshape's Measure panel (live part-studio/82, 190, 495; behaviours
//! "Measure & mass properties"): 220 px, docked at the bottom right, with
//! "Measure" and a close button, the "Select entities to measure" field,
//! Measure type, Length unit and Angle unit selects, the Reference coordinate
//! system checkbox, and one row per result (distances with signed X / Y / Z
//! sub-rows). The Assembly's (icons2 Round 14), drawn as the Part Studio's
//! own copy in part_studio/menus.rs, which adds the (x) variable buttons.

use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use crate::os_menu::OsMenuItem;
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
    // The measure's own order, as the Part Studio's (live msa436-cyl-cyl s7: Max dist before Min dist for two
    // cylinders, Min first for parallel faces); a zero distance last, with no X / Y / Z (live2 asm-dialogs-1119 mpz:
    // two touching faces read Max dist with its components, then "Min dist: 0.000 mm").
    let zero = |m: &Measurement| matches!(m, Measurement::Distance { distance, .. } if *distance == 0.0);
    let mut ordered: Vec<&(String, Measurement)> = results.iter().collect();
    ordered.sort_by_key(|(_, m)| zero(m));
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
    let units = settings.units(&doc_units);
    let plain = |cx: &App| ButtonCustomVariant::new(cx).color(noshape_ui::measure_select_fill()).foreground(noshape_ui::role::text_primary().into()).hover(noshape_ui::button_pointed(noshape_ui::role::row_hover())).active(noshape_ui::button_pointed(noshape_ui::role::state_selected())).shadow(false);
    // Live (part-studio/82, at 1×): the select over the rest of the row, 14 px black text and a 7 px `#777` ▼ 7 px
    // in from the end of its `#d7d7d7` underline (5 px from the panel's edge).
    let select = |id: &'static str, value: String, items: Vec<(String, MeasureSettings)>, cx: &App| {
        let set = set.clone();
        crate::os_ui::choice_button(Button::new(id)
            .custom(plain(cx))
            .child(noshape_ui::measure_choice(id, value.clone(), |c| crate::ui::menu_arrow("ui-select-caret", 7., c).into_any_element()))
            .map(noshape_ui::measure_select)
            .map(|d| crate::ui_script::mark(d, || format!("dropdown:{value}"))), move |mut m, _, _| {
                for (name, next) in items.iter().cloned() {
                    let set = set.clone();
                    m = m.item(OsMenuItem::new(name.clone()).checked(name == value).on_click(move |_, _, cx| set(next, cx)));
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
    let side = noshape_ui::measure_side;
    // Onshape's selection box: `#def1fb` with a 1 px blue border (active), the caption small on top once something
    // is listed; a 20 × 24 × cell per chip (`#666` ink, red on hover) that drops it; every second chip 35 % lighter.
    let nothing = rows.is_empty() && !selected.is_empty();
    let field = noshape_ui::measure_picks(true)
        .mt(noshape_ui::spaced(5.))
        .mb(noshape_ui::spaced(5.))
        .child(noshape_ui::measure_picks_name(selected.is_empty()).child("Select entities to measure"))
        .children(selected.into_iter().enumerate().map(|(i, t)| {
            let remove = remove.clone();
            noshape_ui::measure_pick(div().id(SharedString::from(format!("measure-chip-{i}"))), i)
                .child(div().flex_1().truncate().child(t))
                .child(
                    div()
                        .id("x")
                        .cursor_pointer()
                        .map(|d| crate::ui_script::mark(d, move || format!("button:x:measure:{i}")))
                        .map(|d| {
                            if noshape_ui::floating() {
                                return crate::os_ui::chip_x(d, noshape_ui::spaced(5.));
                            }
                            let sign = crate::ui::glyph("ui-clear", 9., noshape_ui::role::icon_faint()).group_hover("measure-x", |s| s.text_color(noshape_ui::role::form_error()));
                            d.group("measure-x").w(noshape_ui::length::slot_sm()).h_full().pl(noshape_ui::spaced(5.)).flex().items_center().child(sign)
                        })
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
        .enumerate()
        .map(|(i, r)| {
            if r.axis.is_none() {
                parent = r.label.clone();
            }
            // "12.5 in" -> monospace number on an underline and the unit.
            let (num, unit) = r.value.split_once(' ').map(|(n, u)| (n.to_string(), u.to_string())).unwrap_or((r.value.clone(), String::new()));
            let value = h_flex().gap(noshape_ui::between(2.)).child(noshape_ui::measure_number(num, false)).child(div().text_size(noshape_ui::text_step(12.)).child(unit));
            // Live (part-studio/82): labels, values and units all `#666`.
            let row = noshape_ui::measure_row(r.axis.is_some(), false).debug_selector(move || format!("measure-result-{i}"));
            match r.axis {
                // Live (part-studio/495): the letter, then a glyph in the axis
                // colour: arrows under a distance, converging arrows under Min
                // dist, an I-beam under Max dist.
                Some(i) => {
                    let ((name, color), arrow) = (noshape_ui::measure_axis(i), ["axis-arrow-x", "axis-arrow-y", "axis-arrow-z"][i]);
                    let glyph = if parent.starts_with("Min") {
                        crate::ui::glyph("measure-min-dist", 16., color)
                    } else if parent.starts_with("Max") {
                        crate::ui::glyph("measure-max-dist", 16., color)
                    } else {
                        crate::ui::glyph(arrow, 14., color)
                    };
                    row.child(h_flex().gap(noshape_ui::measure_axis_gap(0.)).child(name).child(glyph)).child(value)
                }
                None => row.child(div().child(format!("{}:", r.label))).child(value),
            }
            .into_any_element()
        })
        .collect();
    let help = crate::ui::help_mark("Measure", noshape_ui::role::icon_help_faint());
    v_flex()
        .id("measure-panel")
        .debug_selector(|| "measure-panel".into())
        .occlude()
        .child(crate::ui::panel_probe("asm-measure"))
        .child(noshape_ui::cover())
        .w(noshape_ui::measure_width())
        .bg(noshape_ui::role::form_fill())
        .map(noshape_ui::form_edge)
        .text_color(noshape_ui::role::text_primary())
        .child(
            noshape_ui::form_header().child(crate::ui::panel_title("asm-measure", noshape_ui::form_title(div()).h_full().flex().items_center().child("Measure"))).child(
                // Live (part-studio/82): a thin `#999` ×, not the dialogs' red ✕.
                div()
                    .id("measure-close")
                    .debug_selector(|| "measure-close".into())
                    .map(|d| crate::ui_script::mark(d, || "button:close:measure".into()))
                    .map(|d| noshape_ui::cancel_box(d, true))
                    .cursor(CursorStyle::Arrow)
                    .child(noshape_ui::cancel_sign(crate::ui::glyph("panel-close", 20., noshape_ui::role::text_hint())))
                    .on_click(move |_, window, cx| close(window, cx)),
            ),
        )
        // A window too low for its rows scrolls them.
        .child(
            v_flex()
                .id("measure-body")
                .debug_selector(|| "measure-body".into())
                .w_full()
                .min_h_0()
                .flex_grow_1()
                .overflow_y_scroll()
                // In a box of their own: a scroll measures from its first child's top, without the field's margin.
                .child(
                    v_flex()
                        .flex_none()
                        .w_full()
                        .child(field)
                        .child(noshape_ui::measure_settings(vec![
                            ("Measure type:", select("measure-type", current.to_string(), type_items, cx)),
                            ("Length unit:", select("measure-length-unit", length_name, length_items, cx)),
                            ("Angle unit:", select("measure-angle-unit", angle_name, angle_items, cx)),
                        ]))
                        .child(noshape_ui::measure_toggle(div(), None).child(crate::ui_script::mark(crate::ui::os_checkbox("measure-ref", "Reference coordinate system", false), || "checkbox:Reference coordinate system".into())))
                        .child(div().h(noshape_ui::spaced(5.)))
                        // Live (part-studio/2244): a selection with nothing to measure says so in a 202 px info box.
                        .when(nothing, |d| {
                            let (fill, outline, text) = crate::ui::alert_colors(crate::ui::AlertKind::Info);
                            d.child(div().mt(noshape_ui::spaced(6.)).mb(noshape_ui::spaced(9.)).ml(side(5.)).w(noshape_ui::measure_width() - side(5.) - side(13.)).rounded(px(noshape_ui::t().radius.small)).border_1().border_color(outline).bg(fill).pt(noshape_ui::spaced(4.)).pb(noshape_ui::spaced(7.)).px(noshape_ui::spaced(11.)).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).text_color(text).child("No measurements available for current selection."))
                        })
                        .children(result_rows),
                ),
        )
        // Live: a 1 px `#d7d7d7` line over a 21 px `#eee` band with the ?.
        .child(div().flex_none().h(noshape_ui::spaced(6.)))
        .child(noshape_ui::measure_foot(4.).flex_none().child(help))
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
        assert_eq!((r[0].label.as_str(), r[4].label.as_str()), ("Max dist", "Min dist"), "the measure's order");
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
