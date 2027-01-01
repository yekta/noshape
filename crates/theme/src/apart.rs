//! Whether the states a user has to tell apart look different: at rest, hovered, selected, open, hidden, failing
//! (docs/DESIGN.md "Contrast"). Distances are in OKLab times 100.

use crate::{Color, Theme, parse, shipped, shipped_source};

/// Between two fills of one item.
const FILL: f32 = 1.8;
/// Between two lines, or two fills in the 3D view.
const MARK: f32 = 2.5;
/// Between two texts.
const INK: f32 = 6.0;
const TEXT: f32 = 4.5;
const LINE: f32 = 3.0;
/// An edge seen through the part it is behind: paler than the others, but there.
const HIDDEN: f32 = 1.2;
/// From here on two colours differ enough in hue to be told apart when they are equally bright.
const HUE: f32 = 12.0;

fn oklab(c: Color) -> [f32; 3] {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (lin(c.r), lin(c.g), lin(c.b));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s]
}

fn distance(a: Color, b: Color) -> f32 {
    oklab(a).iter().zip(oklab(b)).map(|(a, b)| (a - b).powi(2)).sum::<f32>().sqrt() * 100.0
}

struct Check {
    theme: String,
    found: Vec<String>,
}

impl Check {
    /// `states` lie on `ground`: each pair at least `apart`, each at least `contrast` to 1 on the ground.
    fn states(&mut self, what: &str, ground: Color, apart: f32, contrast: f32, states: &[(&str, Color)]) {
        let seen: Vec<(&str, Color)> = states.iter().map(|(name, c)| (*name, c.over(ground))).collect();
        for (k, (a, x)) in seen.iter().enumerate() {
            for (b, y) in &seen[k + 1..] {
                let by = distance(*x, *y);
                if by < apart {
                    self.found.push(format!("{}: {what}: {a} and {b} look alike ({by:.1}, needs {apart})", self.theme));
                }
            }
            let ratio = x.contrast(ground);
            if ratio < contrast {
                self.found.push(format!("{}: {what}: {a} can't be seen ({ratio:.2}:1, needs {contrast}:1)", self.theme));
            }
        }
    }

    /// Fills of one item, which has none at rest.
    fn fills(&mut self, what: &str, ground: Color, states: &[(&str, Color)]) {
        let mut all = vec![("at rest", ground)];
        all.extend(states);
        self.states(what, ground, FILL, 1.0, &all);
    }
}

/// The states of `t` that look alike, or can't be seen where they are.
fn alike(t: &Theme) -> Vec<String> {
    let mut c = Check { theme: t.name.clone(), found: Vec::new() };
    let panel = t.surface.panel;
    let (hover, selected, lit) = (t.state.hover, t.state.selected, t.shell.rail_on);

    let half = |c: Color| c.with_alpha(c.a * 0.5);
    for (what, ground) in [("a panel's rows", panel), ("a dialog's rows", t.surface.raised)] {
        c.fills(what, ground, &[("selected", selected), ("dragged", half(selected))]);
        c.fills(what, ground, &[("hovered", t.row.hover), ("selected", selected), ("related", t.state.related)]);
    }
    c.fills("the documents' rows", t.start.page, &[("hovered", t.start.table.hover), ("selected", t.start.table.on)]);
    c.fills("the documents' rows", t.start.page, &[("selected", t.start.table.on), ("dragged", half(t.start.table.on))]);
    c.fills("the versions", panel, &[("hovered", t.version_graph.row_hover), ("selected", t.version_graph.row_on)]);
    c.fills("the documents page's places", t.start.side, &[("hovered", t.start.nav.hover), ("open", t.start.nav.on)]);
    c.fills("the Sheets panel", panel, &[("hovered", t.drawing.sheet_hover), ("selected", t.drawing.sheet_selected), ("open", t.drawing.sheet_tinted)]);
    c.fills("a table's head", t.surface.table_head, &[("with the focus", t.surface.table_head_on)]);
    c.fills("the document's tabs", t.surface.app, &[("hovered", t.shell.tab.cell_hover), ("open", t.shell.tab.on)]);
    c.fills("a dialog's tabs", t.segment.track, &[("open", t.segment.thumb)]);
    c.fills("a dialog's side", panel, &[("hovered", t.form.side.hover), ("open", t.form.side.on)]);
    c.fills("the toolbar", panel, &[("hovered", hover), ("running", t.tool.on), ("running and hovered", t.tool.on_hover)]);
    c.fills("the sketch toolbar", panel, &[("hovered", hover), ("running", t.tool.on), ("running and hovered", t.tool.sketch_on_hover)]);
    c.fills("a strip of icons", panel, &[("hovered", hover), ("open", lit)]);
    let button = t.button.secondary.over(panel);
    c.fills("a panel's buttons", button, &[("hovered", t.button.secondary_hover), ("switched on", lit.over(panel))]);
    let action = &t.form.action;
    for (what, ground, [rest, hovered, pressed]) in [
        ("a dialog's main button", t.surface.raised, [t.action.fill, t.action.hover, t.action.pressed]),
        ("a form's \u{2713}", panel, [action.accept, action.accept_hover, action.accept_pressed]),
        ("a form's \u{2715}", panel, [action.cancel, action.cancel_hover, action.cancel_pressed]),
        ("a delete button", t.danger.fill, [t.danger.fill, t.button.danger_hover, t.button.danger_pressed]),
    ] {
        c.states(what, ground, FILL, 1.0, &[("at rest", rest), ("hovered", hovered), ("pressed", pressed)]);
    }
    c.states("a dialog's main button", t.surface.raised, FILL, 1.0, &[("at rest", t.action.fill), ("greyed", t.action.disabled)]);
    c.states("a button's text", t.surface.raised, INK, 1.0, &[("at rest", t.text.primary), ("greyed", t.button.off_text)]);
    c.fills("a menu", t.surface.raised, &[("hovered", t.menu.hover), ("ticked", t.menu.checked)]);
    c.states("a group's arrow", panel, INK, 2.0, &[("at rest", t.icon.faint), ("with nothing to unfold", t.icon.quiet)]);
    c.fills("tiles", panel, &[("hovered", hover), ("chosen", selected)]);
    c.states("a detail's shapes, greyed", panel, FILL, 1.0, &[("the others", t.drawing.shape_off), ("the chosen one", t.drawing.shape_on)]);

    let names = [("shown", t.text.primary), ("hidden", t.text.faint), ("failing", t.danger.text), ("hidden and failing", t.assembly.failed_hidden)];
    for (what, fill) in [("names", panel), ("names of hovered rows", t.row.hover.over(panel)), ("names of selected rows", selected.over(panel))] {
        c.states(what, fill, INK, TEXT, &names);
    }

    let view = &t.view3d;
    let (space, light) = (view.background, &view.highlight);
    let sketch = &view.sketch;
    c.states("sketch lines", space, MARK, LINE, &[("free", sketch.under_defined), ("defined", sketch.defined), ("conflicting", sketch.conflict), ("hovered", light.hover), ("selected", light.selected)]);
    c.states("parts' outlines", space, MARK, LINE, &[
        ("hovered", light.hover),
        ("selected", light.selected),
        ("with something selected", light.part_of_selected),
        ("with a lit connector", light.part_of_connector),
        ("open edges", view.edge.boundary),
    ]);
    c.states("points", space, MARK, LINE, &[("hovered", view.point.hover.disc), ("selected", view.point.selected.disc)]);
    let size = &view.dimension;
    c.states("dimensions", space, MARK, LINE, &[("driving", size.driving), ("driven", size.driven), ("hovered", size.hover), ("selected", size.selected)]);
    c.states("faces", view.unshaded_face, MARK, 1.0, &[("at rest", view.unshaded_face), ("hovered", light.hover_fill), ("selected", light.selected_fill), ("picked for a chip", light.chip_fill)]);
    let mate = &view.mate;
    c.states("mates", space, MARK, 1.0, &[("at rest", mate.fill), ("inactive", mate.inactive), ("hovered", mate.hover), ("selected", mate.selected), ("selected and hovered", mate.hover_on_selected)]);
    c.states("planes", space, FILL, 1.0, &[("at rest", view.plane.fill), ("selected", view.plane.selected), ("picked", view.plane.picked), ("nothing", space)]);
    c.states("sketch regions", space, FILL, 1.0, &[("at rest", view.region.fill), ("hovered", view.region.selected), ("nothing", space)]);
    c.states("lines of a sketch that isn't open", space, MARK, 2.0, &[("open", sketch.defined), ("not open", sketch.inactive)]);
    c.states("a sheet's lines", Color::rgb(0xffffff), MARK, LINE, &[("hovered", view.sheet.hover), ("selected", view.sheet.selected), ("related", view.sheet.related)]);
    let parts = &view.part;
    for (what, face) in [
        ("first", parts.first),
        ("second", parts.second),
        ("third", parts.third),
        ("fourth", parts.fourth),
        ("fifth", parts.fifth),
        ("sixth", parts.sixth),
        ("seventh", parts.seventh),
        ("eighth", parts.eighth),
    ] {
        let contrast = if distance(view.edge.hidden, face) < HUE { HIDDEN } else { 1.0 };
        c.states(&format!("edges on the {what} part"), face, MARK, contrast, &[("hidden", view.edge.hidden), ("visible", view.edge.shaded)]);
    }
    c.states("edges of parts that aren't shaded", view.unshaded_face, MARK, HIDDEN, &[("hidden", view.edge.hidden_unshaded), ("visible", view.edge.unshaded)]);
    c.found
}

#[test]
fn states_can_be_told_apart() {
    let found: Vec<String> = ["light", "dark"].iter().flat_map(|name| alike(shipped(name).unwrap())).collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A colour that was wrong once is reported when it is put back, and nothing else is.
#[test]
fn a_state_that_looks_like_another_is_reported() {
    for (name, section, old, about, says) in [
        ("light", "drawing", "sheet-tinted = \"surface.control\"", "Sheets panel", "hovered and open look alike"),
        ("light", "assembly", "failed-hidden = \"danger.outline\"", "names", "hidden and failing can't be seen"),
        ("light", "view3d.highlight", "part-of-selected = \"#ffa033\"", "parts' outlines", "with something selected can't be seen"),
        ("light", "view3d.highlight", "part-of-connector = \"#f2c36c / 85%\"", "parts' outlines", "with a lit connector can't be seen"),
        ("light", "view3d.edge", "hidden = \"#d9d9d9\"", "edges on", "hidden can't be seen"),
        ("dark", "view3d.edge", "hidden = \"#d9d9d9\"", "edges on", "hidden can't be seen"),
        ("light", "tool", "on-hover = \"state.hover\"", "toolbar", "hovered and running and hovered look alike"),
        ("dark", "tool", "on-hover = \"state.hover\"", "toolbar", "hovered and running and hovered look alike"),
        ("light", "drawing", "shape-on = \"surface.control\"", "detail's shapes", "the others and the chosen one look alike"),
        ("light", "icon", "quiet = \"border.subtle\"", "group's arrow", "with nothing to unfold can't be seen"),
        ("dark", "icon", "quiet = \"border.subtle\"", "group's arrow", "with nothing to unfold can't be seen"),
        ("dark", "shell.tab", "cell-hover = \"state.hover\"", "document's tabs", "hovered and open look alike"),
    ] {
        let theme = parse("old", &format!("name = \"Old\"\nextends = \"{name}\"\n[{section}]\n{old}"), &shipped_source).unwrap();
        let found = alike(&theme);
        assert!(found.iter().any(|f| f.contains(says)) && found.iter().all(|f| f.contains(about)), "{name}: {old}: {about}: {says}, but reported: {found:#?}");
    }
}
