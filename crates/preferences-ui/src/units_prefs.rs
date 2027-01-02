//! Preferences › Decimal format and Units (live prefs/00–01,
//! dom/preferences-full.txt): "Use comma as decimal separator"
//! (`noshape_units::set_comma_decimal`: typed expressions accept `1,5`, values
//! show with a comma), the default units of newly created documents, each
//! quantity's "Display decimals", and the Time format. Kept in the config
//! dir; new documents (`new_document`) start with these units, and document
//! times follow the time format (`start_library::format_onshape_time`).

pub use crate::user_units::{UserUnits, apply, current, new_document, save, time_24h};
use crate::user_units::{DECIMALS, OTHER_DECIMALS};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_units::{AngleUnit, LENGTH_UNITS_SHOWN, OTHER_UNITS, OTHER_UNITS_SHOWN};
use std::cell::Cell;
use std::rc::Rc;

/// Unit select 226 px, decimals select 150 px, both 34 px (live 916–950).
const UNIT_W: f32 = 226.;
const DEC_W: f32 = 150.;
const ANGLE_DECIMALS: usize = 7;

/// How a pick (the option's index) changes the draft.
type SetFn = Rc<dyn Fn(&mut UserUnits, usize)>;

/// One select of the section: its options, the shown index and how a pick
/// changes the draft.
struct Choice {
    id: &'static str,
    width: f32,
    options: Vec<String>,
    at: usize,
    set: SetFn,
}

pub struct UnitsPrefsView {
    saved: UserUnits,
    edited: UserUnits,
    /// The select whose native list is open (its id) and the list's
    /// dismiss subscription.
    open: Option<(&'static str, Subscription)>,
    /// When a list last closed: the click on its field that closed it must
    /// not reopen it.
    closed_at: Option<std::time::Instant>,
    bounds: std::collections::HashMap<&'static str, Rc<Cell<Bounds<Pixels>>>>,
}

impl Default for UnitsPrefsView {
    fn default() -> Self {
        Self::new()
    }
}

impl UnitsPrefsView {
    pub fn new() -> Self {
        let saved = current();
        Self { saved, edited: saved, open: None, closed_at: None, bounds: Default::default() }
    }

    fn decimals(n: usize) -> Vec<String> {
        DECIMALS[..n].iter().map(|s| s.to_string()).collect()
    }

    /// The rows in Onshape's order: (label, unit choice, decimals choice).
    fn rows(&self) -> Vec<(String, Choice, Choice)> {
        const IDS: [(&str, &str); 9] = [("u-0", "d-0"), ("u-1", "d-1"), ("u-2", "d-2"), ("u-3", "d-3"), ("u-4", "d-4"), ("u-5", "d-5"), ("u-6", "d-6"), ("u-7", "d-7"), ("u-8", "d-8")];
        let u = self.edited.units;
        let other = |k: usize| -> (String, Choice, Choice) {
            let (label, _, names, _, _) = OTHER_UNITS[k];
            let shown = OTHER_UNITS_SHOWN[k];
            let n = OTHER_DECIMALS[k];
            (
                format!("{label} default unit"),
                Choice { id: IDS[k].0, width: UNIT_W, options: shown.iter().map(|&i| names[i as usize].to_string()).collect(), at: shown.iter().position(|&i| i == u.other[k].0).unwrap_or(0), set: Rc::new(move |e, i| e.units.other[k].0 = shown[i]) },
                Choice { id: IDS[k].1, width: DEC_W, options: Self::decimals(n), at: (u.other[k].1 as usize).min(n - 1), set: Rc::new(move |e, i| e.units.other[k].1 = i as u8) },
            )
        };
        let length = (
            "Length default unit".to_string(),
            Choice { id: "u-length", width: UNIT_W, options: LENGTH_UNITS_SHOWN.iter().map(|l| l.name().to_string()).collect(), at: LENGTH_UNITS_SHOWN.iter().position(|l| *l == u.length).unwrap_or(0), set: Rc::new(|e, i| e.set_length_unit(LENGTH_UNITS_SHOWN[i])) },
            Choice { id: "d-length", width: DEC_W, options: Self::decimals(u.length.display_decimals()), at: (u.length_precision as usize).min(u.length.display_decimals() - 1), set: Rc::new(|e, i| e.units.length_precision = i as u8) },
        );
        let angle = (
            "Angle default unit".to_string(),
            Choice { id: "u-angle", width: UNIT_W, options: AngleUnit::ALL.iter().map(|a| a.name().to_string()).collect(), at: AngleUnit::ALL.iter().position(|a| *a == u.angle).unwrap_or(0), set: Rc::new(|e, i| e.units.angle = AngleUnit::ALL[i]) },
            Choice { id: "d-angle", width: DEC_W, options: Self::decimals(ANGLE_DECIMALS), at: (u.angle_precision as usize).min(ANGLE_DECIMALS - 1), set: Rc::new(|e, i| e.units.angle_precision = i as u8) },
        );
        // Length, Linear acceleration, Angle, Angular velocity, then the mechanical quantities.
        let mut rows = vec![length, other(0), angle, other(1)];
        rows.extend((2..OTHER_UNITS.len()).map(other));
        rows
    }

    /// A browser `<select>` (live: 34 px, 1 px `#aaa`, radius 5.25, `#777` arrow) whose
    /// list is the native-select menu right under it.
    fn select(&mut self, c: Choice, field: String, cx: &mut Context<Self>) -> AnyElement {
        let bounds = self.bounds.entry(c.id).or_default().clone();
        let open = self.open.as_ref().is_some_and(|(id, _)| *id == c.id);
        let label = c.options.get(c.at).cloned().unwrap_or_default();
        crate::ui_script::note_field(|| serde_json::json!({ "label": field, "kind": "select", "value": label }));
        let (id, width, options, at, set) = (c.id, c.width, c.options, c.at, c.set);
        let b2 = bounds.clone();
        div()
            .id(id)
            .map(|d| crate::ui_script::mark(d, || format!("field:{field}")))
            .relative()
            .w(px(width))
            .h(noshape_ui::item_height(34.))
            .flex_none()
            .pl(noshape_ui::room(10.))
            .pr(noshape_ui::room(10.))
            .flex()
            .items_center()
            .justify_between()
            .rounded(noshape_ui::corner(5.25))
            .border_1()
            .border_color(if open { noshape_ui::role::accent_fill() } else { noshape_ui::role::border_control() })
            .bg(noshape_ui::role::surface_panel())
            .cursor_pointer()
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .map(|d| noshape_ui::page_select(d, width, open))
            .child(div().flex_1().min_w_0().truncate().child(label))
            // Chrome's select arrow: an 8 × 5 `#777` triangle (live prefs/01).
            .child(crate::os_ui::select_arrow())
            .child(canvas(move |b, _, _| b2.set(b), |_, _, _, _| {}).absolute().top_0().left_0().size_full())
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                let was_open = this.open.take().is_some_and(|(o, _)| o == id);
                if was_open || this.closed_at.is_some_and(|t| t.elapsed().as_millis() < 300) {
                    cx.notify();
                    return;
                }
                let view = cx.entity();
                let (options, set) = (options.clone(), set.clone());
                let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                    m = m.native_select(width);
                    for (i, o) in options.iter().enumerate() {
                        let (v, set) = (view.clone(), set.clone());
                        m = m.item(crate::os_menu::OsMenuItem::new(o.clone()).checked(i == at).on_click(move |_, _, cx| {
                            v.update(cx, |this, cx| {
                                set(&mut this.edited, i);
                                cx.notify();
                            })
                        }));
                    }
                    m
                });
                let sub = cx.subscribe(&menu, |this, _, _: &DismissEvent, cx| {
                    this.open = None;
                    this.closed_at = Some(std::time::Instant::now());
                    cx.notify();
                });
                this.open = Some((id, sub));
                let b = bounds.get();
                crate::os_menu::open_under(b, 1., false, menu, window, cx);
                cx.notify();
            }))
            .into_any_element()
    }
}

/// A row's label in the UI language: "<quantity> default unit" by live's template ("Länge Standardeinheit").
pub(crate) fn shown_label(english: &str) -> String {
    match english.strip_suffix(" default unit") {
        Some(quantity) => crate::i18n::template("__name__ default unit", &[("name", quantity)]),
        None => crate::i18n::tr(english),
    }
}

impl Render for UnitsPrefsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let changed = self.edited != self.saved;
        let label = |t: String| div().h(noshape_ui::text_line(21.)).text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_name).child(t);
        let mut rows: Vec<AnyElement> = Vec::new();
        for (i, (name, unit, dec)) in self.rows().into_iter().enumerate() {
            let (unit, dec) = (self.select(unit, format!("Units › {name}"), cx), self.select(dec, format!("Units › {name} › Display decimals"), cx));
            rows.push(
                h_flex()
                    .id(("units-row", i))
                    .joined()
                    .items_end()
                    .mb(noshape_ui::room(12.))
                    .child(v_flex().form_row().w(px(UNIT_W)).child(label(shown_label(&name))).child(div().mt(noshape_ui::room(5.)).child(unit)))
                    .child(v_flex().form_row().ml(noshape_ui::room(22.)).w(px(DEC_W)).child(label(crate::i18n::tr("Display decimals"))).child(div().mt(noshape_ui::room(5.)).child(dec)))
                    .child(div().ml(noshape_ui::room(12.)).when(!noshape_ui::floating(), |d| d.mb(noshape_ui::room(7.)).size(noshape_ui::length::glyph_xl())).child(crate::ui::help_link("Default units", div()).child(crate::assets::icon("help-gray", 20., cx))))
                    .into_any_element(),
            );
        }
        let time = self.select(
            Choice { id: "u-time", width: DEC_W, options: vec!["12 hour".into(), "24 hour".into()], at: usize::from(self.edited.time_24h), set: Rc::new(|e, i| e.time_24h = i == 1) },
            "Units › Time format".into(),
            cx,
        );
        v_flex()
            .mb(noshape_ui::section_gap(38.))
            .child(
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .pl(noshape_ui::room(15.))
                    .border_b_1()
                    .border_color(noshape_ui::role::text_primary())
                    .map(noshape_ui::page_section)
                    .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child("Units")),
            )
            .child(
                v_flex()
                    .pl(noshape_ui::room(15.))
                    .pt(noshape_ui::room(18.))
                    .child(
                        h_flex()
                            // Live: 16 px (wider than the 14 px labels).
                            .text_size(noshape_ui::pane_text(16.))
                            .line_height(noshape_ui::text_line(24.))
                            .text_color(noshape_ui::role::text_primary())
                            .when(noshape_ui::floating(), |d| noshape_ui::bare_text(d).flex_wrap())
                            .child("Change the default units for all newly created documents. Units for existing documents are not changed.\u{a0}")
                            .child(
                                div()
                                    .id("units-learn-more")
                                    .text_color(noshape_ui::role::text_link())
                                    .underline()
                                    .map(noshape_ui::underlined_words)
                                    .cursor_pointer()
                                    .child("Learn more about default units.")
                                    .map(|d| crate::ui_script::mark(d, || "button:Units › Learn more about default units.".into()))
                                    .on_click(|_, _, cx| noshape_app_core::help::open("Default units", cx)),
                            ),
                    )
                    .child(v_flex().mt(noshape_ui::room(20.)).children(rows))
                    .child(v_flex().child(label(crate::i18n::tr("Time format"))).child(div().mt(noshape_ui::room(5.)).child(time)))
                    .child(
                        h_flex().mt(noshape_ui::room(24.)).child(
                            div()
                                .id("units-save")
                                .map(|d| {
                                    crate::ui_script::note_field(|| serde_json::json!({ "label": "Units › Save changes", "kind": "button", "value": changed }));
                                    crate::ui_script::mark(d, || "button:Units › Save changes".into())
                                })
                                .map(|d| match noshape_ui::floating() {
                                    true => noshape_ui::page_button(d, changed),
                                    false => d
                                        .h(noshape_ui::item_height(34.))
                                        .px(noshape_ui::room(10.5))
                                        .flex()
                                        .items_center()
                                        .rounded(noshape_ui::corner(5.25))
                                        .bg(noshape_ui::role::action_fill())
                                        .text_size(noshape_ui::text_step(14.))
                                        .text_color(noshape_ui::role::text_on_accent())
                                        .when(!changed, |d| d.opacity(noshape_ui::greyed(0.4))),
                                })
                                .when(changed, |d| {
                                    d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        // The Decimal format section saves its own field.
                                        let mut u = current();
                                        u.units = this.edited.units;
                                        u.time_24h = this.edited.time_24h;
                                        save(u);
                                        this.saved = this.edited;
                                        crate::prefs_general::toast(crate::i18n::tr("Default units updated."), cx);
                                        // Document times shown elsewhere follow the new format.
                                        window.refresh();
                                        cx.notify();
                                    }))
                                })
                                .child("Save changes"),
                        ),
                    ),
            )
    }
}

/// Preferences › Decimal format (live prefs/00): the checkbox and "Save
/// decimal format".
pub struct DecimalPrefsView {
    saved: bool,
    edited: bool,
}

impl Default for DecimalPrefsView {
    fn default() -> Self {
        let saved = current().comma_decimal;
        Self { saved, edited: saved }
    }
}

impl Render for DecimalPrefsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (on, changed) = (self.edited, self.edited != self.saved);
        v_flex()
            .mb(noshape_ui::section_gap(38.))
            .child(
                h_flex()
                    .h(noshape_ui::item_height(32.))
                    .pl(noshape_ui::room(15.))
                    .border_b_1()
                    .border_color(noshape_ui::role::text_primary())
                    .map(noshape_ui::page_section)
                    .child(div().text_size(noshape_ui::text_step(18.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_section_name).child("Decimal format")),
            )
            .child(
                v_flex()
                    .pl(noshape_ui::room(15.))
                    .pt(noshape_ui::room(16.))
                    .child(
                        // A browser checkbox: 13 px box, the label 3 px after it (live 686).
                        h_flex()
                            .id("decimal-comma")
                            .map(|d| {
                                crate::ui_script::note_field(|| serde_json::json!({ "label": "Decimal format › Use comma as decimal separator", "kind": "checkbox", "value": on }));
                                crate::ui_script::mark(d, || "checkbox:Decimal format › Use comma as decimal separator".into())
                            })
                            .h(noshape_ui::text_line(21.))
                            .gap(noshape_ui::check_gap(3.))
                            .cursor_pointer()
                            .text_size(noshape_ui::text_step(14.))
                            .text_color(noshape_ui::role::text_primary())
                            .map(noshape_ui::page_check)
                            .map(|line| noshape_ui::page_setting(line, noshape_ui::page_switch(crate::os_ui::checkbox_box(on), on), "Use comma as decimal separator"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.edited = !this.edited;
                                cx.notify();
                            })),
                    )
                    .child(
                        h_flex().mt(noshape_ui::room(30.)).child(
                            div()
                                .id("decimal-save")
                                .map(|d| {
                                    crate::ui_script::note_field(|| serde_json::json!({ "label": "Decimal format › Save decimal format", "kind": "button", "value": changed }));
                                    crate::ui_script::mark(d, || "button:Decimal format › Save decimal format".into())
                                })
                                .map(|d| match noshape_ui::floating() {
                                    true => noshape_ui::page_button(d, changed),
                                    false => d
                                        .h(noshape_ui::item_height(34.))
                                        .px(noshape_ui::room(10.5))
                                        .flex()
                                        .items_center()
                                        .rounded(noshape_ui::corner(5.25))
                                        .bg(noshape_ui::role::action_fill())
                                        .text_size(noshape_ui::text_step(14.))
                                        .text_color(noshape_ui::role::text_on_accent())
                                        .when(!changed, |d| d.opacity(noshape_ui::greyed(0.4))),
                                })
                                .when(changed, |d| {
                                    d.cursor_pointer().on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        let mut u = current();
                                        u.comma_decimal = this.edited;
                                        save(u);
                                        noshape_units::set_comma_decimal(this.edited);
                                        this.saved = this.edited;
                                        crate::prefs_general::toast(crate::i18n::tr("Decimal format updated."), cx);
                                        // Values on screen follow the new separator.
                                        window.refresh();
                                        cx.notify();
                                    }))
                                })
                                .child("Save decimal format"),
                        ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_units::UnitPrefs;
    // `gpui_kit::*` (via super) exports gpui's `test` attribute; use std's.
    use std::prelude::v1::test;

    #[test]
    fn rows_follow_onshape() {
        let v = UnitsPrefsView::new();
        let rows = v.rows();
        let labels: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Length default unit",
                "Linear acceleration default unit",
                "Angle default unit",
                "Angular velocity default unit",
                "Mass default unit",
                "Density default unit",
                "Force default unit",
                "Frequency default unit",
                "Moment default unit",
                "Pressure default unit",
                "Energy default unit"
            ]
        );
        // Live's decimals counts with Length in Millimeter (behaviours 215): 6 7 7 7 8 9 9 9 8 9 9.
        let counts: Vec<usize> = rows.iter().map(|r| r.2.options.len()).collect();
        assert_eq!(counts, [6, 7, 7, 7, 8, 9, 9, 9, 8, 9, 9]);
    }

    /// Live 11-18 Preferences › Units: Display decimals is kept per unit; Length in Inch shows Inch's own 0.123 and a list
    /// to 0.123456, Millimeter's ends at 0.12345.
    #[test]
    fn length_decimals_are_kept_per_unit() {
        let mut v = UnitsPrefsView::new();
        v.edited = UserUnits::default();
        v.edited.units.length_precision = 5;
        let length = |v: &UnitsPrefsView| {
            let rows = v.rows();
            (rows[0].2.options.last().cloned().unwrap_or_default(), rows[0].2.at)
        };
        assert_eq!(length(&v), ("0.12345".to_string(), 5), "Millimeter at 0.12345");
        v.edited.set_length_unit(noshape_units::LengthUnit::Inch);
        assert_eq!(length(&v), ("0.123456".to_string(), 3), "Inch shows its own 0.123");
        v.edited.units.length_precision = 6;
        v.edited.set_length_unit(noshape_units::LengthUnit::Millimeter);
        assert_eq!(length(&v), ("0.12345".to_string(), 5), "back to Millimeter's 0.12345");
        v.edited.set_length_unit(noshape_units::LengthUnit::Inch);
        assert_eq!(length(&v).1, 6, "and Inch's 0.123456");
    }

    #[test]
    fn prefs_round_trip() {
        let u = UserUnits { units: UnitPrefs::imperial(), time_24h: true, comma_decimal: true, ..Default::default() };
        let t = serde_json::to_string(&u).unwrap_or_default();
        assert_eq!(serde_json::from_str::<UserUnits>(&t).ok(), Some(u));
        assert_eq!(serde_json::from_str::<UserUnits>("{}").ok(), Some(UserUnits::default()));
    }
}
