//! Sketches: created on a plane or planar face, drawn with the sketch
//! editor's own tools (the clicks a person makes, with the same inference
//! snapping and automatic constraints), constrained with the constraint
//! tools and dimensioned with the dimension tool.

use super::{doc_field, edit_studio, feature_arg, s, strings, studio_target, tab_field};
use crate::error::OpError;
use crate::registry::{Args, Op, OpOutput, opt, req};
use crate::{Ctx, OpenDoc, doc, refs, studio};
use glam::DVec2;
use noshape_model::display::PlaneFrame;
use noshape_model::document::TabId;
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::{FeatureId, Reference};
use noshape_model::regen::RegenResult;
use noshape_model::sketch_feature::SketchData;
use noshape_scene::dimension_labels::{LabelPlaces, carrying_labels};
use noshape_scene::sketch_mode::{self as sm, ConstraintTool, SketchEditor, Tool};
use noshape_sketch::{ConstraintId, ConstraintKind, DistanceMode, EntityId, EntityKind, Geometry};
use noshape_units::{Dim, UnitPrefs};
use serde_json::{Value, json};

/// Sketch units per pixel of the headless editor: the 9 px snap radius is
/// 9 µm, so clicks snap to geometry only at (practically) the same place.
pub(super) const WORLD_PER_PX: f64 = 1e-6;

/// Drawing tools: (name, tool, clicks it takes, how).
const DRAW_TOOLS: [(&str, Tool, &str); 19] = [
    ("line", Tool::Line, "Clicks chain segments: [p0, p1, p2...] makes p0-p1, p1-p2...; repeat the first point to close the loop. As in Onshape the closing segment takes no Horizontal / Vertical, even drawn exactly level or plumb (the others do)."),
    ("midpoint_line", Tool::MidpointLine, "[midpoint, end]."),
    ("corner_rectangle", Tool::CornerRect, "[corner, opposite corner]. Horizontal/vertical and coincident constraints, like the UI."),
    ("center_rectangle", Tool::CenterRect, "[center, corner]."),
    ("aligned_rectangle", Tool::AlignedRect, "[corner, second corner (edge direction), third point (width)]."),
    ("circle", Tool::Circle, "[center, point on the circle]."),
    ("three_point_circle", Tool::ThreePointCircle, "[p1, p2, p3] on the circle."),
    ("three_point_arc", Tool::Arc3, "[start, end, point on the arc]."),
    ("tangent_arc", Tool::TangentArc, "[start at the end of a curve, end]."),
    ("center_point_arc", Tool::CenterArc, "[center, start, end] (counter-clockwise)."),
    ("point", Tool::Point, "One click per point."),
    ("spline", Tool::Spline, "Fit spline through the clicked points (2 or more)."),
    ("bezier", Tool::Bezier, "Bezier through control points."),
    ("conic", Tool::Conic, "[start, end, control]."),
    ("slot", Tool::Slot, "[a point on an existing line, arc or spline (its centerline; solid or construction, it stays as it is)]: a slot around it, Ø20 mm wide; `width` sets its Ø dimension. As in Onshape the Slot tool draws no centerline of its own (a click on empty space does nothing: draw the line or arc first) and the pointer doesn't set the width (a further click only commits it)."),
    ("inscribed_polygon", Tool::Polygon, "[center, the middle of an edge] (the construction circle touches the edges); `sides` sets the number of sides (default 6)."),
    ("circumscribed_polygon", Tool::CircumPolygon, "[center, vertex] (the construction circle goes through the vertices); `sides` as above."),
    ("ellipse", Tool::Ellipse, "[center, major axis end, point setting the minor radius]."),
    ("elliptical_arc", Tool::EllipticalArc, "[center, major axis end, start point (also sets the minor radius), end point] (counter-clockwise)."),
];

const CONSTRAINTS: [(&str, ConstraintTool, &str); 16] = [
    ("coincident", ConstraintTool::Coincident, "points/curves coincide (point on curve, collinear lines, same circle)"),
    ("concentric", ConstraintTool::Concentric, "centers of circles/arcs coincide"),
    ("parallel", ConstraintTool::Parallel, "lines parallel"),
    ("tangent", ConstraintTool::Tangent, "curves tangent"),
    ("horizontal", ConstraintTool::Horizontal, "lines horizontal, or two points level"),
    ("vertical", ConstraintTool::Vertical, "lines vertical, or two points aligned vertically"),
    ("midpoint", ConstraintTool::Midpoint, "a point at the midpoint of a line or arc"),
    ("perpendicular", ConstraintTool::Perpendicular, "lines perpendicular"),
    ("equal", ConstraintTool::Equal, "equal lengths / radii"),
    ("symmetric", ConstraintTool::Symmetric, "two entities symmetric about a line (the last entity)"),
    ("mirror", ConstraintTool::Symmetric, "a Mirror's constraint: two lines or arcs mirrored about a line (the last entity), their ends free; other entities symmetric"),
    ("fix", ConstraintTool::Fix, "fix in place"),
    ("normal", ConstraintTool::Normal, "line normal to a curve"),
    ("pierce", ConstraintTool::Pierce, "a point, or a curve through it, where external geometry pierces the sketch plane"),
    ("curvature", ConstraintTool::Curvature, "curvature continuity at a joint"),
    ("flow", ConstraintTool::Flow, "flow (G3) continuity at a joint: tangent, equal curvature and equal rate of change of curvature (a spline, conic or Bezier with a line, arc or spline)"),
];

const DIMENSION_KINDS: &str = "auto (what the Dimension tool infers from the entities and `label` position), distance (point/line/circle to point/line/circle; `mode` center|minimum|maximum for circles), horizontal_distance, vertical_distance (between two points or curves; Onshape has no horizontal dimension of one line, which always gets its aligned length: give the line's two end points), length (line or arc), radius, diameter, angle (two lines), arc_angle, centerline (twice the distance to a line: revolve diameters).";

pub fn ops() -> Vec<Op> {
    let point = json!({ "type": "array", "items": { "type": ["number", "string"] }, "minItems": 2, "maxItems": 2 });
    // sketch_draw's clicks: sketch (x, y), or model (x, y, z) projected onto the sketch plane.
    let click_point = json!({ "type": "array", "items": { "type": ["number", "string"] }, "minItems": 2, "maxItems": 3 });
    vec![
        Op {
            group: "sketch",
            verb: "create",
            summary: "Create a sketch on a plane or planar face",
            description: "Inserts a Sketch feature (\"Insert feature : Sketch 1\") at the rollback bar. Returns its id and plane frame: sketch coordinates (x, y) map to world = origin + x*xdir + y*ydir. On `plane:top` x = world X, y = world Y; on `plane:front` x = X, y = Z; on `plane:right` x = Y, y = Z.",
            fields: vec![doc_field(), tab_field(), req("plane", json!({ "type": ["string", "object"] }), "Plane: `plane:top`, `plane:front`, `plane:right`, a Plane feature (`fplane:…`, or its name), a default plane's name (`Top`), a planar face id, a mate connector or `{\"mate_connector\": {its parameters}}` (one made in the field, feature_schema mateConnector); or `{\"query\": {query_entities arguments}}` matching one planar face (e.g. the top face: {\"query\": {\"kind\": \"faces\", \"normal\": [0, 0, 1], \"near\": [0, 0, 1000], \"limit\": 1}})."), opt("name", s(), "Name (default \"Sketch N\")."), opt("disable_imprinting", json!({ "type": "boolean" }), "The dialog's Disable imprinting (default off).")],
            mutates: true,
            destructive: false,
            run: create,
        },
        Op {
            group: "sketch",
            verb: "draw",
            summary: "Draw sketch geometry with a sketch tool (line, rectangle, circle, arc, spline, slot, polygon, ellipse, point...)",
            description: Box::leak(
                format!(
                    "Runs the sketch editor's drawing tool on the clicks you give, exactly as clicking in the sketch: inference snaps to existing points/curves within 9 µm (a line to horizontal / vertical, a point to another's x or y, only when it practically is) and adds the same automatic constraints (coincident, horizontal, vertical, tangent...). Coordinates are sketch-plane (x, y) in workspace units, or length expressions (\"10 mm\"); a point of three coordinates [x, y, z] is a model (Part Studio) position, projected onto the sketch plane: easiest on a face, whose sketch axes may be turned (the reply's `frame` gives them). One call = one edit of the sketch (\"Edit : Sketch 1\"); `shapes` draws many shapes in that one edit. Returns the created entity ids (`entity:…`), the sketch's solve state and its regions (`region:…` ids for Extrude etc.). Tools:\n{}",
                    DRAW_TOOLS.iter().map(|(n, _, h)| format!("- {n}: {h}")).collect::<Vec<_>>().join("\n")
                )
                .into_boxed_str(),
            ),
            fields: vec![
                doc_field(),
                tab_field(),
                req("sketch", s(), "Sketch feature id or name."),
                opt("tool", json!({ "type": "string", "enum": DRAW_TOOLS.iter().map(|t| t.0).collect::<Vec<_>>() }), "Drawing tool (required without `shapes`)."),
                opt("points", json!({ "type": "array", "items": click_point.clone() }), "The clicks, in order: [[x, y], ...] in sketch coordinates, or [[x, y, z], ...] model positions (required without `shapes`)."),
                opt("shapes", json!({ "type": "array", "items": { "type": "object", "properties": { "tool": { "type": "string", "enum": DRAW_TOOLS.iter().map(|t| t.0).collect::<Vec<_>>() }, "points": { "type": "array", "items": click_point.clone() }, "sides": { "type": ["string", "number"] }, "rho": { "type": "number" }, "minor_radius": { "type": ["string", "number"] }, "width": { "type": ["string", "number"] }, "construction": { "type": "boolean" }, "tangent_arc_switch": { "type": "array", "items": { "type": "integer" } }, "apart": { "type": "array", "items": { "type": "integer" } }, "start_derivative": click_point.clone(), "end_derivative": click_point.clone(), "degree": { "type": "integer", "minimum": 1 }, "knots": { "type": "array", "items": { "type": "number" } }, "weights": { "type": "array", "items": { "type": "number" } }, "direction": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2 }, "clockwise": { "type": "boolean" } }, "required": ["tool", "points"] } }), "Many shapes in one edit, each drawn exactly as its own call would (instead of tool / points / sides / construction). Much faster for many shapes. A line's `direction` [x, y] with its two clicks at one point: a line a sketch fillet consumed, which keeps that direction. `clockwise`: its circles and arcs stored clockwise, as Onshape stores a mirror copy (their edges run clockwise; the geometry is the same)."),
                opt("construction", json!({ "type": "boolean" }), "Make the new geometry construction geometry."),
                opt("sides", json!({ "type": ["string", "number"] }), "Polygon sides, 3 to 1000: a number or an expression, e.g. `#sides`, kept with the polygon and followed (default 6)."),
                opt("rho", json!({ "type": "number" }), "A conic's ρ (0 < ρ < 1; default 0.5), as typed in its box while drawing: its Rho dimension."),
                opt("minor_radius", json!({ "type": ["string", "number"] }), "elliptical_arc: its radius across the major axis; the start point then sets only the start's angle, taken on that ellipse. Default: the ellipse through the start point."),
                opt("width", json!({ "type": ["string", "number"] }), "A slot's width (e.g. \"10 mm\", an expression kept as typed): the value of its Ø dimension, as typed into it after drawing (default Ø20 mm)."),
                opt("start_derivative", click_point.clone(), "spline: the open spline's derivative at its start, [x, y] (per unit of its 0–1 parameter, as Onshape stores `startDerivative`; its end handle placed for it). With `end_derivative`."),
                opt("end_derivative", click_point.clone(), "spline: the derivative at its end (Onshape's `endDerivative`). With `start_derivative`."),
                opt("degree", json!({ "type": "integer", "minimum": 1 }), "bezier: a B-spline of this degree on those control points (any number of them; Onshape's stored B-splines, a Use's or an offset's) instead of the tool's one span. With `knots`."),
                opt("knots", json!({ "type": "array", "items": { "type": "number" } }), "bezier: its knot vector, clamped (control points + degree + 1 values, as Onshape stores a B-spline's)."),
                opt("weights", json!({ "type": "array", "items": { "type": "number" } }), "bezier: a rational B-spline's weights, one per control point."),
                opt("tangent_arc_switch", json!({ "type": "array", "items": { "type": "integer", "minimum": 1 } }), "line: press the Line/tangent arc switch (Shift+A) before these clicks (0-based): that click draws a tangent arc, then the chain goes on with lines (as in Onshape)."),
                opt("apart", json!({ "type": "array", "items": { "type": "integer", "minimum": 0 } }), "These clicks (0-based) don't snap onto existing points: an end placed on another's, kept a point of its own (it may still snap onto a curve there)."),
            ],
            mutates: true,
            destructive: false,
            run: draw,
        },
        Op {
            group: "sketch",
            verb: "constrain",
            summary: "Add a geometric constraint between sketch entities",
            description: Box::leak(
                format!(
                    "Selects the entities and applies the constraint tool, as in the UI (select-first). Entity ids come from `sketch_draw` / `sketch_get` (`entity:…`; curves, or their points). Constraints:\n{}",
                    CONSTRAINTS.iter().map(|(n, _, h)| format!("- {n}: {h}")).collect::<Vec<_>>().join("\n")
                )
                .into_boxed_str(),
            ),
            fields: vec![
                doc_field(),
                tab_field(),
                req("sketch", s(), "Sketch feature id or name."),
                req("constraint", json!({ "type": "string", "enum": CONSTRAINTS.iter().map(|c| c.0).collect::<Vec<_>>() }), "Constraint."),
                req(
                    "entities",
                    json!({ "type": ["array", "string"], "items": { "type": "string" }, "minItems": 1 }),
                    "Sketch entity ids, or the origin (`origin`) to constrain to it; or `\"all\"`: every entity of the sketch, curves and points (a whole sketch fixed in one call). Fix on a line holds the line where it lies, its ends free to slide along it (Onshape's): fix the ends too, or give `with_ends`.",
                ),
                opt("with_ends", json!({ "type": "boolean" }), "The curves' end points too, as if selected with them (Fix on lines with their ends: the lines pinned whole)."),
            ],
            mutates: true,
            destructive: false,
            run: constrain,
        },
        Op {
            group: "sketch",
            verb: "dimension",
            summary: "Add a driving dimension (value or expression) to sketch entities",
            description: Box::leak(format!("The Dimension tool: placed as a reference, made driving unless that over-constrains the sketch, then set to `value` when given (\"20 mm\", \"#width\", \"45 deg\"; a bare number uses workspace units). Kinds: {DIMENSION_KINDS}").into_boxed_str()),
            fields: vec![
                doc_field(),
                tab_field(),
                req("sketch", s(), "Sketch feature id or name."),
                opt("entities", json!({ "type": "array", "items": { "type": "string" }, "minItems": 1, "maxItems": 2 }), "One or two sketch entity ids (`entity:…`) or `origin` (or give `dimensions`)."),
                opt(
                    "dimensions",
                    json!({ "type": "array", "minItems": 1, "items": { "type": "object", "required": ["entities"], "properties": { "entities": { "type": "array", "items": { "type": "string" } }, "value": { "type": ["string", "number"] }, "kind": { "type": "string" }, "mode": { "type": "string" }, "label": { "type": "array", "items": { "type": "number" } } } } }),
                    "Many dimensions in one edit (one undo step): [{entities, value?, kind?, mode?, label?}], each as the single form's fields; the reply's `dimensions` lists their ids in order. One that fails adds none.",
                ),
                opt("value", json!({ "type": ["string", "number"] }), "Value or expression. Without it the dimension keeps the measured value, as when the Dimension tool's value box is accepted unchanged. A distance is no coordinate: as in Onshape a negative value flips the geometry to the other side of its reference, a positive one keeps the side it is on."),
                opt("kind", json!({ "type": "string", "enum": ["auto", "distance", "horizontal_distance", "vertical_distance", "length", "radius", "diameter", "angle", "arc_angle", "centerline"] }), "Dimension kind (default auto)."),
                opt("mode", json!({ "type": "string", "enum": ["center", "minimum", "maximum", "near_far"] }), "Distance to a circle/arc measured to its center (default), nearest or farthest point; between two circles near_far measures from the first's nearest point to the second's farthest."),
                opt("label", point.clone(), "Label position in sketch coordinates (also picks the auto kind: above/below two points gives a horizontal distance, beside them a vertical one; between two lines, the quadrant an angle measures)."),
            ],
            mutates: true,
            destructive: false,
            run: dimension,
        },
        Op {
            group: "sketch",
            verb: "set_dimension",
            summary: "Change a sketch dimension's value or expression",
            description: "Like double-clicking a dimension and typing a value. Negative distances and angles flip the geometry, as in Onshape.",
            fields: vec![doc_field(), tab_field(), req("sketch", s(), "Sketch feature id or name."), req("dimension", s(), "Dimension id (`dim:…` from sketch_get / sketch_dimension)."), req("value", json!({ "type": ["string", "number"] }), "Value or expression; a negative distance flips the geometry to the other side of its reference (Onshape), a positive one keeps the side.")],
            mutates: true,
            destructive: false,
            run: set_dimension,
        },
        Op {
            group: "sketch",
            verb: "dimension_options",
            summary: "A sketch dimension's menu: driving / driven, tolerance and precision, configure",
            description: "The sketch dimension's context menu: Change to driven / driving dimension (`driving`), Tolerance and precision… (`tolerance` none, symmetrical, deviation, limits, min, max or basic, with `upper` / `lower` values and `precision` decimals or \"default\"; not on angles of some kinds, as the menu), Configure dimension with a List or Checkbox `configure` input (each configuration starts with the current value; set them with config_set_value on the sketch with `param` the reply's `configured_param`), Unconfigure dimension (`unconfigure`).",
            fields: vec![
                doc_field(),
                tab_field(),
                req("sketch", s(), "Sketch feature id or name."),
                req("dimension", s(), "Dimension id (`dim:…`)."),
                opt("driving", json!({ "type": "boolean" }), "Driving (true) or driven (false)."),
                opt("tolerance", json!({ "type": "string", "enum": ["none", "symmetrical", "deviation", "limits", "min", "max", "basic"] }), "Tolerance type."),
                opt("upper", json!({ "type": ["string", "number"] }), "Symmetrical ± / Deviation + / Limits upper value."),
                opt("lower", json!({ "type": ["string", "number"] }), "Deviation − / Limits lower value."),
                opt("precision", json!({ "type": ["integer", "string"] }), "Decimals 0–8, or \"default\" (the workspace precision)."),
                opt("configure", s(), "Configuration input (id or name) to configure the dimension with."),
                opt("unconfigure", json!({ "type": "boolean" }), "Unconfigure the dimension."),
            ],
            mutates: true,
            destructive: false,
            run: dimension_options,
        },
        Op {
            group: "sketch",
            verb: "delete",
            summary: "Delete sketch entities, constraints or dimensions",
            description: "Deleting a curve deletes its constraints; its points stay when other curves use them.",
            fields: vec![
                doc_field(),
                tab_field(),
                req("sketch", s(), "Sketch feature id or name."),
                opt("entities", json!({ "type": "array", "items": { "type": "string" } }), "Entity ids."),
                opt("constraints", json!({ "type": "array", "items": { "type": "string" } }), "Constraint or dimension ids (`con:…`, `dim:…`)."),
            ],
            mutates: true,
            destructive: true,
            run: delete,
        },
        Op {
            group: "sketch",
            verb: "set_construction",
            summary: "Toggle construction geometry",
            description: "",
            fields: vec![doc_field(), tab_field(), req("sketch", s(), "Sketch feature id or name."), req("entities", json!({ "type": "array", "items": { "type": "string" } }), "Entity ids."), opt("construction", json!({ "type": "boolean", "default": true }), "true: construction.")],
            mutates: true,
            destructive: false,
            run: set_construction,
        },
        Op {
            group: "sketch",
            verb: "get",
            summary: "A sketch's entities, constraints, dimensions, solve state and regions",
            description: "Entities with ids and geometry (sketch coordinates, workspace units), constraints and dimensions (`dim:…`, value and expression), DOF and status (fully defined, under defined, over defined), regions (`region:…` ids, area, `center` of the outer loop's box, a point `inside` the region, the outer loop's `bounds`, the `boundary` curves and of them the `outer` loop's) for Extrude / Revolve, and the plane frame.",
            fields: vec![doc_field(), tab_field(), req("sketch", s(), "Sketch feature id or name."), opt("at", json!({ "type": "array", "items": { "type": ["number", "string"] }, "minItems": 2, "maxItems": 3 }), "Only the regions holding this point: sketch [x, y], or a model position [x, y, z] projected onto the sketch plane.")],
            mutates: false,
            destructive: false,
            run: get,
        },
        Op {
            group: "sketch",
            verb: "paste",
            summary: "Copy a sketch onto another plane (Copy sketch / Paste sketch)",
            description: "The context menus' Copy sketch then Paste sketch on a plane or planar face: a copy of `sketch` (its entities, constraints and dimensions; or of each of `sketches`, copied together) on `plane`, at the rollback bar of `to_tab` (default: the sketch's own Part Studio). One edit (\"Paste sketch\"). Returns the (first) new sketch, and with `sketches` the new sketches' `names`.",
            fields: vec![doc_field(), tab_field(), opt("sketch", s(), "Sketch feature id or name to copy."), opt("sketches", strings(), "Several sketches copied together (ids or names), pasted in one edit."), req("plane", s(), "Plane to paste onto: `plane:top` (or `Top`), a Plane feature (`fplane:…` or its name), a planar face id or a mate connector."), opt("to_tab", s(), "Part Studio to paste into (default: the same one).")],
            mutates: true,
            destructive: false,
            run: paste,
        },
        Op {
            group: "sketch",
            verb: "export",
            summary: "Export a sketch or a planar face as DXF (Export as DXF/DWG…)",
            description: "The context menus' Export as DXF/DWG… of a sketch (its curves) or of a planar face (its boundary), in the plane's coordinates, millimeters, at the dialog's default version (Release 14), as live's: every curve exactly (LINE / CIRCLE / ARC / ELLIPSE / SPLINE by its control points) on layer MODELSKETCH_VISIBLE; construction curves, points and external references left out. `format` svg writes the same geometry as SVG.",
            fields: vec![doc_field(), tab_field(), opt("sketch", s(), "Sketch feature id or name."), opt("face", s(), "Instead: a planar face id (`face:…`)."), req("file", s(), "Output path."), opt("format", json!({ "type": "string", "enum": ["dxf", "svg"], "default": "dxf" }), "File format.")],
            mutates: false,
            destructive: false,
            run: export_sketch,
        },
    ]
}

// ------------------------------------------------------------ values

/// A length from JSON: a number in workspace units or an expression with units (meters out).
pub(crate) fn length_value(v: &Value, units: &UnitPrefs) -> Result<f64, OpError> {
    let text = match v {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => return Err(OpError::invalid("a length: a number (workspace units) or an expression like \"10 mm\"")),
    };
    noshape_units::evaluate_as(&text, Dim::LENGTH, units, &noshape_units::EmptyScope).map(|q| q.value).map_err(|e| OpError::invalid(format!("`{text}`: {e}")))
}

/// An angle: a number (workspace angle units) or an expression ("3 deg").
pub(crate) fn angle_value(v: &Value, units: &UnitPrefs) -> Result<f64, OpError> {
    let text = match v {
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        _ => return Err(OpError::invalid("an angle: a number (workspace units) or an expression like \"3 deg\"")),
    };
    noshape_units::evaluate_as(&text, Dim::ANGLE, units, &noshape_units::EmptyScope).map(|q| q.value).map_err(|e| OpError::invalid(format!("`{text}`: {e}")))
}

pub(super) fn point_value(v: &Value, units: &UnitPrefs) -> Result<DVec2, OpError> {
    let a = v.as_array().filter(|a| a.len() == 2).ok_or_else(|| OpError::invalid("a point is [x, y]"))?;
    Ok(DVec2::new(length_value(&a[0], units)?, length_value(&a[1], units)?))
}

/// A sketch_draw click: sketch [x, y], or a model position [x, y, z]
/// projected onto the sketch plane.
fn click_value(v: &Value, units: &UnitPrefs, frame: &PlaneFrame) -> Result<DVec2, OpError> {
    match v.as_array().map(Vec::len) {
        Some(3) => {
            let a = v.as_array().expect("array");
            let p = glam::DVec3::new(length_value(&a[0], units)?, length_value(&a[1], units)?, length_value(&a[2], units)?);
            Ok(frame.to_local(p))
        }
        Some(2) => point_value(v, units),
        _ => Err(OpError::invalid("a point is [x, y] (sketch) or [x, y, z] (model)")),
    }
}

pub(super) fn entity_id(sketch: FeatureId, e: EntityId) -> String {
    refs::to_id(&Reference::SketchEntity { sketch, entity: e.0 })
}

pub(super) fn constraint_id(c: ConstraintId, dimension: bool) -> String {
    format!("{}:{}", if dimension { "dim" } else { "con" }, c.0)
}

fn parse_constraint_id(s: &str) -> Option<ConstraintId> {
    let n = s.strip_prefix("dim:").or_else(|| s.strip_prefix("con:")).unwrap_or(s);
    n.parse().ok().map(ConstraintId)
}

/// A sketch entity argument: `entity:F…:n` of this sketch, `origin` (the
/// sketch's origin point, created on demand like the UI's origin snaps), or
/// model geometry (`edge:…`, `vertex:…`, `face:…`, a plane, another
/// sketch's entity) when `external` allows it: as when the dimension and
/// constraint tools pick it, a linked construction entity stands in
/// (`pierce`: the point where an edge crosses the sketch plane).
pub(super) fn parse_entity(v: &Value, t: &mut SketchTarget, external: bool, pierce: bool) -> Result<EntityId, OpError> {
    let s = v.as_str().ok_or_else(|| OpError::invalid("entity id string"))?;
    if s == "origin" {
        return Ok(sm::origin_point(&mut t.data.sketch));
    }
    let r = refs::parse_str(s);
    match r {
        Some(Reference::SketchEntity { sketch: sk, entity }) if sk == t.id => {
            let id = EntityId(entity);
            t.data.sketch.entity(id).map(|_| id).ok_or_else(|| OpError::not_found(format!("`{s}` is not in the sketch (deleted?)")))
        }
        Some(r @ (Reference::SketchEntity { .. } | Reference::Edge(_) | Reference::Vertex(_) | Reference::Face(_) | Reference::Plane(_) | Reference::FeaturePlane(_) | Reference::ConstructionPlane { .. })) if external => {
            // An edge or another sketch's curve: where it crosses the sketch plane.
            let pierce = pierce && matches!(r, Reference::Edge(_) | Reference::SketchEntity { .. });
            let bb = t.data.sketch.bbox();
            let cursor = if bb.is_empty() { DVec2::ZERO } else { bb.center() };
            let model = crate::sketch_use::Model { context: &t.regen.context, display: &t.regen.display, frame: &t.frame };
            crate::sketch_use::external_entity(&mut t.data, model, WORLD_PER_PX, cursor, &r, pierce, true)
                .ok_or_else(|| OpError::invalid(format!("`{s}` can't be referenced in this sketch (not found in the model up to the sketch, or parallel to the sketch plane)")))
        }
        Some(Reference::SketchEntity { .. }) => Err(OpError::invalid(format!("`{s}` belongs to another sketch"))),
        _ => Err(OpError::invalid(format!("`{s}` is not a sketch entity id (`entity:…`)"))),
    }
}

// ------------------------------------------------------------ helpers

pub(super) struct SketchTarget {
    pub tab: TabId,
    pub id: FeatureId,
    pub index: usize,
    pub name: String,
    pub data: SketchData,
    pub frame: PlaneFrame,
    /// The Part Studio regenerated up to the sketch, as while editing it.
    pub regen: RegenResult,
    pub units: UnitPrefs,
    /// The dimension labels before the edit: they go along with it as it's committed.
    labels: LabelPlaces,
}

pub(super) fn target(od: &mut OpenDoc, tab: TabId, a: &Args) -> Result<SketchTarget, OpError> {
    let ps = doc::studio(od.doc(), tab)?;
    let id = feature_arg(ps, a, "sketch")?;
    let f = ps.feature(id).expect("found");
    if f.type_id != "sketch" {
        return Err(OpError::param("sketch", &format!("`{}` is a {}, not a sketch", f.name, f.type_id)));
    }
    let index = ps.index_of(id).expect("found");
    let mut data = match f.params.get("sketch") {
        Some(ParamValue::Sketch(d)) => (**d).clone(),
        _ => SketchData::default(),
    };
    let name = f.name.clone();
    // The sketch mode regenerates up to the sketch being edited.
    let regen = od.regenerate_with(tab, None, |o| {
        o.upto = Some(index + 1);
        o.editing_sketch = Some(id);
    })?;
    // As the opened sketch in the app (`take_solved_draft`): its Uses where the model has them now, its dimensions as
    // their variables give them (user strong-hook: #height 80 -> 85 mm), its curves where the regeneration solved them.
    let labels = LabelPlaces::of(&data);
    let units = od.doc().settings.units;
    follow_counts(od, tab, &mut data, &regen.context.variables)?;
    if let Some(s) = regen.context.sketch(id) {
        data.sketch.adopt_values(&s.sketch);
        data.sketch.adopt_geometry(&s.sketch);
        data.sketch.update_driven_dimensions();
    }
    let frame = regen.context.sketch(id).map(|s| s.frame).unwrap_or(PlaneFrame::TOP);
    Ok(SketchTarget { tab, id, index, name, data, frame, regen, units, labels })
}

pub(super) fn editor(t: &SketchTarget) -> SketchEditor {
    let mut ed = SketchEditor::new(t.id, t.frame);
    ed.world_per_px = WORLD_PER_PX;
    ed.exact_inference = true;
    // Tool sizes (fillet radius, offset, pattern spacing...) as the sketch
    // mode sets them for the workspace unit.
    ed.apply_unit_defaults(t.units.length);
    ed
}

/// The parity translator's constraint to model geometry live's sketch no longer finds (its external query empty):
/// a reference-only external point where sketch point `entity` is, coincident with it, its reference resolving to
/// nothing, so the sketch is Onshape's WARNING "Some external references are missing." (TICKETS
/// PARITY-MISSING-EXTERNAL-REFS). `args`: `sketch`, `entity` and the optional `tab`.
pub(crate) fn pin_to_missing_reference(ctx: &mut Ctx, args: &Value) -> Result<(), OpError> {
    let op = crate::registry::by_tool_name("sketch_constrain").ok_or_else(|| OpError::invalid("no sketch_constrain"))?;
    let a = Args { op, value: args };
    let (od, tab) = studio_target(ctx, &a)?;
    let mut t = target(od, tab, &a)?;
    let id = parse_entity(a.get("entity").ok_or_else(|| OpError::param("entity", "required"))?, &mut t, false, false)?;
    let p = t.data.sketch.point(id).ok_or_else(|| OpError::param("entity", "not a sketch point"))?;
    let ext = t.data.sketch.use_external_point(p);
    let _ = t.data.sketch.set_reference_only(ext, true);
    let nothing = noshape_model::reference::TopoName::Vertex { faces: std::sync::Arc::from(Vec::new()), ordinal: u16::MAX };
    t.data.external_refs.insert(ext.0, Reference::Vertex(nothing));
    t.data.sketch.add_constraint(ConstraintKind::Coincident { a: id, b: ext }).map_err(|e| OpError::invalid(format!("{e}")))?;
    commit(od, t)
}

/// The parity translator's sketch pattern (live's CIRCULAR_PATTERN / LINEAR_PATTERN): the instances it drew linked
/// as our pattern tool links its copies, and recorded so Edit pattern finds them. Not an op: the app links only the
/// copies its tool makes. `args`: `sketch`, the optional `tab`, and either `circular` (instances, the seeds' first,
/// each a list of entity ids in the seeds' order), `center` (a point entity) and `full`, or `grid` (rows along the
/// second direction of instances along the first, `grid[0][0]` the seeds).
pub(crate) fn link_sketch_pattern(ctx: &mut Ctx, args: &Value) -> Result<(), OpError> {
    let op = crate::registry::by_tool_name("sketch_constrain").ok_or_else(|| OpError::invalid("no sketch_constrain"))?;
    let a = Args { op, value: args };
    let (od, tab) = studio_target(ctx, &a)?;
    let mut t = target(od, tab, &a)?;
    let list = |v: &Value, t: &mut SketchTarget| -> Result<Vec<EntityId>, OpError> {
        v.as_array().ok_or_else(|| OpError::param("instances", "lists of entity ids"))?.iter().map(|e| parse_entity(e, t, false, false)).collect()
    };
    let mut marked = false;
    let made = if let Some(instances) = args["circular"].as_array() {
        let groups = instances.iter().map(|g| list(g, &mut t)).collect::<Result<Vec<_>, _>>()?;
        let center = parse_entity(args.get("center").ok_or_else(|| OpError::param("center", "required"))?, &mut t, false, false)?;
        // Copies of Use'd seeds reach as Use'd ends do, linked or not (asm-infento a3f7a1 Sketch 1's teeth: unlinked).
        let pairs: Vec<(EntityId, EntityId)> = groups.iter().skip(1).flat_map(|g| groups[0].iter().copied().zip(g.iter().copied())).collect();
        marked = t.data.sketch.mark_use_copies(&pairs);
        sm::link_circular_pattern(&mut t.data, &groups, center, args["full"].as_bool().unwrap_or(true))
    } else {
        let rows = args["grid"].as_array().ok_or_else(|| OpError::param("grid", "required (or circular)"))?;
        let grid = rows.iter().map(|r| r.as_array().ok_or_else(|| OpError::param("grid", "rows of instances"))?.iter().map(|g| list(g, &mut t)).collect::<Result<Vec<_>, _>>()).collect::<Result<Vec<_>, _>>()?;
        sm::link_linear_pattern_grid(&mut t.data, &grid)
    };
    if made.is_none() {
        if marked {
            commit(od, t)?;
        }
        return Err(OpError::invalid("the instances aren't copies of the seeds"));
    }
    t.data.sketch.solve();
    commit(od, t)
}

/// The parity translator's OFFSET (live's: a copy and its source tied to the first pair's offset): the pair already
/// drawn linked as our Offset tool links its copies. Not an op, as [`link_sketch_pattern`]. `args`: `sketch`, the
/// optional `tab`, `source`, `copy`, `master_source`, `master_copy`.
pub(crate) fn link_sketch_offset(ctx: &mut Ctx, args: &Value) -> Result<(), OpError> {
    let op = crate::registry::by_tool_name("sketch_constrain").ok_or_else(|| OpError::invalid("no sketch_constrain"))?;
    let a = Args { op, value: args };
    let (od, tab) = studio_target(ctx, &a)?;
    let mut t = target(od, tab, &a)?;
    // (A source may be model geometry: live's externalMaster / externalSecond, an Offset of model edges.)
    let id = |name: &str, t: &mut SketchTarget, external: bool| parse_entity(args.get(name).ok_or_else(|| OpError::param(name, "required"))?, t, external, false);
    let (source, copy, ms, mc) = (id("source", &mut t, true)?, id("copy", &mut t, false)?, id("master_source", &mut t, true)?, id("master_copy", &mut t, false)?);
    t.data.sketch.link_offset_pair(source, copy, ms, mc).map_err(|e| OpError::invalid(e.to_string()))?;
    t.data.sketch.solve();
    commit(od, t)
}

/// Commit the edited sketch data ("Edit : Sketch 1").
pub(super) fn commit(od: &mut OpenDoc, mut t: SketchTarget) -> Result<(), OpError> {
    t.labels.carry(&mut t.data);
    let ps = doc::studio(od.doc(), t.tab)?;
    let config = ps.configuration.defaults();
    let mut feature = ps.configuration.for_editing(&ps.features[t.index], &config);
    feature.params.set("sketch", ParamValue::Sketch(std::sync::Arc::new(t.data)));
    edit_studio(od, t.tab, &studio::edit_description(&t.name), |ps| {
        studio::edit_feature(ps, t.index, feature, &config);
        Ok(())
    })
}

/// Sketch coordinates in replies, without floating-point noise
/// (`-18.000000000000004` → `-18`).
fn r9(v: f64) -> f64 {
    (v * 1e9).round() / 1e9
}

fn geometry_json(data: &SketchData, sketch: FeatureId, e: &noshape_sketch::Entity, k: f64) -> Value {
    let p = |id: EntityId| data.sketch.point(id).map(|q| json!([r9(q.x * k), r9(q.y * k)])).unwrap_or(Value::Null);
    let eid = |id: EntityId| json!(entity_id(sketch, id));
    let mut v = match &e.geometry {
        Geometry::Point { pos } => json!({ "type": "point", "at": [r9(pos.x * k), r9(pos.y * k)] }),
        Geometry::Line { start, end } => {
            let mut v = json!({ "type": "line", "start": p(*start), "end": p(*end), "start_point": eid(*start), "end_point": eid(*end) });
            if let Some(d) = e.held_direction {
                v["direction"] = json!([d.x, d.y]);
            }
            v
        }
        Geometry::Circle { center, radius } => json!({ "type": "circle", "center": p(*center), "radius": r9(radius * k), "center_point": eid(*center) }),
        Geometry::Arc { center, start, end } => json!({ "type": "arc", "center": p(*center), "start": p(*start), "end": p(*end), "center_point": eid(*center), "start_point": eid(*start), "end_point": eid(*end) }),
        Geometry::Ellipse { center, major, minor } => json!({ "type": "ellipse", "center": p(*center), "major": [r9(major.x * k), r9(major.y * k)], "minor_radius": r9(minor * k), "center_point": eid(*center) }),
        Geometry::EllipticalArc { center, major, minor, start, end } => json!({ "type": "elliptical_arc", "center": p(*center), "major": [r9(major.x * k), r9(major.y * k)], "minor_radius": r9(minor * k), "center_point": eid(*center), "start_point": eid(*start), "end_point": eid(*end) }),
        Geometry::BSpline { control, degree, knots, .. } => {
            let mut v = json!({ "type": "bspline", "degree": degree, "control_points": control.iter().map(|c| p(*c)).collect::<Vec<_>>(), "point_ids": control.iter().map(|c| eid(*c)).collect::<Vec<_>>(), "knots": knots, "start_point": control.first().map(|c| eid(*c)), "end_point": control.last().map(|c| eid(*c)) });
            // A Bezier's control polygon: lines pole to pole that take constraints and dimensions.
            let arms = data.sketch.handle_arms(e.id);
            if !arms.is_empty() {
                v["handle_arms"] = json!(arms.into_iter().map(|a| a.map(eid)).collect::<Vec<_>>());
            }
            v
        }
        Geometry::FitSpline { points, handles } => {
            let mut v = json!({ "type": "spline", "points": points.iter().map(|c| p(*c)).collect::<Vec<_>>(), "point_ids": points.iter().map(|c| eid(*c)).collect::<Vec<_>>() });
            // Closed on its first point: periodic (its last point is its first).
            if points.len() > 3 && points.first() == points.last() {
                v["closed"] = json!(true);
            }
            // Its end handles' tips (Onshape's white handles), start's then end's, and the arms to them (lines that
            // take constraints and dimensions).
            if let Some((h0, h1)) = handles {
                v["handles"] = json!([eid(*h0), eid(*h1)]);
                v["handle_arms"] = json!(data.sketch.handle_arms(e.id).into_iter().map(|a| a.map(eid)).collect::<Vec<_>>());
            }
            v
        }
        Geometry::Conic { start, control, end, rho } => json!({ "type": "conic", "start": p(*start), "control": p(*control), "end": p(*end), "rho": rho, "start_point": eid(*start), "control_point": eid(*control), "end_point": eid(*end) }),
    };
    v["id"] = json!(entity_id(sketch, e.id));
    // A spline's handle arm: the spline and its end; a Bezier's control polygon line: the Bezier and its place.
    if let Some((curve, k)) = data.sketch.arm_of(e.id) {
        v["handle_of"] = json!(entity_id(sketch, curve));
        if data.sketch.is_spline_arm(e.id) {
            v["handle_end"] = json!(if k == 0 { "start" } else { "end" });
        } else {
            v["polygon_index"] = json!(k);
        }
    }
    if e.construction {
        v["construction"] = json!(true);
    }
    if e.external {
        v["external"] = json!(true);
    }
    v
}

/// A constraint's entity: a sketch entity, or (live: constraints to the
/// Origin or a model edge reference it, no sketch entity) the model
/// reference a hidden reference-only point or curve stands for.
fn constrained_id(data: &SketchData, sketch: FeatureId, e: EntityId) -> String {
    if data.sketch.entity(e).is_some_and(|x| x.reference_only) {
        return refs::to_id(data.external_refs.get(&e.0).unwrap_or(&Reference::Origin));
    }
    entity_id(sketch, e)
}

fn constraint_json(data: &SketchData, sketch: FeatureId, c: &noshape_sketch::Constraint, units: &UnitPrefs) -> Value {
    let dim = c.kind.is_dimension();
    let mut v = json!({
        "id": constraint_id(c.id, dim),
        "type": c.kind.name(),
        "entities": c.kind.entities().iter().map(|e| constrained_id(data, sketch, *e)).collect::<Vec<_>>(),
    });
    if dim {
        if let Some(val) = c.kind.value() {
            // dim_value_text scales it itself (an ellipse axis: Ø of twice its
            // radius; qa AGENT-ELLIPSE-DIM-VALUE).
            v["value"] = json!(sm::dim_value_text(&c.kind, val, units));
        }
        v["driving"] = json!(c.driving);
        if let Some(e) = data.dimension_exprs.get(&c.id.0) {
            v["expression"] = json!(e.text);
        }
        if let Some([x, y]) = data.dimension_labels.get(&c.id.0) {
            let k = crate::ops::query::len_scale(units);
            v["label"] = json!([r9(x * k), r9(y * k)]);
        }
        if let Some(t) = data.dimension_tolerances.get(&c.id.0) {
            let unit = sm::dim_unit(&c.kind);
            let q = |x: f64| noshape_units::format_quantity_exact(noshape_units::Quantity::new(x, unit), units);
            v["tolerance"] = json!({ "type": format!("{:?}", t.kind).to_lowercase(), "upper": q(t.upper), "lower": q(t.lower), "precision": t.precision });
        }
    }
    v
}

/// What the reply shows after a sketch edit: new entities, solve state, regions.
pub(super) fn sketch_state(od: &mut OpenDoc, tab: TabId, id: FeatureId, before: Option<&[EntityId]>) -> Result<Value, OpError> {
    let units = od.doc().settings.units;
    let k = crate::ops::query::len_scale(&units);
    let ps = doc::studio(od.doc(), tab)?;
    let mut data = match ps.feature(id).and_then(|f| f.params.get("sketch")) {
        Some(ParamValue::Sketch(d)) => (**d).clone(),
        _ => SketchData::default(),
    };
    let features: Vec<(FeatureId, String)> = ps.features.iter().map(|f| (f.id, f.name.clone())).collect();
    let r = od.regenerate(tab, None)?;
    // As the app shows it: its Uses where the model has them now, its dimensions and its patterns' counts as their
    // variables give them.
    follow_counts(od, tab, &mut data, &r.context.variables)?;
    if let Some(s) = r.context.sketch(id) {
        carrying_labels(&mut data, |d| d.sketch.adopt_solved(&s.sketch));
    }
    // Features the edit broke downstream (or that were already failing), as feature replies report them.
    let failed: Vec<Value> = features
        .iter()
        .filter_map(|(fid, name)| {
            let st = r.display.feature_state(*fid)?;
            (crate::ops::api_status(st) == noshape_model::display::FeatureStatus::Error).then(|| json!({ "feature": fid.to_string(), "name": name, "message": st.message, "faulty_params": st.faulty }))
        })
        .collect();
    let mut v = json!({ "sketch": id.to_string(), "units": crate::ops::query::units_json(&units), "failed": failed });
    // Reference-only geometry (the Origin, model edges constraints point
    // at) isn't a sketch entity in live: constraints name the reference.
    // (`created`: what was drawn, one entry a shape; a spline's handle arms come with it, named in its
    // `handle_arms`, and are listed by sketch_get.)
    let entities: Vec<Value> = data.sketch.entities().filter(|e| !e.reference_only && before.is_none_or(|b| !b.contains(&e.id) && e.handle_of.is_none())).map(|e| geometry_json(&data, id, e, k)).collect();
    v[if before.is_some() { "created" } else { "entities" }] = json!(entities);
    if before.is_none() {
        v["constraints"] = json!(data.sketch.constraints().map(|c| constraint_json(&data, id, c, &units)).collect::<Vec<_>>());
        if !data.patterns.is_empty() {
            v["patterns"] = super::sketch_edit::patterns_json(&data, id, k);
        }
        if !data.texts.is_empty() {
            v["texts"] = json!(data.texts.iter().map(|t| json!({ "text": t.text, "font": t.font, "box_lines": t.box_lines.iter().map(|l| entity_id(id, EntityId(*l))).collect::<Vec<_>>() })).collect::<Vec<_>>());
        }
        if !data.images.is_empty() {
            v["images"] = json!(data.images.iter().map(|i| json!({ "name": i.name, "box_lines": i.box_lines.iter().map(|l| entity_id(id, EntityId(*l))).collect::<Vec<_>>() })).collect::<Vec<_>>());
        }
    }
    if let Some(sr) = r.context.sketch(id) {
        let status = match &sr.report.status {
            noshape_sketch::SolveStatus::Solved => {
                if sr.report.dof == Some(0) {
                    "fully defined".to_string()
                } else {
                    "under defined".to_string()
                }
            }
            noshape_sketch::SolveStatus::Overconstrained { .. } => "over defined (conflicting constraints)".to_string(),
            noshape_sketch::SolveStatus::Failed { reason } => format!("failed: {reason}"),
        };
        v["status"] = json!(status);
        v["dof"] = json!(sr.report.dof);
        let disp = r.display.sketches.iter().find(|d| d.feature == id);
        let inner = noshape_model::regen::features::sketch::inner_regions(sr);
        v["regions"] = json!(sr
            .regions
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let key = noshape_model::regen::eval::encode_region_key(&g.id);
                let area = disp.and_then(|d| d.regions.iter().find(|x| x.key == key)).map(|x| x.area * k * k);
                let mut rv = json!({ "id": refs::to_id(&Reference::SketchRegion { sketch: id, key: key.clone() }) });
                if let Some(a) = area {
                    rv["area"] = json!((a * 1e6).round() / 1e6);
                }
                let b = g.outer.bbox();
                let c = (b.min + b.max) * 0.5;
                rv["center"] = json!([c.x * k, c.y * k]);
                rv["bounds"] = json!({ "min": [b.min.x * k, b.min.y * k], "max": [b.max.x * k, b.max.y * k] });
                let inside = g.interior_point();
                rv["inside"] = json!([inside.x * k, inside.y * k]);
                let mut boundary: Vec<String> = std::iter::once(&g.outer).chain(&g.holes).flat_map(|l| l.sources.iter().map(|s| entity_id(id, s.entity))).collect();
                boundary.dedup();
                rv["boundary"] = json!(boundary);
                let mut outer: Vec<String> = g.outer.sources.iter().map(|s| entity_id(id, s.entity)).collect();
                outer.dedup();
                rv["outer"] = json!(outer);
                rv["holes"] = json!(g.holes.len());
                if sr.imprinted.get(i).copied().unwrap_or(false) {
                    rv["imprinted"] = json!(true);
                }
                if inner.get(i).copied().unwrap_or(false) {
                    rv["inner"] = json!(true);
                }
                rv
            })
            .collect::<Vec<_>>());
        let fr = sr.frame;
        v["frame"] = json!({ "origin": crate::ops::query::pt(fr.origin, k), "x": [fr.x.x, fr.x.y, fr.x.z], "y": [fr.y.x, fr.y.y, fr.y.z], "normal": [fr.normal.x, fr.normal.y, fr.normal.z] });
    }
    if let Some(st) = r.display.feature_state(id)
        && let Some(m) = &st.message
    {
        v["message"] = json!(m);
    }
    // On a sheet metal flat (live 2468): shown only in the flat view.
    if r.display.sketches.iter().any(|s| s.feature == id && s.on_flat) {
        v["on_flat"] = json!(true);
    }
    Ok(v)
}

/// The sketch's regions (id, area) before an edit, for [`only_changed_regions`].
pub(super) fn region_areas(od: &mut OpenDoc, tab: TabId, id: FeatureId) -> Result<Vec<(String, f64)>, OpError> {
    let v = sketch_state(od, tab, id, Some(&[]))?;
    Ok(v["regions"].as_array().into_iter().flatten().filter_map(|r| Some((r["id"].as_str()?.to_string(), r["area"].as_f64().unwrap_or(-1.0)))).collect())
}

/// An edit's reply lists the regions it made or changed (new, or another area), not every region of the sketch (a
/// text's glyphs make hundreds): `regions_removed` names those gone, `regions_unchanged` counts the rest
/// (sketch_get lists all).
pub(super) fn only_changed_regions(v: &mut Value, before: &[(String, f64)]) {
    let Some(regions) = v["regions"].as_array_mut() else { return };
    let removed: Vec<&str> = before.iter().map(|(b, _)| b.as_str()).filter(|b| !regions.iter().any(|r| r["id"].as_str() == Some(*b))).collect();
    let removed = json!(removed);
    let mut kept = 0;
    regions.retain(|r| {
        let (id, area) = (r["id"].as_str().unwrap_or(""), r["area"].as_f64().unwrap_or(-1.0));
        let same = before.iter().any(|(b, a)| b == id && (a - area).abs() <= 1e-9 * a.abs().max(1.0));
        kept += usize::from(same);
        !same
    });
    if removed.as_array().is_some_and(|r| !r.is_empty()) {
        v["regions_removed"] = removed;
    }
    if kept > 0 {
        v["regions_unchanged"] = json!(kept);
    }
}

// ------------------------------------------------------------ handlers

/// A plane given by name, as `plane:…` or `fplane:…`: a default plane's ("Top", "top plane") or a Plane feature's
/// name or id. A name both have, or two Plane features have, is refused with the matches listed.
fn named_plane(ps: &PartStudio, v: Value) -> Result<Value, OpError> {
    let Value::String(key) = &v else { return Ok(v) };
    if refs::parse_str(key).is_some() || refs::parse(&v).is_ok() {
        return Ok(v);
    }
    let k = key.trim().to_ascii_lowercase();
    let datum = ["top", "front", "right"].into_iter().find(|d| k == *d || k == format!("{d} plane"));
    let feature = doc::find_feature_of(ps, key, Some("cPlane"));
    let ambiguous = |list: String| Err(OpError::invalid(format!("`{key}` names {list}; give its id")).with_param("plane"));
    match (datum, feature) {
        (Some(d), Ok(f)) => ambiguous(format!("the default plane `plane:{d}` and a Plane feature `fplane:{f}`")),
        (Some(d), Err(e)) if e.code == "not_found" => Ok(json!(format!("plane:{d}"))),
        (None, Ok(f)) => Ok(json!(format!("fplane:{f}"))),
        (_, Err(e)) if e.code != "not_found" => Err(OpError { message: e.message.replace("features are named", "Plane features are named"), ..e }.with_param("plane")),
        _ => {
            let planes = ps.features.iter().filter(|f| f.type_id == "cPlane").map(|f| format!(", {} (fplane:{})", f.name, f.id)).collect::<String>();
            Err(OpError::not_found(format!("no plane `{key}`; planes: Top (plane:top), Front (plane:front), Right (plane:right){planes}; or a planar face id, a mate connector id or {{\"query\": …}}")).with_param("plane"))
        }
    }
}

fn create(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let mut plane = a.get("plane").expect("required").clone();
    if let Some(q) = plane.get("query").filter(|_| plane.as_object().is_some_and(|o| o.len() == 1)) {
        let ids = super::feature::query_ids(ctx, a, q).map_err(|e| e.under("plane"))?;
        if ids.len() > 1 {
            return Err(OpError::invalid(format!("the query matched {} entities; a sketch needs one plane or planar face: narrow it (query_entities lists them)", ids.len())).with_param("plane"));
        }
        plane = ids[0].clone();
    }
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let ps = doc::studio(od.doc(), tab)?;
    let mut plane = named_plane(ps, plane)?;
    let mut f = ps.new_feature("sketch", &units).expect("sketch type");
    // A mate connector made in the Sketch plane field (Onshape's in-feature one): the sketch's sub-feature.
    if plane.get("mate_connector").is_some() {
        let mut params = serde_json::Map::from_iter([("plane".to_string(), plane)]);
        super::feature::in_feature_connectors(&mut f, &mut params, &units, od.doc()).map_err(|mut e| {
            e.param = e.param.map(|p| p.trim_start_matches("params.").to_string());
            e
        })?;
        plane = params.remove("plane").expect("kept");
    }
    let plane = refs::parse(&plane).map_err(|e| e.with_param("plane"))?;
    f.params.set("sketchPlane", ParamValue::Query(vec![plane]));
    if let Some(n) = a.opt_str("name")? {
        // The default name given is no custom one (a paste names the copy as a new sketch).
        if n.trim() != f.name {
            f.made_as(n.trim());
        }
    }
    // The Sketch dialog's "Disable imprinting" (model edges aren't projected).
    if let Some(b) = a.get("disable_imprinting").and_then(Value::as_bool) {
        f.params.set("disableImprinting", ParamValue::Bool(b));
    }
    let (id, name) = (f.id, f.name.clone());
    let index = ps.rollback_index();
    edit_studio(od, tab, &studio::insert_description(&name), |ps| Ok(studio::insert_feature(ps, f, index)))?;
    let mut v = sketch_state(od, tab, id, None)?;
    v["name"] = json!(name);
    let report = super::regen_report_with(od, tab, &[id])?;
    if let Some(st) = report["features"].as_array().and_then(|fs| fs.iter().find(|x| x["id"] == id.to_string())) {
        v["feature_status"] = st.clone();
    }
    Ok(v.into())
}

/// Move to `p` and click (press and release in place), as the editor's
/// pointer events arrive from the viewport.
pub(super) fn click(ed: &mut SketchEditor, data: &mut SketchData, p: DVec2) {
    ed.pointer_move(data, p, false, false);
    let h = data.sketch.pick(p, WORLD_PER_PX * 4.0);
    ed.hover = h;
    ed.tool_down(data, p, h, false, false);
    ed.tool_up(data, p);
}

fn draw(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let vars = variables_at(od, tab)?;
    let mut t = target(od, tab, a)?;
    let before: Vec<EntityId> = t.data.sketch.entities().map(|e| e.id).collect();
    match a.opt_array("shapes")? {
        // Many shapes, each drawn as its own call would, in one edit.
        Some(list) => {
            if list.is_empty() {
                return Err(OpError::param("shapes", "at least one shape"));
            }
            for (i, sh) in list.iter().enumerate() {
                let p = format!("shapes[{i}].");
                let obj = sh.as_object().ok_or_else(|| OpError::param(&format!("shapes[{i}]"), "an object { tool, points, sides?, construction? }"))?;
                let tool = obj.get("tool").and_then(Value::as_str).ok_or_else(|| OpError::param(&format!("{p}tool"), "required"))?;
                let points = obj.get("points").and_then(Value::as_array).ok_or_else(|| OpError::param(&format!("{p}points"), "required: [[x, y], ...]"))?;
                let sides = polygon_sides(obj.get("sides"), &p, &units, &vars)?;
                let rho = obj.get("rho").filter(|v| !v.is_null()).map(|v| v.as_f64().ok_or_else(|| OpError::param(&format!("{p}rho"), "a number between 0 and 1"))).transpose()?;
                let minor = minor_radius(obj.get("minor_radius"), tool, &units, &p)?;
                let construction = obj.get("construction").map(|v| v.as_bool().ok_or_else(|| OpError::param(&format!("{p}construction"), "true or false"))).transpose()?.unwrap_or(false);
                let switches = switch_list(obj.get("tangent_arc_switch"), &format!("{p}tangent_arc_switch"))?;
                let apart = switch_list(obj.get("apart"), &format!("{p}apart"))?;
                let ends = end_derivatives(obj.get("start_derivative"), obj.get("end_derivative"), &units, &p)?;
                let knots = knot_args(obj.get("degree"), obj.get("knots"), obj.get("weights"), &p)?;
                let direction = obj
                    .get("direction")
                    .filter(|v| !v.is_null())
                    .map(|v| match v.as_array().map(Vec::as_slice) {
                        Some([x, y]) => x.as_f64().zip(y.as_f64()).map(|(x, y)| DVec2::new(x, y)).ok_or_else(|| OpError::param(&format!("{p}direction"), "two numbers [x, y]")),
                        _ => Err(OpError::param(&format!("{p}direction"), "two numbers [x, y]")),
                    })
                    .transpose()?;
                let clockwise = obj.get("clockwise").map(|v| v.as_bool().ok_or_else(|| OpError::param(&format!("{p}clockwise"), "true or false"))).transpose()?.unwrap_or(false);
                let last = t.data.sketch.entities().map(|e| e.id).max();
                draw_shape(&mut t, &units, &p, tool, points, (sides, rho, minor), construction, (&switches, &apart), ends, knots, direction)?;
                if let Some(w) = obj.get("width").filter(|v| !v.is_null()) {
                    slot_width(&mut t, &units, &vars, tool, w, &format!("{p}width"), last)?;
                }
                if clockwise {
                    let made: Vec<_> = t.data.sketch.entities().map(|e| e.id).filter(|id| Some(*id) > last).collect();
                    for id in made {
                        t.data.sketch.set_clockwise(id, true);
                    }
                }
            }
        }
        None => {
            let (tool, points) = (a.opt_str("tool")?.ok_or_else(|| OpError::param("tool", "required (or `shapes`)"))?, a.opt_array("points")?.ok_or_else(|| OpError::param("points", "required (or `shapes`)"))?);
            let switches = switch_list(a.get("tangent_arc_switch"), "tangent_arc_switch")?;
            let ends = end_derivatives(a.get("start_derivative"), a.get("end_derivative"), &units, "")?;
            let knots = knot_args(a.get("degree"), a.get("knots"), a.get("weights"), "")?;
            let apart = switch_list(a.get("apart"), "apart")?;
            let rho = a.get("rho").filter(|v| !v.is_null()).map(|v| v.as_f64().ok_or_else(|| OpError::param("rho", "a number between 0 and 1"))).transpose()?;
            let last = t.data.sketch.entities().map(|e| e.id).max();
            draw_shape(&mut t, &units, "", tool, points, (polygon_sides(a.get("sides"), "", &units, &vars)?, rho, minor_radius(a.get("minor_radius"), tool, &units, "")?), a.bool_or("construction", false)?, (&switches, &apart), ends, knots, None)?;
            if let Some(w) = a.get("width").filter(|v| !v.is_null()) {
                slot_width(&mut t, &units, &vars, tool, w, "width", last)?;
            }
        }
    }
    let (id, tab) = (t.id, t.tab);
    let regions = region_areas(od, tab, id)?;
    commit(od, t)?;
    let mut v = sketch_state(od, tab, id, Some(&before))?;
    only_changed_regions(&mut v, &regions);
    Ok(v.into())
}

/// An elliptical arc's own `minor_radius`, where its start isn't clicked on it.
fn minor_radius(v: Option<&Value>, tool: &str, units: &UnitPrefs, p: &str) -> Result<Option<f64>, OpError> {
    let Some(v) = v.filter(|v| !v.is_null()) else { return Ok(None) };
    let param = format!("{p}minor_radius");
    if tool != "elliptical_arc" {
        return Err(OpError::param(&param, "the elliptical_arc tool's"));
    }
    let r = length_value(v, units).map_err(|e| e.with_param(param.clone()))?;
    if r > 0.0 { Ok(Some(r)) } else { Err(OpError::param(&param, "a length above 0")) }
}

/// A drawn slot's width typed into its Ø dimension (live: the slot comes at the tool's Ø20; its value is edited after).
fn slot_width(t: &mut SketchTarget, units: &UnitPrefs, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>, tool: &str, v: &Value, param: &str, since: Option<EntityId>) -> Result<(), OpError> {
    if tool != "slot" {
        return Err(OpError::param(param, "the slot tool's"));
    }
    let text = value_text(v)?;
    let cid = t
        .data
        .sketch
        .constraints()
        .find(|c| matches!(c.kind, noshape_sketch::ConstraintKind::Diameter { curve, .. } if Some(curve) > since))
        .map(|c| c.id)
        .ok_or_else(|| OpError::param(param, "the slot has no width dimension"))?;
    let mut ed = editor(t);
    ed.apply_dimension(&mut t.data, cid, &text, units, vars).map_err(|m| OpError::param(param, &m))
}

/// A B-spline's `degree` and `knots` (both or neither) and its `weights`.
type Knots = (usize, Vec<f64>, Option<Vec<f64>>);
fn knot_args(degree: Option<&Value>, knots: Option<&Value>, weights: Option<&Value>, p: &str) -> Result<Option<Knots>, OpError> {
    let numbers = |v: &Value, name: &str| -> Result<Vec<f64>, OpError> {
        v.as_array().and_then(|l| l.iter().map(Value::as_f64).collect::<Option<Vec<f64>>>()).ok_or_else(|| OpError::param(&format!("{p}{name}"), "a list of numbers"))
    };
    let (degree, knots, weights) = (degree.filter(|v| !v.is_null()), knots.filter(|v| !v.is_null()), weights.filter(|v| !v.is_null()));
    match (degree, knots) {
        (Some(d), Some(k)) => {
            let d = d.as_u64().filter(|d| *d >= 1).ok_or_else(|| OpError::param(&format!("{p}degree"), "a whole number, 1 or more"))? as usize;
            Ok(Some((d, numbers(k, "knots")?, weights.map(|w| numbers(w, "weights")).transpose()?)))
        }
        (None, None) if weights.is_none() => Ok(None),
        (None, None) => Err(OpError::param(&format!("{p}weights"), "needs `degree` and `knots`")),
        (Some(_), None) => Err(OpError::param(&format!("{p}knots"), "required with degree")),
        (None, Some(_)) => Err(OpError::param(&format!("{p}degree"), "required with knots")),
    }
}

/// `start_derivative` / `end_derivative`: both or neither.
fn end_derivatives(start: Option<&Value>, end: Option<&Value>, units: &UnitPrefs, p: &str) -> Result<Option<(DVec2, DVec2)>, OpError> {
    let value = |v: Option<&Value>, name: &str| v.filter(|v| !v.is_null()).map(|v| point_value(v, units).map_err(|e| e.with_param(format!("{p}{name}")))).transpose();
    match (value(start, "start_derivative")?, value(end, "end_derivative")?) {
        (Some(a), Some(b)) => Ok(Some((a, b))),
        (None, None) => Ok(None),
        (Some(_), None) => Err(OpError::param(&format!("{p}end_derivative"), "required with start_derivative")),
        (None, Some(_)) => Err(OpError::param(&format!("{p}start_derivative"), "required with end_derivative")),
    }
}

/// `tangent_arc_switch`: click indices (None: none).
fn switch_list(v: Option<&Value>, param: &str) -> Result<Vec<usize>, OpError> {
    match v {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(l)) => l.iter().map(|x| x.as_u64().map(|n| n as usize).ok_or_else(|| OpError::param(param, "click indices"))).collect(),
        Some(_) => Err(OpError::param(param, "click indices")),
    }
}

fn polygon_sides(v: Option<&Value>, p: &str, units: &UnitPrefs, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Result<Option<(usize, String)>, OpError> {
    v.filter(|v| !v.is_null()).map(|v| super::sketch_edit::count_text_value(v, &format!("{p}sides"), noshape_model::sketch_pattern::POLYGON_SIDES, units, vars)).transpose()
}

/// One drawing tool run on its clicks with a fresh editor, as one
/// `sketch_draw` call does (`p`: the parameter prefix for errors).
/// `switches`: the line tool's Shift+A before those clicks; `apart`: clicks that don't snap onto existing points.
#[allow(clippy::too_many_arguments)]
fn draw_shape(t: &mut SketchTarget, units: &UnitPrefs, p: &str, name: &str, points: &[Value], (sides, rho, minor): (Option<(usize, String)>, Option<f64>, Option<f64>), construction: bool, (switches, apart): (&[usize], &[usize]), ends: Option<(DVec2, DVec2)>, knots: Option<Knots>, direction: Option<DVec2>) -> Result<(), OpError> {
    let tool = DRAW_TOOLS.iter().find(|x| x.0 == name).map(|x| x.1).ok_or_else(|| {
        let names: Vec<&str> = DRAW_TOOLS.iter().map(|t| t.0).collect();
        OpError::param(&format!("{p}tool"), &format!("`{name}` is not a drawing tool{}; tools: {}", crate::error::did_you_mean(name, names.iter().copied()), names.join(", ")))
    })?;
    let frame = t.frame;
    let points = points.iter().enumerate().map(|(i, v)| click_value(v, units, &frame).map_err(|e| e.with_param(format!("{p}points[{i}]")))).collect::<Result<Vec<_>, _>>()?;
    if points.is_empty() {
        return Err(OpError::param(&format!("{p}points"), "at least one click"));
    }
    // A stored B-spline (Onshape's from a Use or an offset, any number of poles): made from its poles, not by the
    // Bezier tool's clicks (at most 16, as live's).
    if let Some((degree, knots, weights)) = knots {
        if name != "bezier" {
            return Err(OpError::param(&format!("{p}knots"), "the bezier tool's"));
        }
        let id = t.data.sketch.add_bspline(&points, degree.min(points.len().saturating_sub(1)).max(1)).map_err(|e| OpError::param(&format!("{p}points"), &e.to_string()))?;
        if let Err(e) = t.data.sketch.set_bspline_knots(id, degree, knots, weights) {
            let _ = t.data.sketch.remove_entity(id);
            return Err(OpError::param(&format!("{p}knots"), &e.to_string()));
        }
        if construction {
            let _ = t.data.sketch.set_construction(id, true);
        }
        t.data.sketch.solve();
        return Ok(());
    }
    // A line a sketch fillet consumed (Onshape's stored zero-length line): at its point, keeping its direction.
    if let Some(dir) = direction {
        let (Some(a), Some(b), true) = (points.first(), points.get(1), name == "line" && points.len() == 2) else {
            return Err(OpError::param(&format!("{p}direction"), "a line's of two clicks at one point"));
        };
        if a.distance(*b) >= noshape_sketch::entities::HELD_LENGTH {
            return Err(OpError::param(&format!("{p}direction"), "a line's of zero length (its two clicks at one point)"));
        }
        let id = t.data.sketch.add_line(*a, *a);
        if let Err(e) = t.data.sketch.keep_direction(id, dir) {
            let _ = t.data.sketch.remove_entity(id);
            return Err(OpError::param(&format!("{p}direction"), &e.to_string()));
        }
        if construction {
            let _ = t.data.sketch.set_construction(id, true);
        }
        t.data.sketch.solve();
        return Ok(());
    }
    let before: Vec<EntityId> = t.data.sketch.entities().map(|e| e.id).collect();
    let last_pattern = t.data.patterns.iter().map(|p| p.id).max().unwrap_or(0);
    let mut ed = editor(t);
    ed.set_tool(tool);
    if let Some((n, _)) = &sides {
        ed.polygon_sides = *n;
    }
    ed.arc_minor = minor;
    // The conic's ρ, as typed in its box while drawing (live: 0 < ρ < 1; its Rho dimension).
    if let Some(r) = rho {
        if name != "conic" {
            return Err(OpError::param(&format!("{p}rho"), "the conic tool's"));
        }
        if !(r > 0.0 && r < 1.0) {
            return Err(OpError::param(&format!("{p}rho"), "a number between 0 and 1"));
        }
        ed.conic_rho = r;
    }
    if !switches.is_empty() && name != "line" {
        return Err(OpError::param(&format!("{p}tangent_arc_switch"), "the line tool's switch"));
    }
    if let Some(k) = switches.iter().find(|k| **k == 0 || **k >= points.len()) {
        return Err(OpError::param(&format!("{p}tangent_arc_switch"), &format!("click {k}: between the first and the last click")));
    }
    for (k, c) in points.iter().enumerate() {
        // Shift+A while chaining (Line / Tangent arc).
        for _ in switches.iter().filter(|s| **s == k) {
            ed.toggle_tangent_arc();
        }
        ed.no_point_snap = apart.contains(&k);
        // A centre point arc, or an elliptical arc, sweeps as the cursor went round the centre: on its way to the end,
        // the pointer passes the counter-clockwise arc's middle (straight there, a half circle's turn of exactly 180°
        // read as clockwise).
        let sweep_from = match tool {
            Tool::CenterArc => Some(1),
            Tool::EllipticalArc => Some(2),
            _ => None,
        };
        if let Some(f) = sweep_from.filter(|f| k == f + 1) {
            let (ctr, from) = (points[0], points[f]);
            let half = noshape_sketch::geom::ccw_sweep((from - ctr).to_angle(), (*c - ctr).to_angle()) / 2.0;
            ed.pointer_move(&mut t.data, ctr + (from - ctr).rotate(DVec2::from_angle(half)), false, false);
        }
        click(&mut ed, &mut t.data, *c);
    }
    // Commit what the tool still holds (spline, slot, polygon), then leave it.
    if ed.slot_pending() {
        ed.commit_slot(&mut t.data);
    }
    let _ = ed.escape_commit(&mut t.data);
    if ed.polygon_sides_pending() {
        ed.finish_polygon(&mut t.data);
    }
    // (An expression stays the polygon's: retyped on its "Nx" label.)
    if let Some((n, text)) = sides.filter(|(_, text)| text.parse::<f64>().is_err())
        && let Some(id) = t.data.patterns.iter().filter(|p| p.polygon && p.id > last_pattern).map(|p| p.id).max()
    {
        ed.edit_finished_pattern(&mut t.data, id, sm::PatternHandle::CircularCount, n as f64, Some(&text));
    }
    ed.cancel();
    // The Origin a click snapped to (an external point) isn't a drawn shape.
    let created: Vec<EntityId> = t.data.sketch.entities().filter(|e| !before.contains(&e.id) && !e.external).map(|e| e.id).collect();
    if created.is_empty() {
        let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
        let hint = ed.message.clone().unwrap_or_else(|| format!("the clicks didn't complete {article} {name} (see sketch_draw's tool list for the clicks it takes)"));
        return Err(OpError::invalid(format!("nothing was drawn: {hint}")).with_param(format!("{p}points")));
    }
    if let Some((start, end)) = ends {
        if name != "spline" {
            return Err(OpError::param(&format!("{p}start_derivative"), "the spline tool's"));
        }
        let spline = created.iter().copied().find(|e| matches!(t.data.sketch.entity(*e).map(|x| &x.geometry), Some(noshape_sketch::Geometry::FitSpline { .. })));
        let spline = spline.ok_or_else(|| OpError::param(&format!("{p}points"), "no spline was drawn"))?;
        t.data.sketch.set_fit_spline_end_derivatives(spline, start, end).map_err(|e| OpError::param(&format!("{p}start_derivative"), &e.to_string()))?;
        t.data.sketch.solve();
    }
    if construction {
        for e in &created {
            let _ = t.data.sketch.set_construction(*e, true);
        }
        t.data.sketch.solve();
    }
    Ok(())
}

fn constrain(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let mut t = target(od, tab, a)?;
    let name = a.str("constraint")?;
    let c = CONSTRAINTS.iter().find(|x| x.0 == name).map(|x| x.1).ok_or_else(|| {
        let names: Vec<&str> = CONSTRAINTS.iter().map(|c| c.0).collect();
        OpError::param("constraint", &format!("`{name}` is not a constraint{}; constraints: {}", crate::error::did_you_mean(name, names.iter().copied()), names.join(", ")))
    })?;
    let pierce = c == ConstraintTool::Pierce;
    let mut given = match a.get("entities") {
        Some(Value::String(all)) if all.eq_ignore_ascii_case("all") => t.data.sketch.entities().filter(|e| !e.external).map(|e| e.id).collect(),
        Some(Value::String(_)) => return Err(OpError::param("entities", "a list of entity ids, or \"all\"")),
        _ => a.array("entities")?.iter().enumerate().map(|(i, v)| parse_entity(v, &mut t, true, pierce).map_err(|e| e.with_param(format!("entities[{i}]")))).collect::<Result<Vec<_>, _>>()?,
    };
    if a.bool_or("with_ends", false)? {
        let ends: Vec<EntityId> = given.iter().filter_map(|e| t.data.sketch.endpoints(*e)).flat_map(|(a, b)| [a, b]).collect();
        given.extend(ends);
    }
    // The entities are a selection, as in the UI: each once.
    let mut ids: Vec<EntityId> = Vec::new();
    for e in &given {
        if !ids.contains(e) {
            ids.push(*e);
        }
    }
    // Points that are one point already (a corner drawn on the origin, the
    // endpoint two curves share) are coincident: nothing to add.
    let one_point = c == ConstraintTool::Coincident && given.len() >= 2 && ids.len() == 1 && t.data.sketch.point(ids[0]).is_some();
    if one_point || sm::already_coincident(&t.data.sketch, c, &ids) {
        let (id, tab) = (t.id, t.tab);
        let mut v = sketch_state(od, tab, id, Some(&[]))?;
        v.as_object_mut().expect("object").remove("created");
        let regions = region_areas(od, tab, id)?;
        only_changed_regions(&mut v, &regions);
        v["added"] = json!([]);
        // Onshape shows nothing here; the reply says why nothing changed.
        v["message"] = json!(if one_point { "The points are already coincident (they are the same point)." } else { "The points are already coincident." });
        return Ok(v.into());
    }
    let before: Vec<ConstraintId> = t.data.sketch.constraints().map(|c| c.id).collect();
    // Onshape's MIRROR of two lines or arcs holds the lines or circles, not their ends (asm-pinslot's washer: one
    // trimmed shorter after; b601 cc192): added with that hint before its solve, which would otherwise pair the ends.
    let all = |es: &[EntityId], k: EntityKind| es.iter().all(|e| t.data.sketch.kind(*e) == Some(k));
    let mirrored = name == "mirror" && ids.len() == 3 && all(&ids[2..], EntityKind::Line) && (all(&ids[..2], EntityKind::Line) || all(&ids[..2], EntityKind::Arc));
    if mirrored {
        let sketch = &mut t.data.sketch;
        let was = sketch.clone();
        let made = sketch.add_constraint(ConstraintKind::Symmetric { a: ids[0], b: ids[1], axis: ids[2] }).map_err(|e| OpError::invalid(e.to_string()).with_param("entities"))?;
        sketch.mirror_lines_only(made).map_err(|e| OpError::invalid(e.to_string()))?;
        if !sketch.solve().is_solved() {
            *sketch = was;
            return Err(OpError::invalid("These lines or arcs can't be mirrored about that line here (the sketch can't be solved with it)").with_param("entities"));
        }
    }
    let mut ed = editor(&t);
    let picked = ids.len();
    ed.selection = ids;
    if !mirrored && !ed.constraint_command(&mut t.data, c) {
        // (The tool shows no hint, as live; the reply says what's missing.)
        let why = ed.refusal.clone().or_else(|| ed.message.clone()).unwrap_or_else(|| {
            if picked < c.arity() {
                format!("Select {} entit{} for {}", c.arity(), if c.arity() == 1 { "y" } else { "ies" }, c.label())
            } else {
                format!("{name} doesn't apply to these entities")
            }
        });
        // What it takes (the constraints' table), and for Symmetric what to do instead of a point (qa's agent session
        // v0.4.36: Symmetric about "origin").
        let takes = CONSTRAINTS.iter().find(|x| x.0 == name).map(|x| x.2).unwrap_or_default();
        let tip = if name == "symmetric" { "; a point such as \"origin\" is no mirror line: to centre a shape on the origin, dimension its corners from \"origin\" (horizontal_distance / vertical_distance)" } else { "" };
        // (Live's own refusals say what the constraint requires already: "A parallel constraint requires two lines.")
        let why = if why.contains("requires") { why } else { format!("{why} ({name}: {takes}{tip})") };
        return Err(OpError::invalid(why).with_param("entities"));
    }
    let added: Vec<String> = t.data.sketch.constraints().filter(|c| !before.contains(&c.id)).map(|c| constraint_id(c.id, false)).collect();
    let (id, tab) = (t.id, t.tab);
    let regions = region_areas(od, tab, id)?;
    commit(od, t)?;
    let mut v = sketch_state(od, tab, id, Some(&[]))?;
    v.as_object_mut().expect("object").remove("created");
    only_changed_regions(&mut v, &regions);
    v["added"] = json!(added);
    Ok(v.into())
}

fn dimension_kind(kind: &str, ids: &[EntityId], mode: DistanceMode, data: &SketchData, label: Option<DVec2>) -> Result<ConstraintKind, OpError> {
    let one = || ids.first().copied().ok_or_else(|| OpError::param("entities", "one entity"));
    let two = || match ids {
        [a, b] => Ok((*a, *b)),
        _ => Err(OpError::param("entities", "two entities")),
    };
    // Onshape: one line always gets its aligned length; a horizontal / vertical dimension is between two items.
    let level = || match ids {
        [l] if data.sketch.kind(*l) == Some(EntityKind::Line) => Err(OpError::param("entities", "one line gets its aligned length (kind `length`); for a horizontal or vertical dimension give two points, such as the line's two end points")),
        _ => two(),
    };
    // An ellipse's (or elliptical arc's) radius / diameter is the axis the Dimension tool picks
    // (Ø of the major or minor axis, as live's ellipse dimension).
    let ellipse = matches!(ids, [e] if matches!(data.sketch.entity(*e).map(|x| &x.geometry), Some(noshape_sketch::Geometry::Ellipse { .. } | noshape_sketch::Geometry::EllipticalArc { .. })));
    let kind = if ellipse && matches!(kind, "radius" | "diameter") { "auto" } else { kind };
    Ok(match kind {
        "auto" => {
            let cursor = label.or_else(|| {
                let pts: Vec<DVec2> = ids.iter().filter_map(|e| entity_anchor(&data.sketch, *e)).collect();
                (!pts.is_empty()).then(|| pts.iter().sum::<DVec2>() / pts.len() as f64 + DVec2::new(1e-3, 1e-3))
            });
            let c = cursor.ok_or_else(|| OpError::param("entities", "no geometry to dimension"))?;
            sm::smart_dimension(&data.sketch, ids, c).ok_or_else(|| OpError::param("entities", "the Dimension tool can't dimension these entities; give `kind`"))?
        }
        "distance" => {
            let (a, b) = two()?;
            let circular = |e: EntityId| data.sketch.kind(e).is_some_and(|k| k.is_circular());
            if mode == DistanceMode::NearFar && !(circular(a) && circular(b)) {
                return Err(OpError::param("mode", "near_far measures between two circles or arcs"));
            }
            ConstraintKind::Distance { a, b, value: 0.0, mode }
        }
        "centerline" => {
            let (a, b) = two()?;
            ConstraintKind::Distance { a, b, value: 0.0, mode: DistanceMode::Centerline }
        }
        "horizontal_distance" => {
            let (a, b) = level()?;
            ConstraintKind::HorizontalDistance { a, b, value: 0.0 }
        }
        "vertical_distance" => {
            let (a, b) = level()?;
            ConstraintKind::VerticalDistance { a, b, value: 0.0 }
        }
        "length" => ConstraintKind::Length { curve: one()?, value: 0.0 },
        "radius" => ConstraintKind::Radius { curve: one()?, value: 0.0 },
        "diameter" => ConstraintKind::Diameter { curve: one()?, value: 0.0 },
        "angle" => {
            let (a, b) = two()?;
            // The label picks the quadrant measured, as the Dimension tool's cursor.
            match label.and_then(|c| sm::smart_dimension(&data.sketch, &[a, b], c)) {
                Some(k @ ConstraintKind::Angle { .. }) => k,
                _ => ConstraintKind::Angle { a, b, value: 0.0 },
            }
        }
        "arc_angle" => ConstraintKind::ArcAngle { arc: one()?, value: 0.0 },
        _ => return Err(OpError::param("kind", "unknown dimension kind")),
    })
}

/// Where a dimension label goes by default: a point, or a curve's middle.
fn entity_anchor(sk: &noshape_sketch::Sketch, e: EntityId) -> Option<DVec2> {
    if let Some(p) = sk.point(e) {
        return Some(p);
    }
    let pts: Vec<DVec2> = sk.entity(e)?.point_refs().iter().filter_map(|p| sk.point(*p)).collect();
    (!pts.is_empty()).then(|| pts.iter().sum::<DVec2>() / pts.len() as f64)
}

pub(super) fn value_text(v: &Value) -> Result<String, OpError> {
    match v {
        Value::Number(n) => Ok(n.to_string()),
        // An expression sent in quotes ("\"60 mm\"": agents do, MCP-QUOTED-VALUE) is that expression: a quoted text is
        // never a dimension's value.
        Value::String(s) if !s.trim().is_empty() => {
            let t = s.trim();
            Ok(t.strip_prefix('"').and_then(|x| x.strip_suffix('"')).filter(|x| !x.trim().is_empty() && !x.contains('"')).unwrap_or(t).trim().to_string())
        }
        _ => Err(OpError::param("value", "a value or expression")),
    }
}

/// Variables visible to a sketch's dimensions (Part Studio, Variable Studio
/// and configuration variables at the sketch).
pub(super) fn variables_at(od: &mut OpenDoc, tab: TabId) -> Result<std::collections::BTreeMap<String, noshape_units::Quantity>, OpError> {
    let own = od.regenerate(tab, None)?.context.variables.clone();
    variables_with(od, tab, &own)
}

/// A sketch's patterns as their typed counts come out now.
fn follow_counts(od: &mut OpenDoc, tab: TabId, data: &mut SketchData, own: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Result<(), OpError> {
    if data.patterns.iter().any(|p| !p.texts.is_empty()) {
        let units = od.doc().settings.units;
        data.follow_count_texts(&units, &variables_with(od, tab, own)?);
    }
    Ok(())
}

/// As regeneration layers them: Variable Studio and configuration variables, then the Part Studio's `own`.
fn variables_with(od: &mut OpenDoc, tab: TabId, own: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Result<std::collections::BTreeMap<String, noshape_units::Quantity>, OpError> {
    let config = od.current_config(tab)?;
    let units = od.doc().settings.units;
    let mut vars = od.regen_options(tab).document_variables;
    vars.extend(doc::studio(od.doc(), tab)?.configuration.variable_values(&config, &units));
    vars.extend(own.clone());
    Ok(vars)
}

fn dimension(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let vars = variables_at(od, tab)?;
    let mut t = target(od, tab, a)?;
    // One dimension from the call's own fields, or a list of them in `dimensions`: one edit (one undo step).
    let list = match a.get("dimensions") {
        Some(Value::Array(items)) if !items.is_empty() => {
            if a.get("entities").is_some() {
                return Err(OpError::param("entities", "give `entities` or `dimensions`, not both"));
            }
            Some(items)
        }
        Some(_) => return Err(OpError::param("dimensions", "a list of dimensions: [{entities, value?, kind?, mode?, label?}]")),
        None if a.get("entities").is_none() => return Err(OpError::param("entities", "required: one or two sketch entity ids (or `dimensions`: a list)")),
        None => None,
    };
    let mut added = Vec::new();
    match list {
        Some(items) => {
            const ITEM: [&str; 5] = ["entities", "value", "kind", "mode", "label"];
            for (i, item) in items.iter().enumerate() {
                let Some(o) = item.as_object() else { return Err(OpError::param(&format!("dimensions[{i}]"), "an object: {entities, value?, kind?, mode?, label?}")) };
                if let Some(k) = o.keys().find(|k| !ITEM.contains(&k.as_str())) {
                    let hint = crate::error::did_you_mean(k, ITEM);
                    return Err(OpError::param(&format!("dimensions[{i}].{k}"), &format!("unknown field{hint}; a dimension takes: {}", ITEM.join(", "))));
                }
                let one = Args { op: a.op, value: item };
                added.push(dimension_one(&mut t, &one, &units, &vars).map_err(|e| e.under(&format!("dimensions[{i}]")))?);
            }
        }
        None => added.push(dimension_one(&mut t, a, &units, &vars)?),
    }
    let warnings: Vec<(String, Option<&str>)> = added
        .iter()
        .map(|&(cid, solved)| {
            let driving = t.data.sketch.constraint(cid).is_some_and(|c| c.driving);
            let w = if !driving {
                Some("The dimension would over-constrain the sketch, so it was added as a driven (reference) dimension, as in Onshape.")
            } else if !solved {
                Some(sm::SKETCH_NOT_SOLVED)
            } else {
                None
            };
            (constraint_id(cid, true), w)
        })
        .collect();
    let (id, tab) = (t.id, t.tab);
    let before = region_areas(od, tab, id)?;
    commit(od, t)?;
    let mut v = sketch_state(od, tab, id, Some(&[]))?;
    v.as_object_mut().expect("object").remove("created");
    only_changed_regions(&mut v, &before);
    if list.is_some() {
        v["dimensions"] = json!(warnings.iter().map(|(d, _)| d).collect::<Vec<_>>());
        let w: Vec<Value> = warnings.iter().filter_map(|(d, w)| w.map(|w| json!({ "dimension": d, "warning": w }))).collect();
        if !w.is_empty() {
            v["warnings"] = json!(w);
        }
    } else {
        let (d, w) = &warnings[0];
        v["dimension"] = json!(d);
        if let Some(w) = w {
            v["warning"] = json!(w);
        }
    }
    Ok(v.into())
}

/// One dimension of a sketch_dimension call (its `entities`, `value`, `kind`, `mode`, `label`) added to `t`; whether
/// the sketch still solves.
fn dimension_one(t: &mut SketchTarget, a: &Args, units: &UnitPrefs, vars: &std::collections::BTreeMap<String, noshape_units::Quantity>) -> Result<(ConstraintId, bool), OpError> {
    let ids = a.array("entities")?.iter().enumerate().map(|(i, v)| parse_entity(v, t, true, false).map_err(|e| e.with_param(format!("entities[{i}]")))).collect::<Result<Vec<_>, _>>()?;
    let mode = match a.opt_str("mode")? {
        None | Some("center") => DistanceMode::Center,
        Some("minimum") => DistanceMode::Minimum,
        Some("maximum") => DistanceMode::Maximum,
        Some("near_far") => DistanceMode::NearFar,
        Some(_) => return Err(OpError::param("mode", "center, minimum, maximum or near_far")),
    };
    let label = match a.get("label") {
        Some(l) => Some(point_value(l, units).map_err(|e| e.with_param("label"))?),
        None => None,
    };
    let kind = dimension_kind(a.opt_str("kind")?.unwrap_or("auto"), &ids, mode, &t.data, label)?;
    // Live sf468-second-radius-3: a second radius on an arc (a sketch fillet's has one), or a second diameter, is refused.
    if let Some(has) = sm::second_size(&t.data.sketch, &kind) {
        let what = if matches!(t.data.sketch.constraint(has).map(|c| &c.kind), Some(ConstraintKind::Diameter { .. })) { "diameter" } else { "radius" };
        return Err(OpError::invalid(format!(
            "{} The curve already has a {what} dimension ({}; a sketch fillet's first arc gets one): change its value with sketch_set_dimension.",
            sm::DIMENSION_FAILED,
            constraint_id(has, true)
        ))
        .with_param("entities"));
    }
    let text = a.get("value").map(value_text).transpose()?;
    let cid = sm::add_dimension(&mut t.data, kind, label, None).ok_or_else(|| OpError::invalid("the dimension doesn't apply to these entities").with_param("entities"))?;
    // A value is typed into the new dimension's box: an over-defining one becomes driving, and a value the sketch
    // can't take is kept with the sketch red, as in the app (live errors-1118: a redundant 40, a conflicting 50, a
    // triangle's 30).
    let Some(text) = text else { return Ok((cid, true)) };
    let mut ed = editor(t);
    ed.dim_edit = Some(sm::DimEdit { constraint: cid, text: text.clone(), created: true, compact: false, at: None });
    match ed.apply_dimension(&mut t.data, cid, &text, units, vars) {
        Ok(()) => Ok((cid, true)),
        Err(m) if m == sm::SKETCH_NOT_SOLVED => Ok((cid, false)),
        Err(m) => Err(OpError::invalid(m).with_param("value")),
    }
}

fn set_dimension(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let vars = variables_at(od, tab)?;
    let mut t = target(od, tab, a)?;
    let cid = parse_constraint_id(a.str("dimension")?).filter(|c| t.data.sketch.constraint(*c).is_some_and(|c| c.kind.is_dimension())).ok_or_else(|| OpError::param("dimension", "not a dimension of this sketch"))?;
    let text = value_text(a.get("value").expect("required"))?;
    let mut ed = editor(&t);
    ed.apply_dimension(&mut t.data, cid, &text, &units, &vars).map_err(|m| OpError::invalid(m).with_param("value"))?;
    let (id, tab) = (t.id, t.tab);
    let regions = region_areas(od, tab, id)?;
    commit(od, t)?;
    let mut v = sketch_state(od, tab, id, Some(&[]))?;
    v.as_object_mut().expect("object").remove("created");
    only_changed_regions(&mut v, &regions);
    Ok(v.into())
}

fn dimension_options(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use noshape_model::sketch_feature::ToleranceKind as T;
    let (od, tab) = studio_target(ctx, a)?;
    let units = od.doc().settings.units;
    let mut t = target(od, tab, a)?;
    let cid = parse_constraint_id(a.str("dimension")?).filter(|c| t.data.sketch.constraint(*c).is_some_and(|c| c.kind.is_dimension())).ok_or_else(|| OpError::param("dimension", "not a dimension of this sketch"))?;
    let kind = t.data.sketch.constraint(cid).expect("found").kind.clone();
    let mut changed = false;
    if let Some(d) = a.get("driving").and_then(Value::as_bool)
        && t.data.sketch.constraint(cid).is_some_and(|c| c.driving != d)
    {
        let mut ed = editor(&t);
        ed.toggle_driving(&mut t.data, cid).map_err(|m| OpError::invalid(m).with_param("driving"))?;
        changed = true;
    }
    let tol_given = ["tolerance", "upper", "lower", "precision"].iter().any(|k| a.get(k).is_some());
    if tol_given {
        if !sm::tolerance_allowed(&kind) {
            return Err(OpError::param("tolerance", "this dimension takes no tolerance (the menu doesn't offer it)"));
        }
        let unit = sm::dim_unit(&kind);
        let q = |k: &str| -> Result<Option<f64>, OpError> {
            match a.get(k) {
                None => Ok(None),
                Some(v) => {
                    let text = value_text(v)?;
                    noshape_units::evaluate_as(&text, unit, &units, &noshape_units::EmptyScope).map(|q| Some(q.value.abs())).map_err(|e| OpError::param(k, &e.to_string()))
                }
            }
        };
        let (upper, lower) = (q("upper")?, q("lower")?);
        let entry = t.data.dimension_tolerances.entry(cid.0).or_default();
        if let Some(k) = a.opt_str("tolerance")? {
            entry.kind = match k {
                "none" => T::None,
                "symmetrical" => T::Symmetrical,
                "deviation" => T::Deviation,
                "limits" => T::Limits,
                "min" => T::Min,
                "max" => T::Max,
                "basic" => T::Basic,
                _ => return Err(OpError::param("tolerance", "none, symmetrical, deviation, limits, min, max or basic")),
            };
        }
        if let Some(u) = upper {
            entry.upper = u;
        }
        if let Some(l) = lower {
            entry.lower = l;
        }
        match a.get("precision") {
            None => {}
            Some(Value::String(p)) if p == "default" => entry.precision = None,
            Some(v) => entry.precision = Some(v.as_u64().filter(|n| *n <= 8).ok_or_else(|| OpError::param("precision", "0–8 or \"default\""))? as u8),
        }
        if entry.kind == T::None && entry.precision.is_none() {
            t.data.dimension_tolerances.remove(&cid.0);
        }
        changed = true;
    }
    let (sketch, tab, text) = (t.id, t.tab, studio::dimension_text(&t.data, cid.0, &units));
    if changed {
        commit(od, t)?;
    }
    if let Some(input) = a.opt_str("configure")? {
        let ps = doc::studio(od.doc(), tab)?;
        let id = ps
            .configuration
            .inputs
            .iter()
            .find(|i| i.id == input || i.name == input)
            .filter(|i| matches!(i.kind, noshape_model::configuration::ConfigInputKind::List { .. } | noshape_model::configuration::ConfigInputKind::Checkbox { .. }))
            .map(|i| i.id.clone())
            .ok_or_else(|| OpError::param("configure", "a List or Checkbox configuration input of this Part Studio"))?;
        let text = text.ok_or_else(|| OpError::param("dimension", "no value"))?;
        edit_studio(od, tab, studio::CONFIGURE_DIMENSION, |ps| {
            studio::configure_dimension(ps, sketch, cid.0, &id, &text);
            Ok(())
        })?;
        changed = true;
    }
    if a.bool_or("unconfigure", false)? {
        edit_studio(od, tab, studio::UNCONFIGURE_DIMENSION, |ps| {
            studio::unconfigure_dimension(ps, sketch, cid.0);
            Ok(())
        })?;
        changed = true;
    }
    if !changed {
        return Err(OpError::invalid("nothing to change: give driving, tolerance / upper / lower / precision, configure or unconfigure"));
    }
    let mut v = sketch_state(od, tab, sketch, None)?;
    v["configured_param"] = json!(studio::configured_dim_key(cid.0));
    Ok(v.into())
}

fn delete(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let mut t = target(od, tab, a)?;
    let mut ed = editor(&t);
    if let Some(list) = a.opt_array("entities")? {
        ed.selection = list.iter().enumerate().map(|(i, v)| parse_entity(v, &mut t, false, false).map_err(|e| e.with_param(format!("entities[{i}]")))).collect::<Result<Vec<_>, _>>()?;
    }
    if let Some(list) = a.opt_array("constraints")? {
        ed.selected_constraints = list
            .iter()
            .enumerate()
            .map(|(i, v)| v.as_str().and_then(parse_constraint_id).filter(|c| t.data.sketch.constraint(*c).is_some()).ok_or_else(|| OpError::param(&format!("constraints[{i}]"), "not a constraint of this sketch")))
            .collect::<Result<Vec<_>, _>>()?;
    }
    let gone = crate::studio::missing_reference(od.doc(), doc::studio(od.doc(), tab)?);
    if !crate::sketch_use::delete_selection(&mut ed, &mut t.data, gone) {
        return Err(OpError::invalid(ed.message.clone().unwrap_or_else(|| "nothing to delete".into())));
    }
    let (id, tab) = (t.id, t.tab);
    commit(od, t)?;
    Ok(sketch_state(od, tab, id, None)?.into())
}

fn set_construction(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let mut t = target(od, tab, a)?;
    let on = a.bool_or("construction", true)?;
    let ids = a.array("entities")?.iter().enumerate().map(|(i, v)| parse_entity(v, &mut t, false, false).map_err(|e| e.with_param(format!("entities[{i}]")))).collect::<Result<Vec<_>, _>>()?;
    for e in &ids {
        t.data.sketch.set_construction(*e, on).map_err(|e| OpError::invalid(e.to_string()))?;
    }
    t.data.sketch.solve();
    let (id, tab) = (t.id, t.tab);
    commit(od, t)?;
    Ok(sketch_state(od, tab, id, None)?.into())
}

fn get(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let t = target(od, tab, a)?;
    let mut v = sketch_state(od, tab, t.id, None)?;
    v["name"] = json!(t.name);
    // `at`: only the regions holding that point (a click inside a region).
    if let Some(at) = a.get("at") {
        let units = od.doc().settings.units;
        let r = od.regenerate(tab, None)?;
        let sr = r.context.sketch(t.id).ok_or_else(|| OpError::param("sketch", "the sketch did not solve"))?;
        let p = click_value(at, &units, &sr.frame).map_err(|e| e.with_param("at"))?;
        let holding: Vec<bool> = sr.regions.iter().map(|g| g.contains(p)).collect();
        if let Some(regions) = v["regions"].as_array_mut() {
            let mut i = 0;
            regions.retain(|_| {
                i += 1;
                holding.get(i - 1).copied().unwrap_or(false)
            });
        }
    }
    Ok(v.into())
}

fn paste(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    let (od, tab) = studio_target(ctx, a)?;
    let ps = doc::studio(od.doc(), tab)?;
    // One sketch, or several copied together (Copy on several selected sketches).
    let keys: Vec<(String, String)> = match (a.opt_str("sketch")?, a.opt_array("sketches")?) {
        (Some(k), None) => vec![("sketch".into(), k.to_string())],
        (None, Some(list)) if !list.is_empty() => list.iter().enumerate().map(|(i, v)| (format!("sketches[{i}]"), v.as_str().unwrap_or_default().to_string())).collect(),
        (Some(_), Some(_)) => return Err(OpError::param("sketches", "give `sketch` or `sketches`, not both")),
        _ => return Err(OpError::param("sketch", "required: the sketch to copy (or `sketches`)")),
    };
    let mut copied = Vec::new();
    for (field, key) in &keys {
        let id = doc::find_feature_of(ps, key, Some("sketch")).map_err(|e| e.with_param(field.as_str()))?;
        let f = ps.feature(id).ok_or_else(|| OpError::param(field, &format!("no feature `{key}`")))?;
        if f.type_id != "sketch" {
            return Err(OpError::param(field, &format!("`{}` is a {}, not a sketch", f.name, f.type_id)));
        }
        copied.push(f.clone());
    }
    let dest = match a.opt_str("to_tab")? {
        Some(t) => doc::find_tab(od.doc(), t).map_err(|e| e.with_param("to_tab"))?,
        None => tab,
    };
    let plane = named_plane(doc::studio(od.doc(), dest).map_err(|e| e.with_param("to_tab"))?, a.get("plane").expect("required").clone())?;
    let plane = refs::parse(&plane).map_err(|e| e.with_param("plane"))?;
    let new = edit_studio(od, dest, "Paste sketch", |ps| Ok(crate::studio::paste_sketches_onto(ps, &copied, plane)))?;
    let Some(new_id) = new.first().copied() else { return Err(OpError::new("internal", "nothing pasted")) };
    let mut v = sketch_state(od, dest, new_id, None)?;
    let names: Vec<String> = new.iter().filter_map(|id| doc::studio(od.doc(), dest).ok()?.feature(*id).map(|f| f.name.clone())).collect();
    v["name"] = json!(names.first());
    if keys.len() > 1 {
        v["names"] = json!(names);
    }
    Ok(v.into())
}

fn export_sketch(ctx: &mut Ctx, a: &Args) -> Result<OpOutput, OpError> {
    use crate::sketch_export as x;
    let (od, tab) = studio_target(ctx, a)?;
    let r = od.regenerate(tab, None)?;
    let svg = match a.opt_str("format")?.unwrap_or("dxf") {
        "dxf" => false,
        "svg" => true,
        _ => return Err(OpError::param("format", "dxf or svg")),
    };
    // DXF: the exact curves at the dialog's defaults (Release 14, millimeters); SVG: sheet geometry.
    let (data, curves) = match (a.opt_str("sketch")?, a.opt_str("face")?) {
        (Some(_), _) => {
            let ps = doc::studio(od.doc(), tab)?;
            let id = feature_arg(ps, a, "sketch")?;
            let sk = r.display.sketches.iter().find(|s| s.feature == id).ok_or_else(|| OpError::param("sketch", "the sketch isn't shown (suppressed or after the rollback bar)"))?;
            if svg {
                let g = x::sketch_sheet(&r.context, sk);
                (noshape_model::drawing::export::to_svg(&g).into_bytes(), g.lines.len())
            } else {
                let c = x::sketch_curves(&r.context, id);
                (x::dxf(&c)?, c.len())
            }
        }
        (None, Some(fid)) => {
            let face = refs::parse_str(fid).ok_or_else(|| OpError::param("face", "a face id"))?;
            let bad = || OpError::param("face", "not a planar face of this Part Studio");
            if svg {
                let g = x::face_sheet(&r.context, &face).ok_or_else(bad)?;
                (noshape_model::drawing::export::to_svg(&g).into_bytes(), g.lines.len())
            } else {
                let c = x::face_curves(&r.context, &face).ok_or_else(bad)?;
                (x::dxf(&c)?, c.len())
            }
        }
        (None, None) => return Err(OpError::param("sketch", "a sketch or a face")),
    };
    let path = std::path::Path::new(a.str("file")?);
    std::fs::write(path, &data).map_err(|e| OpError::new("io", format!("{}: {e}", path.display())).with_param("file"))?;
    Ok(json!({ "file": path.display().to_string(), "bytes": data.len(), "curves": curves }).into())
}
