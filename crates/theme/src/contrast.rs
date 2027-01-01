//! Whether a theme can be read: text 4.5:1 on its surface, icons and outlines that carry meaning 3:1 (WCAG 2.2 AA).

use crate::{Color, Theme};

const TEXT: f32 = 4.5;
const GRAPHIC: f32 = 3.0;
/// What lights under the pointer against the same place unlit.
const LIT: f32 = 1.5;
/// A drawing sheet is white in every theme.
const PAPER: Color = Color::rgb(0xffffff);

#[derive(Clone, Debug, PartialEq)]
pub struct Shortfall {
    /// The keys, as `text.faint on surface.panel`.
    pub pair: String,
    pub ratio: f32,
    pub needed: f32,
}

/// Every pair of the theme that is too faint.
pub fn shortfalls(t: &Theme) -> Vec<Shortfall> {
    let mut out = Vec::new();
    let opaque = |c: Color| c.over(t.surface.app);
    let panel = opaque(t.surface.panel);
    let surfaces = [("surface.app", t.surface.app), ("surface.panel", panel), ("surface.raised", opaque(t.surface.raised)), ("surface.control", t.surface.control.over(panel))];
    let mut check = |name: &str, color: Color, on: &str, below: Color, needed: f32| {
        let ratio = color.over(below).contrast(below);
        if ratio < needed {
            out.push(Shortfall { pair: format!("{name} on {on}"), ratio, needed });
        }
    };
    for (on, below) in surfaces {
        check("text.primary", t.text.primary, on, below, TEXT);
        check("text.secondary", t.text.secondary, on, below, TEXT);
        check("text.faint", t.text.faint, on, below, TEXT);
        check("icon.primary", t.icon.primary, on, below, GRAPHIC);
        check("border.focus", t.border.focus, on, below, GRAPHIC);
    }
    check("text.link", t.text.link, "surface.panel", panel, TEXT);
    check("border.control", t.border.control, "surface.panel", panel, GRAPHIC);
    check("text.primary", t.text.primary, "surface.tooltip", opaque(t.surface.tooltip), TEXT);
    for (on, fill) in [("state.hover", t.state.hover), ("state.pressed", t.state.pressed), ("state.related", t.state.related)] {
        check("text.primary", t.text.primary, on, fill.over(panel), TEXT);
        check("icon.primary", t.icon.primary, on, fill.over(panel), GRAPHIC);
    }
    for (on, fill) in [("state.hover", t.state.hover), ("state.selected", t.state.selected), ("state.selected-hover", t.state.selected_hover)] {
        check("text.secondary", t.text.secondary, on, fill.over(panel), TEXT);
        check("text.faint", t.text.faint, on, fill.over(panel), TEXT);
    }
    for (on, fill) in [("state.selected", t.state.selected), ("state.selected-hover", t.state.selected_hover)] {
        check("text.selected", t.text.selected, on, fill.over(panel), TEXT);
    }
    for (on, fill) in [("action.fill", t.action.fill), ("action.hover", t.action.hover), ("action.pressed", t.action.pressed)] {
        check("action.text", t.action.text, on, fill.over(panel), TEXT);
    }
    for (name, tone) in [("accent", &t.accent), ("success", &t.success), ("warning", &t.warning), ("danger", &t.danger), ("info", &t.info)] {
        check(&format!("{name}.text"), tone.text, &format!("{name}.soft"), tone.soft.over(panel), TEXT);
        check(&format!("{name}.text"), tone.text, "surface.panel", panel, TEXT);
        check(&format!("{name}.fill"), tone.fill, "surface.panel", panel, GRAPHIC);
    }
    check("modal.branch-text", t.modal.branch_text, "modal.branch", t.modal.branch.over(panel), TEXT);
    let graph = &t.version_graph;
    for (on, lane) in [("lane-1", graph.lane_1), ("lane-2", graph.lane_2), ("lane-3", graph.lane_3), ("lane-4", graph.lane_4), ("lane-5", graph.lane_5), ("lane-6", graph.lane_6)] {
        check("text.primary", t.text.primary, &format!("version-graph.{on}"), lane.with_alpha(t.opacity.soft).over(panel), TEXT);
    }
    for (name, ink, on, below) in [
        ("text.strong", t.text.strong, "surface.panel", panel),
        ("text.sample", t.text.sample, "surface.well", t.surface.well.over(panel)),
        ("modal.about-text", t.modal.about_text, "surface.panel", panel),
        ("modal.about-link", t.modal.about_link, "surface.panel", panel),
        ("measure.select.ink", t.measure.select.ink, "measure.select.fill", t.measure.select.fill.over(panel)),
        ("appearance.ink", t.appearance.ink, "appearance.ground", t.appearance.ground.over(panel)),
        ("select.flat.text", t.select.flat.text, "select.flat.fill", t.select.flat.fill.over(panel)),
        ("text.primary", t.text.primary, "shell.tab.compare-off", t.shell.tab.compare_off.over(t.surface.tab)),
        ("compare.name", t.compare.name, "surface.panel", panel),
        ("compare.units", t.compare.units, "surface.panel", panel),
        ("compare.value", t.compare.value, "surface.panel", panel),
        ("text.primary", t.text.primary, "compare.base-row", t.compare.base_row.over(panel)),
        ("text.primary", t.text.primary, "compare.target-row", t.compare.target_row.over(panel)),
        ("text.primary", t.text.primary, "compare.code-gutter", t.compare.code_gutter.over(panel)),
        ("text.primary", t.text.primary, "compare.gone-mark", t.compare.gone_mark.over(t.compare.gone.over(panel))),
        ("text.primary", t.text.primary, "compare.new-mark", t.compare.new_mark.over(t.compare.new.over(panel))),
    ] {
        check(name, ink, on, below, TEXT);
    }
    let code = &t.typing;
    for (name, ink) in [("comment", code.comment), ("operator", code.operator), ("string", code.string), ("digits", code.digits), ("keyword", code.keyword), ("variable", code.variable)] {
        check(&format!("typing.{name}"), ink, "surface.panel", panel, TEXT);
    }
    let foot = &t.form.foot;
    check("form.foot.track-on", foot.track_on, "surface.panel", panel, GRAPHIC);
    for (on, fill) in [("form.foot.button.fill", foot.button.fill), ("form.foot.button.on", foot.button.on)] {
        check("form.foot.button.text", foot.button.text, on, fill.over(panel), TEXT);
    }
    let (v, bg) = (&t.view3d, t.view3d.background);
    for (name, line) in [
        ("view3d.edge.unshaded", v.edge.unshaded),
        ("view3d.origin", v.origin),
        ("view3d.sketch.defined", v.sketch.defined),
        ("view3d.sketch.under-defined", v.sketch.under_defined),
        ("view3d.sketch.conflict", v.sketch.conflict),
        ("view3d.sketch.frame", v.sketch.frame),
        ("view3d.sketch.inactive", v.sketch.inactive),
        ("view3d.sketch-tool.inference", v.sketch_tool.inference),
        ("view3d.sketch-tool.related", v.sketch_tool.related),
        ("view3d.select-box.window", v.select_box.window),
        ("view3d.select-box.crossing", v.select_box.crossing),
        ("view3d.select-box.zoom", v.select_box.zoom),
        ("view3d.dimension.driving", v.dimension.driving),
        ("view3d.dimension.driven", v.dimension.driven),
        ("view3d.dimension.hover", v.dimension.hover),
        ("view3d.dimension.selected", v.dimension.selected),
        ("dimension.configured", t.dimension.configured),
    ] {
        check(name, line, "view3d.background", bg, GRAPHIC);
    }
    let plane = v.plane.fill.over(bg);
    for (name, mark) in [
        ("view3d.highlight.hover", v.highlight.hover),
        ("view3d.highlight.selected", v.highlight.selected),
        ("view3d.highlight.chip", v.highlight.chip),
        ("view3d.point.hover.disc", v.point.hover.disc),
        ("view3d.point.selected.disc", v.point.selected.disc),
        ("view3d.point.hover-on-selected.disc", v.point.hover_on_selected.disc),
        ("view3d.sketch.trim", v.sketch.trim),
        ("view3d.sketch.mirror", v.sketch.mirror),
    ] {
        check(name, mark, "view3d.background", bg, GRAPHIC);
        check(name, mark, "view3d.plane.fill", plane, GRAPHIC);
    }
    check("view3d.sketch.name", v.sketch.name, "view3d.background", bg, TEXT);
    check("view3d.plane.text", v.plane.text, "view3d.background", bg, TEXT);
    let (cube, light) = (&v.cube.solid, &v.light);
    let in_light = |share: f32| {
        let of = |c: u8| (f32::from(c) * (1.0 + (share - 1.0) * cube.shade)).min(255.0) as u8;
        Color { r: of(cube.body.r), g: of(cube.body.g), b: of(cube.body.b), a: 1.0 }
    };
    for (on, face) in [("body, lit", in_light(light.sky + light.key + light.fill)), ("body, in shade", in_light(light.ground))] {
        check("view3d.cube.solid.label", cube.label, &format!("view3d.cube.solid.{on}"), face, TEXT);
        check("view3d.cube.solid.label", cube.label, &format!("view3d.cube.solid.hover over {on}"), cube.hover.over(face), TEXT);
        check("view3d.cube.solid.hover", cube.hover, &format!("view3d.cube.solid.{on}"), face, LIT);
    }
    for (name, handle) in [("idle", &v.handle.idle), ("quiet", &v.handle.quiet), ("hovered", &v.handle.hovered), ("dragged", &v.handle.dragged)] {
        check(&format!("view3d.handle.{name}.outline"), handle.outline, "view3d.background", bg, GRAPHIC);
    }
    for (name, axis) in [("x", v.axis.x), ("y", v.axis.y), ("z", v.axis.z)] {
        check(&format!("view3d.axis.{name}"), axis, "view3d.background", bg, GRAPHIC);
    }
    let sign = &v.mate;
    for (name, fill) in [("paper", sign.paper), ("fill", sign.fill), ("inactive", sign.inactive), ("hover", sign.hover), ("selected", sign.selected), ("hover-on-selected", sign.hover_on_selected)] {
        check("view3d.mate.ink", sign.ink, &format!("view3d.mate.{name}"), fill, GRAPHIC);
    }
    let sheet = &v.sheet;
    for (name, mark) in [
        ("hover", sheet.hover),
        ("selected", sheet.selected),
        ("related", sheet.related),
        ("center", sheet.center),
        ("drawn", sheet.drawn),
        ("snap", sheet.snap),
        ("point", sheet.point),
        ("guide", sheet.guide),
        ("guide-cross", sheet.guide_cross),
        ("error", sheet.error),
        ("dangling", sheet.dangling),
    ] {
        check(&format!("view3d.sheet.{name}"), mark, "paper", PAPER, GRAPHIC);
    }
    out
}
