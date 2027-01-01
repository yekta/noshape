//! The drawing view menu's and View properties dialog's edits of a view,
//! shared by the drawing editor and the agent API.

use noshape_model::drawing::views;
use noshape_model::drawing::*;

/// Tangent edges display (Onshape: Hidden / Solid / Phantom).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TangentMode {
    Hidden,
    Solid,
    Phantom,
}

impl TangentMode {
    pub fn of(v: &DrawingView) -> Self {
        match (v.show_tangent_edges, v.tangent_phantom) {
            (false, _) => TangentMode::Hidden,
            (true, false) => TangentMode::Solid,
            (true, true) => TangentMode::Phantom,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            TangentMode::Hidden => "Hidden",
            TangentMode::Solid => "Solid",
            TangentMode::Phantom => "Phantom",
        }
    }
    pub fn apply(self, v: &mut DrawingView) {
        v.show_tangent_edges = self != TangentMode::Hidden;
        v.tangent_phantom = self == TangentMode::Phantom;
    }
}

pub const ORIENTATIONS: [(ViewOrientation, &str); 7] = [
    (ViewOrientation::Top, "Top"),
    (ViewOrientation::Left, "Left"),
    (ViewOrientation::Right, "Right"),
    (ViewOrientation::Front, "Front"),
    (ViewOrientation::Back, "Back"),
    (ViewOrientation::Bottom, "Bottom"),
    (ViewOrientation::Isometric, "Isometric"),
];

pub fn orientation_name(o: ViewOrientation) -> &'static str {
    ORIENTATIONS.iter().find(|(x, _)| *x == o).map(|(_, n)| *n).unwrap_or("Front")
}

/// A base view back on a standard orientation (no named view; a sketch
/// view keeps facing its sketch).
pub fn set_standard_orientation(v: &mut DrawingView, o: ViewOrientation) {
    if let ViewKind::Base { orientation, .. } = &mut v.kind {
        *orientation = o;
    }
    v.named_section.clear();
    if v.named_view.take().is_some() || v.sketch.is_none() {
        v.custom_frame = None;
    }
}

/// A base view turned by a projected view's View orientation ▸ (`reoriented_base`): `o` names it, `frame` (when not
/// `o`'s own) is its view frame.
pub fn set_base_frame(v: &mut DrawingView, o: ViewOrientation, frame: Option<[[f64; 3]; 2]>) {
    set_standard_orientation(v, o);
    v.custom_frame = frame;
}

/// Default view name: the orientation of a base view or the standard
/// orientation a projected view shows ("Right"), else the view type.
pub fn default_view_name(drawing: &Drawing, sheet: &Sheet, v: &DrawingView) -> String {
    match &v.kind {
        ViewKind::Base { orientation, .. } => v.named_view.clone().unwrap_or_else(|| orientation_name(*orientation).to_string()),
        ViewKind::Projected { .. } => views::standard_orientation(drawing, sheet, v.id).map(|o| orientation_name(o).to_string()).unwrap_or_else(|| "Isometric".into()),
        ViewKind::Auxiliary { .. } => "Auxiliary view".into(),
        ViewKind::Section { label, .. } | ViewKind::AlignedSection { label, .. } => format!("Section {label}-{label}"),
        ViewKind::Detail { label, .. } => format!("Detail {label}"),
    }
}

/// View properties › Name as the dialog opens: a section or detail view is "Section" / "Detail" (live workflows-1123
/// 08 s16, 09 s11), the others their default name.
pub fn props_view_name(drawing: &Drawing, sheet: &Sheet, v: &DrawingView) -> String {
    match &v.kind {
        ViewKind::Section { .. } | ViewKind::AlignedSection { .. } => "Section".into(),
        ViewKind::Detail { .. } => "Detail".into(),
        _ => default_view_name(drawing, sheet, v),
    }
}

/// View properties › View label as the dialog opens: a Connected detail draws no label of its own (its line names it),
/// so the box is clear (live workflows-1123 09 s11: only "SCALE 2:1" drawn, View label unticked).
pub fn props_view_label(v: &DrawingView) -> bool {
    v.view_label_shown() && !(matches!(v.kind, ViewKind::Detail { .. }) && v.detail_style == 1)
}

/// Order ▸ Bring to front / Send to back (the view list is the layer stack).
pub fn order_view(s: &mut Sheet, id: ViewId, front: bool) {
    if let Some(i) = s.views.iter().position(|v| v.id == id) {
        let v = s.views.remove(i);
        if front {
            s.views.push(v);
        } else {
            s.views.insert(0, v);
        }
    }
}

/// Align views ▸ Vertically / Horizontally: the view's center lines up with
/// the clicked view's center `at` (vertically: the same x).
pub fn align_view(v: &mut DrawingView, at: [f64; 2], vertical: bool) {
    if vertical {
        v.position[0] = at[0];
    } else {
        v.position[1] = at[1];
    }
}

/// Rotate view ▸ Vertical to… / Horizontal to…: the rotation (from
/// `rotation`) that turns the view by the smallest angle so the straight
/// edge from `pa` to `pb` (sheet) is vertical / horizontal (lines have no
/// direction: mod 180°). Apply it with [`set_view_rotation`].
pub fn rotation_to_line(rotation: f64, pa: [f64; 2], pb: [f64; 2], vertical: bool) -> f64 {
    let angle = (pb[1] - pa[1]).atan2(pb[0] - pa[0]);
    let target = if vertical { std::f64::consts::FRAC_PI_2 } else { 0.0 };
    let pi = std::f64::consts::PI;
    let mut delta = (target - angle).rem_euclid(pi);
    if delta > pi / 2.0 {
        delta -= pi;
    }
    rotation + delta
}

/// Set view `id`'s rotation (radians). Its edge dimensions turn with it,
/// as live (behaviours "V44: Rotate view › Vertical to… with dimensions",
/// qa DWG-ROTATE-VIEW-DIMS-ZERO): a horizontal / vertical linear dimension
/// whose points lie along its measured axis keeps its value and side,
/// swapping orientation on a quarter turn (aligned for other angles);
/// others keep their sheet orientation and re-measure.
pub fn set_view_rotation(s: &mut Sheet, id: ViewId, rotation: f64) {
    let Some(v) = s.view_mut(id) else { return };
    let old = v.rotation;
    v.rotation = rotation;
    let delta = rotation - old;
    if delta.abs() < 1e-12 {
        return;
    }
    let half_pi = std::f64::consts::FRAC_PI_2;
    let quarters = (delta / half_pi).round();
    let square = (delta - quarters * half_pi).abs() < 1e-6;
    let turn = |x: [f64; 2], a: f64| [x[0] * a.cos() - x[1] * a.sin(), x[0] * a.sin() + x[1] * a.cos()];
    for a in &mut s.annotations {
        let AnnotationKind::LinearDimension { view, a: pa, b: pb, offset, orientation, .. } = &mut a.kind else { continue };
        if *view != id || *orientation == DimOrientation::Aligned {
            continue;
        }
        let (dir, nrm) = if *orientation == DimOrientation::Horizontal { ([1.0, 0.0], [0.0, 1.0]) } else { ([0.0, 1.0], [1.0, 0.0]) };
        // The measured segment on the sheet before the turn (view → sheet
        // turns by the old rotation; the scale doesn't matter here).
        let d = turn([pb[0] - pa[0], pb[1] - pa[1]], old);
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l < 1e-12 || (d[0] * dir[1] - d[1] * dir[0]).abs() > l * 1e-6 {
            continue;
        }
        let new_d = turn(d, delta);
        let side = turn(nrm, delta);
        let (o, n) = if !square {
            let u = [new_d[0] / l, new_d[1] / l];
            (DimOrientation::Aligned, [-u[1], u[0]])
        } else if quarters.rem_euclid(2.0) == 1.0 {
            if *orientation == DimOrientation::Horizontal { (DimOrientation::Vertical, [1.0, 0.0]) } else { (DimOrientation::Horizontal, [0.0, 1.0]) }
        } else {
            (*orientation, nrm)
        };
        *orientation = o;
        // The same side of the edge as before.
        if side[0] * n[0] + side[1] * n[1] < 0.0 {
            *offset = -*offset;
        }
    }
}

/// Adjust linestyle's Linestyle, Dashes, Thickness and color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeLook {
    pub pattern: LinePattern,
    pub dashes: f64,
    pub thickness: f64,
    pub color: Option<[u8; 3]>,
}

/// Adjust linestyle ✓: the picked model edges of view `v` get `look`
/// (None: Revert to drawing properties).
pub fn set_edge_styles(v: &mut DrawingView, edges: &[(noshape_model::BodyId, noshape_model::reference::TopoName)], look: Option<EdgeLook>) {
    for (body, name) in edges {
        v.edge_styles.retain(|s| !(s.body == *body && s.name == *name));
        if let Some(l) = look {
            v.edge_styles.push(EdgeStyle { body: body.clone(), name: name.clone(), pattern: l.pattern, dashes: l.dashes, thickness: l.thickness, color: l.color });
        }
    }
}

/// A row of the Sheets panel: a tab (or one of its parts) at a version (`SourceKey::version`; None: as it is now). The
/// same tab at another version, or pinned there (live hm0101-drw-pinreplace2), is another row, with its own Replace…,
/// Change configuration… and Pin reference.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    pub tab: noshape_model::document::TabId,
    pub part: Option<noshape_model::BodyId>,
    pub version: Option<String>,
    /// Pin reference.
    pub locked: bool,
}

impl Reference {
    /// What `view` shows, by its base view.
    pub fn of(s: &Sheet, view: ViewId) -> Option<Self> {
        let (key, part) = views::view_source(s, view)?;
        let locked = s.view(views::root_view(s, view)?)?.pinned.as_ref().is_some_and(|p| p.locked);
        Some(Self { tab: key.tab, part, version: key.version, locked })
    }

    /// Whether `v` is one of its base views.
    pub fn shown_by(&self, v: &DrawingView) -> bool {
        self.source_of(v) && v.pinned.as_ref().is_some_and(|p| p.locked) == self.locked && matches!(&v.kind, ViewKind::Base { part, .. } if *part == self.part)
    }

    /// Its base views (sheet, view) on every sheet.
    pub fn views(&self, d: &Drawing) -> Vec<(usize, ViewId)> {
        d.sheets.iter().enumerate().flat_map(|(i, s)| s.views.iter().filter(|v| self.shown_by(v)).map(move |v| (i, v.id))).collect()
    }

    /// Those that show it at `config`: a row of the Sheets panel, whose Change configuration… and Replace… leave the
    /// views at another value alone (live hm1230-drw-cfgasm6, hm1230-drw-replrow).
    pub fn views_at(&self, d: &Drawing, config: &noshape_model::configuration::ConfigValues, inputs: &noshape_model::configuration::Configuration) -> Vec<(usize, ViewId)> {
        let row = config_selection(inputs, config);
        let at = |v: &DrawingView| matches!(&v.kind, ViewKind::Base { config, .. } if config_selection(inputs, config) == row);
        self.views(d).into_iter().filter(|(sheet, v)| d.sheets[*sheet].view(*v).is_some_and(at)).collect()
    }

    /// Whether `v` is a base view of its tab and version, whatever the part and pinned or not.
    fn source_of(&self, v: &DrawingView) -> bool {
        matches!(&v.kind, ViewKind::Base { source, .. } if *source == self.tab) && v.pinned.as_ref().map(|p| &p.id) == self.version.as_ref()
    }
}

/// What Replace… puts in a reference's place: a tab (or one of its parts), of another document's version or this one's
/// (`pinned`), in `config`.
pub struct NewSource {
    pub tab: noshape_model::document::TabId,
    pub part: Option<noshape_model::BodyId>,
    pub pinned: Option<noshape_model::drawing::PinnedVersion>,
    pub config: noshape_model::configuration::ConfigValues,
}

impl NewSource {
    fn show_in(&self, v: &mut DrawingView, with_part: bool) {
        let ViewKind::Base { source, part, config, .. } = &mut v.kind else { return };
        // (Never the old view's: live hm1227-drw-replace-cfg.)
        *config = self.config.clone();
        *source = self.tab;
        if with_part {
            *part = self.part.clone();
        }
        v.pinned = self.pinned.clone();
    }
}

/// Reference › Replace… (sheets panel, view row): the base views `old` (sheet, view) show `new` instead (one drawing
/// edit "Replace"; help H:sheets).
pub fn replace_reference(d: &mut Drawing, old: &[(usize, ViewId)], new: &NewSource) {
    for (i, s) in d.sheets.iter_mut().enumerate() {
        replace_views(s, new, true, |v| old.contains(&(i, v.id)));
    }
}

/// The base views that show `old` show `new`, their BOM tables too, at its configuration.
fn replace_views(s: &mut Sheet, new: &NewSource, with_part: bool, old: impl Fn(&DrawingView) -> bool) {
    let mut bases = Vec::new();
    for v in s.views.iter_mut().filter(|v| old(v)) {
        new.show_in(v, with_part);
        bases.push(v.id);
    }
    for i in boms_of(s, &bases) {
        if let TableKind::Bom { config, .. } = &mut s.tables[i].kind {
            *config = Some(new.config.clone());
        }
    }
}

/// The BOM tables (their places in `s.tables`) of the views hanging from the base views `bases`.
fn boms_of(s: &Sheet, bases: &[ViewId]) -> Vec<usize> {
    let root = |v: ViewId| views::root_view(s, v);
    let of = |k: &TableKind| matches!(k, TableKind::Bom { view, source: None, .. } if root(*view).is_some_and(|r| bases.contains(&r)));
    s.tables.iter().enumerate().filter(|(_, t)| of(&t.kind)).map(|(i, _)| i).collect()
}

/// The base views `bases` show `config`; a BOM table keeps the one it was made at (an older drawing's follows its view
/// until then).
fn configure_views(s: &mut Sheet, bases: &[ViewId], config: &noshape_model::configuration::ConfigValues) {
    for i in boms_of(s, bases) {
        let now = views::table_source(s, &s.tables[i]).map(|k| k.config);
        if let TableKind::Bom { config, .. } = &mut s.tables[i].kind {
            *config = now;
        }
    }
    for v in s.views.iter_mut().filter(|v| bases.contains(&v.id)) {
        if let ViewKind::Base { config: c, .. } = &mut v.kind {
            *c = config.clone();
        }
    }
}

/// Change configuration…: the base views of `views` (sheet, view) show `config`, with what hangs from them; a view that
/// isn't there any more is skipped. Every input is stored, those not given at the reference's `defaults` (live dm batch
/// 2: unchecking Boss gives every view "Boss=false;Height=10+mm;Size=Small").
pub fn change_configuration(d: &mut Drawing, views: &[(usize, ViewId)], config: &noshape_model::configuration::ConfigValues, defaults: &noshape_model::configuration::ConfigValues) {
    let config = every_input(config, defaults);
    for (sheet, view) in views {
        let Some(s) = d.sheets.get_mut(*sheet) else { continue };
        let Some(root) = views::root_view(s, *view) else { continue };
        configure_views(s, &[root], &config);
    }
}

/// A configuration input's value as a reference's card shows it: a checkbox draws its box (live hm1228-drw-cfgasm5).
#[derive(Clone, Debug, PartialEq)]
pub enum ShownValue {
    Text(String),
    Tick(bool),
}

/// A configured source's selection, input by input ("Size", "Small").
pub fn config_selection(inputs: &noshape_model::configuration::Configuration, values: &noshape_model::configuration::ConfigValues) -> Vec<(String, ShownValue)> {
    use noshape_model::configuration::ConfigInputKind;
    let shown = |i: &noshape_model::configuration::ConfigInput| match (values.0.get(&i.id), &i.kind) {
        (v, ConfigInputKind::Checkbox { default }) => ShownValue::Tick(v.map_or(*default, |v| v == "true")),
        (Some(v), ConfigInputKind::List { options, .. }) => ShownValue::Text(options.iter().find(|o| &o.id == v).map_or_else(|| v.clone(), |o| o.name.clone())),
        (Some(v), _) => ShownValue::Text(v.clone()),
        (None, _) => ShownValue::Text(i.default_text()),
    };
    inputs.inputs.iter().map(|i| (i.name.clone(), shown(i))).collect()
}

fn every_input(config: &noshape_model::configuration::ConfigValues, defaults: &noshape_model::configuration::ConfigValues) -> noshape_model::configuration::ConfigValues {
    let mut config = config.clone();
    for (k, v) in &defaults.0 {
        config.0.entry(k.clone()).or_insert_with(|| v.clone());
    }
    config
}

/// BOM table › Replace: every base view of `old`'s tab and version on the
/// sheet shows `new` (one sheet edit "Replace").
pub fn replace_sheet_source(s: &mut Sheet, old: &Reference, new: &NewSource) {
    replace_views(s, new, false, |v| old.source_of(v));
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshape_model::configuration::ConfigValues;
    use noshape_model::document::TabId;

    fn size(v: &str) -> ConfigValues {
        ConfigValues([("size".to_string(), v.to_string())].into())
    }

    /// The source's one input, "small" by default.
    fn sizes() -> noshape_model::configuration::Configuration {
        use noshape_model::configuration::{ConfigInput, ConfigInputKind, Configuration};
        let kind = ConfigInputKind::Text { default: "small".into() };
        Configuration { inputs: vec![ConfigInput { id: "size".into(), name: "Size".into(), kind, visible_when: None, excluded: false }], ..Default::default() }
    }

    fn old() -> Reference {
        Reference { tab: TabId(1), part: None, version: None, locked: false }
    }

    /// Two base views of one assembly (1, with 2 projected from it, and 3), a BOM on 2 and one on 3.
    fn sheet() -> Sheet {
        let view = |id: u64, kind: ViewKind| DrawingView { id: ViewId(id), kind, ..Default::default() };
        let base = || ViewKind::Base { source: TabId(1), config: size("small"), orientation: ViewOrientation::Front, part: None };
        let bom = |id: u64, view: u64| {
            let kind = TableKind::Bom { view: ViewId(view), structured: false, top_level: false, bottom_to_top: false, overrides: Vec::new(), default_template: false, source: None, config: None };
            Table::new(id, kind, [0.0, 0.0])
        };
        Sheet { views: vec![view(1, base()), view(2, ViewKind::Projected { parent: ViewId(1), direction: None }), view(3, base())], tables: vec![bom(1, 2), bom(2, 3)], ..Default::default() }
    }

    fn shown(s: &Sheet) -> ([ConfigValues; 2], [ConfigValues; 2]) {
        let view = |id: u64| views::view_source(s, ViewId(id)).unwrap().0.config;
        let table = |i: usize| views::table_source(s, &s.tables[i]).unwrap().config;
        ([view(2), view(3)], [table(0), table(1)])
    }

    /// Live hm1228-drw-cfgasm4 (one family changes) and hm1228-drw-varviews (a BOM keeps its own), an older drawing's
    /// BOM, without one of its own, too.
    #[test]
    fn a_boms_configuration_stays_when_its_views_changes() {
        let mut s = sheet();
        configure_views(&mut s, &[ViewId(1)], &size("large"));
        assert_eq!(shown(&s), ([size("large"), size("small")], [size("small"), size("small")]));
        let mut d = Drawing { sheets: vec![sheet()], ..Default::default() };
        let views = old().views_at(&d, &size("small"), &sizes());
        assert_eq!(views, [(0, ViewId(1)), (0, ViewId(3))]);
        change_configuration(&mut d, &views, &size("large"), &ConfigValues::default());
        assert_eq!(shown(&d.sheets[0]), ([size("large"), size("large")], [size("small"), size("small")]));
    }

    /// Live hm1230-drw-cfgasm6: of a source shown at two values, the row that changes takes its own views (one without
    /// a value of its own shows the default), on every sheet; the others keep theirs.
    #[test]
    fn a_rows_views_change_and_the_other_rows_keep_theirs() {
        let mut two = sheet();
        configure_views(&mut two, &[ViewId(1)], &size("medium"));
        configure_views(&mut two, &[ViewId(3)], &ConfigValues::default());
        let mut d = Drawing { sheets: vec![two, sheet()], ..Default::default() };
        let small = old().views_at(&d, &size("small"), &sizes());
        assert_eq!(small, [(0, ViewId(3)), (1, ViewId(1)), (1, ViewId(3))]);
        assert_eq!(old().views_at(&d, &size("medium"), &sizes()), [(0, ViewId(1))]);
        change_configuration(&mut d, &small, &size("large"), &size("small"));
        assert_eq!([0, 1].map(|i| shown(&d.sheets[i]).0), [[size("medium"), size("large")], [size("large"), size("large")]]);
        // Replace… too (live hm1230-drw-replrow).
        let large = old().views_at(&d, &size("large"), &sizes());
        replace_reference(&mut d, &large, &NewSource { tab: TabId(2), part: None, pinned: None, config: size("small") });
        assert_eq!((old().views(&d), shown(&d.sheets[0]).0), (vec![(0, ViewId(1))], [size("medium"), size("small")]));
    }

    /// A replaced view's BOM goes with it; one on a view that showed the new source before keeps its configuration.
    #[test]
    fn a_replaced_views_bom_goes_with_it() {
        let mut s = sheet();
        if let ViewKind::Base { source, .. } = &mut s.views[2].kind {
            *source = TabId(2);
        }
        configure_views(&mut s, &[ViewId(3)], &size("large"));
        let mut d = Drawing { sheets: vec![s], ..Default::default() };
        let views = old().views(&d);
        replace_reference(&mut d, &views, &NewSource { tab: TabId(2), part: None, pinned: None, config: size("medium") });
        assert_eq!(shown(&d.sheets[0]), ([size("medium"), size("large")], [size("medium"), size("small")]));
    }
}
