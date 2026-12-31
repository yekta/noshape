//! Flattened 2D geometry of a drawing sheet (in millimeters, origin at the
//! sheet's lower-left corner, Y up). Produced from views (via the kernel's
//! hidden-line projection), annotations, border and title block; consumed by
//! the drawing editor renderer and the SVG/DXF/PDF exporters.

use super::font;
use super::format::DimText;
use super::{Annotation, AnnotationKind, ArcCondition, DatumTargetArea, DimOrientation, Drawing, Projection, Sheet, TitleBlockStyle, ViewId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum LineStyle {
    Visible,
    Hidden,
    Tangent,
    /// Tangent edges as phantom lines (long dash, two short dashes).
    Phantom,
    Centerline,
    Thin,
    Border,
    Section,
}

impl LineStyle {
    /// Pen width in millimeters. Model edges as Onshape's Drawing
    /// properties › Views defaults (live dom/drawing-wt-widgets: Visible
    /// edges 0.40 mm, Hidden / Tangent edges 0.15 mm; its DXF lineweights,
    /// `cad_layers`); the others ISO 128.
    pub fn width_mm(self) -> f64 {
        match self {
            LineStyle::Visible => 0.4,
            LineStyle::Border => 0.7,
            LineStyle::Section => 0.7,
            LineStyle::Hidden | LineStyle::Tangent | LineStyle::Phantom => 0.15,
            LineStyle::Centerline | LineStyle::Thin => 0.25,
        }
    }
    /// Dash pattern in millimeters (empty = solid).
    pub fn dashes(self) -> &'static [f64] {
        match self {
            LineStyle::Hidden => &[3.0, 1.5],
            LineStyle::Centerline => &[8.0, 1.5, 1.5, 1.5],
            LineStyle::Phantom => &[8.0, 1.5, 1.5, 1.5, 1.5, 1.5],
            LineStyle::Section => &[10.0, 2.0, 2.0, 2.0],
            _ => &[],
        }
    }
    pub fn layer(self) -> &'static str {
        match self {
            LineStyle::Visible => "VISIBLE",
            LineStyle::Hidden => "HIDDEN",
            LineStyle::Tangent => "TANGENT",
            LineStyle::Phantom => "PHANTOM",
            LineStyle::Centerline => "CENTER",
            LineStyle::Thin => "ANNOTATION",
            LineStyle::Border => "BORDER_FRAME",
            LineStyle::Section => "SECTION",
        }
    }
}

/// The title block projection symbol's circles and cone (mm): live's PDF pen of 7 plot units of 1/600 in.
pub const PROJECTION_SYMBOL_PEN_MM: f64 = 7.0 * 25.4 / 600.0;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Polyline2 {
    pub points: Vec<[f64; 2]>,
    pub style: LineStyle,
    pub closed: bool,
    /// Selection id in the drawing editor (0 = none).
    pub pick: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Anchor {
    BottomLeft,
    BottomCenter,
    Center,
    TopLeft,
    TopCenter,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Text2 {
    pub pos: [f64; 2],
    pub height: f64,
    pub text: String,
    /// Radians, counter-clockwise.
    pub angle: f64,
    pub anchor: Anchor,
    pub pick: u32,
}

/// Filled triangle (arrowheads).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fill2 {
    pub points: Vec<[f64; 2]>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SheetGeometry {
    /// Dimension lines whose ends lie under closed arrowheads (line, start, end inset; mm): on paper they run from
    /// arrow base to arrow base (live drw-inspection-item.dxf / .pdf: the 1.575's line starts 0.18 in in from each
    /// tip); on screen to the tips, where a datum on the line keeps its place.
    #[serde(default)]
    pub arrow_insets: Vec<(usize, f64, f64)>,
    /// Each annotation's fills (annotation id, fill range): a dangling
    /// one's arrowheads and triangles turn red with it.
    pub annotation_fills: Vec<(u64, std::ops::Range<usize>)>,
    /// Filled arrowheads and cutting line shafts (fill indices): live's PDF
    /// outlines each with a 1 plot unit stroke.
    #[serde(default)]
    pub outlined_fills: Vec<usize>,
    /// The whole sheet's shift along x in a DXF / DWG export (mm; `SheetSize::cad_x_shift`).
    #[serde(default)]
    pub cad_dx: f64,
    pub width: f64,
    pub height: f64,
    pub lines: Vec<Polyline2>,
    pub texts: Vec<Text2>,
    pub fills: Vec<Fill2>,
    /// Editing grips of annotations (Onshape shows them on a hovered or
    /// selected dimension).
    pub grips: Vec<Grip>,
    /// Indices into `texts` of overridden dimension values (exports can
    /// underline them).
    pub overridden: Vec<usize>,
    /// Colored ranges (everything else is black ink); the last span that
    /// covers an element wins.
    pub colors: Vec<ColorSpan>,
    /// Dimension / annotation style (Drawing properties › Dimensions and
    /// Annotations), set by [`SheetGeometry::add_annotations`].
    pub style: SheetStyle,
    /// The annotation being drawn is a dimension (its arrowheads use the
    /// dimension style).
    in_dim: bool,
    /// The annotation being drawn has its arrows flipped (outside).
    flip_arrows: bool,
    /// The linear dimension being drawn: its value moved along the line.
    text_along: Option<f64>,
    /// The linear dimension being drawn: its extension line jogs, and where
    /// other dimensions' lines cross its lines (Break dimension).
    jogs: [Option<super::ExtJog>; 2],
    cuts: Vec<[f64; 2]>,
    /// The linear dimension being drawn: the straight edge (sheet coordinates) its second point lies on.
    ext_edge: Option<[[f64; 2]; 2]>,
    /// Inserted images (drawn under the geometry; exports embed them).
    pub images: Vec<GeomImage>,
    /// Texts in a font other than the default (last span wins).
    pub fonts: Vec<FontSpan>,
    /// Struck-through note texts and the lines drawn through them: DWG /
    /// DXF 2013+ keep the strike as MTEXT formatting, older versions drop it
    /// (help exporting_a_drawing: "Strikethrough text needs Version 2013").
    pub struck_texts: Vec<std::ops::Range<usize>>,
    pub strike_lines: Vec<usize>,
    /// Lines of model edges whose curve is free-form (no line, circle or
    /// ellipse): CAD files write them as splines, whatever shape they make.
    pub freeform_lines: Vec<usize>,
    /// Export option "Export splines as polylines": CAD files write a free-form model edge as a 3D POLYLINE.
    #[serde(default)]
    pub splines_as_polylines: bool,
    /// Lines of model edges on a circle or ellipse, with that conic on the sheet (centre and two conjugate
    /// semi-diameters: `c + a cos t + b sin t`), sorted by line: CAD files write them as CIRCLE / ARC / ELLIPSE.
    #[serde(default)]
    pub conic_lines: Vec<(usize, [[f64; 2]; 3])>,
    /// Lines a CAD file writes as they are, a POLYLINE (a crop's profile through material, live drw-crop-spline.dxf),
    /// sorted.
    #[serde(default)]
    pub polyline_lines: Vec<usize>,
    /// Lines of a mesh part's silhouettes and folds (sorted): a CAD file writes them as an LWPOLYLINE, or a LINE when
    /// straight (live's drawings of mesh parts).
    #[serde(default)]
    pub mesh_lines: Vec<usize>,
    /// Lines of model edges another part shares in 3D (sorted), which CAD files write for each part though they lie on
    /// one another (c2-duct-multipart).
    #[serde(default)]
    pub shared_lines: Vec<usize>,
    /// Lines of exploded text (sorted), each a glyph's closed outline: CAD files write them as they are, an LWPOLYLINE
    /// (live-opt-drw-polyall).
    #[serde(default)]
    pub glyph_lines: Vec<usize>,
    /// Export layers of exploded texts: CAD files list them though the text left nothing (live keeps ANNOTATION_TEXT
    /// for an empty view label exploded, c2-duct-multipart live-opt-drw-polyall).
    #[serde(skip)]
    pub exploded_layers: Vec<super::cad_layers::CadLayer>,
    /// Template format lines (sorted): the screen runs them on half their
    /// pen width past their ends so corners stay closed; exports keep
    /// live's exact ends.
    pub square_caps: Vec<usize>,
    /// Colored areas drawn under all the ink (pending revision rows).
    pub backdrops: Vec<(Vec<[f64; 2]>, [u8; 3])>,
    /// Translucent areas drawn over all the ink (a release watermark):
    /// outline, colour, opacity. The colour mode leaves them as they are.
    pub overlays: Vec<(Vec<[f64; 2]>, [u8; 3], f32)>,
    /// Grey areas behind property fields, on screen only (Drawing
    /// properties › Notes › Hide property background turns them off).
    pub field_backdrops: Vec<Vec<[f64; 2]>>,
    /// Elements on a format layer (border frame, zones, title block; last
    /// span wins).
    pub layers: Vec<LayerSpan>,
    /// Lines drawn with their own pen (Adjust linestyle).
    pub pens: Vec<PenSpan>,
    /// What the elements are, for the DXF / DWG layers (`cad_layers`; last
    /// span wins, untagged ones by style).
    #[serde(skip)]
    pub cad: Vec<super::cad_layers::CadSpan>,
    /// Text styles of the DXF / DWG export by kind of text (`cad_layers`).
    #[serde(skip)]
    pub cad_text_styles: Vec<super::cad_layers::CadTextStyleSpan>,
    /// Texts the DXF / DWG export writes as one MTEXT (`cad_layers`).
    #[serde(skip)]
    pub cad_mtext: Vec<super::cad_layers::CadMtext>,
    /// Hatched sections, written as HATCH entities by the DXF / DWG export.
    #[serde(skip)]
    pub hatches: Vec<super::cad_layers::HatchRegion>,
    /// Element groups the DXF / DWG export writes as one object
    /// (dimensions), and their elements (`cad_objects`).
    #[serde(skip)]
    pub cad_objects: Vec<super::cad_objects::CadObject>,
    #[serde(skip)]
    pub cad_members: Vec<super::cad_objects::CadMember>,
    /// Each value of an ordinate group as drawn, for export (live: one ordinate DIMENSION per value).
    #[serde(skip)]
    pub ordinate_values: Vec<super::cad_objects::OrdinateValue>,
    /// The projected edges of each view (its range of `lines`): a shaded
    /// view shows its picture instead, except while hovered or selected.
    pub view_edges: Vec<(super::ViewId, std::ops::Range<usize>)>,
    /// Callout leaders as drawn (annotation id, index in
    /// `CalloutStyle::all_leaders`, path), for picking their lines and nodes.
    pub leader_paths: Vec<(u64, usize, LeaderPath)>,
    /// Title block cells holding a field (key, cell rectangle [x0, y0, x1,
    /// y1], its value's `texts`): each is a note edited in place (live qa4
    /// round 5 s11 (4)).
    pub title_cells: Vec<(String, [f64; 4], std::ops::Range<usize>)>,
    /// Where a field picks when that isn't its whole cell (key, rectangle): TITLE's lines, each its text and the line
    /// above.
    #[serde(default)]
    pub title_hits: Vec<(String, [f64; 4])>,
}

/// Chamfer dimension settings (Drawing properties › Dimensions › Chamfer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChamferStyle {
    pub dim45: bool,
    pub content45: super::ChamferContent,
    pub dim: bool,
    pub content: super::ChamferContent,
    pub length_precision: Option<u8>,
    pub angle_precision: Option<u8>,
}

/// Lines, texts and fills on a sheet layer.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LayerSpan {
    pub lines: std::ops::Range<usize>,
    pub texts: std::ops::Range<usize>,
    pub fills: std::ops::Range<usize>,
    pub layer: super::SheetLayer,
}

/// Annotation types with their own style (Drawing properties ›
/// Annotations › Notes, Callouts, Datums, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AnnType {
    Notes,
    Callouts,
    Datums,
    GeometricTolerances,
    SurfaceFinish,
    HoleCallouts,
    FlagNotes,
    WeldSymbols,
    BendNotes,
    /// Edge condition symbols (live drw-properties-annotations, between Surface finish and Weld symbols).
    EdgeCondition,
}

impl AnnType {
    /// In the Annotations tab's order.
    pub const ALL: [AnnType; 10] = [
        AnnType::Notes,
        AnnType::FlagNotes,
        AnnType::Callouts,
        AnnType::Datums,
        AnnType::GeometricTolerances,
        AnnType::SurfaceFinish,
        AnnType::EdgeCondition,
        AnnType::WeldSymbols,
        AnnType::BendNotes,
        AnnType::HoleCallouts,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AnnType::Notes => "Notes",
            AnnType::Callouts => "Callouts",
            AnnType::Datums => "Datums",
            AnnType::GeometricTolerances => "Geometric tolerances",
            AnnType::SurfaceFinish => "Surface finish symbols",
            AnnType::HoleCallouts => "Hole/thread callouts",
            AnnType::FlagNotes => "Flag notes",
            AnnType::WeldSymbols => "Weld symbols",
            AnnType::BendNotes => "Bend notes",
            AnnType::EdgeCondition => "Edge condition symbols",
        }
    }

    pub fn of(kind: &super::AnnotationKind) -> Option<Self> {
        use super::AnnotationKind as K;
        Some(match kind {
            K::Note { .. } => AnnType::Notes,
            K::Balloon { .. } => AnnType::Callouts,
            K::Datum { .. } | K::DatumTarget { .. } => AnnType::Datums,
            K::Gdt { .. } => AnnType::GeometricTolerances,
            K::SurfaceFinish { .. } => AnnType::SurfaceFinish,
            K::HoleCallout { .. } => AnnType::HoleCallouts,
            K::Weld { .. } => AnnType::WeldSymbols,
            K::EdgeCondition { .. } => AnnType::EdgeCondition,
            _ => return None,
        })
    }
}

/// One annotation type's font, text height and color (None: the "All
/// annotations" value).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AnnTypeStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<TextFont>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
}

/// A text font (Drawing properties › Font): family, bold, italic.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TextFont {
    #[serde(deserialize_with = "migrated_family")]
    pub family: String,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
}

/// The drawing Font lists' families (live drawing/161, dom/drawing-
/// properties-annotations: these 22 in this order).
pub const FONT_FAMILIES: [&str; 22] = [
    "APMONO",
    "ARComp",
    "ARIsoP1",
    "ARItal",
    "ARMono",
    "ARSimp",
    "ARTxt",
    "Arimo",
    "DejaVu Sans",
    "DejaVu Sans Mono",
    "DejaVu Serif",
    "Noto Sans",
    "Noto Sans Chinese Simplified",
    "Noto Sans Chinese Simplified Light",
    "Noto Sans Chinese Traditional",
    "Noto Sans Chinese Traditional Light",
    "Noto Sans Japanese",
    "Noto Sans Korean",
    "Noto Sans UI",
    "Noto Serif",
    "Open Sans",
    "Tinos",
];

/// Onshape's default drawing font.
pub const DRAWING_DEFAULT_FONT: &str = "Noto Sans";

/// Families of earlier documents not on live's list, as their nearest one
/// on it (lead decision S28): Liberation Sans → Arimo, Liberation Serif →
/// Tinos (the same metrics), Liberation Mono → DejaVu Sans Mono; any other
/// unknown name is ARSimp, as live (asb 10-24: unknown fonts render in
/// ARSimp.shx and re-open as "ARSimp").
pub fn migrate_font_family(family: &str) -> &str {
    match family {
        "Liberation Sans" => "Arimo",
        "Liberation Serif" => "Tinos",
        "Liberation Mono" => "DejaVu Sans Mono",
        f if FONT_FAMILIES.contains(&f) => f,
        _ => "ARSimp",
    }
}

/// The SHX shape fonts of the list (live: no Bold / Italic for them).
pub fn is_shx(family: &str) -> bool {
    matches!(family, "APMONO" | "ARComp" | "ARIsoP1" | "ARItal" | "ARMono" | "ARSimp" | "ARTxt")
}

fn migrated_family<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let f = <String as serde::Deserialize>::deserialize(d)?;
    Ok(migrate_font_family(&f).to_string())
}

/// Texts drawn in a font.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FontSpan {
    pub texts: std::ops::Range<usize>,
    pub font: TextFont,
}

/// An image on the sheet: lower-left corner and size (mm), the encoded
/// file, and (filled in by the app for PDF export) its decoded RGB pixels.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeomImage {
    pub pos: [f64; 2],
    pub size: [f64; 2],
    pub data_base64: std::sync::Arc<str>,
    pub rgb: Option<(u32, u32, std::sync::Arc<Vec<u8>>)>,
}

impl GeomImage {
    /// MIME type from the file's magic bytes.
    pub fn mime(&self) -> &'static str {
        let b = crate::sketch_feature::base64_decode(&self.data_base64.chars().take(16).collect::<String>()).unwrap_or_default();
        if b.starts_with(&[0xFF, 0xD8]) {
            "image/jpeg"
        } else if b.starts_with(b"GIF") {
            "image/gif"
        } else {
            "image/png"
        }
    }
}

/// Arrowhead types (Drawing properties › Dimensions / Annotations).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ArrowType {
    None,
    #[default]
    Filled,
    Unfilled,
    Open,
    Oblique,
    FilledDot,
}

impl ArrowType {
    pub const ALL: [ArrowType; 6] = [ArrowType::None, ArrowType::Filled, ArrowType::Unfilled, ArrowType::Open, ArrowType::Oblique, ArrowType::FilledDot];
    pub fn name(self) -> &'static str {
        match self {
            ArrowType::None => "None",
            ArrowType::Filled => "Filled",
            ArrowType::Unfilled => "Unfilled",
            ArrowType::Open => "Open",
            ArrowType::Oblique => "Oblique",
            ArrowType::FilledDot => "Filled dot",
        }
    }
}

/// Text height (mm), arrowhead length (mm) and type, and color of
/// dimensions and of other annotations.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SheetStyle {
    pub dim_text: f64,
    pub dim_arrow: f64,
    pub dim_arrow_type: ArrowType,
    pub dim_color: Option<[u8; 3]>,
    /// Drawing properties › Construction geometry › Sketch driven dimensions
    /// color: dimensions that drive the drawing's sketch.
    pub sketch_dim_color: Option<[u8; 3]>,
    pub ann_text: f64,
    pub ann_arrow: f64,
    pub ann_arrow_type: ArrowType,
    pub ann_color: Option<[u8; 3]>,
    /// Fonts (None: the default sans).
    pub dim_font: Option<TextFont>,
    pub ann_font: Option<TextFont>,
    /// Gaps and extensions (mm): text to dimension line, geometry to
    /// extension line, extension past the dimension line; horizontal text.
    pub text_gap: f64,
    pub geometry_gap: f64,
    pub extension: f64,
    /// A dimension's first / second extension line hidden (its own style).
    pub hide_ext: [bool; 2],
    pub text_horizontal: bool,
    /// Per annotation type overrides, and the datum triangle size (mm).
    pub ann_types: Vec<(AnnType, AnnTypeStyle)>,
    pub datum_size: f64,
    /// Dimensions: Text justification of the lines above / below the value
    /// and the dual line (Drawing properties › Dimensions).
    pub dim_justify: super::TextJustify,
    /// Callouts: text justification, stack direction and gap (mm).
    pub callout_justify: super::TextJustify,
    pub callout_stack: super::StackDirection,
    pub callout_stack_gap: f64,
    /// Datum target areas' hatch (standard, pattern).
    pub target_hatch: (usize, usize),
    /// Dimensions › Underline overridden dimensions (drawn on screen).
    pub underline_overridden: bool,
    /// Gaps and extensions › Lock the angle of all jogged dimensions to 45°.
    pub lock_jog_45: bool,
    /// Ordinate dimensions › Dimension style ISO: a small open circle at the
    /// end of each ordinate leader (live drawing/382).
    pub ordinate_iso: bool,
    /// An ISO (not ANSI) drawing: the DXF / DWG dimension styles are live's
    /// Onshape-ISO-25 family; ANSI linear values sit inline on a broken
    /// dimension line (live asbdt-1). Default: ISO, as the default A3 sheet.
    pub iso: bool,
    /// Construction geometry › Virtual sharps: Edge extension (else a
    /// centermark cross), pen (mm) and colour.
    pub virtual_sharp_extension: bool,
    pub virtual_sharp_pen: f64,
    pub virtual_sharp_color: Option<[u8; 3]>,
    /// Tables › Revision tables › Revision callouts.
    pub revision_callout: RevisionCalloutStyle,
}

/// Revision callouts' border, fit (characters; 0: Tight Fit), font and text
/// (Drawing properties › Tables › Revision tables).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RevisionCalloutStyle {
    pub shape: super::CalloutBorder,
    pub chars: u8,
    pub font: Option<TextFont>,
    pub text: super::RowText,
}

impl Default for RevisionCalloutStyle {
    fn default() -> Self {
        Self { shape: super::CalloutBorder::Triangle, chars: 1, font: None, text: super::RowText::default() }
    }
}

/// A datum target point's cross (mm; live: 14 plot units of 0.12 pt).
const TARGET_CROSS_PEN_MM: f64 = 14.0 * 0.12 / 72.0 * 25.4;

/// The pen of lines that go with an annotation's text, a callout's border and a note's leader (mm; live: 0.72 pt
/// in drw-callout-shape-hexagon's and drw-note-add-leader's PDFs).
const TEXT_LINE_PEN_MM: f64 = 0.254;

/// A callout border's half extents (mm) around a `w` wide label `h` high.
fn callout_extent(border: super::CalloutBorder, w: f64, h: f64) -> (f64, f64) {
    use super::CalloutBorder as B;
    match border {
        B::Circle | B::DoubleCircle | B::SquareCircle | B::Octagon => {
            let r = (w / 2.0 + h * 0.8).max(h * 1.2);
            (r, r)
        }
        B::SplitCircle => {
            let r = (w / 2.0 + h * 0.9).max(h * 1.6);
            (r, r)
        }
        B::Rectangle | B::Underline | B::None => (w / 2.0 + h * 0.5, h * 0.8),
        // Live2 feel/callout-geom.json (4 characters): a 5 h × 2 h box, its point h further right.
        B::Flag => (w / 2.0 + h * 1.3, h),
        // Live2 feel/callout-geom.json (2 characters): a regular hexagon, circumradius 1.5 h, its flats top and bottom.
        B::Hexagon => {
            let r = w / 2.0 + h * 0.9;
            (r, r * 3f64.sqrt() / 2.0)
        }
        B::Diamond => (w / 2.0 + h * 1.2, h * 1.3),
        B::Triangle => {
            let r = (w / 2.0 + h * 0.6) * 1.6;
            (r, r)
        }
    }
}

/// A callout border's outlines (polyline, closed) centred on `ck`.
/// Split a polyline into dashes following `pattern` (on, off, on, off...),
/// starting `phase` mm into it.
pub fn dash(points: &[[f64; 2]], closed: bool, pattern: &[f64], phase: f64) -> Vec<Vec<[f64; 2]>> {
    let mut pts: Vec<[f64; 2]> = points.to_vec();
    if closed && pts.len() > 2 {
        pts.push(pts[0]);
    }
    if pattern.is_empty() {
        return vec![pts];
    }
    let total: f64 = pattern.iter().sum();
    if total <= 0.0 {
        return vec![pts];
    }
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    let mut cur: Vec<[f64; 2]> = Vec::new();
    let mut k = 0usize;
    let mut left = pattern[0];
    let mut on = true;
    let mut skip = phase.rem_euclid(total);
    while skip > 1e-12 {
        let step = left.min(skip);
        skip -= step;
        left -= step;
        if left <= 1e-12 {
            k = (k + 1) % pattern.len();
            left = pattern[k];
            on = k.is_multiple_of(2);
        }
    }
    for w in pts.windows(2) {
        let (mut a, b) = (w[0], w[1]);
        let mut seg = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        if seg <= 1e-12 {
            continue;
        }
        let dir = [(b[0] - a[0]) / seg, (b[1] - a[1]) / seg];
        while seg > 1e-12 {
            let step = left.min(seg);
            let p = [a[0] + dir[0] * step, a[1] + dir[1] * step];
            if on {
                if cur.is_empty() {
                    cur.push(a);
                }
                cur.push(p);
            }
            a = p;
            seg -= step;
            left -= step;
            if left <= 1e-12 {
                if on && cur.len() >= 2 {
                    out.push(std::mem::take(&mut cur));
                }
                cur.clear();
                k = (k + 1) % pattern.len();
                left = pattern[k];
                on = k.is_multiple_of(2);
            }
        }
    }
    if cur.len() >= 2 {
        out.push(cur);
    }
    out
}

fn callout_outlines(border: super::CalloutBorder, ck: [f64; 2], rx: f64, ry: f64) -> Vec<(Vec<[f64; 2]>, bool)> {
    use super::CalloutBorder as B;
    let ring = |r: f64, n: usize, a0: f64| -> Vec<[f64; 2]> { (0..n).map(|i| a0 + i as f64 / n as f64 * std::f64::consts::TAU).map(|t| [ck[0] + r * t.cos(), ck[1] + r * t.sin()]).collect() };
    match border {
        B::None => vec![],
        B::Circle | B::SplitCircle => vec![(ring(rx, 40, 0.0), true)],
        B::DoubleCircle => vec![(ring(rx, 40, 0.0), true), (ring(rx * 0.82, 40, 0.0), true)],
        B::SquareCircle => {
            let q = rx * 1.08;
            vec![(ring(rx, 40, 0.0), true), (vec![[ck[0] - q, ck[1] - q], [ck[0] + q, ck[1] - q], [ck[0] + q, ck[1] + q], [ck[0] - q, ck[1] + q]], true)]
        }
        B::Octagon => vec![(ring(rx / (std::f64::consts::PI / 8.0).cos(), 8, std::f64::consts::PI / 8.0), true)],
        B::Rectangle => vec![(vec![[ck[0] - rx, ck[1] - ry], [ck[0] + rx, ck[1] - ry], [ck[0] + rx, ck[1] + ry], [ck[0] - rx, ck[1] + ry]], true)],
        B::Underline => vec![(vec![[ck[0] - rx, ck[1] - ry], [ck[0] + rx, ck[1] - ry]], false)],
        B::Flag => vec![(vec![[ck[0] - rx, ck[1] - ry], [ck[0] + rx, ck[1] - ry], [ck[0] + rx + ry, ck[1]], [ck[0] + rx, ck[1] + ry], [ck[0] - rx, ck[1] + ry]], true)],
        B::Hexagon => {
            let e = rx / 2.0;
            vec![(vec![[ck[0] - rx, ck[1]], [ck[0] - rx + e, ck[1] - ry], [ck[0] + rx - e, ck[1] - ry], [ck[0] + rx, ck[1]], [ck[0] + rx - e, ck[1] + ry], [ck[0] - rx + e, ck[1] + ry]], true)]
        }
        B::Diamond => vec![(vec![[ck[0] - rx, ck[1]], [ck[0], ck[1] - ry], [ck[0] + rx, ck[1]], [ck[0], ck[1] + ry]], true)],
        B::Triangle => vec![(ring(rx, 3, std::f64::consts::FRAC_PI_2).into_iter().map(|q| [q[0], q[1] - ry * 0.25]).collect(), true)],
    }
}

impl SheetStyle {
    /// An annotation type's own style (defaults when not set).
    pub fn type_style(&self, kind: &super::AnnotationKind) -> AnnTypeStyle {
        AnnType::of(kind).and_then(|t| self.ann_types.iter().find(|(k, _)| *k == t)).map(|(_, s)| s.clone()).unwrap_or_default()
    }
}

impl Default for SheetStyle {
    fn default() -> Self {
        Self { dim_text: 3.5, dim_arrow: 3.0, dim_arrow_type: ArrowType::Filled, dim_color: None, sketch_dim_color: None, ann_text: 3.5, ann_arrow: 3.0, ann_arrow_type: ArrowType::Filled, ann_color: None, dim_font: None, ann_font: None, text_gap: 1.2, geometry_gap: 1.0, extension: 2.0, hide_ext: [false; 2], text_horizontal: false, ann_types: Vec::new(), datum_size: 3.0, dim_justify: super::TextJustify::Center, callout_justify: super::TextJustify::Center, callout_stack: super::StackDirection::Auto, callout_stack_gap: 1.27, target_hatch: (0, 0), underline_overridden: true, lock_jog_45: false, ordinate_iso: false, iso: true, virtual_sharp_extension: false, virtual_sharp_pen: 0.4, virtual_sharp_color: None, revision_callout: RevisionCalloutStyle::default() }
    }
}

/// Lines drawn with their own width (mm) and dash pattern (last span wins).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PenSpan {
    pub lines: std::ops::Range<usize>,
    pub width_mm: f64,
    pub dashes: Vec<f64>,
    /// The dash pattern centred on each line (Adjust linestyle, live: equal
    /// end dashes) instead of starting at its first point.
    pub centered: bool,
}

/// Where a dash pattern starts (its offset, mm) so that it lies centred on a
/// line `len` long, as live draws Adjust linestyle edges ("dx linestyle
/// dash lengths": a 40 mm Dashed edge is 4.125, gap, 3 × (6.35, gap),
/// 4.125): whole periods after the first dash, and the first dash's
/// remainder split between both ends.
pub fn centered_phase(len: f64, pattern: &[f64]) -> f64 {
    let period: f64 = pattern.iter().sum();
    let Some(&first) = pattern.first() else { return 0.0 };
    if period.is_nan() || len.is_nan() || period <= 0.0 || len <= 0.0 {
        return 0.0;
    }
    let tail = period - first;
    if len < tail {
        return 0.0;
    }
    let k = ((len - tail) / period).floor();
    let end = (len - tail - k * period) / 2.0;
    first - end
}

/// Lines, texts and fills drawn in a color (index ranges into the
/// geometry's vectors).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ColorSpan {
    pub lines: std::ops::Range<usize>,
    pub texts: std::ops::Range<usize>,
    pub fills: std::ops::Range<usize>,
    pub rgb: [u8; 3],
}

/// Where the geometry ends (lines, texts, fills), for [`SheetGeometry::color_since`].
pub type GeomMark = (usize, usize, usize);

/// A grip of an annotation (sheet mm).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Grip {
    pub pick: u32,
    pub pos: [f64; 2],
    pub kind: GripKind,
}

/// Where each annotation's geometry starts: (annotation, texts, lines, fills).
type Starts<'a> = [(&'a Annotation, usize, usize, usize)];
/// A point on a line with the segment ends and whether the line is closed.
type OnLine = ([f64; 2], [f64; 2], [f64; 2], bool);

impl SheetGeometry {
    /// The point a datum attached by `o` sits on, with the segment it lies
    /// on and whether that polyline is closed (a frame): from the geometry
    /// of the annotation laid out so far (`starts`, see `annotations`).
    fn attached_point(&self, starts: &Starts, o: &super::DatumOn) -> Option<OnLine> {
        let k = starts.iter().position(|s| s.0.id == o.ann)?;
        let l1 = starts.get(k + 1).map(|s| s.2).unwrap_or(self.lines.len());
        let pick = (o.ann & 0xFFFF_FFFF) as u32;
        let line = self.lines[starts[k].2..l1].iter().filter(|l| l.pick == pick).nth(o.line as usize)?;
        let n = line.points.len();
        let i = o.seg as usize;
        let (w0, w1) = (*line.points.get(i)?, if i + 1 < n { line.points[i + 1] } else if line.closed && n > 2 { line.points[0] } else { return None });
        Some(([w0[0] + (w1[0] - w0[0]) * o.t, w0[1] + (w1[1] - w0[1]) * o.t], w0, w1, line.closed))
    }

    /// A leader's dot on a face (as a callout's).
    fn leader_dot(&mut self, p: [f64; 2]) {
        self.fills.push(Fill2 {
            points: (0..8)
                .map(|i| {
                    let t = i as f64 / 8.0 * std::f64::consts::TAU;
                    [p[0] + 0.6 * t.cos(), p[1] + 0.6 * t.sin()]
                })
                .collect(),
        });
    }

    /// A datum on a dimension hides the arrowheads it covers (help H:datum):
    /// the dimension's filled triangles with a corner within `r` of `at` are
    /// emptied (not removed, so later indices stay valid).
    fn hide_covered_arrows(&mut self, starts: &Starts, ann: u64, at: [f64; 2], r: f64) {
        let Some(k) = starts.iter().position(|s| s.0.id == ann) else { return };
        if !starts[k].0.kind.is_dimension() {
            return;
        }
        let f1 = starts.get(k + 1).map(|s| s.3).unwrap_or(self.fills.len());
        for f in &mut self.fills[starts[k].3..f1] {
            // An arrowhead (a filled triangle) with a corner under the datum's triangle.
            if f.points.len() == 3 && f.points.iter().any(|p| ((p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2)).sqrt() < r) {
                f.points.clear();
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GripKind {
    /// Where a dimension attaches to the geometry (Onshape: light-blue dot).
    Origin,
    /// End of a dimension line (orange dot).
    End,
    /// Arrow / flip handle on the dimension line (orange diamond).
    Handle,
    /// The two snap points of a jogged extension line (orange dots).
    Jog,
    /// A centerline's end, past its picked point (orange square).
    Tip,
}

/// A centerline's two ends on the sheet: past each picked point by the standard's extension (live 2230: 2.5 mm ISO,
/// 0.09 in ANSI) and by what its tip grip added (`extra`, mm).
pub fn centerline_tips(p: [f64; 2], q: [f64; 2], iso: bool, extra: [f64; 2]) -> [[f64; 2]; 2] {
    let ext = if iso { 2.5 } else { 0.09 * 25.4 };
    let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-12);
    let u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
    let (s, e) = (ext + extra[0], ext + extra[1]);
    [[p[0] - u[0] * s, p[1] - u[1] * s], [q[0] + u[0] * e, q[1] + u[1] * e]]
}

/// An angle turned by half turns into (-90°, 90°]: text along it reads left to right.
fn upright(a: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    let a = (a + PI).rem_euclid(2.0 * PI) - PI;
    if a > FRAC_PI_2 + 1e-9 {
        a - PI
    } else if a <= -FRAC_PI_2 + 1e-9 {
        a + PI
    } else {
        a
    }
}

/// The gap (text heights) between a value's whole number and its stacked fraction (live numfmt-1118: 1–2 px at 12 px).
const FRACTION_GAP: f64 = 0.12;

impl SheetGeometry {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height, ..Default::default() }
    }

    /// The sheet layer of line / text / fill `i` (None: the drawing).
    pub fn line_sheet_layer(&self, i: usize) -> Option<super::SheetLayer> {
        self.layers.iter().rev().find(|s| s.lines.contains(&i)).map(|s| s.layer)
    }
    pub fn text_sheet_layer(&self, i: usize) -> Option<super::SheetLayer> {
        self.layers.iter().rev().find(|s| s.texts.contains(&i)).map(|s| s.layer)
    }
    pub fn fill_sheet_layer(&self, i: usize) -> Option<super::SheetLayer> {
        self.layers.iter().rev().find(|s| s.fills.contains(&i)).map(|s| s.layer)
    }

    /// DXF / DWG layer of line `i`: its sheet layer's, else by style.
    pub fn line_layer(&self, i: usize) -> &'static str {
        self.layers.iter().rev().find(|s| s.lines.contains(&i)).and_then(|s| s.layer.cad_layer()).unwrap_or_else(|| self.lines[i].style.layer())
    }

    /// DXF / DWG layer of text `i` (None: the annotation layer).
    pub fn text_layer(&self, i: usize) -> Option<&'static str> {
        self.layers.iter().rev().find(|s| s.texts.contains(&i)).and_then(|s| s.layer.cad_layer())
    }

    /// DXF / DWG layer of fill `i` (None: the annotation layer).
    pub fn fill_layer(&self, i: usize) -> Option<&'static str> {
        self.layers.iter().rev().find(|s| s.fills.contains(&i)).and_then(|s| s.layer.cad_layer())
    }

    /// Rotate everything added since `mark` by `angle` (radians) about `c`.
    pub fn rotate_since(&mut self, mark: GeomMark, c: [f64; 2], angle: f64) {
        let (s, co) = angle.sin_cos();
        let rot = |p: [f64; 2]| {
            let d = [p[0] - c[0], p[1] - c[1]];
            [c[0] + d[0] * co - d[1] * s, c[1] + d[0] * s + d[1] * co]
        };
        for l in &mut self.lines[mark.0..] {
            l.points.iter_mut().for_each(|p| *p = rot(*p));
        }
        for t in &mut self.texts[mark.1..] {
            t.pos = rot(t.pos);
            t.angle += angle;
        }
        for f in &mut self.fills[mark.2..] {
            f.points.iter_mut().for_each(|p| *p = rot(*p));
        }
    }

    pub fn mark(&self) -> GeomMark {
        (self.lines.len(), self.texts.len(), self.fills.len())
    }

    /// Color everything added since `m`.
    pub fn color_since(&mut self, m: GeomMark, rgb: [u8; 3]) {
        let span = ColorSpan { lines: m.0..self.lines.len(), texts: m.1..self.texts.len(), fills: m.2..self.fills.len(), rgb };
        if !(span.lines.is_empty() && span.texts.is_empty() && span.fills.is_empty()) {
            self.colors.push(span);
        }
    }

    /// Text `i` is struck through (a note's Strikethrough).
    pub fn text_struck(&self, i: usize) -> bool {
        self.struck_texts.iter().any(|r| r.contains(&i))
    }

    pub fn text_font(&self, i: usize) -> Option<&TextFont> {
        self.fonts.iter().rev().find(|s| s.texts.contains(&i)).map(|s| &s.font)
    }

    /// Line `i`'s pen: width (mm) and dash pattern.
    /// Line `i`'s dash offset: centred for Adjust linestyle pens, else 0.
    pub fn line_dash_phase(&self, i: usize) -> f64 {
        match self.pens.iter().rev().find(|s| s.lines.contains(&i)) {
            Some(p) if p.centered && !p.dashes.is_empty() => {
                let pts = &self.lines[i].points;
                let len: f64 = pts.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
                centered_phase(len, &p.dashes)
            }
            _ => 0.0,
        }
    }

    pub fn line_pen(&self, i: usize) -> (f64, Vec<f64>) {
        match self.pens.iter().rev().find(|s| s.lines.contains(&i)) {
            Some(p) => (p.width_mm, p.dashes.clone()),
            None => (self.lines[i].style.width_mm(), self.lines[i].style.dashes().to_vec()),
        }
    }

    pub fn line_color(&self, i: usize) -> Option<[u8; 3]> {
        self.colors.iter().rev().find(|s| s.lines.contains(&i)).map(|s| s.rgb)
    }
    pub fn text_color(&self, i: usize) -> Option<[u8; 3]> {
        self.colors.iter().rev().find(|s| s.texts.contains(&i)).map(|s| s.rgb)
    }
    pub fn fill_color(&self, i: usize) -> Option<[u8; 3]> {
        self.colors.iter().rev().find(|s| s.fills.contains(&i)).map(|s| s.rgb)
    }

    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], style: LineStyle) {
        self.lines.push(Polyline2 { points: vec![a, b], style, closed: false, pick: 0 });
    }

    pub fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, style: LineStyle) {
        self.lines.push(Polyline2 { points: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]], style, closed: true, pick: 0 });
    }

    pub fn text(&mut self, pos: [f64; 2], height: f64, text: impl Into<String>, anchor: Anchor) {
        self.texts.push(Text2 { pos, height, text: text.into(), angle: 0.0, anchor, pick: 0 });
    }

    /// An arrowhead at `tip` pointing along `dir`; `len` is relative to
    /// the default 3 mm (scaled by the dimension / annotation style).
    pub fn arrow(&mut self, tip: [f64; 2], dir: [f64; 2], len: f64) {
        let (size, kind) = if self.in_dim { (self.style.dim_arrow, self.style.dim_arrow_type) } else { (self.style.ann_arrow, self.style.ann_arrow_type) };
        self.arrow_as(tip, dir, len * size / 3.0, kind);
    }

    /// An arrowhead `len` mm long of type `kind` (Drawing properties ›
    /// Views' own arrowheads).
    pub fn arrow_as(&mut self, tip: [f64; 2], dir: [f64; 2], len: f64, kind: ArrowType) {
        let l = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-12);
        let (dx, dy) = (dir[0] / l, dir[1] / l);
        // A third as wide as long (live DXF SOLIDs: ANSI 0.18 x 0.06 in,
        // ISO 2.5 x 0.833 mm; dimensions, cutting lines, leaders alike).
        let w = len / 6.0;
        let base = [tip[0] - dx * len, tip[1] - dy * len];
        let (left, right) = ([base[0] - dy * w, base[1] + dx * w], [base[0] + dy * w, base[1] - dx * w]);
        match kind {
            ArrowType::None => {}
            ArrowType::Filled => {
                self.outlined_fills.push(self.fills.len());
                self.fills.push(Fill2 { points: vec![tip, left, right] });
            }
            ArrowType::Unfilled => self.lines.push(Polyline2 { points: vec![tip, left, right], style: LineStyle::Thin, closed: true, pick: 0 }),
            ArrowType::Open => self.lines.push(Polyline2 { points: vec![left, tip, right], style: LineStyle::Thin, closed: false, pick: 0 }),
            ArrowType::Oblique => {
                // A 45° tick through the tip.
                let h = len * 0.5;
                let (ox, oy) = ((dx - dy) * std::f64::consts::FRAC_1_SQRT_2 * h, (dy + dx) * std::f64::consts::FRAC_1_SQRT_2 * h);
                self.lines.push(Polyline2 { points: vec![[tip[0] - ox, tip[1] - oy], [tip[0] + ox, tip[1] + oy]], style: LineStyle::Thin, closed: false, pick: 0 });
            }
            ArrowType::FilledDot => {
                // As wide as an arrow is long, centred on the tip (live2 drawprops-1119 arrowhead-dot).
                let r = len * 0.5;
                let pts: Vec<[f64; 2]> = (0..12).map(|i| {
                    let t = i as f64 / 12.0 * std::f64::consts::TAU;
                    [tip[0] + r * t.cos(), tip[1] + r * t.sin()]
                }).collect();
                for i in 1..pts.len() - 1 {
                    self.fills.push(Fill2 { points: vec![pts[0], pts[i], pts[i + 1]] });
                }
            }
        }
    }

    /// Border frame with zone markers and an ISO-style title block.
    /// An imported DWG / DXF space: its geometry in its own colours (black,
    /// the foreground, stays the default ink) and texts; no border or title
    /// block.
    pub fn add_imported(&mut self, s: &super::imported::ImportedSpace) {
        for (pts, c) in &s.lines {
            let i = self.lines.len();
            self.lines.push(Polyline2 { points: pts.clone(), style: LineStyle::Thin, closed: false, pick: 0 });
            if *c != [0, 0, 0] {
                self.colors.push(ColorSpan { lines: i..i + 1, texts: 0..0, fills: 0..0, rgb: *c });
            }
        }
        for t in &s.texts {
            let i = self.texts.len();
            self.texts.push(Text2 { pos: t.pos, height: t.height, text: t.text.clone(), angle: t.angle, anchor: Anchor::BottomLeft, pick: 0 });
            if t.color != [0, 0, 0] {
                self.colors.push(ColorSpan { lines: 0..0, texts: i..i + 1, fills: 0..0, rgb: t.color });
            }
        }
    }

    pub fn add_border_and_title(&mut self, sheet: &Sheet) {
        self.add_border_and_title_with(sheet, &|s| s.to_string());
    }

    /// Border and title block with property fields expanded by `expand`
    /// (third angle projection symbol).
    pub fn add_border_and_title_with(&mut self, sheet: &Sheet, expand: &dyn Fn(&str) -> String) {
        self.add_border_and_title_full(sheet, Projection::ThirdAngle, expand);
    }

    /// Border frame, zone markers and the sheet's title block layout.
    pub fn add_border_and_title_full(&mut self, sheet: &Sheet, projection: Projection, expand: &dyn Fn(&str) -> String) {
        // Onshape's templates (live asb 10-24 "template frames"): the frame
        // (`SheetSize::frame_rect`) and zone dividers across the band outside
        // it with the zone labels in it; nothing at the sheet edge (the
        // editor draws the paper's outline). Both ANSI and ISO templates
        // number zones from the right and letter them from the bottom.
        // Border "Do not include" (live drawing/820-a): only the frame stays;
        // no zone strip.
        let format = sheet.format;
        let [fx0, fy0, fx1, fy1] = sheet.size.frame_rect();
        self.cad_dx = sheet.size.cad_x_shift();
        self.rect(fx0, fy0, fx1, fy1, LineStyle::Border);
        // A Japanese template's texts, the zones' too, are in its Japanese
        // text style (live JIS_*.dwt).
        let t0 = self.texts.len();
        if format.border {
            self.add_zones(sheet);
        }
        let value_of = |k: &str, v: &str| -> String {
            match k {
                // The sheet scale property ("----" until the first view, live 820).
                "Scale" if v.is_empty() => expand("{sheet.scale}"),
                "Size" if v.is_empty() => sheet.size.label().to_string(),
                _ => expand(v),
            }
        };
        match sheet.title_style {
            TitleBlockStyle::None => {}
            TitleBlockStyle::AnsiContinuation | TitleBlockStyle::IsoContinuation => self.continuation_block(sheet, &value_of),
            TitleBlockStyle::Simple => {
                // Two columns of fields, 180 mm wide, in the lower-right corner.
                let (tw, th) = (180.0, 8.0 * ((sheet.title_block.fields.len() as f64) / 2.0).ceil());
                let (x0, y0) = (fx1 - tw, fy0);
                self.rect(x0, y0, fx1, y0 + th, LineStyle::Border);
                let rows = sheet.title_block.fields.len().div_ceil(2).max(1);
                for (i, (k, v)) in sheet.title_block.fields.iter().enumerate() {
                    let col = i % 2;
                    let row = i / 2;
                    let cx = x0 + col as f64 * tw / 2.0;
                    let cy = y0 + th - (row as f64 + 1.0) * th / rows as f64;
                    if col == 1 {
                        self.line([cx, cy], [cx, cy + th / rows as f64], LineStyle::Thin);
                    }
                    if row > 0 && col == 0 {
                        self.line([x0, cy + th / rows as f64], [fx1, cy + th / rows as f64], LineStyle::Thin);
                    }
                    self.text([cx + 1.5, cy + th / rows as f64 - 3.2], 1.8, k.to_uppercase(), Anchor::BottomLeft);
                    let t0 = self.texts.len();
                    self.text([cx + 1.5, cy + 1.2], 3.0, value_of(k, v), Anchor::BottomLeft);
                    self.title_cells.push((k.clone(), [cx, cy, cx + tw / 2.0, cy + th / rows as f64], t0..self.texts.len()));
                }
            }
            style => self.onshape_title_block(sheet, style == TitleBlockStyle::Iso, projection, &value_of),
        }
        if sheet.title_language == super::tb_lang::TitleLanguage::Japanese {
            self.cad_text_style_since(t0, super::cad_layers::CadTextStyle::JapaneseFields);
        }
    }

    /// Zone dividers and labels in the band between the sheet edge and the
    /// frame. Onshape's templates number zones from the right and letter them
    /// from the bottom (Start zones "Bottom right"); "Top left" numbers from
    /// the left and letters from the top. Letters skip O (live drawing/560:
    /// A0 runs A..L with I). Geometry as live's templates (asb 10-24
    /// "template frames", m = `frame_margin`): ANSI zones divide the sheet
    /// exactly, ISO / JIS ones are whole millimetres centred on it. Dividers
    /// run from the frame to 0.05 m from each edge; labels at m / 2 from the
    /// edges (the DXF moves them 0.05 m right with the frame,
    /// `SheetSize::cad_x_shift`).
    fn add_zones(&mut self, sheet: &Sheet) {
        let (w, h) = (self.width, self.height);
        let [nx, ny] = sheet.format.zone_counts(sheet.size).map(|n| n as usize);
        let top_left = sheet.format.start == super::ZoneStart::TopLeft;
        let th = sheet.size.zone_label_height();
        let m = sheet.size.frame_margin();
        let [fx0, fy0, fx1, fy1] = sheet.size.frame_rect();
        // (Live's DXF numbers less its x shift; none on a custom size, whose zones keep them.)
        let s = sheet.size.cad_x_shift();
        // Zone pitch and the first divider's offset along a side of length `len`.
        let ansi = sheet.size.is_ansi() || matches!(sheet.size, super::SheetSize::Custom { .. });
        let grid = |len: f64, n: usize, shift: f64| {
            let step = if ansi { len / n as f64 } else { (len / n as f64).floor() };
            (step, (len - n as f64 * step) / 2.0 + shift)
        };
        if nx > 0 {
            let (step, x00) = grid(w, nx, 0.05 * m - s);
            for i in 1..nx {
                let x = x00 + step * i as f64;
                self.line([x, fy0], [x, 0.05 * m], LineStyle::Thin);
                self.line([x, fy1], [x, h - 0.05 * m], LineStyle::Thin);
            }
            for i in 0..nx {
                let x = x00 + step * (i as f64 + 0.5);
                let n = if top_left { i + 1 } else { nx - i };
                self.text([x, h - m / 2.0], th, n.to_string(), Anchor::Center);
                self.text([x, m / 2.0], th, n.to_string(), Anchor::Center);
            }
        }
        if ny > 0 {
            let (step, y00) = grid(h, ny, 0.0);
            for j in 1..ny {
                let y = y00 + step * j as f64;
                self.line([fx0, y], [0.1 * m - s, y], LineStyle::Thin);
                self.line([fx1, y], [w - s, y], LineStyle::Thin);
            }
            for j in 0..ny {
                let y = y00 + step * (j as f64 + 0.5);
                let letter = zone_letter(if top_left { ny - 1 - j } else { j });
                self.text([0.55 * m - s, y], th, letter.clone(), Anchor::Center);
                self.text([w - 0.45 * m - s, y], th, letter, Anchor::Center);
            }
        }
    }

    /// Onshape's title block (the ANSI and ISO templates share the layout,
    /// live drawing/156 and 189): the tolerance notes, DO NOT SCALE DRAWING,
    /// BREAK ALL SHARP EDGES AND REMOVE BURRS and the projection angle at the
    /// left; NAME (SIGNATURE on ISO) / DATE rows DRAWN, CHECKED, APPROVED, then
    /// MATERIAL / FINISH; the logo row, TITLE, SIZE / DWG NO. / REV. and
    /// SCALE / WEIGHT / SHEET at the right. Cell edges are fractions of the
    /// block measured on the live templates.
    fn onshape_title_block(&mut self, sheet: &Sheet, iso: bool, projection: Projection, value_of: &dyn Fn(&str, &str) -> String) {
        let Some([x0, y0, x1, y1]) = title_block_rect(sheet) else { return };
        let (bw, bh) = (x1 - x0, y1 - y0);
        let px = |u: f64| x0 + u * bw;
        let py = |v: f64| y0 + v * bh;
        let pick = |a: f64, i: f64| if iso { i } else { a };
        // The grid as live's templates draw it (samples/tpl-*.dxf): in inches
        // of ANSI A's 6.075 × 1.5 in block and ISO A3's 8.5 × 2 in one, the
        // same fractions of the block at every size.
        let (tw, th) = if iso { (8.5, 2.0) } else { (6.075, 1.5) };
        let fu = |x: f64| x / tw;
        let fv = |y: f64| y / th;
        let left = fu(pick(1.2, 1.6));
        let mid = fu(pick(3.0, 4.4));
        let cols: Vec<f64> = if iso { [1.6, 2.3, 3.1, 3.9, 4.4].map(fu).to_vec() } else { [1.2, 1.8, 2.55, 3.0].map(fu).to_vec() };
        let rows: [f64; 7] = if iso { [2.0, 1.76, 1.52, 1.28, 1.04, 0.8, 0.56] } else { [1.5, 1.32, 1.14, 0.96, 0.78, 0.6, 0.42] }.map(fv);
        let left_rows = if iso { [2.0, 1.064, 0.832, 0.56, 0.4, 0.0] } else { [1.5, 0.798, 0.624, 0.42, 0.3, 0.0] }.map(fv);
        let split = fu(pick(2.1, 3.0));
        let right_rows = if iso { [2.0, 1.5, 0.66, 0.26, 0.0] } else { [1.5, 1.125, 0.495, 0.195, 0.0] }.map(fv);
        let size_cols = if iso { [4.9, 8.1] } else { [3.375, 5.775] }.map(fu);
        let scale_cols = if iso { [5.28, 7.1] } else { [3.66, 5.025] }.map(fu);
        let k = bh / 38.1;
        // Text heights (live DXF, drw2 10-20 e): every one a multiple of the
        // label height L, 0.032 of the block's height (0.048 in on ANSI A,
        // 0.064 in on ISO A3; live asb 10-24 "template frames").
        let lab = 0.032 * bh;
        // Frame and grid (live 164: thin lines throughout). The outline as
        // live's templates draw it: the left side, the top in three (at the
        // left and middle columns) and the bottom of the left column; the
        // rest lies on the sheet's frame.
        self.line([x0, y0], [x0, y1], LineStyle::Thin);
        self.line([x0, y0], [px(left), y0], LineStyle::Thin);
        for (a, b) in [(x0, px(left)), (px(left), px(mid)), (px(mid), x1)] {
            self.line([a, y1], [b, y1], LineStyle::Thin);
        }
        self.line([px(left), y0], [px(left), y1], LineStyle::Thin);
        self.line([px(mid), y0], [px(mid), y1], LineStyle::Thin);
        for v in &left_rows[1..left_rows.len() - 1] {
            self.line([x0, py(*v)], [px(left), py(*v)], LineStyle::Thin);
        }
        for v in &rows[1..] {
            self.line([px(left), py(*v)], [px(mid), py(*v)], LineStyle::Thin);
        }
        for c in &cols[1..cols.len() - 1] {
            self.line([px(*c), py(rows[6])], [px(*c), y1], LineStyle::Thin);
        }
        self.line([px(split), y0], [px(split), py(rows[6])], LineStyle::Thin);
        for v in &right_rows[1..right_rows.len() - 1] {
            self.line([px(mid), py(*v)], [x1, py(*v)], LineStyle::Thin);
        }
        for c in size_cols {
            self.line([px(c), py(right_rows[3])], [px(c), py(right_rows[2])], LineStyle::Thin);
        }
        for c in scale_cols {
            self.line([px(c), y0], [px(c), py(right_rows[3])], LineStyle::Thin);
        }
        // Custom template › Language (live: only the labels are translated;
        // long translations wrap in their cell and some shrink).
        let lang = sheet.title_language;
        let tr = lang.strings();
        let en = lang.is_english();
        // Where live's templates put each text (samples/tpl-*.dxf, asb 10-24
        // "template frames"; the same fractions of the block at every size):
        // labels hang from their top left, notes from their top centre,
        // values sit on their centre. Each is one MTEXT of live's width (a
        // fraction of the block's) whose lines are 5/3 of the text height
        // apart; values also have their cell's height and an empty one is
        // an empty MTEXT (live writes " ").
        let at = |u: (f64, f64), v: f64| [px(pick(u.0, u.1)), py(v)];
        let wide = |w: (f64, f64)| pick(w.0, w.1) * bw;
        // (`wrapped`: one paragraph wrapped into `lines`.)
        // (`p` is where an English text of height `h` hangs; `k` scales it
        // for the language: live hangs a text 0.9 of its height below its
        // cell's top, a left one 0.55 of it in.)
        let block = |g: &mut Self, p: [f64; 2], h: f64, k: f64, lines: &[String], anchor: Anchor, w: (f64, f64), wrapped: bool| {
            let p = [p[0] + if anchor == Anchor::TopLeft { 0.55 * (k - 1.0) * h } else { 0.0 }, p[1] - 0.9 * (k - 1.0) * h];
            let h = k * h;
            let t0 = g.texts.len();
            for (i, l) in lines.iter().enumerate() {
                g.text([p[0], p[1] - i as f64 * h * 5.0 / 3.0], h, l.clone(), anchor);
            }
            g.cad_mtext_since(t0, wide(w), 0.0, wrapped);
        };
        let note = |g: &mut Self, p: [f64; 2], h: f64, k: f64, t: &str, anchor: Anchor, w: (f64, f64)| block(g, p, h, k, &[t.to_string()], anchor, w, false);
        let label = |g: &mut Self, u: (f64, f64), v: f64, t: &str, h: f64, w: (f64, f64)| note(g, at(u, v), h, 1.0, t, Anchor::TopLeft, w);
        let label_k = |g: &mut Self, u: (f64, f64), v: f64, t: &str, k: f64, w: (f64, f64)| note(g, at(u, v), lab, k, t, Anchor::TopLeft, w);
        // A field's value on its spot (several lines stack about it), in
        // Onshape-Standard-Fields; `dh` its cell's height in the block.
        let field = |g: &mut Self, spot: [f64; 2], h: f64, v: &str, w: (f64, f64), dh: f64| {
            let lines: Vec<&str> = v.split('\n').filter(|l| !l.is_empty()).collect();
            let n = lines.len() as f64;
            let t0 = g.texts.len();
            for (i, l) in lines.iter().enumerate() {
                g.text([spot[0], spot[1] + ((n - 1.0) / 2.0 - i as f64) * h * 1.6], h, l.to_string(), Anchor::Center);
            }
            if lines.is_empty() {
                g.text(spot, h, String::new(), Anchor::Center);
            }
            // (Several lines: one MTEXT each, about the spot.)
            for i in t0..g.texts.len() {
                g.cad_mtext.push(super::cad_layers::CadMtext { texts: i..i + 1, width: wide(w), height: dh * bh, wrapped: false });
            }
            g.cad_text_style_since(t0, super::cad_layers::CadTextStyle::Fields);
        };
        // A field's value and the cell it edits.
        let value_in = |g: &mut Self, cell: [f64; 4], spot: [f64; 2], key: &str, h: f64, w: (f64, f64), dh: f64| {
            let v = value_of(key, sheet.title_field(key).unwrap_or(""));
            let t0 = g.texts.len();
            field(g, spot, h, &v, w, dh);
            let [u0, v0, u1, v1] = cell;
            let (xa, xb, ya, yb) = (px(u0).min(px(u1)), px(u0).max(px(u1)), py(v0).min(py(v1)), py(v0).max(py(v1)));
            g.title_cells.push((key.to_string(), [xa, ya, xb, yb], t0..g.texts.len()));
        };
        // Left: tolerance notes, standard notes, projection.
        let units = sheet.title_field("Units").filter(|u| !u.is_empty()).unwrap_or(if iso { "MILLIMETERS" } else { "INCHES" });
        let word = match units {
            "MILLIMETERS" => tr.millimeters,
            "INCHES" => tr.inches.unwrap_or("INCHES"),
            u => u,
        };
        let unless_h = lab * tr.unless_h;
        let (left_w, half_w) = ((0.19358, 0.18447), (0.09679, 0.09224));
        // Live wraps at the full cell width (the text may touch the border).
        block(self, at((0.00435, 0.00414), 0.9712), lab, tr.unless_h, &wrap_text(&tr.unless.replace("{u}", if en { units } else { word }), unless_h, left * bw), Anchor::TopLeft, left_w, true);
        // ANSI in inches: the decimal tolerances (right-aligned by their
        // leading spaces) and the fractional one; ANSI in millimetres and ISO
        // only the angular one.
        let inches = !iso && units == "INCHES";
        if inches {
            block(self, at((0.00435, 0.00414), 0.8512), lab, 1.0, &["    .XX = ±.0-", "  .XXX = ±.00-", ".XXXX = ±.000-"].map(String::from), Anchor::TopLeft, half_w, false);
        }
        let fractional = if inches { tr.fractional.unwrap_or("FRACTIONAL = ±") } else { "" };
        block(self, at((0.10268, 0.09784), 0.85407), 0.9 * lab, 1.0, &[String::new(), tr.angular.to_string(), fractional.to_string()], Anchor::TopLeft, half_w, false);
        label_k(self, (0.00435, 0.00414), 0.6592, tr.surface_finish, tr.surface_h, half_w);
        // The surface finish mark after the label (live: from (0.54, 0.918) in
        // ANSI A's inches, scaled with the block; long translations push it
        // right).
        let inch = 25.4 * k;
        let sf_x = if en { x0 + 0.54 * inch } else { (x0 + 0.54 * inch).max(x0 + 1.4 * k + font::text_width(tr.surface_finish, lab * tr.surface_h)) };
        let sf = |dx: f64, y: f64| [sf_x + dx * inch, y0 + y * inch];
        self.lines.push(Polyline2 { points: vec![sf(0.0, 0.918), sf(0.03, 0.866), sf(0.093, 0.9752), sf(0.159, 0.9752)], style: LineStyle::Thin, closed: false, pick: 0 });
        let note_u = (0.09877, 0.09412);
        // 1.3 L, smaller in some languages (live).
        note(self, at(note_u, 0.49453), 1.3 * lab, tr.dns_h, tr.do_not_scale, Anchor::TopCenter, left_w);
        block(self, at(note_u, 0.3872), lab, 1.0, &wrap_text(tr.break_edges, lab, left * bw), Anchor::TopCenter, left_w, true);
        let proj = if projection == Projection::FirstAngle { tr.first_angle } else { tr.third_angle.unwrap_or("THIRD ANGLE PROJECTION") };
        note(self, at(note_u, 0.2512), lab, 1.0, proj, Anchor::TopCenter, left_w);
        self.projection_symbol([px(pick(note_u.0, note_u.1)), py(0.0992)], projection, bh / 38.1);
        // Middle: NAME (SIGNATURE) / DATE, DRAWN / CHECKED / APPROVED, two
        // more (empty) rows, MATERIAL / FINISH.
        let (name_u, date_u) = ((0.35802, 0.31765), (0.45679, 0.48824));
        let (name_w, date_w) = ((0.12346, 0.09412), (0.07407, 0.05882));
        // (ISO: SIGNATURE first, live's order.)
        if iso {
            note(self, at((0.0, 0.41176), 0.9712), lab, 1.0, tr.signature, Anchor::TopCenter, (0.0, 0.09224));
        }
        label(self, (0.30064, 0.27473), 0.9712, tr.name, lab, (0.12099, 0.09224));
        note(self, at(date_u, 0.9712), lab, 1.0, tr.date, Anchor::TopCenter, (0.07259, 0.05765));
        // (label, its keys, its label's and its values' heights in the block)
        let fields: [(&str, &str, &str, f64, f64); 3] = [(tr.drawn, "Drawn by", "Drawn date", 0.8512, 0.82), (tr.checked, "Checked by", "Checked date", 0.7312, 0.70), (tr.approved, "Approved by", "Approved date", 0.6112, 0.58)];
        let dc = cols.len() - 2;
        for (r, (l, name, date, lv, v)) in fields.iter().enumerate() {
            label_k(self, (0.20188, 0.19238), *lv, l, tr.signoff_h, (0.09679, 0.08071));
            value_in(self, [cols[1], rows[r + 2], cols[2], rows[r + 1]], at(name_u, *v), name, 0.84 * lab, name_w, 0.12);
            value_in(self, [cols[dc], rows[r + 2], cols[dc + 1], rows[r + 1]], at(date_u, *v), date, 0.84 * lab, date_w, 0.12);
        }
        for v in [0.46, 0.34] {
            field(self, at((0.24691, 0.22941), v), 1.5 * lab, "", (0.09877, 0.08235), 0.12);
            field(self, at(name_u, v), 0.84 * lab, "", name_w, 0.12);
            field(self, at(date_u, v), 0.84 * lab, "", date_w, 0.12);
        }
        let mat_w = (0.14519, 0.16141);
        // (Each label then its value, live's order.)
        label(self, (0.20188, 0.19238), 0.2512, tr.material, lab, mat_w);
        value_in(self, [cols[0], 0.0, split, rows[6] - 0.08], at((0.2716, 0.27059), 0.14), "Material", 1.5 * lab, (0.14815, 0.16471), 0.28);
        label(self, (0.35002, 0.35708), 0.2512, tr.finish, lab, mat_w);
        value_in(self, [split, 0.0, mid, rows[6] - 0.08], at((0.41975, 0.43529), 0.14), "Finish", 1.5 * lab, (0.14815, 0.16471), 0.28);
        // Right: the (empty) top row, TITLE (three lines), SIZE / DWG NO. /
        // REV., SCALE / WEIGHT / SHEET (live: no text in the top row).
        label(self, (0.49817, 0.52179), 0.7212, tr.title, lab, (0.06049, 0.05765));
        // TITLE's three lines are three fields (live2 title-line-edit: each selects, highlights and edits alone), each
        // a band across the cell. Live picks a line above its text (live2 rmb-probe hover sweep, drw-title-field-*:
        // at x 230 mm the first "----", y 35, picks from 40 to 44, the second, y 30, from 36 to 38; x 205 and 270
        // nothing): first a line's own text, then that offset area, the lower line's where two overlap.
        let pitch = 0.126 * bh;
        let mut above = Vec::new();
        for (i, key) in super::TITLE_KEYS.into_iter().enumerate() {
            let line = 0.67 - 0.126 * i as f64;
            let v = value_of(key, sheet.title_field(key).unwrap_or(""));
            let t0 = self.texts.len();
            field(self, at((0.74691, 0.75882), line), 2.4 * lab, &v, (0.45679, 0.43529), 0.126);
            let pts: Vec<[f64; 2]> = self.texts[t0..].iter().flat_map(font::text_box).collect();
            let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
            let c = at((0.74691, 0.75882), line);
            let (x0, x1t) = if hi - lo > 0.5 { (lo, hi) } else { (c[0] - 2.0, c[0] + 2.0) };
            self.title_hits.push((key.to_string(), [x0 - 1.0, c[1] - 0.15 * pitch, x1t + 1.0, c[1] + 0.15 * pitch]));
            above.push((key.to_string(), [x0 - 1.0, c[1] + 0.15 * pitch, x1t + 1.0, c[1] + 2.0 * pitch]));
            self.title_cells.push((key.to_string(), [px(mid), c[1] - pitch / 2.0, x1, c[1] + pitch / 2.0], t0..self.texts.len()));
        }
        self.title_hits.extend(above.into_iter().rev());
        let small = 0.8 * lab;
        label(self, (0.4973, 0.52096), 0.30693, tr.size, small, (0.06049, 0.05765));
        let size = value_of("Size", sheet.title_field("Size").unwrap_or(""));
        field(self, at((0.52469, 0.54706), 0.23), 3.0 * lab, &size, (0.06173, 0.05882), 0.2);
        label(self, (0.55903, 0.57978), 0.30693, tr.dwg_no, small, (0.38716, 0.36894));
        value_in(self, [size_cols[0], right_rows[3], size_cols[1], right_rows[2] - 0.05], at((0.75309, 0.76471), 0.23), "Part number", 3.0 * lab, (0.39506, 0.37647), 0.2);
        label(self, (0.95409, 0.95625), 0.30693, tr.rev, small, (0.0484, 0.04612));
        value_in(self, [size_cols[1], right_rows[3], 1.0, right_rows[2] - 0.05], at((0.97778, 0.97882), 0.23), "Revision", 3.0 * lab, (0.04444, 0.04235), 0.2);
        label(self, (0.4973, 0.52096), 0.10693, tr.scale, small, (0.10647, 0.10146));
        value_in(self, [mid + 0.03, 0.0, scale_cols[0], right_rows[3] - 0.03], at((0.55309, 0.57412), 0.065), "Scale", 1.8 * lab, (0.09877, 0.09412), 0.13);
        label(self, (0.60594, 0.62449), 0.10693, tr.weight, small, (0.2202, 0.20984));
        value_in(self, [scale_cols[0], 0.0, scale_cols[1], right_rows[3] - 0.03], at((0.71481, 0.72824), 0.065), "Weight", 1.8 * lab, (0.22469, 0.21412), 0.13);
        label(self, (0.83063, 0.83861), 0.10693, tr.sheet, small, (0.16938, 0.16141));
        value_in(self, [scale_cols[1] + 0.03, 0.0, 1.0, right_rows[3] - 0.03], at((0.91852, 0.92235), 0.065), "Sheet", 1.8 * lab, (0.16296, 0.15529), 0.13);
    }

    /// The continuation block (live samples/drw2-l-sheet2.dxf, ANSI A in
    /// inches; offsets from the frame's lower right): one 0.195 in strip,
    /// DWG NO. 1.65 / SIZE 0.375 / SCALE 0.66 / SHEET 0.75 / REV. 0.30 in;
    /// labels 0.0288 in (REV. 0.024) at the cell's top left, values 0.0864 in.
    /// ISO the same (live 1603, samples/dx1603-iso-a3-sheet2.dxf); everything
    /// scales with the title block's height (A3: 4/3 of ANSI A's).
    fn continuation_block(&mut self, sheet: &Sheet, value_of: &dyn Fn(&str, &str) -> String) {
        let inch = 25.4 * continuation_scale(sheet.size);
        let [_, y0, r, _] = sheet.size.frame_rect();
        let top = y0 + 0.195 * inch;
        let x = |d: f64| r - d * inch;
        self.line([x(3.735), top], [r, top], LineStyle::Thin);
        for d in [3.735, 2.085, 1.71, 1.05, 0.30] {
            self.line([x(d), y0], [x(d), top], LineStyle::Thin);
        }
        // (label, its x, its height, key, the value's x, the cell)
        let cells = [
            ("DWG NO.", 3.71916, 0.0288, "Part number", 2.826, (3.735, 2.085)),
            ("SIZE", 2.06916, 0.0288, "Size", 1.8375, (2.085, 1.71)),
            ("SCALE", 1.69416, 0.0288, "Scale", 1.32, (1.71, 1.05)),
            ("SHEET", 1.03416, 0.0288, "Sheet", 0.627, (1.05, 0.30)),
            ("REV.", 0.2868, 0.024, "Revision", 0.135, (0.30, 0.0)),
        ];
        for (label, lx, lh, key, vx, (c0, c1)) in cells {
            let ly = if label == "REV." { 0.1734 } else { 0.16908 };
            self.text([x(lx), y0 + ly * inch], lh * inch, label.to_string(), Anchor::TopLeft);
            let t0 = self.texts.len();
            self.text([x(vx), y0 + 0.0975 * inch], 0.0864 * inch, value_of(key, sheet.title_field(key).unwrap_or("")), Anchor::Center);
            self.title_cells.push((key.to_string(), [x(c0), y0, x(c1), top], t0..self.texts.len()));
        }
    }

    /// The templates' projection symbol centred at `c` (live 1857's
    /// ANSI_A_INCH DXF, inches; ANSI and ISO alike, scaled with the title
    /// block: `scale` 1 on ANSI A's 1.5 in block): circles r 0.108 / 0.054
    /// with a cross ±0.027 and lines from 0.054 to 0.135 off their centre;
    /// the cone 0.054 from the big circle, 0.216 long, half heights 0.054 to
    /// 0.108; its axis three dashes.
    fn projection_symbol(&mut self, c: [f64; 2], projection: Projection, scale: f64) {
        let i = 25.4 * scale;
        let (big, small, len, gap) = (0.108 * i, 0.054 * i, 0.216 * i, 0.054 * i);
        let half = (2.0 * big + gap + len) / 2.0;
        // Third angle: the circles left of the cone; first angle: right.
        let third = projection != Projection::FirstAngle;
        let (circ_x, cone_x) = if third { (c[0] - half + big, c[0] - half + 2.0 * big + gap) } else { (c[0] + half - big, c[0] - half) };
        let y = c[1];
        let n = 64;
        // Live's PDF draws the circles and the cone with a heavier pen (7 plot units, 0.84 pt; drw-note's export),
        // the axes thin.
        let heavy = |g: &mut Self| {
            let i = g.lines.len() - 1;
            g.pens.push(PenSpan { centered: false, lines: i..i + 1, width_mm: PROJECTION_SYMBOL_PEN_MM, dashes: Vec::new() });
        };
        for r in [small, big] {
            let pts = (0..n).map(|k| {
                let t = k as f64 / n as f64 * std::f64::consts::TAU;
                [circ_x + r * t.cos(), y + r * t.sin()]
            });
            self.lines.push(Polyline2 { points: pts.collect(), style: LineStyle::Thin, closed: true, pick: 0 });
            heavy(self);
        }
        let at = |u: [f64; 2], t: f64| [circ_x + u[0] * t, y + u[1] * t];
        for u in [[1.0, 0.0], [0.0, 1.0]] {
            self.line(at(u, small / 2.0), at(u, -small / 2.0), LineStyle::Thin);
        }
        for u in [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]] {
            self.line(at(u, small), at(u, big + small / 2.0), LineStyle::Thin);
        }
        // The cone, narrow end towards the circles in third angle.
        let (narrow, wide) = if third { (cone_x, cone_x + len) } else { (cone_x + len, cone_x) };
        self.lines.push(Polyline2 { points: vec![[wide, y - big], [wide, y + big], [narrow, y + small], [narrow, y - small]], style: LineStyle::Thin, closed: true, pick: 0 });
        heavy(self);
        // Its axis: long, short, long dashes from 0.014 before it to 0.013 past it.
        let s = if third { 1.0 } else { -1.0 };
        for (a, b) in [(-0.014, 0.081), (0.097, 0.119), (0.135, 0.229)] {
            self.line([narrow + s * a * i, y], [narrow + s * b * i, y], LineStyle::Thin);
        }
    }

    /// An inspection item: the number in its border shape, left of `at`
    /// (the upper left corner of the annotation's text).
    fn inspection_bubble(&mut self, at: [f64; 2], n: u32, style: &InspectionStyle, pick: u32) {
        use super::InspectionShape as S;
        let (shape, h, border) = (style.shape, style.text_height, style.border);
        let m = self.mark();
        let text = n.to_string();
        let w = (text.chars().count() as f64 * h * 0.7).max(h);
        // Border size: at least that many characters wide (as callouts).
        let w = if style.chars == 0 { w } else { w.max(style.chars as f64 * h * 0.6) };
        let (rx, ry) = (w * 0.5 + border, h * 0.5 + border);
        let round = matches!(shape, S::Circle | S::DoubleCircle | S::SquareCircle | S::Octagon | S::Triangle);
        // Live (3094): a round border's radius is the text height times (N + 1) / 2, N its characters (Tight Fit:
        // the number's own); 0.08 in text, 2 Characters: 0.12 in.
        let n = if style.chars == 0 { text.chars().count() } else { style.chars as usize };
        let r = h * (n as f64 + 1.0) / 2.0;
        let (rx, ry) = if round { (r, r) } else { (rx, ry) };
        // Over the value: the border's bottom-left at its text's top-left (live drw-inspection-item.dxf, within 0.2 mm).
        let c = [at[0] + rx, at[1] + ry];
        let (bx, by) = (rx, ry);
        let outlines = callout_outlines(shape.border(), c, bx, by);
        if style.solid
            && let Some((pts, _)) = outlines.first()
        {
            // Solid fill: the shape filled in its own colour (live: orange
            // under a black border and number, drawing/1710). One path, outlined in the fill's colour as well: the
            // ring, a line to the centre and back (live drw-inspection-item.pdf, 0.12 pt).
            let mut points = pts.clone();
            points.extend([pts[0], c]);
            self.outlined_fills.push(self.fills.len());
            self.fills.push(Fill2 { points });
            let fill = ColorSpan { lines: 0..0, texts: 0..0, fills: m.2..self.fills.len(), rgb: style.fill_color.unwrap_or(INSPECTION_FILL) };
            self.colors.push(fill);
            if shape == S::Circle {
                self.add_cad_solid_disk(m.2..self.fills.len(), c, rx);
            }
        }
        let border = self.lines.len();
        for (points, closed) in outlines {
            self.lines.push(Polyline2 { points, style: LineStyle::Thin, closed, pick });
        }
        if let Some(rgb) = style.color {
            self.colors.push(ColorSpan { lines: border..self.lines.len(), texts: 0..0, fills: 0..0, rgb });
        }
        let mt = self.mark();
        self.texts.push(Text2 { pos: c, height: h, text, angle: 0.0, anchor: Anchor::Center, pick });
        if let Some(f) = &style.font {
            self.fonts.push(FontSpan { texts: mt.1..self.texts.len(), font: f.clone() });
        }
        if let Some(rgb) = style.text_color {
            self.color_since(mt, rgb);
        }
        self.cad_since(m, super::cad_layers::CadLayer::InspectionCallout);
    }

    /// Render the sheet's annotations (dimensions, notes, centermarks...).
    /// View-relative coordinates are mapped through `env`.
    /// ISO ordinate leader end: a small open circle (≈1.2 mm).
    fn ordinate_circle(&mut self, c: [f64; 2], pick: u32) {
        let points = (0..16).map(|i| {
            let t = i as f64 / 16.0 * std::f64::consts::TAU;
            [c[0] + 0.6 * t.cos(), c[1] + 0.6 * t.sin()]
        }).collect();
        self.lines.push(Polyline2 { points, style: LineStyle::Thin, closed: true, pick });
    }

    /// Break dimension: where linear dimensions' lines (extension lines and
    /// dimension lines) cross, the first of the two (in sheet order) that is
    /// broken gets a gap; only one of two crossing lines is broken.
    fn dimension_crossings(&self, sheet: &Sheet, env: &dyn AnnotationEnv) -> std::collections::HashMap<u64, Vec<[f64; 2]>> {
        let mut segs: Vec<DimSegments> = Vec::new();
        for a in &sheet.annotations {
            let AnnotationKind::LinearDimension { view, a: pa, b: pb, offset, orientation, .. } = &a.kind else { continue };
            let f = linear_frame(env.to_sheet(*view, *pa), env.to_sheet(*view, *pb), *offset, *orientation, &a.jogs, self.style.lock_jog_45, self.style.geometry_gap, self.style.extension);
            let mut s: Vec<[[f64; 2]; 2]> = f.ext.iter().flat_map(|e| e.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()).collect();
            s.push([f.dp, f.dq]);
            segs.push((a.id, !a.unbroken, s));
        }
        let mut cuts: std::collections::HashMap<u64, Vec<[f64; 2]>> = std::collections::HashMap::new();
        for i in 0..segs.len() {
            for j in i + 1..segs.len() {
                let cut = if segs[i].1 { Some(segs[i].0) } else if segs[j].1 { Some(segs[j].0) } else { None };
                let Some(cut) = cut else { continue };
                for a in &segs[i].2 {
                    for b in &segs[j].2 {
                        if let Some(x) = crossing(*a, *b) {
                            cuts.entry(cut).or_default().push(x);
                        }
                    }
                }
            }
        }
        cuts
    }

    pub fn add_annotations(&mut self, sheet: &Sheet, env: &dyn AnnotationEnv) {
        // Where each annotation's geometry starts (inspection bubbles go
        // at the upper left of its text, after the loop).
        let mut starts: Vec<(&Annotation, usize, usize, usize)> = Vec::new();
        self.style = env.sheet_style();
        let mut cuts = self.dimension_crossings(sheet, env);
        let base = self.style.clone();
        for a in &sheet.annotations {
            // The annotation's own style (Styles panel) over the drawing's.
            self.style = base.clone();
            if let Some(st) = &a.style {
                st.apply(&mut self.style, a.kind.is_dimension());
            }
            let (dh, ah0) = (self.style.dim_text, self.style.ann_text);
            let pick = (a.id & 0xFFFF_FFFF) as u32;
            let ah = match a.style.as_ref().and_then(|s| s.height) {
                Some(h) => h,
                None => self.style.type_style(&a.kind).height.unwrap_or(ah0),
            };
            starts.push((a, self.texts.len(), self.lines.len(), self.fills.len()));
            self.in_dim = a.kind.is_dimension();
            self.flip_arrows = a.flip_arrows;
            self.text_along = a.text_along;
            (self.jogs, self.cuts) = match a.kind {
                AnnotationKind::LinearDimension { .. } => (a.jogs, cuts.remove(&a.id).unwrap_or_default()),
                _ => ([None; 2], Vec::new()),
            };
            match &a.kind {
                AnnotationKind::Note { text, height_mm, style } => {
                    let h = *height_mm;
                    let text = super::note::fractions(&env.expand(text));
                    let l = super::note::layout(&text, h, style, a.position);
                    let mark = self.mark();
                    let t0 = self.texts.len();
                    for p in &l.pieces {
                        self.note_text(p.pos, h, &p.text, pick);
                        if let Some(i) = p.item.filter(|i| p.designator && style.flags.contains(i)) {
                            self.flag(p.pos, h, &p.text, style, i, pick);
                        }
                    }
                    for (at, w) in &l.runs {
                        if style.underline {
                            self.lines.push(Polyline2 { points: vec![[at[0], at[1] - h * 0.2], [at[0] + w, at[1] - h * 0.2]], style: LineStyle::Thin, closed: false, pick });
                        }
                        if style.strikethrough {
                            self.strike_lines.push(self.lines.len());
                            self.lines.push(Polyline2 { points: vec![[at[0], at[1] + h * 0.5], [at[0] + w, at[1] + h * 0.5]], style: LineStyle::Thin, closed: false, pick });
                        }
                    }
                    if style.strikethrough {
                        self.struck_texts.push(t0..self.texts.len());
                    }
                    // Leaders leave a side of the box through a landing, or
                    // branch off another leader (`note_leader_paths`).
                    let targets: Vec<[f64; 2]> = style.leaders.iter().map(|ld| match ld.view {
                        Some(v) => env.to_sheet(v, ld.point),
                        None => ld.point,
                    }).collect();
                    for path in note_leader_paths(l.bbox, &style.leaders, &targets) {
                        let (t, last) = (path.points[path.points.len() - 1], path.points[path.points.len() - 2]);
                        self.pens.push(PenSpan { centered: false, lines: self.lines.len()..self.lines.len() + 1, width_mm: TEXT_LINE_PEN_MM, dashes: Vec::new() });
                        self.lines.push(Polyline2 { points: path.points, style: LineStyle::Thin, closed: false, pick });
                        self.arrow(t, [t[0] - last[0], t[1] - last[1]], 3.0);
                    }
                    // A rotated note (no leaders) turns about its middle.
                    if style.angle != 0.0 && style.leaders.is_empty() {
                        self.rotate_since(mark, super::note::center(&l.bbox), style.angle);
                    }
                }
                AnnotationKind::LinearDimension { view, a: pa, b: pb, offset, orientation, override_text } => {
                    let p = env.to_sheet(*view, *pa);
                    let q = env.to_sheet(*view, *pb);
                    // Measured in view coordinates (true length), along the
                    // view's axes for horizontal/vertical dimensions.
                    let rot = env.rotation(*view);
                    let d = [pb[0] - pa[0], pb[1] - pa[1]];
                    let model_len = match orientation {
                        DimOrientation::Aligned => (d[0] * d[0] + d[1] * d[1]).sqrt(),
                        o => {
                            // Sheet axis -> view axis.
                            let axis = if *o == DimOrientation::Horizontal { [1.0, 0.0] } else { [0.0, 1.0] };
                            let va = rotate2(axis, -rot);
                            (d[0] * va[0] + d[1] * va[1]).abs()
                        }
                    };
                    let t = match override_text {
                        // Overridden (help drawing_dimensions: "its other
                        // fields stay editable"): the typed value with the
                        // prefix, suffix, parentheses, text above / below and
                        // the inspection oval (D39).
                        Some(o) => super::format::overridden_text(&a.format, "", o, &|s| env.expand(s)),
                        None => env.text(a, model_len, false, ""),
                    };
                    let first = self.texts.len();
                    self.linear_dimension_text(p, q, *offset, *orientation, &t, pick);
                    if override_text.is_some() && self.texts.len() > first {
                        self.overridden.push(first);
                    }
                }
                AnnotationKind::RadialDimension { view, center, radius, diameter, angle, dim_line, knee } => {
                    let c = env.to_sheet(*view, *center);
                    let r = radius * env.scale(*view);
                    let dir = [angle.cos(), angle.sin()];
                    let tip = [c[0] + dir[0] * r, c[1] + dir[1] * r];
                    // Its grip on the circle (re-attaches, live D26).
                    self.grips.push(Grip { pick, pos: tip, kind: GripKind::Origin });
                    // The knee where the text was dropped (at least clear of the arrow).
                    let k = r + knee.unwrap_or(12.0).max(self.style.dim_arrow + 1.0);
                    let out = [c[0] + dir[0] * k, c[1] + dir[1] * k];
                    let far = [c[0] - dir[0] * r, c[1] - dir[1] * r];
                    let t = if *diameter { env.text(a, radius * 2.0, false, "Ø") } else { env.text(a, *radius, false, "R") };
                    // ANSI, the value dropped inside the circle (live asbdt-3r-1 /
                    // 3d-1, drawing.md D13; live drw-dimension-foreshorten): a
                    // radius's value halfway along the radius to the circle's 0°
                    // point, its arrow outside pointing in with a tail, no
                    // leader; a diameter's value
                    // centred, one arrow inside to the edge it faces, the line
                    // on 0.36 in past it.
                    if !self.style.iso && knee.is_some_and(|k| k < 0.0) {
                        let a_len = self.style.dim_arrow;
                        if *diameter {
                            let w = self.dim_label_width(&t, dh);
                            let g = w / 2.0 + 0.65 * dh;
                            if g < r {
                                self.lines.push(Polyline2 { points: vec![[c[0] + dir[0] * g, c[1] + dir[1] * g], [tip[0] + dir[0] * 9.144, tip[1] + dir[1] * 9.144]], style: LineStyle::Thin, closed: false, pick });
                            }
                            self.arrow(tip, dir, 3.0);
                            self.dim_label(c, 0.0, 0.5, true, &t, dh, pick);
                        } else {
                            self.arrow(tip, [-dir[0], -dir[1]], 3.0);
                            self.lines.push(Polyline2 { points: vec![[tip[0] + dir[0] * a_len, tip[1] + dir[1] * a_len], [tip[0] + dir[0] * 2.0 * a_len, tip[1] + dir[1] * 2.0 * a_len]], style: LineStyle::Thin, closed: false, pick });
                            // Centred where it was dropped (live asbdt-3r-1-inside-3x, drw-drag-feel-1122 R); placed with no
                            // such point, on the middle of the radius to the circle's 0° point (live2 foreshorten-s3: DXF
                            // MTEXT middle centre at the centre + r/2 in x, whichever side the edge was picked).
                            let p = a.position;
                            let at = if (p[0] - c[0]).hypot(p[1] - c[1]) < r { p } else { [c[0] + r / 2.0, c[1]] };
                            self.dim_label(at, 0.0, 0.5, true, &t, dh, pick);
                        }
                        continue;
                    }
                    if !self.style.iso {
                        // ANSI (live asbdt-3, drawing/368): the arrow outside
                        // the circle pointing in, the leader on to the knee
                        // (a diameter's dimension line from the far edge), a
                        // horizontal shoulder an arrow long on the side
                        // facing the circle, the value inline past its end.
                        // Flipped: the arrow inside pointing out.
                        // The leader starts at the arrow's base (live's PDF: not under the arrowhead).
                        let start = match (*diameter, *dim_line || self.flip_arrows) {
                            (true, true) => far,
                            (false, true) => c,
                            (_, false) => [tip[0] + dir[0] * self.style.dim_arrow, tip[1] + dir[1] * self.style.dim_arrow],
                        };
                        self.lines.push(Polyline2 { points: vec![start, out], style: LineStyle::Thin, closed: false, pick });
                        let (inward, node) = if self.flip_arrows { (1.0, -4.0) } else { (-1.0, 4.0) };
                        self.arrow(tip, [dir[0] * inward, dir[1] * inward], 3.0);
                        self.grips.push(Grip { pick, pos: [tip[0] + dir[0] * node, tip[1] + dir[1] * node], kind: GripKind::Handle });
                        // Text alignment Align with dimension line (live2 drawprops-1119): no shoulder, the value inline
                        // along the leader past its end, read left to right.
                        if !self.style.text_horizontal {
                            let w = self.dim_label_width(&t, dh);
                            let at = [out[0] + dir[0] * (w / 2.0 + 0.3 * dh), out[1] + dir[1] * (w / 2.0 + 0.3 * dh)];
                            self.dim_label(at, upright(*angle), 0.5, true, &t, dh, pick);
                            continue;
                        }
                        let side = if dir[0] < 0.0 { -1.0 } else { 1.0 };
                        let sh = [out[0] + side * self.style.dim_arrow, out[1]];
                        self.lines.push(Polyline2 { points: vec![out, sh], style: LineStyle::Thin, closed: false, pick });
                        self.dim_label([sh[0] + side * dh * 0.5, sh[1]], 0.0, if side < 0.0 { 1.0 } else { 0.0 }, true, &t, dh, pick);
                        continue;
                    }
                    if self.flip_arrows {
                        // Flipped: arrows outside pointing in, no line inside.
                        self.lines.push(Polyline2 { points: vec![tip, out], style: LineStyle::Thin, closed: false, pick });
                        self.arrow(tip, [-dir[0], -dir[1]], 3.0);
                        if *diameter {
                            let ext = self.style.dim_arrow + 3.0;
                            self.lines.push(Polyline2 { points: vec![far, [far[0] - dir[0] * ext, far[1] - dir[1] * ext]], style: LineStyle::Thin, closed: false, pick });
                            self.arrow(far, dir, 3.0);
                        }
                    } else {
                        // Live drawing/363–368: a diameter has one arrow on the
                        // near side; with a dimension line the line runs on
                        // across the circle to the far edge.
                        let start = match (*diameter, *dim_line) {
                            (true, true) => far,
                            (true, false) => tip,
                            (false, _) => c,
                        };
                        self.lines.push(Polyline2 { points: vec![start, out], style: LineStyle::Thin, closed: false, pick });
                        self.arrow(tip, dir, 3.0);
                    }
                    // The flip node near the arrow.
                    self.grips.push(Grip { pick, pos: [tip[0] - dir[0] * 4.0, tip[1] - dir[1] * 4.0], kind: GripKind::Handle });
                    // ISO (live request 1649): no shoulder; the value inline
                    // along the leader, turned to it (read left to right) and
                    // sitting on its outer end, the leader running on under it.
                    let w = self.dim_label_width(&t, dh);
                    let end = [out[0] + dir[0] * (w + 1.0), out[1] + dir[1] * (w + 1.0)];
                    self.lines.push(Polyline2 { points: vec![out, end], style: LineStyle::Thin, closed: false, pick });
                    let ang = if dir[0] < -1e-9 || (dir[0].abs() <= 1e-9 && dir[1] < 0.0) { angle + std::f64::consts::PI } else { *angle };
                    let up = [-ang.sin(), ang.cos()];
                    let mid = [(out[0] + end[0]) / 2.0 + up[0] * 0.8, (out[1] + end[1]) / 2.0 + up[1] * 0.8];
                    self.dim_label(mid, ang, 0.5, false, &t, dh, pick);
                }
                AnnotationKind::AngularDimension { view, radius, flip_a, flip_b, three_point, text_angle, .. } => {
                    let (vertex, pa, pb) = a.kind.angular_legs().expect("angular");
                    // A 3 point angular's picked points re-attach (live D26).
                    if *three_point {
                        for p in [vertex, pa, pb] {
                            self.grips.push(Grip { pick, pos: env.to_sheet(*view, p), kind: GripKind::Origin });
                        }
                    }
                    let v = env.to_sheet(*view, vertex);
                    let pa = env.to_sheet(*view, pa);
                    let pb = env.to_sheet(*view, pb);
                    // Extension lines along the edges (or their continuation
                    // through the vertex) out to the arc where it passes
                    // them (live D11).
                    for (p, flipped) in [(pa, *flip_a), (pb, *flip_b)] {
                        let d = [p[0] - v[0], p[1] - v[1]];
                        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                        if l < 1e-9 {
                            continue;
                        }
                        let u = [d[0] / l, d[1] / l];
                        let from = if flipped { self.style.geometry_gap } else { l + self.style.geometry_gap };
                        let to = radius + self.style.extension;
                        if to > from {
                            self.lines.push(Polyline2 { points: vec![[v[0] + u[0] * from, v[1] + u[1] * from], [v[0] + u[0] * to, v[1] + u[1] * to]], style: LineStyle::Thin, closed: false, pick });
                        }
                    }
                    let a0 = (pa[1] - v[1]).atan2(pa[0] - v[0]);
                    let mut a1 = (pb[1] - v[1]).atan2(pb[0] - v[0]);
                    if a1 < a0 {
                        a1 += std::f64::consts::TAU;
                    }
                    let arc = |g: &mut Self, from: f64, to: f64, n: usize| {
                        let points = (0..=n).map(|i| from + (to - from) * i as f64 / n as f64).map(|t| [v[0] + radius * t.cos(), v[1] + radius * t.sin()]).collect();
                        g.lines.push(Polyline2 { points, style: LineStyle::Thin, closed: false, pick });
                    };
                    // ANSI, the value inline: one that doesn't fit between the arrows sends them outside, pointing in,
                    // each with a tail as long as itself, and no arc between them (live drw-dimension-angular.dxf:
                    // 120.0° on a 0.32 in arc; as a linear dimension's, asbdt-2).
                    let (h, a_len) = (self.style.dim_text, self.style.dim_arrow);
                    let gap = self.dim_label_width(&env.text(a, a1 - a0, true, ""), h) / 2.0 + 0.65 * h;
                    let squeezed = !self.style.iso && !self.flip_arrows && text_angle.is_none() && 2.0 * gap + 2.0 * a_len > (a1 - a0) * radius;
                    let tau = std::f64::consts::TAU;
                    let mid = (a0 + a1) / 2.0 + text_angle.unwrap_or(0.0);
                    // ANSI: the value on the arc, the arc broken around it (as a linear value, live asbdt-1); ISO: above it.
                    let inline = !self.style.iso;
                    let rel = (mid - a0).rem_euclid(tau);
                    if !squeezed {
                        let half = gap / radius.max(1e-9);
                        if inline && rel <= a1 - a0 {
                            let m = a0 + rel;
                            for (from, to) in [(a0, m - half), (m + half, a1)] {
                                if to > from {
                                    arc(self, from, to, 12);
                                }
                            }
                        } else {
                            arc(self, a0, a1, 24);
                        }
                    }
                    let e0 = [v[0] + radius * a0.cos(), v[1] + radius * a0.sin()];
                    let e1 = [v[0] + radius * a1.cos(), v[1] + radius * a1.sin()];
                    if squeezed {
                        let e = a_len / radius.max(1e-9);
                        arc(self, a0 - 2.0 * e, a0 - e, 6);
                        arc(self, a1 + e, a1 + 2.0 * e, 6);
                        self.arrow(e0, [-a0.sin(), a0.cos()], 3.0);
                        self.arrow(e1, [a1.sin(), -a1.cos()], 3.0);
                    } else if self.flip_arrows {
                        // Flipped: arrows outside the arc ends pointing in, the arc runs on.
                        let ext = (self.style.dim_arrow + 3.0) / radius.max(1e-9);
                        for (from, to) in [(a0 - ext, a0), (a1, a1 + ext)] {
                            let seg: Vec<[f64; 2]> = (0..=6).map(|i| {
                                let t = from + (to - from) * i as f64 / 6.0;
                                [v[0] + radius * t.cos(), v[1] + radius * t.sin()]
                            }).collect();
                            self.lines.push(Polyline2 { points: seg, style: LineStyle::Thin, closed: false, pick });
                        }
                        self.arrow(e0, [-a0.sin(), a0.cos()], 3.0);
                        self.arrow(e1, [a1.sin(), -a1.cos()], 3.0);
                    } else if (a1 - a0) * radius > 7.0 {
                        self.arrow(e0, [a0.sin(), -a0.cos()], 3.0);
                        self.arrow(e1, [-a1.sin(), a1.cos()], 3.0);
                    }
                    // Flip nodes just inside the arc ends.
                    let k = 4.0 / radius.max(1e-9);
                    for t in [a0 + k, a1 - k] {
                        self.grips.push(Grip { pick, pos: [v[0] + radius * t.cos(), v[1] + radius * t.sin()], kind: GripKind::Handle });
                    }
                    // A label dragged past an end: the arc carried round to
                    // it from the nearer end.
                    if rel > a1 - a0 {
                        let (from, to) = if rel - (a1 - a0) <= tau - rel { (a1, a0 + rel) } else { (a0, a0 + rel - tau) };
                        // (Inline: up to the value's gap.)
                        let to = if inline { to - (to - from).signum() * gap / radius.max(1e-9) } else { to };
                        let seg: Vec<[f64; 2]> = (0..=12).map(|i| {
                            let t = from + (to - from) * i as f64 / 12.0;
                            [v[0] + radius * t.cos(), v[1] + radius * t.sin()]
                        }).collect();
                        self.lines.push(Polyline2 { points: seg, style: LineStyle::Thin, closed: false, pick });
                    }
                    let t = env.text(a, a1 - a0, true, "");
                    let at = if inline { *radius } else { radius + 3.0 };
                    // ANSI with Text alignment Align with dimension line: the value tangent to the arc (live2
                    // drawprops-1119: 225.0° turned along its arc).
                    let turn = if inline && !self.style.text_horizontal { upright(mid + std::f64::consts::FRAC_PI_2) } else { 0.0 };
                    self.dim_label([v[0] + at * mid.cos(), v[1] + at * mid.sin()], turn, 0.5, true, &t, dh, pick);
                }
                AnnotationKind::Centermark { view, center, .. } if env.covered_centermark(*view, *center) => {}
                AnnotationKind::Centermark { view, center, size, angle, arms } => {
                    let c = env.to_sheet(*view, *center);
                    let k = env.scale(*view);
                    let rot = env.rotation(*view) + angle;
                    let (u, w) = (rotate2([1.0, 0.0], rot), rotate2([0.0, 1.0], rot));
                    let end = |d: [f64; 2], i: usize| {
                        let l = (size + arms[i]) * k;
                        [c[0] + d[0] * l, c[1] + d[1] * l]
                    };
                    let ends = [end(u, 0), end(w, 1), end([-u[0], -u[1]], 2), end([-w[0], -w[1]], 3)];
                    self.lines.push(Polyline2 { points: vec![ends[2], ends[0]], style: LineStyle::Centerline, closed: false, pick });
                    self.lines.push(Polyline2 { points: vec![ends[3], ends[1]], style: LineStyle::Centerline, closed: false, pick });
                    // Selected: orange grips at the arm ends, a blue one at the center.
                    for e in ends {
                        self.grips.push(Grip { pick, pos: e, kind: GripKind::Jog });
                    }
                    self.grips.push(Grip { pick, pos: c, kind: GripKind::Origin });
                }
                AnnotationKind::Centerline { view, a: pa, b: pb, tips } => {
                    let p = env.to_sheet(*view, *pa);
                    let q = env.to_sheet(*view, *pb);
                    let ends = centerline_tips(p, q, self.style.iso, tips.map(|t| t * env.scale(*view)));
                    self.lines.push(Polyline2 { points: ends.to_vec(), style: LineStyle::Centerline, closed: false, pick });
                    // Selected: a square at each tip (drag to lengthen or shorten), a blue dot on each picked point (drag
                    // to attach it elsewhere), nothing at the middle (live 12-15 grip-drags).
                    for (tip, end) in ends.into_iter().zip([p, q]) {
                        self.grips.push(Grip { pick, pos: tip, kind: GripKind::Tip });
                        self.grips.push(Grip { pick, pos: end, kind: GripKind::Origin });
                    }
                }
                AnnotationKind::CircleCenterline { view, points } => {
                    if let Some((c, r)) = AnnotationKind::circle_centerline(points) {
                        let c = env.to_sheet(*view, c);
                        let r = r * env.scale(*view);
                        let n = 96;
                        let pts: Vec<[f64; 2]> = (0..n).map(|i| {
                            let t = i as f64 / n as f64 * std::f64::consts::TAU;
                            [c[0] + r * t.cos(), c[1] + r * t.sin()]
                        }).collect();
                        self.lines.push(Polyline2 { points: pts, style: LineStyle::Centerline, closed: true, pick });
                    }
                }
                AnnotationKind::HoleCallout { view, center, radius, leaders } => {
                    let c = env.to_sheet(*view, *center);
                    let r = radius * env.scale(*view);
                    let lines = env.hole_callout(a);
                    let h = ah;
                    let t = a.position;
                    let right = t[0] >= c[0];
                    // A 0.18 in shoulder ending at the landing (live's DXF of drw-hole-callout-palette's callout).
                    const SHOULDER: f64 = 0.18 * 25.4;
                    let shoulder = [t[0] + if right { -SHOULDER } else { SHOULDER }, t[1]];
                    // The leader runs from the shoulder's bend towards the hole's centre, its arrow along it (same DXF).
                    let d = [shoulder[0] - c[0], shoulder[1] - c[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
                    let u = [d[0] / l, d[1] / l];
                    let on = [c[0] + u[0] * r, c[1] + u[1] * r];
                    self.lines.push(Polyline2 { points: vec![on, shoulder, t], style: LineStyle::Thin, closed: false, pick });
                    self.arrow(on, [-u[0], -u[1]], 3.0);
                    // Added leaders: from the same shoulder, an arrow on each hole.
                    for ld in leaders {
                        let p = match ld.view {
                            Some(v) => env.to_sheet(v, ld.point),
                            None => ld.point,
                        };
                        self.lines.push(Polyline2 { points: vec![shoulder, p], style: LineStyle::Thin, closed: false, pick });
                        self.arrow(p, [p[0] - shoulder[0], p[1] - shoulder[1]], 3.0);
                    }
                    let widths: Vec<f64> = lines.iter().map(|s| font::text_width(&super::format::flatten_stacked(s), h)).collect();
                    let w = widths.iter().copied().fold(0.0, f64::max);
                    // The text 0.09 in past the landing, its box centred on it (live drw-hole-callout-palette's
                    // holeCallout: the box ends 2.29 mm before the textPosition, the click).
                    const GAP: f64 = 0.09 * 25.4;
                    let x0 = if right { t[0] + GAP } else { t[0] - GAP - w };
                    let n = lines.len() as f64;
                    for (i, line) in lines.iter().enumerate() {
                        // Lines stacked around the shoulder (bottom-left anchored), each centred on the widest, 5/3 h apart (live
                        // hole-types-plate-drawing: the counterbore's drill line starts 0.173 in right of its ⌴ line; pitch 0.199 in).
                        let pitch = h * 5.0 / 3.0;
                        let y = t[1] + (n - 1.0) * pitch / 2.0 - i as f64 * pitch - h * 0.5;
                        let x0 = x0 + (w - widths[i]) / 2.0;
                        match super::format::split_stacked(line) {
                            // Fit deviations stacked after the size, like a
                            // dimension's deviation tolerance.
                            (before, Some((up, lo)), after) => {
                                let hs = h * 0.65;
                                let xs = x0 + font::text_width(before, h);
                                let xa = xs + font::text_width(up, hs).max(font::text_width(lo, hs));
                                for (x, yy, hh, s) in [(x0, y, h, before), (xs, y + h * 0.5, hs, up), (xs, y - h * 0.25, hs, lo), (xa, y, h, after)] {
                                    if !s.is_empty() {
                                        self.texts.push(Text2 { pos: [x, yy], height: hh, text: s.to_string(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                                    }
                                }
                            }
                            _ => self.texts.push(Text2 { pos: [x0, y], height: h, text: line.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick }),
                        }
                    }
                }
                AnnotationKind::VirtualSharp { view, a1, b1, a2, b2 } => {
                    // Drawing properties › Construction geometry › Virtual
                    // sharps: a small cross at the intersection (Centermark,
                    // Onshape's default) or both edges extended to it.
                    if let Some(x) = AnnotationKind::line_intersection(*a1, *b1, *a2, *b2) {
                        let c = env.to_sheet(*view, x);
                        let l0 = self.lines.len();
                        if self.style.virtual_sharp_extension {
                            for (a, b) in [(*a1, *b1), (*a2, *b2)] {
                                let (a, b) = (env.to_sheet(*view, a), env.to_sheet(*view, b));
                                let d = |p: [f64; 2]| (p[0] - c[0]).hypot(p[1] - c[1]);
                                let near = if d(a) < d(b) { a } else { b };
                                self.lines.push(Polyline2 { points: vec![near, c], style: LineStyle::Thin, closed: false, pick });
                            }
                        } else {
                            let s = 1.5;
                            self.lines.push(Polyline2 { points: vec![[c[0] - s, c[1] - s], [c[0] + s, c[1] + s]], style: LineStyle::Thin, closed: false, pick });
                            self.lines.push(Polyline2 { points: vec![[c[0] - s, c[1] + s], [c[0] + s, c[1] - s]], style: LineStyle::Thin, closed: false, pick });
                        }
                        self.pens.push(PenSpan { centered: false, lines: l0..self.lines.len(), width_mm: self.style.virtual_sharp_pen, dashes: Vec::new() });
                        if let Some(rgb) = self.style.virtual_sharp_color {
                            self.colors.push(ColorSpan { lines: l0..self.lines.len(), texts: 0..0, fills: 0..0, rgb });
                        }
                    }
                }
                // Grouped callouts are drawn after the loop, at their dimension.
                AnnotationKind::Balloon { .. } if a.group.is_some() => {}
                AnnotationKind::Balloon { callout, .. } => {
                    let on = callout.on.as_ref().and_then(|o| self.attached_point(&starts, o)).map(|x| x.0);
                    self.balloon(a, a.position, env, ah, pick, on)
                }
                AnnotationKind::RevisionCallout { anchor, revision, group: None } => {
                    if let Some(label) = env.revision_label(revision) {
                        self.revision_callout(*anchor, label, ah, pick);
                    }
                }
                AnnotationKind::RevisionCallout { .. } => {}
                AnnotationKind::Weld { view, target, spec } => {
                    let map = |l: &super::Leader| match l.view {
                        Some(v) => env.to_sheet(v, l.point),
                        None => l.point,
                    };
                    let tip = match view {
                        Some(v) => env.to_sheet(*v, *target),
                        None => *target,
                    };
                    super::weld::render(self, spec, &[tip], a.position, ah * 0.75, !env.weld_ansi(), pick);
                    // Added leaders, through their nodes (help A5); their
                    // paths published for the leader menu and grips.
                    for (li, l) in spec.leaders.iter().enumerate() {
                        let t = map(l);
                        let mut points = vec![a.position];
                        points.extend(l.nodes.iter().copied());
                        points.push(t);
                        let last = points[points.len() - 2];
                        self.lines.push(Polyline2 { points: points.clone(), style: LineStyle::Thin, closed: false, pick });
                        self.arrow(t, [t[0] - last[0], t[1] - last[1]], 3.0);
                        self.leader_paths.push((a.id, li, LeaderPath { points, head: 1 }));
                    }
                }
                AnnotationKind::EdgeCondition { view, target, spec } => {
                    let to_sheet = |v: Option<ViewId>, p: [f64; 2]| v.map_or(p, |v| env.to_sheet(v, p));
                    let tip = to_sheet(*view, *target);
                    // Each shown row's sign and value in the drawing's length format (live: ".300" in inch,
                    // "0,3" in mm).
                    let values: Vec<String> = spec.shown_rows().iter().map(|r| format!("{}{}", r.sign.prefix(), env.text(a, r.value, false, "").main)).collect();
                    let ansi = env.weld_ansi();
                    super::edge_condition::render(self, spec, &values, (tip, a.position), ah, ansi, pick);
                    for (li, l) in spec.leaders.iter().enumerate() {
                        let t = to_sheet(l.view, l.point);
                        let mut points = vec![a.position];
                        points.extend(l.nodes.iter().copied());
                        points.push(t);
                        let last = points[points.len() - 2];
                        self.lines.push(Polyline2 { points: points.clone(), style: LineStyle::Thin, closed: false, pick });
                        if ansi {
                            self.arrow(t, [t[0] - last[0], t[1] - last[1]], 3.0);
                        }
                        self.leader_paths.push((a.id, li, LeaderPath { points, head: 1 }));
                    }
                }
                AnnotationKind::SurfaceFinish { anchor, value, leaders, on, spec, ext } => {
                    // On an edge: standing on it, turned square to it, on
                    // the upper / right side (Flip: the other).
                    let turn = on.as_ref().and_then(|&(view, at, dir, flip)| {
                        let p = env.to_sheet(view, at);
                        let q = env.to_sheet(view, [at[0] + dir[0], at[1] + dir[1]]);
                        let (ux, uy) = (q[0] - p[0], q[1] - p[1]);
                        let l = (ux * ux + uy * uy).sqrt();
                        if l < 1e-12 {
                            return None;
                        }
                        let mut n = [-uy / l, ux / l];
                        if n[1] < -1e-9 || (n[1].abs() <= 1e-9 && n[0] < 0.0) {
                            n = [-n[0], -n[1]];
                        }
                        if flip {
                            n = [-n[0], -n[1]];
                        }
                        Some((p, n[1].atan2(n[0]) - std::f64::consts::FRAC_PI_2))
                    });
                    let p = turn.map(|t| t.0).unwrap_or(*anchor);
                    // On an extension line: past its end the line is carried
                    // on to the symbol's tip (live request 1624).
                    if let Some((_, w0, w1, false)) = ext.as_ref().and_then(|o| self.attached_point(&starts, o)) {
                        let d = [w1[0] - w0[0], w1[1] - w0[1]];
                        let dd = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
                        let t = ((p[0] - w0[0]) * d[0] + (p[1] - w0[1]) * d[1]) / dd;
                        if !(0.0..=1.0).contains(&t) {
                            let end = if t > 1.0 { w1 } else { w0 };
                            self.lines.push(Polyline2 { points: vec![end, [w0[0] + d[0] * t, w0[1] + d[1] * t]], style: LineStyle::Thin, closed: false, pick });
                        }
                    }
                    let mark = self.mark();
                    // Leaders (Add leader) run from the symbol's point. One
                    // to a face ends in a dot and reaches the symbol through
                    // a shoulder its tip stands on (live request 1624).
                    for (li, l) in leaders.iter().enumerate() {
                        let t = l.view.map(|v| env.to_sheet(v, l.point)).unwrap_or(l.point);
                        // Through its nodes (Add node, help A5).
                        let path = |from: [f64; 2]| {
                            let mut points = vec![from];
                            points.extend(l.nodes.iter().copied());
                            points.push(t);
                            points
                        };
                        if l.dot {
                            let (s0, s1) = ([p[0] - 4.0, p[1]], [p[0] + 8.0, p[1]]);
                            let end = if t[0] > p[0] { s1 } else { s0 };
                            self.lines.push(Polyline2 { points: vec![s0, s1], style: LineStyle::Thin, closed: false, pick });
                            let points = path(end);
                            self.lines.push(Polyline2 { points: points.clone(), style: LineStyle::Thin, closed: false, pick });
                            self.leader_paths.push((a.id, li, LeaderPath { points, head: 1 }));
                            self.leader_dot(t);
                            continue;
                        }
                        let points = path(p);
                        let last = points[points.len() - 2];
                        self.lines.push(Polyline2 { points: points.clone(), style: LineStyle::Thin, closed: false, pick });
                        self.leader_paths.push((a.id, li, LeaderPath { points, head: 1 }));
                        self.arrow(t, [t[0] - last[0], t[1] - last[1]], 3.0);
                    }
                    let symbol = self.mark();
                    self.surface_finish_symbol(p, &env.expand(value), spec, ah, pick);
                    if spec.parens {
                        self.surface_finish_parens(symbol, ah, pick);
                    }
                    if let Some((_, angle)) = turn.filter(|t| t.1.abs() > 1e-9) {
                        self.rotate_since(mark, p, angle);
                    }
                }
                AnnotationKind::Gdt { anchor, frame, leaders, extra } => {
                    // The frame scales with the annotation text height; rows
                    // stack downward from the anchor row (live drawing/212–215).
                    let k = ah / 3.5;
                    let (h, rh) = (3.0 * k, 7.0 * k);
                    let cell_w = |c: &str| (font::text_width(c, h) + 3.0 * k).max(7.0 * k);
                    let rows: Vec<&Vec<String>> = std::iter::once(frame).chain(extra.rows.iter()).collect();
                    // The symbol cell: 2.5 text heights wide at least (live's PDF: 0.30 in at 0.12 in).
                    let sym_w = rows.iter().filter_map(|r| r.first()).filter(|c| c.as_str() != "Composite").map(|c| cell_w(c)).fold(2.5 * ah, f64::max);
                    // On a dimension it follows the dimension (live request 1624).
                    let frame_w = || rows.iter().map(|r| sym_w + r.iter().skip(1).filter(|c| !c.is_empty()).map(|c| cell_w(c)).sum::<f64>()).fold(0.0, f64::max);
                    let mut beside_leader = None;
                    let (x0, y) = match extra.on.as_ref().and_then(|o| Some((o, self.attached_point(&starts, &o.at)?))) {
                        // Dragged off the dimension: on its line's axis, past
                        // an end; the line runs on to the frame as a leader
                        // with an arrowhead at that end, from outside.
                        Some((o, (p, w0, w1, _))) if o.beside => {
                            let d = [w1[0] - w0[0], w1[1] - w0[1]];
                            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
                            let u = [d[0] / l, d[1] / l];
                            let q = [p[0] + u[0] * o.offset[0], p[1] + u[1] * o.offset[0]];
                            let t = ((q[0] - w0[0]) * u[0] + (q[1] - w0[1]) * u[1]) / l;
                            if t > 1.0 {
                                beside_leader = Some((q, w1));
                                (q[0], q[1] - rh / 2.0)
                            } else if t < 0.0 {
                                beside_leader = Some((q, w0));
                                (q[0] - frame_w(), q[1] - rh / 2.0)
                            } else {
                                (q[0], q[1] - rh / 2.0)
                            }
                        }
                        Some((o, (p, ..))) => {
                            let q = [p[0] + o.offset[0], p[1] + o.offset[1]];
                            if o.centered {
                                (q[0] - frame_w() / 2.0, q[1] - rh)
                            } else {
                                (q[0], q[1] - rh / 2.0)
                            }
                        }
                        None => (anchor[0], anchor[1]),
                    };
                    let mut right = x0;
                    let mut sym_top = 0usize;
                    for (ri, row) in rows.iter().enumerate() {
                        let yb = y - ri as f64 * rh;
                        // A Composite row shares the symbol cell of the row(s) above.
                        let composite = ri > 0 && row.first().is_some_and(|c| c == "Composite" || c.is_empty());
                        if !composite {
                            sym_top = ri;
                        }
                        let span = rows[sym_top..].iter().skip(1).take_while(|r| r.first().is_some_and(|c| c == "Composite" || c.is_empty())).count();
                        if !composite {
                            let yl = yb - span as f64 * rh;
                            self.lines.push(Polyline2 { points: vec![[x0, yl], [x0 + sym_w, yl], [x0 + sym_w, yb + rh], [x0, yb + rh]], style: LineStyle::Thin, closed: true, pick });
                            if let Some(sym) = row.first() {
                                self.texts.push(Text2 { pos: [x0 + sym_w / 2.0, (yl + yb + rh) / 2.0], height: h, text: sym.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                            }
                        }
                        let mut x = x0 + sym_w;
                        for cell in row.iter().skip(1).filter(|c| !c.is_empty()) {
                            let w = cell_w(cell);
                            self.lines.push(Polyline2 { points: vec![[x, yb], [x + w, yb], [x + w, yb + rh], [x, yb + rh]], style: LineStyle::Thin, closed: true, pick });
                            self.texts.push(Text2 { pos: [x + w / 2.0, yb + rh / 2.0], height: h, text: cell.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                            x += w;
                        }
                        right = right.max(x);
                        // Prefix left of the frame, suffix right of its row.
                        if let Some(p) = extra.prefix.get(ri).filter(|p| !p.is_empty()) {
                            self.texts.push(Text2 { pos: [x0 - 1.0 * k - font::text_width(p, h), yb + rh / 2.0 - h / 2.0], height: h, text: p.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                        }
                        if let Some(sfx) = extra.suffix.get(ri).filter(|p| !p.is_empty()) {
                            self.texts.push(Text2 { pos: [x + 1.0 * k, yb + rh / 2.0 - h / 2.0], height: h, text: sfx.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                        }
                    }
                    let bottom = y - (rows.len() as f64 - 1.0) * rh;
                    // Upper text above, lower text below, left-aligned.
                    if !extra.upper.is_empty() {
                        self.texts.push(Text2 { pos: [x0, y + rh + 1.0 * k], height: h, text: extra.upper.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                    }
                    if !extra.lower.is_empty() {
                        self.texts.push(Text2 { pos: [x0, bottom - 1.0 * k - h], height: h, text: extra.lower.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                    }
                    if let Some((from, end)) = beside_leader {
                        self.lines.push(Polyline2 { points: vec![from, end], style: LineStyle::Thin, closed: false, pick });
                        self.arrow(end, [end[0] - from[0], end[1] - from[1]], 3.0);
                    }
                    // Leaders leave the nearer short side of the first row through
                    // a shoulder; All around / All over add a circle (two) there.
                    let (x1, ym) = (right, y + rh / 2.0);
                    for (li, l) in leaders.iter().enumerate() {
                        let t = match l.view {
                            Some(v) => env.to_sheet(v, l.point),
                            None => l.point,
                        };
                        let to_right = t[0] > (x0 + x1) / 2.0;
                        let start = if to_right { [x1, ym] } else { [x0, ym] };
                        let sh = [start[0] + if to_right { 4.0 } else { -4.0 }, ym];
                        let leader_mark = self.mark();
                        // Through its nodes (Add node, help A5), as a note's.
                        let mut points = vec![start, sh];
                        points.extend(l.nodes.iter().copied());
                        points.push(t);
                        let last = points[points.len() - 2];
                        self.lines.push(Polyline2 { points: points.clone(), style: LineStyle::Thin, closed: false, pick });
                        self.leader_paths.push((a.id, li, LeaderPath { points, head: 2 }));
                        if l.dot {
                            self.leader_dot(t);
                        } else {
                            self.arrow(t, [t[0] - last[0], t[1] - last[1]], 3.0);
                        }
                        // Its model point lost: the leader red, a red dot at
                        // the old attach point (live request 1625).
                        if l.lost {
                            self.leader_dot(t);
                            self.color_since(leader_mark, [0xdd, 0x52, 0x28]);
                        }
                        let circle = |r: f64| (0..=24).map(|i| i as f64 / 24.0 * std::f64::consts::TAU).map(|a| [sh[0] + r * a.cos(), sh[1] + r * a.sin()]).collect::<Vec<_>>();
                        match extra.leader {
                            super::GdtLeader::Leader => {}
                            super::GdtLeader::AllAround => self.lines.push(Polyline2 { points: circle(1.2), style: LineStyle::Thin, closed: true, pick }),
                            super::GdtLeader::AllOver => {
                                self.lines.push(Polyline2 { points: circle(1.2), style: LineStyle::Thin, closed: true, pick });
                                self.lines.push(Polyline2 { points: circle(0.8), style: LineStyle::Thin, closed: true, pick });
                            }
                        }
                    }
                }
                AnnotationKind::Datum { anchor, label, on, at } => {
                    let (bw, bh) = ((font::text_width(label, ah) + 3.0).max(7.0), 7.0);
                    // On another annotation: the box follows it and the
                    // triangle sits on the line square below the box; past
                    // the end of an open line (an extension line) the line
                    // is carried on to it.
                    let (anchor, c, square) = match on.as_ref().and_then(|o| self.attached_point(&starts, o)) {
                        Some((p, w0, w1, closed)) => {
                            let c = [a.position[0] + p[0] - anchor[0], a.position[1] + p[1] - anchor[1]];
                            let d = [w1[0] - w0[0], w1[1] - w0[1]];
                            let dd = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
                            let t = ((c[0] - w0[0]) * d[0] + (c[1] - w0[1]) * d[1]) / dd;
                            let t = if closed { t.clamp(0.0, 1.0) } else { t };
                            let q = [w0[0] + d[0] * t, w0[1] + d[1] * t];
                            if !(0.0..=1.0).contains(&t) {
                                let end = if t > 1.0 { w1 } else { w0 };
                                self.lines.push(Polyline2 { points: vec![end, q], style: LineStyle::Thin, closed: false, pick });
                            }
                            let n = [-d[1] / dd.sqrt(), d[0] / dd.sqrt()];
                            let side = if (c[0] - q[0]) * n[0] + (c[1] - q[1]) * n[1] < 0.0 { -1.0 } else { 1.0 };
                            if let Some(o) = on {
                                self.hide_covered_arrows(&starts, o.ann, q, self.style.datum_size * 0.6);
                            }
                            (q, c, Some([n[0] * side, n[1] * side]))
                        }
                        None => match at {
                            Some((v, p)) => {
                                let s = env.to_sheet(*v, *p);
                                let d = [s[0] - anchor[0], s[1] - anchor[1]];
                                (s, [a.position[0] + d[0], a.position[1] + d[1]], None)
                            }
                            None => (*anchor, a.position, None),
                        },
                    };
                    self.lines.push(Polyline2 { points: vec![[c[0] - bw / 2.0, c[1] - bh / 2.0], [c[0] + bw / 2.0, c[1] - bh / 2.0], [c[0] + bw / 2.0, c[1] + bh / 2.0], [c[0] - bw / 2.0, c[1] + bh / 2.0]], style: LineStyle::Thin, closed: true, pick });
                    self.texts.push(Text2 { pos: c, height: ah, text: label.clone(), angle: 0.0, anchor: Anchor::Center, pick });
                    let d = [c[0] - anchor[0], c[1] - anchor[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                    if l > 1e-6 {
                        let u = square.unwrap_or([d[0] / l, d[1] / l]);
                        let w = [-u[1], u[0]];
                        // Datum size: the triangle's height (base 1.2 x).
                        let ds = self.style.datum_size;
                        let apex = [anchor[0] + u[0] * ds, anchor[1] + u[1] * ds];
                        self.fills.push(Fill2 { points: vec![[anchor[0] + w[0] * ds * 0.6, anchor[1] + w[1] * ds * 0.6], apex, [anchor[0] - w[0] * ds * 0.6, anchor[1] - w[1] * ds * 0.6]] });
                        // Leader from the triangle to the box's near edge
                        // (`box_exit` walks from the centre against `d`).
                        let hit = box_exit(c, bw / 2.0, bh / 2.0, u);
                        self.lines.push(Polyline2 { points: vec![apex, hit], style: LineStyle::Thin, closed: false, pick });
                    }
                    // Its triangle re-attaches by drag (not one on another annotation).
                    if on.is_none() {
                        self.grips.push(Grip { pick, pos: anchor, kind: GripKind::Origin });
                    }
                }
                AnnotationKind::OrdinateDimension { view, origin, point, horizontal } => {
                    let p = env.to_sheet(*view, *point);
                    for g in [env.to_sheet(*view, *origin), p] {
                        self.grips.push(Grip { pick, pos: g, kind: GripKind::Origin });
                    }
                    let rot = env.rotation(*view);
                    // Leader direction (perpendicular to the measured axis).
                    let n = rotate2(if *horizontal { [0.0, 1.0] } else { [1.0, 0.0] }, rot);
                    let value = if *horizontal { (point[0] - origin[0]).abs() } else { (point[1] - origin[1]).abs() };
                    let t = env.text(a, value, false, "");
                    let e = a.position;
                    let along = (e[0] - p[0]) * n[0] + (e[1] - p[1]) * n[1];
                    let sg = if along < 0.0 { -1.0 } else { 1.0 };
                    // From the point by Dimensions › Geometry gap (live drw-ordinate-dimension.dxf: 0.0625 in).
                    let gap = self.style.geometry_gap;
                    let start = [p[0] + n[0] * sg * gap, p[1] + n[1] * sg * gap];
                    let knee_t = (along - sg * 4.0).abs().min(along.abs()) * sg;
                    let knee = [p[0] + n[0] * knee_t, p[1] + n[1] * knee_t];
                    let end = e;
                    let pts = if ((end[0] - knee[0]) * n[1] - (end[1] - knee[1]) * n[0]).abs() < 0.05 { vec![start, end] } else { vec![start, knee, [end[0] - n[0] * sg * 2.0, end[1] - n[1] * sg * 2.0], end] };
                    self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: false, pick });
                    if self.style.ordinate_iso {
                        self.ordinate_circle(end, pick);
                    }
                    let mut ang = n[1].atan2(n[0]);
                    let mut halign = if sg > 0.0 { 0.0 } else { 1.0 };
                    if ang > std::f64::consts::FRAC_PI_2 + 1e-9 || ang < -std::f64::consts::FRAC_PI_2 - 1e-9 {
                        ang += std::f64::consts::PI;
                        halign = 1.0 - halign;
                    }
                    let at = [end[0] + n[0] * sg * 1.0, end[1] + n[1] * sg * 1.0];
                    self.dim_label(at, ang, halign, true, &t, dh, pick);
                }
                AnnotationKind::ChamferDimension { view, a: ca, b: cb, c: cc, d: cd } => {
                    let pa = env.to_sheet(*view, *ca);
                    let pb = env.to_sheet(*view, *cb);
                    let m = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0];
                    let u = [cb[0] - ca[0], cb[1] - ca[1]];
                    let w = [cd[0] - cc[0], cd[1] - cc[1]];
                    let (lu, lw) = ((u[0] * u[0] + u[1] * u[1]).sqrt(), (w[0] * w[0] + w[1] * w[1]).sqrt());
                    let cosang = if lu * lw > 0.0 { ((u[0] * w[0] + u[1] * w[1]) / (lu * lw)).abs().min(1.0) } else { 1.0 };
                    let dist = lu * cosang;
                    let other = lu * (1.0 - cosang * cosang).max(0.0).sqrt();
                    let ang = cosang.acos();
                    // Drawing properties › Dimensions › Chamfer content and
                    // precisions (the style is chosen when placing: Dimensions
                    // style places two leg dimensions instead).
                    let c = env.chamfer_style();
                    let is45 = (ang.to_degrees() - 45.0).abs() < 0.05;
                    // Its own (Styles panel, A64), else the drawing's.
                    let content = a.style.as_deref().and_then(|s| s.chamfer_content).unwrap_or(if is45 { c.content45 } else { c.content });
                    let mut la = a.clone();
                    if c.length_precision.is_some() {
                        la.format.precision = c.length_precision;
                    }
                    let len = |m: f64| env.text(&la, m, false, "").main;
                    let deg = format!("{}°", super::format::format_number(ang.to_degrees(), c.angle_precision.or(Some(1)), 1));
                    let mut t = env.text(a, dist, false, "");
                    t.main = match content {
                        super::ChamferContent::AngleXLength => format!("{deg} X {}", len(dist)),
                        super::ChamferContent::LengthXAngle => format!("{} X {deg}", len(dist)),
                        super::ChamferContent::LengthXLength => format!("{} X {}", len(dist), len(other)),
                        super::ChamferContent::CLength if is45 => format!("C{}", len(dist)),
                        super::ChamferContent::CLength => format!("{} X {deg}", len(dist)),
                    };
                    // Live (drawing/255z; qa DWG-CHAMFER-NOTE-LANDING): no
                    // underline: the leader ends in a short horizontal landing
                    // at the text's mid-height, the text beside it.
                    // The text centred where it was placed (live drw-dimension-chamfer-placed: placed at sheet
                    // x 110.7, read there).
                    let e = a.position;
                    let side = if e[0] < m[0] { -1.0 } else { 1.0 };
                    let end = [e[0] - side * (self.dim_label_width(&t, dh) / 2.0 + 1.0), e[1]];
                    let k = [end[0] - side * self.style.dim_arrow.max(2.0), e[1]];
                    self.lines.push(Polyline2 { points: vec![m, k, end], style: LineStyle::Thin, closed: false, pick });
                    self.arrow(m, [m[0] - k[0], m[1] - k[1]], 3.0);
                    self.dim_label(e, 0.0, 0.5, true, &t, dh, pick);
                }
                AnnotationKind::ArcLengthDimension { view, center, radius, a: pa, b: pb, mid, offset } => {
                    let c = env.to_sheet(*view, *center);
                    let (sa, sb, sm) = (env.to_sheet(*view, *pa), env.to_sheet(*view, *pb), env.to_sheet(*view, *mid));
                    let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
                    let tau = std::f64::consts::TAU;
                    let a0 = ang(sa);
                    let mut sweep = (ang(sb) - a0).rem_euclid(tau);
                    if sweep < 1e-9 {
                        sweep = tau;
                    }
                    if (ang(sm) - a0).rem_euclid(tau) > sweep {
                        sweep -= tau;
                    }
                    let r0 = radius * env.scale(*view);
                    let rr = r0 + offset.max(2.0);
                    let n = 48;
                    let pts: Vec<[f64; 2]> = (0..=n).map(|i| {
                        let t = a0 + sweep * i as f64 / n as f64;
                        [c[0] + rr * t.cos(), c[1] + rr * t.sin()]
                    }).collect();
                    self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: false, pick });
                    for (k, t) in [a0, a0 + sweep].into_iter().enumerate() {
                        let (ct, st) = (t.cos(), t.sin());
                        let (gap, ext) = (self.style.geometry_gap, self.style.extension);
                        self.lines.push(Polyline2 { points: vec![[c[0] + (r0 + gap) * ct, c[1] + (r0 + gap) * st], [c[0] + (rr + ext) * ct, c[1] + (rr + ext) * st]], style: LineStyle::Thin, closed: false, pick });
                        let tip = [c[0] + rr * ct, c[1] + rr * st];
                        let s = if (k == 0) == (sweep > 0.0) { -1.0 } else { 1.0 };
                        self.arrow(tip, [-st * s, ct * s], 3.0);
                    }
                    // The value on the dimension arc, where the click put it (live drw-dimension-arc-length-fillet s3:
                    // .247 centred on the click, its arc through it).
                    let tm = a0 + sweep / 2.0;
                    let t = env.text(a, radius * sweep.abs(), false, "⌒");
                    self.dim_label([c[0] + rr * tm.cos(), c[1] + rr * tm.sin()], 0.0, 0.5, true, &t, dh, pick);
                }
                AnnotationKind::OrdinateGroup { view, origin, points, horizontal, shifts, knees } => {
                    for p in std::iter::once(origin).chain(points.iter()) {
                        self.grips.push(Grip { pick, pos: env.to_sheet(*view, *p), kind: GripKind::Origin });
                    }
                    let rot = env.rotation(*view);
                    // u: measured axis on the sheet; n: leader direction.
                    let u = rotate2(if *horizontal { [1.0, 0.0] } else { [0.0, 1.0] }, rot);
                    let n = rotate2(if *horizontal { [0.0, 1.0] } else { [1.0, 0.0] }, rot);
                    let dot = |p: [f64; 2], d: [f64; 2]| p[0] * d[0] + p[1] * d[1];
                    let at = |s: f64, l: f64| [u[0] * s + n[0] * l, u[1] * s + n[1] * l];
                    let level = dot(a.position, n);
                    let sheet_pts: Vec<[f64; 2]> = points.iter().map(|p| env.to_sheet(*view, *p)).collect();
                    if sheet_pts.is_empty() {
                        continue;
                    }
                    let mean = sheet_pts.iter().map(|p| dot(*p, n)).sum::<f64>() / sheet_pts.len() as f64;
                    let sg = if level >= mean { 1.0 } else { -1.0 };
                    let along: Vec<f64> = sheet_pts.iter().map(|p| dot(*p, u)).collect();
                    // A value dragged sideways pushes on the ones it reaches, which jog away too (live request 1603).
                    let text_pos = ordinate_text_layout(&along, dot(env.to_sheet(*view, *origin), u), shifts, dh);
                    let mut ang = n[1].atan2(n[0]);
                    let mut halign = if sg > 0.0 { 0.0 } else { 1.0 };
                    if ang > std::f64::consts::FRAC_PI_2 + 1e-9 || ang < -std::f64::consts::FRAC_PI_2 - 1e-9 {
                        ang += std::f64::consts::PI;
                        halign = 1.0 - halign;
                    }
                    for (i, p) in points.iter().enumerate() {
                        let value = if *horizontal { (p[0] - origin[0]).abs() } else { (p[1] - origin[1]).abs() };
                        let t = env.text(a, value, false, "");
                        let (s0, s1) = (along[i], text_pos[i]);
                        let l0 = dot(sheet_pts[i], n) + sg * self.style.geometry_gap;
                        let pts = if (s1 - s0).abs() < 1e-6 {
                            vec![at(s0, l0), at(s0, level)]
                        } else {
                            // Jog: straight, slanted over to the text, straight
                            // again; the knee's round grip moves the bend along
                            // the extension line (live request 1662).
                            let k1 = level - sg * knees.get(i).copied().filter(|k| *k > 0.0).unwrap_or(ORDINATE_KNEE);
                            let k2 = level - sg * 3.0;
                            let k1 = if (k1 - l0) * sg < 0.0 { l0 } else { k1 };
                            self.grips.push(Grip { pick, pos: at(s0, k1), kind: GripKind::Jog });
                            vec![at(s0, l0), at(s0, k1), at(s1, k2), at(s1, level)]
                        };
                        let (l0, t0) = (self.lines.len(), self.texts.len());
                        self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: false, pick });
                        if self.style.ordinate_iso {
                            self.ordinate_circle(at(s1, level), pick);
                        }
                        self.dim_label(at(s1, level + sg * 1.0), ang, halign, true, &t, dh, pick);
                        self.ordinate_values.push(super::cad_objects::OrdinateValue {
                            lines: l0..self.lines.len(),
                            texts: t0..self.texts.len(),
                            origin: env.to_sheet(*view, *origin),
                            feature: sheet_pts[i],
                            leader: at(s1, level),
                            x: *horizontal,
                            value,
                        });
                    }
                }
                AnnotationKind::MaxMinDimension { view, a: pa, ra, ca, b: pb, rb, cb, offset, orientation, b_edge } => {
                    let (sa, sb) = (env.to_sheet(*view, *pa), env.to_sheet(*view, *pb));
                    let rot = env.rotation(*view);
                    let k = env.scale(*view);
                    let (dir, va) = match orientation {
                        DimOrientation::Aligned => {
                            let d = [sb[0] - sa[0], sb[1] - sa[1]];
                            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
                            let m = [pb[0] - pa[0], pb[1] - pa[1]];
                            let lm = (m[0] * m[0] + m[1] * m[1]).sqrt().max(1e-300);
                            ([d[0] / l, d[1] / l], [m[0] / lm, m[1] / lm])
                        }
                        o => {
                            let axis = if *o == DimOrientation::Horizontal { [1.0, 0.0] } else { [0.0, 1.0] };
                            (axis, rotate2(axis, -rot))
                        }
                    };
                    let m = [pb[0] - pa[0], pb[1] - pa[1]];
                    let base = m[0] * va[0] + m[1] * va[1];
                    let s = if base < 0.0 { -1.0 } else { 1.0 };
                    // Signed shift of each end along the a -> b direction.
                    let shift = |r: f64, c: ArcCondition, toward: f64| match c {
                        _ if r <= 0.0 => 0.0,
                        ArcCondition::Center => 0.0,
                        ArcCondition::Min => r * toward,
                        ArcCondition::Max => -r * toward,
                    };
                    let (da, db) = (shift(*ra, *ca, 1.0), shift(*rb, *cb, -1.0));
                    let value = base.abs() - da + db;
                    let qa = [sa[0] + dir[0] * s * da * k, sa[1] + dir[1] * s * da * k];
                    let qb = [sb[0] + dir[0] * s * db * k, sb[1] + dir[1] * s * db * k];
                    let t = env.text(a, value.abs(), false, "");
                    self.ext_edge = b_edge.map(|e| e.map(|x| env.to_sheet(*view, x)));
                    self.linear_dimension_text(qa, qb, *offset, *orientation, &t, pick);
                }
                AnnotationKind::ForeshortenedRadial { view, center, radius, angle, jog } => {
                    let c = env.to_sheet(*view, *center);
                    let r = radius * env.scale(*view);
                    let dir = [angle.cos(), angle.sin()];
                    let tip = [c[0] + dir[0] * r, c[1] + dir[1] * r];
                    let f = env.to_sheet(*view, *jog);
                    let t = env.text(a, *radius, false, "R");
                    // Live (behaviours, 10-30): the leader runs from the arrow through the text, which stays where it
                    // was, to a knee just past it; then the jog, and a leg parallel to the radius ending at `jog`.
                    let tw = self.dim_label_width(&t, dh);
                    let s_text = (tip[0] - a.position[0]) * dir[0] + (tip[1] - a.position[1]) * dir[1];
                    let leg = (s_text + tw / 2.0 + 1.5).max((r * 0.4).clamp(3.0, 12.0));
                    let q = [tip[0] - dir[0] * leg, tip[1] - dir[1] * leg];
                    let t0 = ((q[0] - f[0]) * dir[0] + (q[1] - f[1]) * dir[1]) * 0.55;
                    let b = [f[0] + dir[0] * t0.max(0.0), f[1] + dir[1] * t0.max(0.0)];
                    self.lines.push(Polyline2 { points: vec![f, b, q, tip], style: LineStyle::Thin, closed: false, pick });
                    self.arrow(tip, dir, 3.0);
                    // A short cross marks the false center.
                    let w = [-dir[1], dir[0]];
                    self.line([f[0] - w[0] * 1.5, f[1] - w[1] * 1.5], [f[0] + w[0] * 1.5, f[1] + w[1] * 1.5], LineStyle::Thin);
                    if let Some(l) = self.lines.last_mut() {
                        l.pick = pick;
                    }
                    let mut ang = dir[1].atan2(dir[0]);
                    if ang > std::f64::consts::FRAC_PI_2 + 1e-9 || ang < -std::f64::consts::FRAC_PI_2 - 1e-9 {
                        ang += std::f64::consts::PI;
                    }
                    // A value dropped inside the arc stays where the radius drew it, r/2 right of the centre (live2
                    // drw-dimension-foreshorten 11-15: the same place before, during and after); else on the leader.
                    if !self.style.iso && (a.position[0] - c[0]).hypot(a.position[1] - c[1]) < r {
                        self.dim_label([c[0] + r / 2.0, c[1]], 0.0, 0.5, true, &t, dh, pick);
                        continue;
                    }
                    let on = [tip[0] - dir[0] * s_text.max(tw / 2.0), tip[1] - dir[1] * s_text.max(tw / 2.0)];
                    let up = [-ang.sin(), ang.cos()];
                    self.dim_label([on[0] + up[0] * 1.2, on[1] + up[1] * 1.2], ang, 0.5, false, &t, dh, pick);
                }
                AnnotationKind::ForeshortenedDiameter { view, axis, edge, direct } => {
                    let (a0, a1) = (env.to_sheet(*view, axis[0]), env.to_sheet(*view, axis[1]));
                    let d = [a1[0] - a0[0], a1[1] - a0[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                    if l < 1e-9 {
                        continue;
                    }
                    let u = [d[0] / l, d[1] / l];
                    let n = [-u[1], u[0]];
                    let dot = |p: [f64; 2], q: [f64; 2]| p[0] * q[0] + p[1] * q[1];
                    let e = env.to_sheet(*view, *edge);
                    let off = dot([e[0] - a0[0], e[1] - a0[1]], n);
                    // Flipped by its grip (help foreshorten dimension: "click
                    // the grip when it shows the flip arrow to flip sides"):
                    // the other side of the axis, from the mirrored edge.
                    let (e, off) = if self.flip_arrows { ([e[0] - n[0] * 2.0 * off, e[1] - n[1] * 2.0 * off], -off) } else { (e, off) };
                    let sg = if off < 0.0 { -1.0 } else { 1.0 };
                    let t = dot([a.position[0] - a0[0], a.position[1] - a0[1]], u);
                    let on_axis = [a0[0] + u[0] * t, a0[1] + u[1] * t];
                    let pe = [on_axis[0] + n[0] * off, on_axis[1] + n[1] * off];
                    // Extension line from the edge point to the dimension line.
                    let ev = [pe[0] - e[0], pe[1] - e[1]];
                    let el = (ev[0] * ev[0] + ev[1] * ev[1]).sqrt();
                    if el > 1.0 {
                        let w = [ev[0] / el, ev[1] / el];
                        self.lines.push(Polyline2 { points: vec![[e[0] + w[0], e[1] + w[1]], [pe[0] + w[0] * 2.0, pe[1] + w[1] * 2.0]], style: LineStyle::Thin, closed: false, pick });
                    }
                    let model_off = {
                        let (m0, m1) = (axis[0], axis[1]);
                        let md = [m1[0] - m0[0], m1[1] - m0[1]];
                        let ml = (md[0] * md[0] + md[1] * md[1]).sqrt().max(1e-300);
                        ((edge[0] - m0[0]) * -md[1] / ml + (edge[1] - m0[1]) * md[0] / ml).abs()
                    };
                    let txt = env.text(a, model_off * 2.0, false, "Ø");
                    // Read from below or the right (a vertical value reads
                    // upwards: live request 1718).
                    let mut ang = n[1].atan2(n[0]);
                    if ang > std::f64::consts::FRAC_PI_2 + 1e-9 || ang < -std::f64::consts::FRAC_PI_2 + 1e-9 {
                        ang += std::f64::consts::PI;
                    }
                    let up = [-ang.sin(), ang.cos()];
                    let tw = self.dim_label_width(&txt, dh);
                    if *direct {
                        // Display as regular diameter: across the axis to the
                        // mirrored edge, both arrows, the value in the middle.
                        let far = [on_axis[0] - n[0] * off, on_axis[1] - n[1] * off];
                        self.lines.push(Polyline2 { points: vec![pe, far], style: LineStyle::Thin, closed: false, pick });
                        self.arrow(pe, [n[0] * sg, n[1] * sg], 3.0);
                        self.arrow(far, [-n[0] * sg, -n[1] * sg], 3.0);
                        let mid = [(pe[0] + on_axis[0]) / 2.0 + up[0] * 1.2, (pe[1] + on_axis[1]) / 2.0 + up[1] * 1.2];
                        self.dim_label(mid, ang, 0.5, false, &txt, dh, pick);
                    } else {
                        // Live (request 1718): one line from the edge's foot
                        // to the pointer's side, at least the value long
                        // (away from the axis when the pointer is level), one
                        // arrow at the foot pointing away from the line, the
                        // value along the line at its far end; no line to
                        // the axis.
                        let s = dot([a.position[0] - a0[0], a.position[1] - a0[1]], n);
                        let min = tw + 2.0;
                        let s_end = if (s - off).abs() >= min { s } else { off + sg * min };
                        let end = [on_axis[0] + n[0] * s_end, on_axis[1] + n[1] * s_end];
                        self.lines.push(Polyline2 { points: vec![pe, end], style: LineStyle::Thin, closed: false, pick });
                        let back = if s_end > off { -1.0 } else { 1.0 };
                        self.arrow(pe, [n[0] * back, n[1] * back], 3.0);
                        let w = [-n[0] * back, -n[1] * back];
                        let mid = [end[0] - w[0] * (tw / 2.0 + 0.5) + up[0] * 1.2, end[1] - w[1] * (tw / 2.0 + 0.5) + up[1] * 1.2];
                        self.dim_label(mid, ang, 0.5, false, &txt, dh, pick);
                    }
                    // The flip node by the arrow.
                    self.grips.push(Grip { pick, pos: [pe[0] - n[0] * sg * 4.0, pe[1] - n[1] * sg * 4.0], kind: GripKind::Handle });
                }
                AnnotationKind::DatumTarget { view, anchor, label, area } => {
                    let p = env.to_sheet(*view, *anchor);
                    let k = env.scale(*view);
                    let rot = env.rotation(*view);
                    let opts = a.target.as_deref().cloned().unwrap_or_default();
                    let size = match area {
                        DatumTargetArea::Point | DatumTargetArea::Custom | DatumTargetArea::Dot => String::new(),
                        DatumTargetArea::Circle { diameter } => env.text(a, *diameter, false, "Ø").flat(),
                        DatumTargetArea::Rectangle { width, height } => format!("{}×{}", env.text(a, *width, false, "").flat(), env.text(a, *height, false, "").flat()),
                    };
                    // Angle mode: Instance count targets spaced equally round
                    // the origin (live 1699: 4 gives A1-A4, 90° apart), each
                    // with its symbol and callout turned with it.
                    let os = opts.origin.map(|o| env.to_sheet(*view, o));
                    let turns = match os {
                        Some(_) if opts.angular => opts.instance_turns(),
                        _ => vec![0.0],
                    };
                    let turn = |q: [f64; 2], t: f64| match os {
                        Some(o) => {
                            let r = rotate2([q[0] - o[0], q[1] - o[1]], t);
                            [o[0] + r[0], o[1] + r[1]]
                        }
                        None => q,
                    };
                    // Custom: the picked region, cross-hatched dashed.
                    if matches!(area, DatumTargetArea::Custom) && opts.region.len() > 2 {
                        let pts: Vec<[f64; 2]> = opts.region.iter().map(|q| env.to_sheet(*view, *q)).collect();
                        let (std, pat) = self.style.target_hatch;
                        for l in super::sheet_sketch::hatch_pattern(&pts, std, pat, 0.6, 0.0) {
                            self.lines.push(Polyline2 { points: l.to_vec(), style: LineStyle::Hidden, closed: false, pick });
                        }
                    }
                    for (i, t) in turns.iter().enumerate() {
                        let (pi, ci) = (turn(p, *t), turn(a.position, *t));
                        let (l0, t0, f0) = (self.lines.len(), self.texts.len(), self.fills.len());
                        self.target_symbol(area, pi, k, rot, pick);
                        let li = if i == 0 { label.clone() } else { super::DatumTargetOpts::instance_label(label, i) };
                        self.target_callout(ci, pi, &li, &size, opts.style, pick);
                        // An instance off the model is red on its own (live
                        // 1699; the first target's own check reddens it all).
                        if i > 0
                            && let Some(o) = opts.origin
                            && !env.on_model(*view, {
                                let r = rotate2([anchor[0] - o[0], anchor[1] - o[1]], *t);
                                [o[0] + r[0], o[1] + r[1]]
                            })
                        {
                            self.colors.push(ColorSpan { lines: l0..self.lines.len(), texts: t0..self.texts.len(), fills: f0..self.fills.len(), rgb: OFF_MODEL_RED });
                        }
                    }
                    // Radial lines from the origin to each target.
                    if let (Some(o), true, true) = (os, opts.angular, opts.radial_lines) {
                        for t in &turns {
                            self.lines.push(Polyline2 { points: vec![o, turn(p, *t)], style: LineStyle::Thin, closed: false, pick });
                        }
                    }
                    // Its distance's Precision ▾ (k: X / Diameter distance, Y / Angle) over the drawing's.
                    let basic = |v: f64, angular: bool, symbol: &str, k: usize| {
                        let t = match opts.precisions[k] {
                            Some(p) => {
                                let mut own = a.clone();
                                own.format.precision = Some(p);
                                env.text(&own, v, angular, symbol)
                            }
                            None => env.text(a, v, angular, symbol),
                        };
                        let main = if angular && !env.trailing_zeros() { strip_angle_zeros(&t.main) } else { t.main.clone() };
                        DimText { boxed: true, main, ..t }
                    };
                    match (opts.origin, os, opts.hide_dims) {
                        // Angle (live 1699): a dashed circle through the
                        // target, its diameter across it through the target,
                        // the angle from the reference line (and with
                        // instances, their spacing "4 X 90°"), all basic.
                        (Some(o), Some(os), false) if opts.angular => {
                            let r = ((p[0] - os[0]).powi(2) + (p[1] - os[1]).powi(2)).sqrt();
                            if r > 1e-6 {
                                let circle: Vec<[f64; 2]> = (0..=72).map(|i| {
                                    let t = i as f64 / 72.0 * std::f64::consts::TAU;
                                    [os[0] + r * t.cos(), os[1] + r * t.sin()]
                                }).collect();
                                self.lines.push(Polyline2 { points: circle, style: LineStyle::Hidden, closed: false, pick });
                                let model_r = ((anchor[0] - o[0]).powi(2) + (anchor[1] - o[1]).powi(2)).sqrt();
                                self.linear_dimension_text([2.0 * os[0] - p[0], 2.0 * os[1] - p[1]], p, 0.0, DimOrientation::Aligned, &basic(model_r * 2.0, false, "Ø", 0), pick);
                                let rd = rotate2(opts.reference(), rot);
                                let mut from = rd[1].atan2(rd[0]);
                                if opts.angle_rotate {
                                    from += std::f64::consts::PI;
                                }
                                let to = (p[1] - os[1]).atan2(p[0] - os[0]);
                                let ra = r * 0.6;
                                self.lines.push(Polyline2 { points: vec![os, [os[0] + (ra + 3.0) * from.cos(), os[1] + (ra + 3.0) * from.sin()]], style: LineStyle::Thin, closed: false, pick });
                                self.target_angle(os, ra, from, to, &basic(opts.measured_angle(*anchor, o), true, "", 1), pick);
                                if turns.len() > 1 {
                                    let step = std::f64::consts::TAU / turns.len() as f64;
                                    let mut one = env.text(a, step, true, "");
                                    if !env.trailing_zeros() {
                                        one.main = strip_angle_zeros(&one.main);
                                    }
                                    let t = DimText { main: format!("{} X {}", turns.len(), one.main), boxed: true, ..one };
                                    let t1 = to + turns[1];
                                    self.target_angle(os, r * 0.85, to.min(t1), to.max(t1), &t, pick);
                                }
                            }
                        }
                        // Length: both from the origin to the target, on the
                        // origin's sides (live 1699: a target up and right of
                        // its origin gets "40" along the bottom and "30" on
                        // the left).
                        // A target straight above (or beside) its origin: the one dimension on the line through
                        // both, its text on it (live drw-datum-target-hide-dim: "10" centred on the part's edge).
                        (Some(o), Some(os), false) => {
                            let (dx, dy) = ((anchor[0] - o[0]).abs(), (anchor[1] - o[1]).abs());
                            if dx > 1e-9 {
                                let level = if dy <= 1e-9 { os[1] } else if p[1] >= os[1] { os[1] - 8.0 } else { os[1] + 8.0 };
                                self.linear_dimension_text(os, p, level - os[1].max(p[1]), DimOrientation::Horizontal, &basic(dx, false, "", 0), pick);
                            }
                            if dy > 1e-9 {
                                let level = if dx <= 1e-9 { os[0] } else if p[0] >= os[0] { os[0] - 8.0 } else { os[0] + 8.0 };
                                self.linear_dimension_text(os, p, level - os[0].max(p[0]), DimOrientation::Vertical, &basic(dy, false, "", 1), pick);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // Other overridden dimensions' values are underlined too (D39).
        for (k, &(a, t0, _, _)) in starts.iter().enumerate() {
            let t1 = starts.get(k + 1).map(|s| s.1).unwrap_or(self.texts.len());
            if a.kind.is_dimension() && a.format.value.is_some() && t0 < t1 && !self.overridden.contains(&t0) {
                self.overridden.push(t0);
            }
        }
        self.in_dim = false;
        self.flip_arrows = false;
        self.text_along = None;
        (self.jogs, self.cuts) = ([None; 2], Vec::new());
        self.style = base;
        // Dimension and annotation colors (construction geometry keeps ink).
        let end = self.mark();
        for (k, &(a, t0, l0, f0)) in starts.iter().enumerate() {
            let construction = matches!(a.kind, AnnotationKind::Centermark { .. } | AnnotationKind::Centerline { .. } | AnnotationKind::CircleCenterline { .. } | AnnotationKind::VirtualSharp { .. });
            let mut ts = self.style.type_style(&a.kind);
            if let AnnotationKind::Note { style, .. } = &a.kind {
                // The note's own color and font come first.
                ts.color = style.color.or(ts.color);
                ts.font = style.font.clone().or(ts.font);
            }
            let own = a.style.as_deref();
            let c = own.and_then(|s| s.color).or(if a.sketch_dim.is_some() { self.style.sketch_dim_color.or(self.style.dim_color) } else if a.kind.is_dimension() { self.style.dim_color } else if construction { None } else { ts.color.or(self.style.ann_color) });
            let (l1, t1, f1) = starts.get(k + 1).map(|s| (s.2, s.1, s.3)).unwrap_or(end);
            if f1 > f0 {
                self.annotation_fills.push((a.id, f0..f1));
            }
            if !a.layer.is_drawing() {
                self.layers.push(LayerSpan { lines: l0..l1, texts: t0..t1, fills: f0..f1, layer: a.layer });
            }
            let font = own.and_then(|s| s.font.clone()).or(if a.kind.is_dimension() { self.style.dim_font.clone() } else if construction { None } else { ts.font.or_else(|| self.style.ann_font.clone()) });
            if let Some(font) = font {
                self.fonts.push(FontSpan { texts: t0..t1, font });
            }
            if let Some(c) = c {
                self.colors.push(ColorSpan { lines: l0..l1, texts: t0..t1, fills: f0..f1, rgb: c });
            }
            if matches!(a.kind, AnnotationKind::RevisionCallout { group: None, .. }) {
                self.revision_spans(l0..l1, t0..t1);
            }
        }
        self.add_cad_objects(&starts, end, env);
        // Callouts grouped with a dimension: at the upper right of its text.
        let (tn, ln) = (self.texts.len(), self.lines.len());
        let corner = |g: &Self, id: u64| {
            let k = starts.iter().position(|s| s.0.id == id)?;
            let (t0, t1) = (starts[k].1, starts.get(k + 1).map(|s| s.1).unwrap_or(tn));
            let pts: Vec<[f64; 2]> = g.texts[t0..t1].iter().flat_map(super::font::text_box).collect();
            (!pts.is_empty()).then(|| [pts.iter().map(|p| p[0]).fold(f64::MIN, f64::max), pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max)])
        };
        let grouped: Vec<([f64; 2], String, u32)> = sheet
            .annotations
            .iter()
            .filter_map(|a| match &a.kind {
                AnnotationKind::RevisionCallout { anchor, revision, group: Some(g) } => {
                    let c = corner(self, *g).unwrap_or([0.0, 0.0]);
                    Some(([c[0] + anchor[0], c[1] + anchor[1]], env.revision_label(revision)?, (a.id & 0xFFFF_FFFF) as u32))
                }
                _ => None,
            })
            .collect();
        let grouped_balloons: Vec<(&Annotation, [f64; 2])> = sheet
            .annotations
            .iter()
            .filter(|a| matches!(a.kind, AnnotationKind::Balloon { .. }))
            .filter_map(|a| {
                let c = corner(self, a.group?).unwrap_or([0.0, 0.0]);
                Some((a, [c[0] + a.position[0], c[1] + a.position[1]]))
            })
            .collect();
        let m = self.mark();
        let ah0 = self.style.ann_text;
        for (p, label, pick) in grouped {
            self.revision_callout(p, label, ah0, pick);
        }
        let revisions_end = self.mark();
        for (a, c) in grouped_balloons {
            let ah = self.style.type_style(&a.kind).height.unwrap_or(ah0);
            self.balloon(a, c, env, ah, (a.id & 0xFFFF_FFFF) as u32, None);
        }
        if let Some(c) = self.style.ann_color {
            self.color_since(m, c);
        }
        self.revision_spans(m.0..revisions_end.0, m.1..revisions_end.1);
        // (Inspection bubbles measure the annotations' own geometry only.)
        if let Some(style) = env.inspection_style() {
            for (k, &(a, t0, l0, _)) in starts.iter().enumerate() {
                let Some(n) = a.inspection else { continue };
                let (t1, l1) = starts.get(k + 1).map(|s| (s.1, s.2)).unwrap_or((tn, ln));
                let mut pts: Vec<[f64; 2]> = self.texts[t0..t1].iter().flat_map(super::font::text_box).collect();
                if pts.is_empty() {
                    pts = self.lines[l0..l1].iter().flat_map(|l| l.points.iter().copied()).collect();
                }
                let at = if pts.is_empty() { a.position } else { [pts.iter().map(|p| p[0]).fold(f64::MAX, f64::min), pts.iter().map(|p| p[1]).fold(f64::MIN, f64::max)] };
                let own = InspectionStyle { shape: a.inspection_shape.unwrap_or(style.shape), chars: a.inspection_chars.unwrap_or(style.chars), text_height: a.inspection_height.unwrap_or(style.text_height), ..style.clone() };
                self.inspection_bubble(at, n, &own, inspection_pick(a.id));
            }
        }
    }

    /// Note text at its top-left corner: plain runs and stacked fractions
    /// (numerator over denominator, with or without a bar).
    fn note_text(&mut self, pos: [f64; 2], h: f64, text: &str, pick: u32) {
        use super::note::{FRACTION_SCALE, Seg};
        let mut x = pos[0];
        for seg in super::note::segments(text) {
            match seg {
                Seg::Text(t) => {
                    let w = font::text_width(&t, h);
                    self.texts.push(Text2 { pos: [x, pos[1]], height: h, text: t, angle: 0.0, anchor: Anchor::TopLeft, pick });
                    x += w;
                }
                Seg::Fraction { num, den, bar } => {
                    let fh = h * FRACTION_SCALE;
                    let w = font::text_width(&num, fh).max(font::text_width(&den, fh));
                    let cx = x + h * 0.1 + w / 2.0;
                    self.texts.push(Text2 { pos: [cx, pos[1] + h * 0.15 - fh], height: fh, text: num, angle: 0.0, anchor: Anchor::BottomCenter, pick });
                    self.texts.push(Text2 { pos: [cx, pos[1] - h * 0.55 - fh], height: fh, text: den, angle: 0.0, anchor: Anchor::BottomCenter, pick });
                    if bar {
                        self.lines.push(Polyline2 { points: vec![[x + h * 0.05, pos[1] - h * 0.5], [x + h * 0.15 + w, pos[1] - h * 0.5]], style: LineStyle::Thin, closed: false, pick });
                    }
                    x += w + h * 0.2;
                }
                // Diagonal: the numerator raised, a slash, the denominator
                // on the baseline, all small (help A13).
                Seg::Diagonal { num, den } => {
                    let fh = h * FRACTION_SCALE;
                    let (wn, base) = (font::text_width(&num, fh), pos[1] - h);
                    let x0 = x + h * 0.05;
                    self.texts.push(Text2 { pos: [x0, base + h * 0.45], height: fh, text: num.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                    self.lines.push(Polyline2 { points: vec![[x0 + wn - h * 0.05, base], [x0 + wn + h * 0.25, base + h]], style: LineStyle::Thin, closed: false, pick });
                    self.texts.push(Text2 { pos: [x0 + wn + h * 0.25, base], height: fh, text: den.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
                    x += super::note::diagonal_width(&num, &den, h);
                }
            }
        }
    }

    /// A flag-note flag around a list designator (text top-left at `pos`):
    /// its size fits `flag_chars` characters.
    fn flag(&mut self, pos: [f64; 2], h: f64, designator: &str, style: &super::note::NoteStyle, _item: usize, pick: u32) {
        use super::note::FlagShape;
        let w = font::text_width(designator, h).max(font::text_width(&"0".repeat(style.flag_chars.max(1) as usize), h));
        let c = [pos[0] + font::text_width(designator, h) / 2.0, pos[1] - h / 2.0];
        let r = w / 2.0 + h * 0.5;
        let ring = |r: f64, n: usize, a0: f64| -> Vec<[f64; 2]> { (0..n).map(|i| a0 + i as f64 / n as f64 * std::f64::consts::TAU).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect() };
        let pts: Vec<[f64; 2]> = match style.flag_shape {
            FlagShape::None => return,
            FlagShape::Underline => {
                self.lines.push(Polyline2 { points: vec![[c[0] - r, c[1] - r * 0.8], [c[0] + r, c[1] - r * 0.8]], style: LineStyle::Thin, closed: false, pick });
                return;
            }
            FlagShape::Triangle => vec![[c[0] - r * 1.2, c[1] - r * 0.7], [c[0] + r * 1.2, c[1] - r * 0.7], [c[0], c[1] + r * 1.3]],
            FlagShape::Rectangle => vec![[c[0] - r, c[1] - r * 0.8], [c[0] + r, c[1] - r * 0.8], [c[0] + r, c[1] + r * 0.8], [c[0] - r, c[1] + r * 0.8]],
            FlagShape::Flag => vec![[c[0] - r, c[1] - r * 0.8], [c[0] + r, c[1] - r * 0.8], [c[0] + r + r * 0.6, c[1]], [c[0] + r, c[1] + r * 0.8], [c[0] - r, c[1] + r * 0.8]],
            FlagShape::Diamond => vec![[c[0] - r * 1.3, c[1]], [c[0], c[1] - r * 1.3], [c[0] + r * 1.3, c[1]], [c[0], c[1] + r * 1.3]],
            FlagShape::Hexagon => ring(r * 1.15, 6, 0.0),
            FlagShape::Octagon => ring(r * 1.1, 8, std::f64::consts::PI / 8.0),
            FlagShape::Circle => ring(r, 32, 0.0),
            FlagShape::DoubleCircle => {
                self.lines.push(Polyline2 { points: ring(r * 1.2, 32, 0.0), style: LineStyle::Thin, closed: true, pick });
                ring(r, 32, 0.0)
            }
            FlagShape::SquareCircle => {
                let q = r * 1.15;
                self.lines.push(Polyline2 { points: vec![[c[0] - q, c[1] - q], [c[0] + q, c[1] - q], [c[0] + q, c[1] + q], [c[0] - q, c[1] + q]], style: LineStyle::Thin, closed: true, pick });
                ring(r, 32, 0.0)
            }
        };
        self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: true, pick });
    }

    /// A callout (balloon) centered at `c`: the circle, its leader to the
    /// anchor (`on`: the point on the dimension it is attached to) with a
    /// dot on the part, and its text.
    fn balloon(&mut self, a: &Annotation, c: [f64; 2], env: &dyn AnnotationEnv, ah: f64, pick: u32, on: Option<[f64; 2]>) {
        use super::CalloutBorder as B;
        let AnnotationKind::Balloon { view, anchor, text, callout: cs } = &a.kind else { return };
        let h = cs.height.unwrap_or(ah);
        let p = on.unwrap_or_else(|| env.to_sheet(*view, *anchor));
        // The callout and its stacked callouts: the same size, one gap apart.
        let mut items = vec![env.balloon_text(a, text)];
        items.extend(cs.stacked.iter().map(|st| env.stacked_text(a, st)));
        let line = |main: &str| format!("{}{main}{}", cs.left, cs.right);
        let widest_main = items.iter().map(|m| font::text_width(&line(m), h)).fold(0.0f64, f64::max);
        // Border size: characters (Tight Fit = the text). An empty field's "----" doesn't widen it (live2
        // feel/callout-geom.json: a 2-character hexagon round "----" is 1.5 h out).
        let sized = items.iter().filter(|m| m.as_str() != "----").map(|m| font::text_width(&line(m), h)).fold(0.0f64, f64::max);
        let w = if cs.chars == 0 { widest_main } else { sized.max(cs.chars as f64 * h * 0.6) };
        let split = cs.border == B::SplitCircle;
        let (rx, ry) = callout_extent(cs.border, w, h);
        let step = self.style.callout_stack.step([c[0] - p[0], c[1] - p[1]]);
        let pitch = if step[0] != 0.0 { 2.0 * rx } else { 2.0 * ry } + self.style.callout_stack_gap;
        let just = self.style.callout_justify;
        let leader_left = p[0] < c[0];
        for (k, item) in items.iter().enumerate() {
            let ck = [c[0] + step[0] * pitch * k as f64, c[1] + step[1] * pitch * k as f64];
            let mut outlines = callout_outlines(cs.border, ck, rx, ry);
            if split {
                outlines.push((vec![[ck[0] - rx, ck[1]], [ck[0] + rx, ck[1]]], false));
            }
            // Live (drw-callout-shape-hexagon's DXF and PDF): the border goes with the callout's text, on
            // ANNOTATION_TEXT at 0.25 mm; only the leader is on ANNOTATION_LINES.
            let l0 = self.lines.len();
            for (pts, closed) in outlines {
                self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed, pick });
            }
            if self.lines.len() > l0 {
                let lines = l0..self.lines.len();
                self.cad.push(super::cad_layers::CadSpan { lines: lines.clone(), texts: 0..0, fills: 0..0, layer: super::cad_layers::CadLayer::AnnotationText });
                self.pens.push(PenSpan { centered: false, lines, width_mm: TEXT_LINE_PEN_MM, dashes: Vec::new() });
            }
            // The callout data (left + main + right) in the middle, justified
            // in the widest row; a split circle has it in the top half and the
            // text below in the bottom half.
            let main = line(item);
            let x_of = |t: &str| {
                let tw = font::text_width(t, h);
                ck[0] - widest_main / 2.0 + (widest_main - tw) * just.frac(cs.border != B::None, leader_left)
            };
            let mid_y = if split { ck[1] + ry * 0.45 } else { ck[1] };
            self.texts.push(Text2 { pos: [x_of(&main), mid_y - h / 2.0], height: h, text: main.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
            // Texts above / below: outside the border, centred (a split
            // circle keeps the text below inside its bottom half).
            let gap = h * 0.4;
            let centred = |t: &str| ck[0] - font::text_width(t, h) / 2.0;
            if !cs.above.is_empty() {
                let y = if cs.border == B::None { ck[1] + h * 0.9 } else { ck[1] + ry + gap };
                self.texts.push(Text2 { pos: [centred(&cs.above), y], height: h, text: cs.above.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
            }
            if !cs.below.is_empty() {
                let y = if split { ck[1] - ry * 0.45 - h / 2.0 } else if cs.border == B::None { ck[1] - h * 1.9 } else { ck[1] - ry - gap - h };
                self.texts.push(Text2 { pos: [centred(&cs.below), y], height: h, text: cs.below.clone(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
            }
        }
        // The leader from the first callout to the part: an arrow on an edge,
        // a dot on a face. Border None: a short shoulder at the middle row.
        // Leaders added with Add leader end in an arrow; each runs through
        // its nodes, from the border or from a node of an earlier leader.
        let all = cs.all_leaders(*view, *anchor);
        for (i, ld) in all.iter().enumerate() {
            if i == 0 && cs.free {
                continue;
            }
            let p = if i == 0 { p } else { ld.view.map(|v| env.to_sheet(v, ld.point)).unwrap_or(ld.point) };
            let next = ld.nodes.first().copied().unwrap_or(p);
            let start = match ld.start {
                super::LeaderStart::Node(j, n) if j < i && (j > 0 || !cs.free) && n < all[j].nodes.len() => all[j].nodes[n],
                _ if cs.border == B::None => {
                    let left = next[0] < c[0];
                    let sx = if left { c[0] - w / 2.0 - h * 0.3 } else { c[0] + w / 2.0 + h * 0.3 };
                    let shoulder = [sx + if left { -h * 1.2 } else { h * 1.2 }, c[1]];
                    self.lines.push(Polyline2 { points: vec![[sx, c[1]], shoulder], style: LineStyle::Thin, closed: false, pick });
                    shoulder
                }
                // Live2 feel/callout-geom.json: a hexagon's leader leaves from its side vertex, a flag's from the middle
                // of its side (the point on the right).
                _ if matches!(cs.border, B::Hexagon | B::Flag) => {
                    if next[0] < c[0] {
                        [c[0] - rx, c[1]]
                    } else {
                        [c[0] + rx + if cs.border == B::Flag { ry } else { 0.0 }, c[1]]
                    }
                }
                _ => {
                    let d = [next[0] - c[0], next[1] - c[1]];
                    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
                    let u = [d[0] / l, d[1] / l];
                    let r = match cs.border {
                        B::Circle | B::DoubleCircle | B::SplitCircle | B::Octagon | B::Triangle => rx,
                        B::SquareCircle => rx * 1.08 / u[0].abs().max(u[1].abs()).max(1e-9),
                        B::Rectangle | B::Flag | B::Underline => (rx / u[0].abs().max(1e-9)).min(ry / u[1].abs().max(1e-9)),
                        // The ellipse through the shape's extremes.
                        _ => rx * ry / (rx * u[1]).hypot(ry * u[0]).max(1e-9),
                    };
                    [c[0] + u[0] * r, c[1] + u[1] * r]
                }
            };
            let mut points = vec![start];
            points.extend(ld.nodes.iter().copied());
            points.push(p);
            let last = points[points.len() - 2];
            self.lines.push(Polyline2 { points: points.clone(), style: LineStyle::Thin, closed: false, pick });
            self.leader_paths.push((a.id, i, LeaderPath { points, head: 1 }));
            if i == 0 && cs.on_face {
                self.fills.push(Fill2 { points: (0..8).map(|i| {
                    let t = i as f64 / 8.0 * std::f64::consts::TAU;
                    [p[0] + 0.6 * t.cos(), p[1] + 0.6 * t.sin()]
                }).collect() });
            } else {
                self.arrow(p, [p[0] - last[0], p[1] - last[1]], 3.0);
            }
        }
    }

    /// A datum target's symbol at `p` (sheet): ✕ (Point), a filled dot (Dot;
    /// Custom: a small one where its leader ends, live 1699), or the
    /// hatched circle / rectangle of its size (`k` sheet mm per view unit,
    /// the view turned `rot`).
    fn target_symbol(&mut self, area: &DatumTargetArea, p: [f64; 2], k: f64, rot: f64, pick: u32) {
        let dot = |me: &mut Self, r: f64| {
            let pts: Vec<[f64; 2]> = (0..16).map(|i| {
                let t = i as f64 / 16.0 * std::f64::consts::TAU;
                [p[0] + r * t.cos(), p[1] + r * t.sin()]
            }).collect();
            for i in 1..pts.len() - 1 {
                me.fills.push(Fill2 { points: vec![pts[0], pts[i], pts[i + 1]] });
            }
        };
        match area {
            // Live (drw-datum-target, ANSI): the cross 0.708 text heights each way, at 14 plot units (1.68 pt).
            DatumTargetArea::Point => {
                let (e, l0) = (0.708 * self.style.dim_text, self.lines.len());
                for d in [[1.0, 1.0], [1.0, -1.0]] {
                    self.lines.push(Polyline2 { points: vec![[p[0] - d[0] * e, p[1] - d[1] * e], [p[0] + d[0] * e, p[1] + d[1] * e]], style: LineStyle::Visible, closed: false, pick });
                }
                self.pens.push(PenSpan { centered: false, lines: l0..self.lines.len(), width_mm: TARGET_CROSS_PEN_MM, dashes: Vec::new() });
            }
            DatumTargetArea::Dot => dot(self, 0.7),
            DatumTargetArea::Custom => dot(self, 0.45),
            DatumTargetArea::Circle { diameter } => {
                let r = diameter / 2.0 * k;
                let pts: Vec<[f64; 2]> = (0..48).map(|i| {
                    let t = i as f64 / 48.0 * std::f64::consts::TAU;
                    [p[0] + r * t.cos(), p[1] + r * t.sin()]
                }).collect();
                self.target_hatch(&pts, pick);
                self.lines.push(Polyline2 { points: pts, style: LineStyle::Centerline, closed: true, pick });
            }
            DatumTargetArea::Rectangle { width, height } => {
                let (hx, hy) = (rotate2([width / 2.0 * k, 0.0], rot), rotate2([0.0, height / 2.0 * k], rot));
                let c = |sx: f64, sy: f64| [p[0] + hx[0] * sx + hy[0] * sy, p[1] + hx[1] * sx + hy[1] * sy];
                let pts = vec![c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
                self.target_hatch(&pts, pick);
                self.lines.push(Polyline2 { points: pts, style: LineStyle::Centerline, closed: true, pick });
            }
        }
    }

    /// A datum target's callout bubble at `c` (size above the divider, the
    /// label below) with its leader to the target at `p`, and the pointer
    /// of the moveable styles.
    fn target_callout(&mut self, c: [f64; 2], p: [f64; 2], label: &str, size: &str, style: super::TargetStyle, pick: u32) {
        // Live (drw-datum-target's DXF, ANSI, text 0.12 in): the bubble 1.62 text heights round, its halves' texts
        // 2/3 of one above and below the middle, the bubble and its divider on ANNOTATION_LINES.
        let h = self.style.dim_text;
        let r = 1.62 * h;
        let half = h * 2.0 / 3.0;
        let pts = (0..40).map(|i| {
            let t = i as f64 / 40.0 * std::f64::consts::TAU;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        });
        let l0 = self.lines.len();
        self.lines.push(Polyline2 { points: pts.collect(), style: LineStyle::Thin, closed: true, pick });
        self.lines.push(Polyline2 { points: vec![[c[0] - r, c[1]], [c[0] + r, c[1]]], style: LineStyle::Thin, closed: false, pick });
        self.cad.push(super::cad_layers::CadSpan { lines: l0..self.lines.len(), texts: 0..0, fills: 0..0, layer: super::cad_layers::CadLayer::AnnotationLines });
        self.texts.push(Text2 { pos: [c[0], c[1] - half], height: h, text: label.to_string(), angle: 0.0, anchor: Anchor::Center, pick });
        // (No size: live writes the top half's empty text.)
        if size.is_empty() {
            self.texts.push(Text2 { pos: [c[0], c[1] + half], height: h, text: String::new(), angle: 0.0, anchor: Anchor::Center, pick });
        }
        if !size.is_empty() && style.outside() {
            // Live request 1735: a dot in the top half, the size outside on
            // a short leader with a shoulder, up-right (rotational: up-left).
            let dot = [c[0], c[1] + half];
            let pts: Vec<[f64; 2]> = (0..12).map(|i| {
                let t = i as f64 / 12.0 * std::f64::consts::TAU;
                [dot[0] + 0.45 * t.cos(), dot[1] + 0.45 * t.sin()]
            }).collect();
            for i in 1..pts.len() - 1 {
                self.fills.push(Fill2 { points: vec![pts[0], pts[i], pts[i + 1]] });
            }
            let sx = if style.moveable() == Some(false) { -1.0 } else { 1.0 };
            let knee = [c[0] + sx * (r + 1.0), c[1] + r + 1.0];
            let end = [knee[0] + sx * 2.0, knee[1]];
            self.lines.push(Polyline2 { points: vec![dot, knee, end], style: LineStyle::Thin, closed: false, pick });
            let w = font::text_width(size, h);
            let x = if sx > 0.0 { end[0] + 0.8 } else { end[0] - 0.8 - w };
            self.texts.push(Text2 { pos: [x, knee[1] - 1.4], height: h, text: size.to_string(), angle: 0.0, anchor: Anchor::BottomLeft, pick });
        } else if !size.is_empty() {
            let h = (2.4f64).min(8.5 / font::text_width(size, 1.0).max(1e-9));
            self.texts.push(Text2 { pos: [c[0], c[1] + half], height: h, text: size.to_string(), angle: 0.0, anchor: Anchor::Center, pick });
        }
        let d = [p[0] - c[0], p[1] - c[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l > r + 0.5 {
            self.lines.push(Polyline2 { points: vec![[c[0] + d[0] / l * r, c[1] + d[1] / l * r], p], style: LineStyle::Thin, closed: false, pick });
        }
        // Moveable styles: a pointer on the bubble (horizontal, or turned
        // toward the target).
        if let (Some(horizontal), true) = (style.moveable(), l > 1e-9) {
            let u = if horizontal { [if d[0] < 0.0 { -1.0 } else { 1.0 }, 0.0] } else { [d[0] / l, d[1] / l] };
            let n = [-u[1], u[0]];
            let tip = [c[0] + u[0] * (r + 2.5), c[1] + u[1] * (r + 2.5)];
            let s1 = [c[0] + u[0] * r * 0.6 + n[0] * r * 0.8, c[1] + u[1] * r * 0.6 + n[1] * r * 0.8];
            let s2 = [c[0] + u[0] * r * 0.6 - n[0] * r * 0.8, c[1] + u[1] * r * 0.6 - n[1] * r * 0.8];
            self.lines.push(Polyline2 { points: vec![s1, tip, s2], style: LineStyle::Thin, closed: false, pick });
        }
    }

    /// A datum target's angle (Angle mode): the arc of radius `r` round
    /// `c` from angle `from` to `to` (the shorter way), arrows at both ends
    /// when there is room, and the value `t` outside its middle.
    fn target_angle(&mut self, c: [f64; 2], r: f64, from: f64, to: f64, t: &DimText, pick: u32) {
        let tau = std::f64::consts::TAU;
        let mut sweep = (to - from).rem_euclid(tau);
        let (mut a0, mut a1) = (from, from + sweep);
        if sweep > std::f64::consts::PI {
            sweep = tau - sweep;
            (a0, a1) = (to, to + sweep);
        }
        let pts: Vec<[f64; 2]> = (0..=24).map(|i| {
            let t = a0 + (a1 - a0) * i as f64 / 24.0;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        }).collect();
        self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: false, pick });
        if sweep * r > 7.0 {
            self.arrow([c[0] + r * a0.cos(), c[1] + r * a0.sin()], [a0.sin(), -a0.cos()], 3.0);
            self.arrow([c[0] + r * a1.cos(), c[1] + r * a1.sin()], [-a1.sin(), a1.cos()], 3.0);
        }
        let mid = (a0 + a1) / 2.0;
        let h = self.style.dim_text;
        self.dim_label([c[0] + (r + 3.0) * mid.cos(), c[1] + (r + 3.0) * mid.sin()], 0.0, 0.5, true, t, h, pick);
    }

    /// A datum target area's hatch (Drawing properties › Datums › Target
    /// hatch pattern).
    fn target_hatch(&mut self, area: &[[f64; 2]], pick: u32) {
        let (std, pat) = self.style.target_hatch;
        for l in super::sheet_sketch::hatch_pattern(area, std, pat, 0.6, 0.0) {
            self.lines.push(Polyline2 { points: l.to_vec(), style: LineStyle::Thin, closed: false, pick });
        }
    }

    /// A revision callout centred on `p`: Revision tables › Revision
    /// callouts' border (Triangle: equilateral, base below the label), at
    /// least its fit's characters wide, and text height.
    fn revision_callout(&mut self, p: [f64; 2], label: String, ah: f64, pick: u32) {
        let rc = &self.style.revision_callout;
        let (shape, chars, h) = (rc.shape, rc.chars, rc.text.height.unwrap_or(ah));
        let tw = font::text_width(&label, h);
        let w = if chars == 0 { tw } else { tw.max(chars as f64 * h * 0.6) };
        if shape == super::CalloutBorder::Triangle {
            let s = if chars == 0 { w + h * 2.4 } else { (w + h * 2.4).max(h * 3.2) };
            let th = s * 0.866;
            let y0 = p[1] - th / 3.0;
            self.lines.push(Polyline2 { points: vec![[p[0] - s / 2.0, y0], [p[0] + s / 2.0, y0], [p[0], y0 + th]], style: LineStyle::Thin, closed: true, pick });
        } else {
            let (rx, ry) = callout_extent(shape, w, h);
            for (points, closed) in callout_outlines(shape, p, rx, ry) {
                self.lines.push(Polyline2 { points, style: LineStyle::Thin, closed, pick });
            }
        }
        self.texts.push(Text2 { pos: p, height: h, text: label, angle: 0.0, anchor: Anchor::Center, pick });
    }

    /// Revision callouts' font, Bold / Italic and colour on a callout's
    /// lines and texts (over the annotations' own).
    fn revision_spans(&mut self, lines: std::ops::Range<usize>, texts: std::ops::Range<usize>) {
        let rc = &self.style.revision_callout;
        if rc.font.is_some() || rc.text.bold || rc.text.italic {
            let family = rc.font.as_ref().or(self.style.ann_font.as_ref()).map_or(DRAWING_DEFAULT_FONT, |f| f.family.as_str()).to_string();
            let font = TextFont { family, bold: rc.text.bold, italic: rc.text.italic };
            self.fonts.push(FontSpan { texts: texts.clone(), font });
        }
        if let Some(rgb) = rc.text.color {
            self.colors.push(ColorSpan { lines, texts, fills: 0..0, rgb });
        }
    }

    /// Width (mm) of a dimension label's value, its fraction stacked when it has one.
    pub fn dim_main_width(&self, t: &DimText, h: f64) -> f64 {
        match t.fraction.then(|| super::format::split_fraction(&t.main)).flatten() {
            Some((before, num, den, after)) => {
                let wb = font::text_width(before, h);
                wb + if before.ends_with(|c: char| c.is_ascii_digit()) { FRACTION_GAP * h } else { 0.0 } + font::text_width(num, h).max(font::text_width(den, h)) + font::text_width(after, h)
            }
            None => font::text_width(&t.main, h),
        }
    }

    /// The value at `[x, base]` (its baseline's start) in label coordinates (`loc`), its fraction stacked: numerator and denominator
    /// at the text's height either side of a rule through the middle of the whole number (live numfmt-1118: 2 px
    /// either side of the rule at a 12 px text height, 1–2 px after the whole number).
    fn dim_main(&mut self, t: &DimText, [x, base]: [f64; 2], h: f64, angle: f64, loc: &dyn Fn(f64, f64) -> [f64; 2], pick: u32) {
        let Some((before, num, den, after)) = t.fraction.then(|| super::format::split_fraction(&t.main)).flatten() else {
            self.texts.push(Text2 { pos: loc(x, base), height: h, text: t.main.clone(), angle, anchor: Anchor::BottomLeft, pick });
            return;
        };
        if !before.is_empty() {
            self.texts.push(Text2 { pos: loc(x, base), height: h, text: before.to_string(), angle, anchor: Anchor::BottomLeft, pick });
        }
        let xs = x + font::text_width(before, h) + if before.ends_with(|c: char| c.is_ascii_digit()) { FRACTION_GAP * h } else { 0.0 };
        let (wn, wd) = (font::text_width(num, h), font::text_width(den, h));
        let w = wn.max(wd);
        let rule = base + h * 0.5;
        let gap = h / 6.0;
        self.texts.push(Text2 { pos: loc(xs + (w - wn) / 2.0, rule + gap), height: h, text: num.to_string(), angle, anchor: Anchor::BottomLeft, pick });
        self.texts.push(Text2 { pos: loc(xs + (w - wd) / 2.0, rule - gap - h), height: h, text: den.to_string(), angle, anchor: Anchor::BottomLeft, pick });
        self.lines.push(Polyline2 { points: vec![loc(xs, rule), loc(xs + w, rule)], style: LineStyle::Thin, closed: false, pick });
        if !after.is_empty() {
            self.texts.push(Text2 { pos: loc(xs + w, base), height: h, text: after.to_string(), angle, anchor: Anchor::BottomLeft, pick });
        }
    }

    /// Width (mm) of a dimension label.
    pub fn dim_label_width(&self, t: &DimText, h: f64) -> f64 {
        let wm = self.dim_main_width(t, h);
        match (&t.upper, &t.lower) {
            (Some(u), Some(l)) => wm + if t.main.is_empty() { 0.0 } else { 1.0 } + font::text_width(u, h * 0.65).max(font::text_width(l, h * 0.65)),
            _ => wm,
        }
    }

    /// Place a dimension label at `at` (baseline start/center/end by
    /// `halign` 0/0.5/1 along `angle`; vertically centered when
    /// `vcenter`), with stacked tolerances and a basic-dimension frame.
    #[allow(clippy::too_many_arguments)]
    pub fn dim_label(&mut self, at: [f64; 2], angle: f64, halign: f64, vcenter: bool, t: &DimText, h: f64, pick: u32) {
        let (sn, cs) = angle.sin_cos();
        let u = [cs, sn];
        let v = [-sn, cs];
        let total = self.dim_label_width(t, h);
        let x0 = -halign * total;
        // Lines of width `w` beside the value: Text justification (S25;
        // Auto as Center for dimensions).
        let just = self.style.dim_justify;
        let line_x = |w: f64| match just {
            super::TextJustify::Left => x0,
            super::TextJustify::Right => x0 + total - w,
            _ => x0 + (total - w) / 2.0,
        };
        let stacked = t.upper.is_some() && t.lower.is_some();
        let base = if vcenter { if stacked && t.main.is_empty() { -h * 0.15 } else { -h / 2.0 } } else if stacked && t.main.is_empty() { h * 0.95 } else { 0.0 };
        // With text above or below, the whole block is centred on `at`, not its value (live hm1222-paltxt: rows 5/3 of the
        // text's height apart, an Enter in Text above leaving an empty row over the value, one in Text below none).
        let row = h * 5.0 / 3.0;
        let (over, under) = (above_lines(t), below_lines(t));
        let base = if vcenter { base + row * (under.len() as f64 - over.len() as f64) / 2.0 } else { base };
        let loc = |x: f64, y: f64| [at[0] + u[0] * x + v[0] * y, at[1] + u[1] * x + v[1] * y];
        let wm = self.dim_main_width(t, h);
        if !t.main.is_empty() {
            self.dim_main(t, [x0, base], h, angle, &loc, pick);
        }
        if let (Some(up), Some(lo)) = (&t.upper, &t.lower) {
            let xs = x0 + wm + if t.main.is_empty() { 0.0 } else { 1.0 };
            let hs = if t.main.is_empty() { h * 0.8 } else { h * 0.65 };
            let (yu, yl) = if t.main.is_empty() { (base + h * 0.05, base - h * 0.95) } else { (base + h * 0.5, base - h * 0.25) };
            self.texts.push(Text2 { pos: loc(xs, yu), height: hs, text: up.clone(), angle, anchor: Anchor::BottomLeft, pick });
            self.texts.push(Text2 { pos: loc(xs, yl), height: hs, text: lo.clone(), angle, anchor: Anchor::BottomLeft, pick });
            // Stacked with line: the rule between them, as wide as the wider.
            if t.rule {
                let w = font::text_width(up, hs).max(font::text_width(lo, hs));
                let y = (yu + yl + hs) / 2.0;
                self.lines.push(Polyline2 { points: vec![loc(xs, y), loc(xs + w, y)], style: LineStyle::Thin, closed: false, pick });
            }
        }
        if t.boxed {
            let (xa, xb, ya, yb) = (x0 - 0.8, x0 + total + 0.8, base - 0.8, base + h + 0.8);
            self.lines.push(Polyline2 { points: vec![loc(xa, ya), loc(xb, ya), loc(xb, yb), loc(xa, yb)], style: LineStyle::Thin, closed: true, pick });
        }
        // The dual value: a second line, the same height, on the value
        // (centred by default), above (Top) or below (Bottom) it (live asb 10-24).
        if let Some(d) = &t.dual {
            let w = font::text_width(d, h);
            let y = if t.dual_below { base - h * 1.6 } else { base + h * 1.6 };
            self.texts.push(Text2 { pos: loc(line_x(w), y), height: h, text: d.clone(), angle, anchor: Anchor::BottomLeft, pick });
        }
        // Above / below text, on the value as justified.
        for (lines, step, dual) in [(over, row, t.dual.is_some() && !t.dual_below), (under, -row, t.dual.is_some() && t.dual_below)] {
            for (i, line) in lines.into_iter().enumerate().filter(|(_, l)| !l.is_empty()) {
                let w = font::text_width(line, h);
                let y = base + step * (i + 1 + usize::from(dual)) as f64;
                self.texts.push(Text2 { pos: loc(line_x(w), y), height: h, text: line.to_string(), angle, anchor: Anchor::BottomLeft, pick });
            }
        }
        // Inspection dimension: an oval (half circles at the ends).
        if t.oval {
            let (ya, yb) = (base - 0.8, base + h + 0.8);
            let r = (yb - ya) / 2.0;
            let (xa, xb) = (x0 - 0.6, x0 + total + 0.6);
            let yc = (ya + yb) / 2.0;
            let mut pts = Vec::new();
            for i in 0..=12 {
                let a = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * i as f64 / 12.0;
                pts.push(loc(xb + r * a.cos(), yc + r * a.sin()));
            }
            for i in 0..=12 {
                let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * i as f64 / 12.0;
                pts.push(loc(xa + r * a.cos(), yc + r * a.sin()));
            }
            self.lines.push(Polyline2 { points: pts, style: LineStyle::Thin, closed: true, pick });
        }
    }

    /// Linear dimension between sheet points p and q.
    pub fn linear_dimension(&mut self, p: [f64; 2], q: [f64; 2], offset: f64, orientation: DimOrientation, text: &str, pick: u32) {
        self.linear_dimension_text(p, q, offset, orientation, &DimText::plain(text), pick);
    }

    /// Linear dimension with a formatted label.
    pub fn linear_dimension_text(&mut self, p: [f64; 2], q: [f64; 2], offset: f64, orientation: DimOrientation, text: &DimText, pick: u32) {
        let mut f = linear_frame(p, q, offset, orientation, &self.jogs, self.style.lock_jog_45, self.style.geometry_gap, self.style.extension);
        if let Some(edge) = self.ext_edge.take() {
            ext_from_edge(&mut f.ext, p, q, edge, self.style.geometry_gap, self.style.extension);
        }
        let (dir, dp, dq) = (f.dir, f.dp, f.dq);
        let half = self.style.dim_text * 0.4;
        let cuts = std::mem::take(&mut self.cuts);
        let dist = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        for e in &f.ext {
            // Its side: the one whose point it starts from.
            let side = usize::from(dist(e[0], q) < dist(e[0], p));
            if self.style.hide_ext[side] {
                continue;
            }
            for piece in cut_polyline(e, &cuts, half) {
                self.lines.push(Polyline2 { points: piece, style: LineStyle::Thin, closed: false, pick });
            }
        }
        for j in &f.jog_points {
            self.grips.push(Grip { pick, pos: *j, kind: GripKind::Jog });
        }
        let d = [dq[0] - dp[0], dq[1] - dp[1]];
        let dl = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
        let du = [d[0] / dl, d[1] / dl];
        // The line breaks around text that sits on it: a dual value
        // straddling it (live asbdd-20), and in ANSI drawings every value
        // (live asbdt-1: inline, its middle on the line). The gap is DIMGAP,
        // 0.75 of the text height from the ink, = 0.65 from our text box;
        // here the half gap along the line.
        let h = self.style.dim_text;
        let along = !(self.style.text_horizontal && dir[1].abs() > 1e-9);
        // ISO: above the line, except horizontal text on a non-horizontal
        // line (Text alignment Horizontal), inline (live asb 10-25 ISO).
        let inline = !self.style.iso || !along;
        let gap = match dual_straddles(text) {
            Some(dual) if along => Some(font::text_width(&dual, h).max(self.dim_main_width(text, h)) / 2.0 + 0.65 * h),
            Some(_) => None,
            None if inline => {
                // Horizontal text on a sloped line: its box's extent along it.
                let (over, under) = (above_lines(text), below_lines(text));
                let w = over.iter().chain(&under).fold(self.dim_label_width(text, h), |w, l| w.max(font::text_width(l, h)));
                let tall = h + (over.len() + under.len()) as f64 * h * 5.0 / 3.0;
                let (sx, cy) = (dir[1].abs(), dir[0].abs());
                Some(if along { w / 2.0 } else { w / 2.0 * cy + tall / 2.0 * sx } + 0.65 * h)
            }
            None => None,
        };
        // ANSI (live asbdt-2): a value that doesn't fit between the arrows
        // stays centred and the arrows go outside, pointing in, each with a
        // tail as long as itself; no line between the extension lines.
        let a_len = self.style.dim_arrow;
        // The value dragged along the line (D24): inside it stays inline with
        // the line broken around it; past an extension line (live asbdt-1b/c)
        // the line runs unbroken between the arrows and on to just before it.
        let mid = [(dp[0] + dq[0]) / 2.0, (dp[1] + dq[1]) / 2.0];
        let half_line = dl / 2.0;
        // ISO (live request 1679): arrows that don't fit go outside, pointing
        // in with their tails, a line joining the extension lines, wherever
        // the value is; the value, until dragged, right of the right arrow's
        // tail, above the line carried on to its far end.
        let iso_squeezed = !inline && !self.flip_arrows && 2.0 * a_len > dl;
        let iso_out = iso_squeezed && self.text_along.is_none();
        let jogged = (f.mid[0] - mid[0]) * dir[0] + (f.mid[1] - mid[1]) * dir[1];
        let s_along = if iso_out { half_line + 2.0 * a_len + self.dim_main_width(text, h) / 2.0 } else { self.text_along.unwrap_or(0.0) + jogged };
        let c = [mid[0] + dir[0] * s_along, mid[1] + dir[1] * s_along];
        let outside = (s_along.abs() > half_line && self.text_along.is_some()) || iso_out;
        let squeezed = iso_squeezed || (inline && !self.flip_arrows && !outside && gap.is_some_and(|g| 2.0 * g + 2.0 * a_len > dl));
        // ANSI: a value moved against an extension line (within its gap and an arrow of it) sends both arrows outside,
        // pointing in with their tails, no line between the extension lines (live2 place-1118: flipped 13–19 px inside
        // an end, not 53–59; feel coverage 11-20 D2).
        let crowded = inline && !self.style.iso && !squeezed && !outside && self.text_along.is_some() && gap.is_some_and(|g| half_line - s_along.abs() < g + a_len);
        if outside {
            // From the extension line on the value's side to its gap.
            let g = gap.unwrap_or(self.dim_main_width(text, h) / 2.0 + 0.65 * h);
            let sign = s_along.signum();
            let from = [mid[0] + dir[0] * sign * half_line, mid[1] + dir[1] * sign * half_line];
            // ISO (text above the line): under the value to its far end
            // (live request 1679).
            let reach = if inline { -g } else { self.dim_main_width(text, h) / 2.0 };
            let to = [c[0] + dir[0] * sign * reach, c[1] + dir[1] * sign * reach];
            if (to[0] - from[0]) * dir[0] * sign + (to[1] - from[1]) * dir[1] * sign > 0.0 {
                self.lines.push(Polyline2 { points: vec![from, to], style: LineStyle::Thin, closed: false, pick });
            }
        }
        let gap = if outside { None } else { gap };
        let broken = |line: [[f64; 2]; 2]| -> Vec<Vec<[f64; 2]>> {
            let Some(g) = gap else { return vec![line.to_vec()] };
            let t = |p: [f64; 2]| (p[0] - c[0]) * du[0] + (p[1] - c[1]) * du[1];
            let at = |t: f64| [c[0] + du[0] * t, c[1] + du[1] * t];
            let (t0, t1) = (t(line[0]), t(line[1]));
            let mut out = Vec::new();
            if t0 < -g {
                out.push(vec![line[0], at(t1.min(-g))]);
            }
            if t1 > g {
                out.push(vec![at(t0.max(g)), line[1]]);
            }
            out
        };
        if squeezed || crowded {
            if iso_squeezed {
                self.lines.push(Polyline2 { points: vec![dp, dq], style: LineStyle::Thin, closed: false, pick });
            }
            for (end, out) in [(dp, [-du[0], -du[1]]), (dq, du)] {
                let base = [end[0] + out[0] * a_len, end[1] + out[1] * a_len];
                self.lines.push(Polyline2 { points: vec![base, [base[0] + out[0] * a_len, base[1] + out[1] * a_len]], style: LineStyle::Thin, closed: false, pick });
            }
            self.arrow(dp, d, 3.0);
            self.arrow(dq, [-d[0], -d[1]], 3.0);
        } else if self.flip_arrows {
            // Flipped: arrows outside pointing in, the line runs past them.
            let ext = self.style.dim_arrow + 3.0;
            for seg in broken([[dp[0] - du[0] * ext, dp[1] - du[1] * ext], [dq[0] + du[0] * ext, dq[1] + du[1] * ext]]) {
                for piece in cut_polyline(&seg, &cuts, half) {
                    self.lines.push(Polyline2 { points: piece, style: LineStyle::Thin, closed: false, pick });
                }
            }
            self.arrow(dp, d, 3.0);
            self.arrow(dq, [-d[0], -d[1]], 3.0);
        } else {
            let closed = matches!(self.style.dim_arrow_type, ArrowType::Filled | ArrowType::Unfilled) && dl > 2.0 * a_len;
            let at = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
            for seg in broken([dp, dq]) {
                for piece in cut_polyline(&seg, &cuts, half) {
                    let ends = (piece.first().is_some_and(|p| at(*p, dp)), piece.last().is_some_and(|p| at(*p, dq)));
                    if closed && (ends.0 || ends.1) {
                        self.arrow_insets.push((self.lines.len(), if ends.0 { a_len } else { 0.0 }, if ends.1 { a_len } else { 0.0 }));
                    }
                    self.lines.push(Polyline2 { points: piece, style: LineStyle::Thin, closed: false, pick });
                }
            }
            self.arrow(dp, [-d[0], -d[1]], 3.0);
            self.arrow(dq, d, 3.0);
        }
        for (pos, kind) in [
            (p, GripKind::Origin),
            (q, GripKind::Origin),
            (dp, GripKind::End),
            (dq, GripKind::End),
            ([dp[0] + du[0] * 4.0, dp[1] + du[1] * 4.0], GripKind::Handle),
            ([dq[0] - du[0] * 4.0, dq[1] - du[1] * 4.0], GripKind::Handle),
        ] {
            self.grips.push(Grip { pick, pos, kind });
        }
        let mut angle = dir[1].atan2(dir[0]);
        if angle > std::f64::consts::FRAC_PI_2 + 1e-9 || angle < -std::f64::consts::FRAC_PI_2 - 1e-9 {
            angle += std::f64::consts::PI;
        }
        // Place the text on its own "up" side of the dimension line.
        let up = [-angle.sin(), angle.cos()];
        let tg = self.style.text_gap;
        if inline && dual_straddles(text).is_none() {
            // ANSI: on the line, centred (horizontal text on a sloped line
            // too, the line broken around its box).
            let angle = if along { angle } else { 0.0 };
            // A fractional value stacked as the others (live2 drawprops-1119: "3 19/128" on a linear dimension).
            if text.upper.is_none() && !text.boxed && text.above.is_none() && text.below.is_none() && !text.oval && !text.fraction {
                self.texts.push(Text2 { pos: c, height: h, text: text.main.clone(), angle, anchor: Anchor::Center, pick });
            } else {
                self.dim_label(c, angle, 0.5, true, text, h, pick);
            }
            return;
        }
        let mut mid = [c[0] + up[0] * tg, c[1] + up[1] * tg];
        if self.style.text_horizontal && angle.abs() > 1e-9 {
            // Horizontal text beside a non-horizontal dimension line: clear
            // the line by the text's half width along `up`.
            let w = self.dim_label_width(text, self.style.dim_text);
            let k = (w / 2.0 * angle.sin().abs() + self.style.dim_text / 2.0 * (1.0 - angle.cos().abs())).max(0.0);
            mid = [mid[0] + up[0] * k, mid[1] + up[1] * k];
            angle = 0.0;
        }
        if let Some(dual) = dual_straddles(text) {
            // Dual (live asb 10-24): the dimension line runs between the two
            // lines, broken around them; the dual above it for Top, below it
            // for Bottom.
            let h = self.style.dim_text;
            let below = [mid[0] - up[0] * (2.0 * tg + h), mid[1] - up[1] * (2.0 * tg + h)];
            let (top_text, bottom_text) = if text.dual_below { (text.main.clone(), dual) } else { (dual, text.main.clone()) };
            self.texts.push(Text2 { pos: mid, height: h, text: top_text, angle, anchor: Anchor::BottomCenter, pick });
            self.texts.push(Text2 { pos: below, height: h, text: bottom_text, angle, anchor: Anchor::BottomCenter, pick });
        } else if text.upper.is_none() && !text.boxed && text.above.is_none() && text.below.is_none() && !text.oval {
            self.texts.push(Text2 { pos: mid, height: self.style.dim_text, text: text.main.clone(), angle, anchor: Anchor::BottomCenter, pick });
        } else {
            let mid = if text.boxed { [mid[0] + up[0] * 0.8, mid[1] + up[1] * 0.8] } else { mid };
            self.dim_label(mid, angle, 0.5, false, text, self.style.dim_text, pick);
        }
    }
}

/// A dimension's Text above as rows, the one next to the value first.
fn above_lines(t: &DimText) -> Vec<&str> {
    t.above.as_deref().filter(|s| !s.is_empty()).map_or_else(Vec::new, |s| s.split('\n').rev().collect())
}

/// A dimension's Text below as rows, the one next to the value first.
fn below_lines(t: &DimText) -> Vec<&str> {
    let text = t.below.as_deref().unwrap_or_default().trim_end_matches('\n');
    if text.is_empty() { Vec::new() } else { text.split('\n').collect() }
}

/// The dual value of a dimension label drawn as two lines across the
/// dimension line (plain values only).
fn dual_straddles(text: &DimText) -> Option<String> {
    text.dual.clone().filter(|_| text.upper.is_none() && !text.boxed && text.above.is_none() && text.below.is_none() && !text.oval)
}

/// Where a linear dimension's lines go (sheet mm): its direction, the
/// dimension line's ends (moved sideways by jogs), the extension lines as
/// polylines (with their jogs) and the jogs' snap points.
pub struct LinearFrame {
    pub dir: [f64; 2],
    pub dp: [f64; 2],
    pub dq: [f64; 2],
    /// The dimension line's middle without its jogs: where the value stays
    /// (live drw-dimension-add-jog: Add jog lengthens the line, the value
    /// doesn't move along it).
    pub mid: [f64; 2],
    pub ext: Vec<Vec<[f64; 2]>>,
    pub jog_points: Vec<[f64; 2]>,
    /// Per extension line: (model point, unit direction, length to the
    /// dimension line) — for jog editing.
    pub legs: [([f64; 2], [f64; 2], f64); 2],
}

/// An extension line from `q` along the straight edge `q` lies on starts at the edge's end nearest the dimension line,
/// and there is none when the line crosses the edge (live drw-max-min-fillet-arc: Front's side edge carries no line).
fn ext_from_edge(ext: &mut Vec<Vec<[f64; 2]>>, p: [f64; 2], q: [f64; 2], [e0, e1]: [[f64; 2]; 2], gap: f64, overshoot: f64) {
    let sub = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    let len = |a: [f64; 2]| a[0].hypot(a[1]);
    let Some(k) = ext.iter().position(|e| e.len() == 2 && len(sub(e[0], q)) < len(sub(e[0], p))) else { return };
    let v = sub(ext[k][1], q);
    let (d, l) = (sub(e1, e0), len(v));
    if l < 1e-9 || len(d) < 1e-9 {
        return;
    }
    let u = [v[0] / l, v[1] / l];
    if (d[0] * u[1] - d[1] * u[0]).abs() > 1e-3 * len(d) {
        return;
    }
    let (t0, t1) = (dot(sub(e0, q), u), dot(sub(e1, q), u));
    let line = l - overshoot;
    let start = line.clamp(t0.min(t1), t0.max(t1)) + gap;
    if start >= line {
        ext.remove(k);
        return;
    }
    ext[k][0] = [q[0] + u[0] * start, q[1] + u[1] * start];
}

/// The geometry of a linear dimension between sheet points `p` and `q`.
#[allow(clippy::too_many_arguments)]
pub fn linear_frame(p: [f64; 2], q: [f64; 2], offset: f64, orientation: DimOrientation, jogs: &[Option<super::ExtJog>; 2], lock45: bool, gap: f64, ext: f64) -> LinearFrame {
    let (dir, nrm) = match orientation {
        DimOrientation::Horizontal => ([1.0, 0.0], [0.0, 1.0]),
        DimOrientation::Vertical => ([0.0, 1.0], [1.0, 0.0]),
        DimOrientation::Aligned => {
            let d = [q[0] - p[0], q[1] - p[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
            ([d[0] / l, d[1] / l], [-d[1] / l, d[0] / l])
        }
    };
    let proj = |x: [f64; 2]| x[0] * dir[0] + x[1] * dir[1];
    let base = |x: [f64; 2]| x[0] * nrm[0] + x[1] * nrm[1];
    let level = base(p).max(base(q)) + offset;
    let at = |x: [f64; 2]| {
        let s = proj(x);
        [dir[0] * s + nrm[0] * level, dir[1] * s + nrm[1] * level]
    };
    let mut ends = [at(p), at(q)];
    let mut out = Vec::new();
    let mut jog_points = Vec::new();
    let mut legs = [([0.0; 2], [0.0, 1.0], 0.0); 2];
    for (k, src) in [p, q].into_iter().enumerate() {
        let dst = ends[k];
        let v = [dst[0] - src[0], dst[1] - src[1]];
        let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
        let u = if l > 1e-9 { [v[0] / l, v[1] / l] } else { nrm };
        legs[k] = (src, u, l);
        let start = [src[0] + u[0] * gap, src[1] + u[1] * gap];
        match jogs[k] {
            Some(j) => {
                let j0 = [src[0] + u[0] * l * j.at.clamp(0.0, 1.0), src[1] + u[1] * l * j.at.clamp(0.0, 1.0)];
                let drop = if lock45 { j.shift.abs() } else { j.drop }.clamp(0.0, l * (1.0 - j.at.clamp(0.0, 1.0)));
                let j1 = [j0[0] + u[0] * drop + dir[0] * j.shift, j0[1] + u[1] * drop + dir[1] * j.shift];
                let end = [dst[0] + dir[0] * j.shift, dst[1] + dir[1] * j.shift];
                out.push(vec![start, j0, j1, [end[0] + u[0] * ext, end[1] + u[1] * ext]]);
                jog_points.extend([j0, j1]);
                ends[k] = end;
            }
            None if l > gap => out.push(vec![start, [dst[0] + u[0] * ext, dst[1] + u[1] * ext]]),
            None => {}
        }
    }
    let mid = { let (a, b) = (at(p), at(q)); [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] };
    LinearFrame { dir, dp: ends[0], dq: ends[1], mid, ext: out, jog_points, legs }
}

/// A polyline with gaps of `half` mm on each side of the `cuts` points
/// that lie on it (Break dimension).
pub fn cut_polyline(points: &[[f64; 2]], cuts: &[[f64; 2]], half: f64) -> Vec<Vec<[f64; 2]>> {
    let mut out = vec![vec![points[0]]];
    for w in points.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if len < 1e-9 {
            continue;
        }
        let u = [d[0] / len, d[1] / len];
        // Cut points on this segment, by distance from `a`.
        let mut ts: Vec<f64> = cuts
            .iter()
            .filter_map(|c| {
                let t = (c[0] - a[0]) * u[0] + (c[1] - a[1]) * u[1];
                let off = ((c[0] - a[0]) * u[1] - (c[1] - a[1]) * u[0]).abs();
                (off < 1e-6 && t > -1e-9 && t < len + 1e-9).then_some(t)
            })
            .collect();
        ts.sort_by(f64::total_cmp);
        let pt = |t: f64| [a[0] + u[0] * t, a[1] + u[1] * t];
        for t in ts {
            let last = out.last_mut().expect("a piece");
            last.push(pt((t - half).max(0.0)));
            out.push(vec![pt((t + half).min(len))]);
        }
        out.last_mut().expect("a piece").push(b);
    }
    out.retain(|piece| piece.windows(2).map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt()).sum::<f64>() > 1e-6);
    out
}

/// A linear dimension's line segments for Break dimension: (annotation id,
/// broken, segments).
type DimSegments = (u64, bool, Vec<[[f64; 2]; 2]>);

/// Where two segments cross (not at their ends).
fn crossing(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> Option<[f64; 2]> {
    let r = [a[1][0] - a[0][0], a[1][1] - a[0][1]];
    let s = [b[1][0] - b[0][0], b[1][1] - b[0][1]];
    let den = r[0] * s[1] - r[1] * s[0];
    if den.abs() < 1e-12 {
        return None;
    }
    let w = [b[0][0] - a[0][0], b[0][1] - a[0][1]];
    let t = (w[0] * s[1] - w[1] * s[0]) / den;
    let u = (w[0] * r[1] - w[1] * r[0]) / den;
    let eps = 1e-6;
    (t > eps && t < 1.0 - eps && u > eps && u < 1.0 - eps).then(|| [a[0][0] + r[0] * t, a[0][1] + r[1] * t])
}

/// How far before an ordinate group's value row a jogged extension line
/// bends by default (sheet mm); the slant ends 3 mm before the row.
pub const ORDINATE_KNEE: f64 = 6.0;

/// Ordinate values pushed apart from the ones dragged sideways (`shifts`
/// non-zero): going outward from each, a value closer than `gap` to the
/// previous one moves on to `gap` (live request 1603: the neighbour a dragged
/// value would cover is jogged away).
pub fn ordinate_push_apart(pos: &mut [f64], shifts: &[f64], gap: f64) {
    let mut order: Vec<usize> = (0..pos.len()).collect();
    order.sort_by(|a, b| pos[*a].total_cmp(&pos[*b]));
    for k in 0..order.len() {
        if shifts.get(order[k]).is_none_or(|s| s.abs() < 1e-9) {
            continue;
        }
        let mut last = pos[order[k]];
        for &j in &order[k + 1..] {
            if pos[j] - last < gap {
                pos[j] = last + gap;
            }
            last = pos[j];
        }
        let mut last = pos[order[k]];
        for &j in order[..k].iter().rev() {
            if last - pos[j] < gap {
                pos[j] = last - gap;
            }
            last = pos[j];
        }
    }
}

/// Text positions (along the measured axis) of ordinate values at `along`, the group's zero at `zero`: going away
/// from the zero, a value closer than `gap` to the one before it moves on to `gap` past it (live drw-dims-1123: five
/// equal values stacked 0.1836 in apart outward from the one left at its own place).
pub fn ordinate_text_positions(along: &[f64], zero: f64, gap: f64) -> Vec<f64> {
    let mut order: Vec<usize> = (0..along.len()).collect();
    order.sort_by(|a, b| (along[*a] - zero).abs().total_cmp(&(along[*b] - zero).abs()));
    let mut out = along.to_vec();
    let at_zero = order.iter().map(|&i| along[i]).find(|p| p - zero >= 0.0).filter(|p| p - zero < gap);
    for side in [1.0, -1.0] {
        let mut last = if side < 0.0 { at_zero } else { None };
        for &i in order.iter().filter(|&&i| (along[i] - zero >= 0.0) == (side > 0.0)) {
            let p = match last {
                Some(l) if (along[i] - l) * side < gap => l + side * gap,
                _ => along[i],
            };
            out[i] = p;
            last = Some(p);
        }
    }
    out
}

/// Where an ordinate group's value texts sit along the measured axis (sheet mm): stacked apart (live drw-dims-1123:
/// 1.53 text heights, 0.1836 in at 0.12 in), then the ones dragged sideways (`shifts`) moved, pushing on the rest.
pub fn ordinate_text_layout(along: &[f64], zero: f64, shifts: &[f64], text_height: f64) -> Vec<f64> {
    let gap = 1.53 * text_height;
    let mut at = ordinate_text_positions(along, zero, gap);
    for (t, s) in at.iter_mut().zip(shifts) {
        *t += s;
    }
    ordinate_push_apart(&mut at, shifts, gap);
    at
}

/// Sheet rectangle [x0, y0, x1, y1] (mm) of a sheet's title block.
pub fn title_block_rect(sheet: &Sheet) -> Option<[f64; 4]> {
    // Imported DWG / DXF sheets have no title block of ours.
    if sheet.imported.is_some() {
        return None;
    }
    let [_, y0, x1, _] = sheet.size.frame_rect();
    let tb = sheet.size.title_block_height();
    let (bw, bh) = match sheet.title_style {
        TitleBlockStyle::None => return None,
        TitleBlockStyle::Simple => (180.0, 8.0 * ((sheet.title_block.fields.len() as f64) / 2.0).ceil()),
        // Onshape's template block in the frame's lower right corner (live
        // asb 10-24 "template frames": 4.25 x its height on ISO / JIS, 4.05 x
        // on ANSI).
        TitleBlockStyle::Iso => (4.25 * tb, tb),
        TitleBlockStyle::Ansi => (4.05 * tb, tb),
        TitleBlockStyle::AnsiContinuation | TitleBlockStyle::IsoContinuation => {
            let k = 25.4 * continuation_scale(sheet.size);
            (3.735 * k, 0.195 * k)
        }
    };
    Some([x1 - bw, y0, x1, y0 + bh])
}

/// The continuation strip's size relative to ANSI A's (it scales with the
/// title block's height: live ANSI A 1, ISO A3 4/3).
fn continuation_scale(size: super::SheetSize) -> f64 {
    size.title_block_height() / 38.1
}

/// Where a ray from the center of a `hw` x `hh` (half sizes) box in
/// direction `d` leaves the box.
fn box_exit(c: [f64; 2], hw: f64, hh: f64, d: [f64; 2]) -> [f64; 2] {
    let tx = if d[0].abs() > 1e-12 { hw / d[0].abs() } else { f64::INFINITY };
    let ty = if d[1].abs() > 1e-12 { hh / d[1].abs() } else { f64::INFINITY };
    let t = tx.min(ty);
    [c[0] - d[0] * t, c[1] - d[1] * t]
}

/// How annotations map to the sheet and how their texts are produced.
pub trait AnnotationEnv {
    /// View coordinates (meters) -> sheet (mm).
    fn to_sheet(&self, view: ViewId, p: [f64; 2]) -> [f64; 2];
    /// Sheet mm per model meter in a view.
    fn scale(&self, view: ViewId) -> f64;
    /// Rotation of a view on the sheet (radians).
    fn rotation(&self, view: ViewId) -> f64;
    /// Formatted value of a dimension.
    fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> DimText;
    /// Property fields expanded.
    fn expand(&self, s: &str) -> String;
    /// Displayed text of a callout (BOM item when linked).
    fn balloon_text(&self, a: &Annotation, text: &str) -> String;
    /// Text of a stacked callout (empty: its part's BOM item).
    fn stacked_text(&self, _a: &Annotation, st: &super::StackedCallout) -> String {
        if st.text.trim().is_empty() { "----".into() } else { st.text.clone() }
    }
    /// Drawing properties › Length trailing zeros (datum target angles
    /// follow it: live request 1699's "36.9°", "4 X 90°" in a drawing
    /// without them).
    fn trailing_zeros(&self) -> bool {
        true
    }
    /// Whether a view point (meters) lands on the model (a datum target
    /// instance off it is drawn red, live 1699).
    fn on_model(&self, _view: ViewId, _p: [f64; 2]) -> bool {
        true
    }
    /// Whether view `view` draws an automatic centermark on the circle centred at `center` (view metres): a Single
    /// centermark there is drawn as that mark, not again (live "dx (01:08)": one set of lines in the DXF).
    fn covered_centermark(&self, _view: ViewId, _center: [f64; 2]) -> bool {
        false
    }
    /// Drawing-wide dimension / annotation style.
    fn sheet_style(&self) -> SheetStyle {
        SheetStyle::default()
    }
    /// Inspection item bubbles' look, None while hidden.
    fn inspection_style(&self) -> Option<InspectionStyle> {
        Some(InspectionStyle { shape: super::InspectionShape::Circle, text_height: 2.5, border: 1.2, chars: 2, color: None, solid: false, font: None, text_color: None, fill_color: None })
    }
    /// Weld symbols follow ANSI (else ISO).
    fn weld_ansi(&self) -> bool {
        true
    }
    /// Dimensions › Chamfer settings.
    fn chamfer_style(&self) -> ChamferStyle {
        ChamferStyle { dim45: false, content45: super::ChamferContent::LengthXAngle, dim: true, content: super::ChamferContent::LengthXAngle, length_precision: None, angle_precision: None }
    }
    /// Label of a revision callout ("B*" while pending), None when hidden.
    fn revision_label(&self, revision: &str) -> Option<String> {
        Some(revision.to_string())
    }
    /// Lines of a hole / thread callout (from the Hole feature).
    /// A dimension's dual units for the DXF / DWG export (None: single).
    fn dual_cad(&self, _a: &Annotation, _angular: bool) -> Option<super::cad_objects::CadDual> {
        None
    }
    fn hole_callout(&self, _a: &Annotation) -> Vec<String> {
        vec!["⌀?".into()]
    }
}

/// A simple environment for tests and free sheets: identity mapping per
/// view (`scale` mm per m) and default formatting.
pub struct PlainEnv<'a> {
    pub drawing: &'a Drawing,
    pub scale: f64,
}

impl AnnotationEnv for PlainEnv<'_> {
    fn trailing_zeros(&self) -> bool {
        self.drawing.props.trailing_zeros
    }
    fn chamfer_style(&self) -> ChamferStyle {
        let p = &self.drawing.props;
        ChamferStyle { dim45: p.chamfer_45_dimension, content45: p.chamfer_45_content, dim: p.chamfer_dimension, content: p.chamfer_content, length_precision: p.chamfer_length_precision, angle_precision: p.chamfer_angle_precision }
    }
    fn to_sheet(&self, _: ViewId, p: [f64; 2]) -> [f64; 2] {
        [p[0] * self.scale, p[1] * self.scale]
    }
    fn scale(&self, _: ViewId) -> f64 {
        self.scale
    }
    fn rotation(&self, _: ViewId) -> f64 {
        0.0
    }
    fn text(&self, a: &Annotation, value: f64, angular: bool, symbol: &str) -> DimText {
        match a.format.value.as_deref() {
            Some(v) => super::format::overridden_text(&a.format, symbol, v, &super::format::text_codes),
            None => super::format::dim_text(self.drawing, &a.format, value, angular, symbol),
        }
    }
    fn expand(&self, s: &str) -> String {
        super::format::text_codes(s)
    }
    fn balloon_text(&self, _: &Annotation, text: &str) -> String {
        text.to_string()
    }
}

/// Live's orange-red for what lost its model reference (#DD5228).
pub const OFF_MODEL_RED: [u8; 3] = [0xdd, 0x52, 0x28];

/// "90.0°" → "90°", "36.90°" → "36.9°" (either decimal separator).
pub fn strip_angle_zeros(s: &str) -> String {
    let Some(deg) = s.find('°') else { return s.to_string() };
    let head = &s[..deg];
    let start = head.rfind(|c: char| !(c.is_ascii_digit() || c == '.' || c == ',')).map_or(0, |i| i + head[i..].chars().next().map_or(1, char::len_utf8));
    let num = &head[start..];
    if !num.contains(['.', ',']) {
        return s.to_string();
    }
    let trimmed = num.trim_end_matches('0').trim_end_matches(['.', ',']);
    format!("{}{trimmed}{}", &head[..start], &s[deg..])
}

/// Rotate a 2D vector counter-clockwise by `a` radians.
pub fn rotate2(v: [f64; 2], a: f64) -> [f64; 2] {
    super::rotate2(v, a)
}

/// The drawing scale lists' values in live's order (Insert view, View
/// properties, Sheet properties; live behaviours "spec: drawing Insert view
/// panel for an ASSEMBLY", qa-scale-06): 1:1 … 1:100, then 2:1 … 100:1.
pub const SCALE_LIST: [f64; 30] = [
    1.0, 1.0 / 2.0, 1.0 / 3.0, 1.0 / 4.0, 1.0 / 5.0, 1.0 / 6.0, 1.0 / 8.0, 1.0 / 10.0, 1.0 / 12.0, 1.0 / 16.0, 1.0 / 20.0, 1.0 / 25.0, 1.0 / 32.0, 1.0 / 40.0, 1.0 / 50.0, 1.0 / 80.0, 1.0 / 100.0,
    2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 32.0, 50.0, 100.0,
];

pub fn format_scale(s: f64) -> String {
    if s >= 1.0 {
        format!("{}:1", trim(s))
    } else {
        format!("1:{}", trim(1.0 / s))
    }
}

/// A typed scale as live keeps it (request 1645): a ratio "a:b" or "a/b"
/// stays unreduced ("2:4"), a bare number n reads "n:1". Its value and the
/// text to keep (None: `format_scale` reads the same).
pub fn typed_scale(s: &str) -> Option<(f64, Option<String>)> {
    let s = s.trim();
    let (a, b) = s.split_once([':', '/']).map_or((s, "1"), |(a, b)| (a.trim(), b.trim()));
    let v = a.parse::<f64>().ok()? / b.parse::<f64>().ok()?;
    if !(v.is_finite() && v > 0.0) {
        return None;
    }
    let text = format!("{a}:{b}");
    Some((v, (text != format_scale(v)).then_some(text)))
}

/// A scale's text: as typed while that still gives the scale, else
/// [`format_scale`]'s.
pub fn scale_text(s: f64, typed: Option<&str>) -> String {
    match typed.and_then(typed_scale) {
        Some((v, Some(t))) if (v - s).abs() <= 1e-12 * s.max(1.0) => t,
        _ => format_scale(s),
    }
}

fn trim(x: f64) -> String {
    let s = format!("{x:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Pick id of an annotation's inspection item bubble (before the editor's
/// pick table remaps it): the annotation's id with the top bit set.
pub fn inspection_pick(id: u64) -> u32 {
    ((id & 0x7FFF_FFFF) as u32) | 0x8000_0000
}

/// Drawing properties › Inspection: the bubbles' look (text height and
/// border size in mm; color None = black; solid = filled, white number).
#[derive(Clone, Debug, PartialEq)]
pub struct InspectionStyle {
    pub shape: super::InspectionShape,
    pub text_height: f64,
    pub border: f64,
    /// Border size in characters (0: Tight Fit).
    pub chars: u8,
    pub color: Option<[u8; 3]>,
    pub solid: bool,
    pub font: Option<TextFont>,
    /// The number's colour and the solid fill's (None: live's orange).
    pub text_color: Option<[u8; 3]>,
    pub fill_color: Option<[u8; 3]>,
}

/// Inspection › Solid fill's default colour (live drawing/1710).
pub const INSPECTION_FILL: [u8; 3] = [255, 99, 51];

/// The `i`th zone letter (0 = A), skipping O; past Z the letters double
/// (AA, BB, ...).
pub fn zone_letter(i: usize) -> String {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNPQRSTUVWXYZ";
    let c = LETTERS[i % LETTERS.len()] as char;
    c.to_string().repeat(i / LETTERS.len() + 1)
}

/// Greedy line breaking of `text` at height `h` into lines at most `w` mm
/// wide (words; a word wider than a line, e.g. CJK text without spaces,
/// breaks between characters).
pub fn wrap_text(text: &str, h: f64, w: f64) -> Vec<String> {
    let fits = |s: &str| font::text_width(s, h) <= w;
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split(' ').filter(|x| !x.is_empty()) {
        let joined = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if fits(&joined) {
            cur = joined;
            continue;
        }
        if !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
        }
        if fits(word) {
            cur = word.to_string();
        } else {
            for c in word.chars() {
                let mut t = cur.clone();
                t.push(c);
                if !cur.is_empty() && !fits(&t) {
                    lines.push(std::mem::take(&mut cur));
                }
                cur.push(c);
            }
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// A note leader's polyline (sheet mm): `head` points before its nodes (the
/// side point and the bend, or the one branch point), then the nodes, then
/// the target.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LeaderPath {
    pub points: Vec<[f64; 2]>,
    pub head: usize,
}

impl LeaderPath {
    /// The bend: where the landing ends (the branch point of a branch).
    pub fn bend(&self) -> [f64; 2] {
        self.points[self.head - 1]
    }
}

/// The paths of a note's leaders (live drw2 10-21 g): from the box `bbox`'s
/// side (`Leader.right`, else the one nearer the target) through a
/// horizontal landing (`Leader.landing`, 0.18 in) to the bend, or from the
/// bend or a node of an earlier leader; then the nodes, then `targets[i]`.
pub fn note_leader_paths(bbox: [f64; 4], leaders: &[super::Leader], targets: &[[f64; 2]]) -> Vec<LeaderPath> {
    use super::LeaderStart;
    let [x0, y0, x1, y1] = bbox;
    let ym = (y0 + y1) / 2.0;
    let mut out: Vec<LeaderPath> = Vec::new();
    for (i, ld) in leaders.iter().enumerate() {
        let t = targets.get(i).copied().unwrap_or(ld.point);
        let head = match ld.start {
            LeaderStart::Bend(j) if j < i => vec![out[j].bend()],
            LeaderStart::Node(j, n) if j < i && n < leaders[j].nodes.len() => vec![leaders[j].nodes[n]],
            _ => {
                // Live (5 samples, 11-15): 0.09 in out from the box on the target's side, 0.18 in long, at the
                // middle of the text block.
                let right = ld.right.unwrap_or(t[0] > (x0 + x1) / 2.0);
                let gap = 0.09 * 25.4;
                let start = if right { [x1 + gap, ym] } else { [x0 - gap, ym] };
                let l = ld.landing.unwrap_or(0.18 * 25.4);
                vec![start, [start[0] + if right { l } else { -l }, ym]]
            }
        };
        let n = head.len();
        let mut points = head;
        points.extend(ld.nodes.iter().copied());
        points.push(t);
        out.push(LeaderPath { points, head: n });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A max/min dimension to a straight edge along its extension line: that line starts at the edge's end nearest
    /// the dimension line, and there is none when the dimension line crosses the edge (live drw-max-min-fillet-arc s6).
    #[test]
    fn an_extension_line_along_the_measured_edge_starts_at_its_end() {
        let at_x = |g: &SheetGeometry, x: f64| g.lines.iter().filter(|l| l.points.len() == 2 && l.points.iter().all(|p| (p[0] - x).abs() < 1e-9)).map(|l| [l.points[0][1], l.points[1][1]]).collect::<Vec<_>>();
        let mut g = SheetGeometry::new(420.0, 297.0);
        let gap = g.style.geometry_gap;
        g.ext_edge = Some([[90.0, 112.0], [90.0, 100.0]]);
        g.linear_dimension_text([50.0, 106.0], [90.0, 106.0], -20.0, DimOrientation::Aligned, &DimText::plain("40"), 1);
        assert!(g.ext_edge.is_none(), "used once");
        let right = at_x(&g, 90.0);
        assert!(right.len() == 1 && (right[0][0] - (100.0 - gap)).abs() < 1e-9, "from the edge's lower end: {right:?}");
        assert!(at_x(&g, 50.0).iter().any(|l| (l[0] - (106.0 - gap)).abs() < 1e-9), "the other side unchanged");
        let mut g = SheetGeometry::new(420.0, 297.0);
        g.ext_edge = Some([[90.0, 112.0], [90.0, 100.0]]);
        g.linear_dimension_text([50.0, 106.0], [90.0, 106.0], -3.0, DimOrientation::Aligned, &DimText::plain("40"), 1);
        assert!(at_x(&g, 90.0).is_empty(), "the dimension line crosses the edge: {:?}", at_x(&g, 90.0));
    }

    /// ANSI, the value dragged against the right extension line (feel coverage 11-20 D2): the arrows go outside with
    /// their tails, nothing between the extension lines but the value.
    #[test]
    fn a_value_against_an_extension_line_sends_the_arrows_out_with_no_line_inside() {
        let mut g = SheetGeometry::new(420.0, 297.0);
        g.style.iso = false;
        g.text_along = Some(26.0);
        g.linear_dimension_text([50.0, 100.0], [110.0, 100.0], -20.0, DimOrientation::Horizontal, &DimText::plain("60"), 1);
        let a = g.style.dim_arrow;
        let t = g.texts.iter().find(|t| t.text == "60").unwrap();
        assert!((t.pos[0] - 106.0).abs() < 1e-9, "where it was dragged: {:?}", t.pos);
        let y = t.pos[1];
        let pieces: Vec<[f64; 2]> = g.lines.iter().filter(|l| l.points.len() == 2 && l.points.iter().all(|p| (p[1] - y).abs() < 1e-9)).map(|l| [l.points[0][0].min(l.points[1][0]), l.points[0][0].max(l.points[1][0])]).collect();
        assert!(pieces.iter().all(|p| p[1] <= 50.0 + 1e-9 || p[0] >= 110.0 - 1e-9), "no line inside: {pieces:?}");
        assert!(pieces.iter().any(|p| (p[0] - (50.0 - 2.0 * a)).abs() < 1e-9 && (p[1] - (50.0 - a)).abs() < 1e-9), "left tail: {pieces:?}");
        assert!(pieces.iter().any(|p| (p[0] - (110.0 + a)).abs() < 1e-9 && (p[1] - (110.0 + 2.0 * a)).abs() < 1e-9), "right tail: {pieces:?}");
    }

    /// Live2 drawprops-1119: a dot arrowhead is as wide as an arrow is long, centred on the tip; text turned along a
    /// leader or an arc reads left to right.
    #[test]
    fn dot_arrowheads_and_upright_text() {
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.arrow_as([10.0, 10.0], [1.0, 0.0], 4.5, ArrowType::FilledDot);
        let xs: Vec<f64> = g.fills.iter().flat_map(|f| f.points.iter().map(|p| p[0])).collect();
        let span = xs.iter().copied().fold(f64::MIN, f64::max) - xs.iter().copied().fold(f64::MAX, f64::min);
        assert!((span - 4.5).abs() < 1e-9, "{span}");
        use std::f64::consts::{FRAC_PI_2, PI};
        for (a, want) in [(0.3, 0.3), (PI - 0.3, -0.3), (-PI + 0.3, 0.3), (FRAC_PI_2, FRAC_PI_2), (-FRAC_PI_2, FRAC_PI_2), (225f64.to_radians(), 45f64.to_radians())] {
            assert!((upright(a) - want).abs() < 1e-9, "{a} -> {} (want {want})", upright(a));
        }
    }

    /// A new sheet after an ANSI sheet gets the continuation block (live
    /// 1410, samples/drw2-l-sheet2.dxf): one strip with DWG NO. / SIZE /
    /// SCALE / SHEET / REV. at the frame's lower right.
    #[test]
    fn ansi_continuation_sheets() {
        let mut d = super::super::Drawing::default();
        d.sheets[0].size = super::super::SheetSize::AnsiA;
        d.sheets[0].title_style = TitleBlockStyle::Ansi;
        d.sheets[0].title_block.fields = super::super::templates::default_fields(TitleBlockStyle::Ansi, true);
        let i = d.add_sheet(0);
        let s = &d.sheets[i];
        assert_eq!(s.title_style, TitleBlockStyle::AnsiContinuation);
        let mut g = SheetGeometry::new(279.4, 215.9);
        g.add_border_and_title_full(s, super::super::Projection::ThirdAngle, &|v: &str| v.replace("{sheet.number} of {sheet.count}", "2 of 2"));
        let texts: Vec<&str> = g.texts.iter().map(|t| t.text.as_str()).collect();
        for t in ["DWG NO.", "SIZE", "SCALE", "SHEET", "REV.", "A", "2 of 2"] {
            assert!(texts.contains(&t), "{t} in {texts:?}");
        }
        let r = title_block_rect(s).unwrap();
        let [_, y0, x1, _] = s.size.frame_rect();
        assert!((r[2] - x1).abs() < 1e-9 && (r[1] - y0).abs() < 1e-9 && (r[3] - r[1] - 4.953).abs() < 1e-9 && (r[2] - r[0] - 94.869).abs() < 1e-9, "{r:?}");
    }

    /// Live's note leader shoulder (dx/q-shoulder, 5 samples, 0.12 in text): 0.18 in long, starting 0.09 in out from
    /// the text box on the target's side, at the middle of the text block (top − 0.06 in for one line, − 0.26 for
    /// three: lines 5/3 of the height apart).
    #[test]
    fn note_leader_shoulder_as_live() {
        use super::super::note::{layout, NoteStyle, NoteVAlign};
        use super::super::Leader;
        const IN: f64 = 25.4;
        let h = 0.12 * IN;
        let style = NoteStyle { valign: NoteVAlign::Top, ..Default::default() };
        for (text, drop) in [("TEMP", 0.06), ("TEMP\nSECOND\nTHIRD", 0.26)] {
            let l = layout(text, h, &style, [2.3639 * IN, 1.5821 * IN]);
            let [x0, _, x1, top] = l.bbox;
            for (target, side) in [([1.0 * IN, 0.5 * IN], x0 - 0.09 * IN), ([6.0 * IN, 0.5 * IN], x1 + 0.09 * IN)] {
                let paths = note_leader_paths(l.bbox, &[Leader { point: target, ..Default::default() }], &[target]);
                let p = &paths[0].points;
                let bend = side + if target[0] < x0 { -0.18 * IN } else { 0.18 * IN };
                assert!((p[0][0] - side).abs() < 1e-9 && (p[1][0] - bend).abs() < 1e-9 && p[2] == target, "{text:?}: {p:?}");
                assert!((top - p[0][1] - drop * IN).abs() < 0.002 * IN && p[1][1] == p[0][1], "{text:?}: {} in under the top", (top - p[0][1]) / IN);
            }
        }
    }

    /// Help A20: a note whose leader ends on a view, and a callout anchored
    /// in one, move with that view; a sheet note doesn't.
    #[test]
    fn annotations_attached_to_a_view_move_with_it() {
        use super::super::{Annotation, AnnotationKind, Leader, ViewId, SHEET_VIEW};
        let mut note = Annotation { kind: AnnotationKind::note("N", 3.5), ..Default::default() };
        assert_eq!(note.moves_with_view(), None);
        if let AnnotationKind::Note { style, .. } = &mut note.kind {
            style.leaders.push(Leader { view: Some(ViewId(3)), point: [0.01, 0.0], ..Default::default() });
        }
        assert_eq!(note.moves_with_view(), Some(ViewId(3)));
        let callout = Annotation { kind: AnnotationKind::Balloon { view: ViewId(2), anchor: [0.0; 2], text: String::new(), callout: Default::default() }, ..Default::default() };
        assert_eq!(callout.moves_with_view(), Some(ViewId(2)));
        let free = Annotation { kind: AnnotationKind::Balloon { view: SHEET_VIEW, anchor: [0.0; 2], text: String::new(), callout: Default::default() }, ..Default::default() };
        assert_eq!(free.moves_with_view(), None);
    }

    /// After an ISO A3 sheet: the same strip, 4/3 the ANSI A one (live 1603,
    /// samples/dx1603-iso-a3-sheet2.dxf, mm): cells from x 284.008, 339.888,
    /// 352.588, 374.94, 400.34 to the frame's 410.5, 6.604 high; DWG NO. at
    /// (284.544, 15.726) h 0.975; values at y 13.302, h 2.926.
    #[test]
    fn iso_continuation_sheets() {
        let mut d = super::super::Drawing::default();
        d.sheets[0].size = super::super::SheetSize::A3;
        d.sheets[0].title_style = TitleBlockStyle::Iso;
        d.sheets[0].title_block.fields = super::super::templates::default_fields(TitleBlockStyle::Iso, false);
        let i = d.add_sheet(0);
        let s = &d.sheets[i];
        assert_eq!(s.title_style, TitleBlockStyle::IsoContinuation);
        let mut g = SheetGeometry::new(420.0, 297.0);
        g.add_border_and_title_full(s, super::super::Projection::FirstAngle, &|v: &str| v.replace("{sheet.number} of {sheet.count}", "2 of 2").replace("{sheet.scale}", "----"));
        // (Live's DXF numbers: the sheet's x moved right by `cad_dx`.)
        let dx = g.cad_dx;
        let near = |a: f64, b: f64| (a - b).abs() < 2e-3;
        let nearx = |a: f64, b: f64| near(a + dx, b);
        for x in [284.008, 339.888, 352.588, 374.94, 400.34] {
            assert!(g.lines.iter().any(|l| nearx(l.points[0][0], x) && nearx(l.points[1][0], x) && near(l.points[0][1].min(l.points[1][1]), 10.0) && near(l.points[0][1].max(l.points[1][1]), 16.604)), "{x}");
        }
        let t = |s: &str| g.texts.iter().find(|t| t.text == s).unwrap_or_else(|| panic!("{s}"));
        let dwg = t("DWG NO.");
        assert!(nearx(dwg.pos[0], 284.544) && near(dwg.pos[1], 15.726) && near(dwg.height, 0.975), "{:?} {}", dwg.pos, dwg.height);
        let sheet = t("2 of 2");
        assert!(nearx(sheet.pos[0], 389.266) && near(sheet.pos[1], 13.302) && near(sheet.height, 2.926), "{:?}", sheet.pos);
        assert!(nearx(t("A3").pos[0], 348.27) && near(t("----").pos[1], 13.302));
        assert!(nearx(t("REV.").pos[0], 400.787) && near(t("REV.").pos[1], 15.873));
    }

    /// D24 (live asbdt-1a…c): a value dragged along an ANSI dimension stays
    /// inline; inside, the line breaks around it there; past an extension
    /// line the line runs unbroken between the arrows and on to the value.
    #[test]
    fn dimension_value_dragged_along_the_line() {
        let run = |s: Option<f64>| {
            let mut g = SheetGeometry::new(420.0, 297.0);
            g.style.iso = false;
            g.text_along = s;
            g.linear_dimension_text([50.0, 100.0], [110.0, 100.0], -20.0, DimOrientation::Horizontal, &DimText::plain("60"), 1);
            g
        };
        let pieces = |g: &SheetGeometry, y: f64| -> Vec<[f64; 2]> {
            let mut v: Vec<[f64; 2]> = g.lines.iter().filter(|l| l.points.len() == 2 && (l.points[0][1] - y).abs() < 1e-9 && (l.points[1][1] - y).abs() < 1e-9).map(|l| [l.points[0][0].min(l.points[1][0]), l.points[0][0].max(l.points[1][0])]).collect();
            v.sort_by(|a, b| a[0].total_cmp(&b[0]));
            v
        };
        let h = SheetGeometry::new(420.0, 297.0).style.dim_text;
        let half = font::text_width("60", h) / 2.0 + 0.65 * h;
        // Inside, 15 mm right of the middle.
        let g = run(Some(15.0));
        let t = g.texts.iter().find(|t| t.text == "60").unwrap();
        assert_eq!(t.pos[0], 95.0);
        assert_eq!(pieces(&g, t.pos[1]), [[50.0, 95.0 - half], [95.0 + half, 110.0]]);
        // Past the right extension line: unbroken, then on to the value.
        let g = run(Some(50.0));
        let t = g.texts.iter().find(|t| t.text == "60").unwrap();
        assert_eq!((t.pos[0], t.anchor), (130.0, Anchor::Center));
        assert_eq!(pieces(&g, t.pos[1]), [[50.0, 110.0], [110.0, 130.0 - half]]);
    }

    /// Dimensions › Text justification places the lines above / below the
    /// value: Left on its left edge, Right on its right edge, Center centred.
    #[test]
    fn dimension_text_justification() {
        let t = DimText { main: "10".into(), above: Some("ABOVE THE VALUE".into()), ..Default::default() };
        for (just, want) in [(super::super::TextJustify::Left, 0.0), (super::super::TextJustify::Center, 0.5), (super::super::TextJustify::Right, 1.0)] {
            let mut g = SheetGeometry::new(200.0, 200.0);
            g.style.dim_justify = just;
            g.dim_label([100.0, 100.0], 0.0, 0.0, false, &t, 3.5, 1);
            let (main, above) = (&g.texts[0], &g.texts[1]);
            let (wm, wa) = (font::text_width("10", 3.5), font::text_width("ABOVE THE VALUE", 3.5));
            let x = main.pos[0] + (wm - wa) * want;
            assert!((above.pos[0] - x).abs() < 1e-9, "{just:?}: {} vs {x}", above.pos[0]);
        }
    }

    /// Live hm1222-paltxt: the value and the text above and below it are centred on the placement point as one block, rows
    /// 5/3 of the text's height apart (20 px at 1:1); REF, Enter leaves an empty row above the value, MAX, Enter none below.
    #[test]
    fn a_dimensions_text_block_is_centred_on_its_place() {
        let h = 3.0;
        let rows = |above: Option<&str>, below: Option<&str>| -> Vec<(String, f64)> {
            let t = DimText { main: "1.575".into(), above: above.map(str::to_string), below: below.map(str::to_string), ..Default::default() };
            let mut g = SheetGeometry::new(200.0, 200.0);
            g.dim_label([100.0, 100.0], 0.0, 0.5, true, &t, h, 1);
            // Each row's middle, in rows from the placement point.
            g.texts.iter().map(|t| (t.text.clone(), ((t.pos[1] + h / 2.0 - 100.0) / (h * 5.0 / 3.0) * 1e6).round() / 1e6)).collect()
        };
        let at = |v: &[(&str, f64)]| v.iter().map(|(t, y)| (t.to_string(), *y)).collect::<Vec<_>>();
        assert_eq!(rows(None, None), at(&[("1.575", 0.0)]));
        assert_eq!(rows(Some("REF"), None), at(&[("1.575", -0.5), ("REF", 0.5)]));
        assert_eq!(rows(Some("REF\n"), None), at(&[("1.575", -1.0), ("REF", 1.0)]));
        assert_eq!(rows(Some("REF\n"), Some("MAX\n")), at(&[("1.575", -0.5), ("REF", 1.5), ("MAX", -1.5)]));
    }

    /// Inches fractional (live numfmt-1118): "2 3/4" is the whole number, then 3 over 4 at the text's height either side
    /// of a rule through the whole number's middle, as wide as the wider; the label is that much narrower than inline.
    #[test]
    fn a_fractional_value_is_drawn_stacked() {
        let t = DimText { main: "2 3/4".into(), fraction: true, ..Default::default() };
        let mut g = SheetGeometry::new(200.0, 200.0);
        let h = 3.0;
        g.dim_label([100.0, 100.0], 0.0, 0.0, false, &t, h, 1);
        let texts: Vec<(&str, [f64; 2], f64)> = g.texts.iter().map(|t| (t.text.as_str(), t.pos, t.height)).collect();
        assert_eq!(texts.iter().map(|t| t.0).collect::<Vec<_>>(), ["2", "3", "4"]);
        assert!(texts.iter().all(|t| t.2 == h), "all at the text's height");
        let rule = g.lines.last().expect("the rule");
        assert!((rule.points[0][1] - (100.0 + h / 2.0)).abs() < 1e-9, "through the whole number's middle");
        let (num, den) = (texts[1].1, texts[2].1);
        assert!(num[1] > rule.points[0][1] && den[1] + h < rule.points[0][1], "3 above the rule, 4 below");
        assert!(rule.points[0][0] > 100.0 + font::text_width("2", h), "after the whole number");
        assert!(g.dim_label_width(&t, h) < font::text_width("2 3/4", h), "narrower than inline");
        let inline = DimText { main: "2 3/4".into(), ..Default::default() };
        let mut g2 = SheetGeometry::new(200.0, 200.0);
        g2.dim_label([100.0, 100.0], 0.0, 0.0, false, &inline, h, 1);
        assert_eq!(g2.texts.len(), 1, "without the flag it stays one text");
        // A linear dimension's value inline on its line (ANSI) is stacked too (live2 drawprops-1119: "3 19/128").
        let mut g3 = SheetGeometry::new(200.0, 200.0);
        g3.style.iso = false;
        g3.linear_dimension_text([50.0, 100.0], [150.0, 100.0], 10.0, DimOrientation::Horizontal, &DimText { main: "1 147/256".into(), fraction: true, ..Default::default() }, 1);
        assert_eq!(g3.texts.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["1", "147", "256"]);
    }

    /// Drawing properties › Inspection: Solid fill in its own colour (live's
    /// orange by default) under the border and number, which keep theirs.
    #[test]
    fn inspection_bubble_fill_text_and_border_colours() {
        let style = |solid, text_color, fill_color| InspectionStyle { shape: super::super::InspectionShape::Circle, text_height: 2.5, border: 1.2, chars: 2, color: Some([0, 0, 200]), solid, font: None, text_color, fill_color };
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.inspection_bubble([50.0, 50.0], 3, &style(true, None, None), 1);
        assert!(!g.fills.is_empty() && (0..g.fills.len()).all(|i| g.fill_color(i) == Some(INSPECTION_FILL)));
        assert_eq!(g.line_color(0), Some([0, 0, 200]));
        assert_eq!(g.text_color(0), None);
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.inspection_bubble([50.0, 50.0], 3, &style(false, Some([10, 20, 30]), Some([1, 2, 3])), 1);
        assert!(g.fills.is_empty() && g.text_color(0) == Some([10, 20, 30]));
    }

    /// Live drw-inspection-item.dxf: the bubble sits over the value, its circle's bottom-left at the given corner, on
    /// INSPECTION_CALLOUT with its fill one solid disk (a HATCH).
    #[test]
    fn inspection_bubble_over_the_value_on_its_layer() {
        use super::super::cad_layers::CadLayer;
        use super::super::cad_objects::CadObject;
        let style = InspectionStyle { shape: super::super::InspectionShape::Circle, text_height: 2.032, border: 1.2, chars: 2, color: None, solid: true, font: None, text_color: None, fill_color: None };
        let mut g = SheetGeometry::new(300.0, 300.0);
        g.inspection_bubble([100.0, 50.0], 1, &style, 1);
        let r = 2.032 * 1.5;
        assert!((g.texts[0].pos[0] - (100.0 + r)).abs() < 1e-9 && (g.texts[0].pos[1] - (50.0 + r)).abs() < 1e-9, "{:?}", g.texts[0].pos);
        assert!((0..g.lines.len()).all(|i| g.cad_line_layer(i) == CadLayer::InspectionCallout));
        assert!((0..g.fills.len()).all(|i| g.cad_fill_layer(i) == CadLayer::InspectionCallout));
        assert!(matches!(g.cad_objects.as_slice(), [CadObject::SolidDisk { r: rr, .. }] if (rr - r).abs() < 1e-9));
    }

    /// Live drw-inspection-item.pdf (live2 11-15): the solid fill is one path, filled and outlined in its colour: the
    /// ring, then a line to the centre and back (perimeter + 2 r at 0.12 pt).
    #[test]
    fn inspection_bubble_fill_is_one_outlined_path() {
        let style = InspectionStyle { shape: super::super::InspectionShape::Circle, text_height: 2.032, border: 1.2, chars: 2, color: None, solid: true, font: None, text_color: None, fill_color: None };
        let mut g = SheetGeometry::new(300.0, 300.0);
        g.inspection_bubble([100.0, 50.0], 1, &style, 1);
        let r = 2.032 * 1.5;
        assert_eq!((g.fills.len(), g.outlined_fills.as_slice()), (1, [0].as_slice()));
        let p = &g.fills[0].points;
        let length: f64 = p.windows(2).chain(std::iter::once([p[p.len() - 1], p[0]].as_slice())).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
        let ring = 2.0 * std::f64::consts::PI * r;
        assert!((length - (ring + 2.0 * r)).abs() < 0.01 * ring, "{length} vs {}", ring + 2.0 * r);
    }

    /// Live 3094 (text 0.08 in): a circle bubble's radius is 0.08 / 0.12 / 0.16 / 0.20 / 0.24 in for 1-5 characters,
    /// 0.08 Tight Fit round one digit; text 0.16 in, 2 characters: 0.24.
    #[test]
    fn inspection_bubble_radius_as_lives() {
        let radius = |h_in: f64, chars: u8, n: u32| {
            let style = InspectionStyle { shape: super::super::InspectionShape::Circle, text_height: h_in * 25.4, border: 1.2, chars, color: None, solid: false, font: None, text_color: None, fill_color: None };
            let mut g = SheetGeometry::new(300.0, 300.0);
            g.inspection_bubble([150.0, 150.0], n, &style, 1);
            let xs: Vec<f64> = g.lines[0].points.iter().map(|p| p[0]).collect();
            (xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min)) / 2.0 / 25.4
        };
        for (chars, live) in [(1, 0.08), (2, 0.12), (3, 0.16), (4, 0.20), (5, 0.24), (0, 0.08)] {
            assert!((radius(0.08, chars, 7) - live).abs() < 1e-3, "{chars} characters: {} in, live {live}", radius(0.08, chars, 7));
        }
        assert!((radius(0.16, 2, 7) - 0.24).abs() < 1e-3);
    }

    /// Live2 feel/callout-geom.json (text 0.12 in): a 2-character hexagon is regular, circumradius 1.5 h, vertices left
    /// and right; a 4-character flag a 5 h × 2 h box with its point h to the right.
    #[test]
    fn callout_hexagon_and_flag_sizes() {
        use super::super::CalloutBorder as B;
        let h = 3.048;
        let (rx, ry) = callout_extent(B::Hexagon, 2.0 * h * 0.6, h);
        assert!((rx - 1.5 * h).abs() < 1e-9 && (ry - 0.1559 * 25.4).abs() < 0.01, "{rx} {ry}");
        let hex = &callout_outlines(B::Hexagon, [0.0, 0.0], rx, ry)[0].0;
        for (v, live) in hex.iter().zip([[-0.18, 0.0], [-0.09, -0.1559], [0.09, -0.1559], [0.18, 0.0], [0.09, 0.1559], [-0.09, 0.1559]]) {
            assert!((v[0] - live[0] * 25.4).abs() < 0.01 && (v[1] - live[1] * 25.4).abs() < 0.01, "{v:?} live {live:?} in");
        }
        let (rx, ry) = callout_extent(B::Flag, 4.0 * h * 0.6, h);
        let flag = &callout_outlines(B::Flag, [0.0, 0.0], rx, ry)[0].0;
        let xs: Vec<f64> = flag.iter().map(|p| p[0] / 25.4).collect();
        let ys: Vec<f64> = flag.iter().map(|p| p[1] / 25.4).collect();
        let (lo, hi) = (xs.iter().copied().fold(f64::MAX, f64::min), xs.iter().copied().fold(f64::MIN, f64::max));
        assert!((lo + 0.30).abs() < 1e-3 && (hi - 0.42).abs() < 1e-3, "flag x {lo} .. {hi} in");
        assert!(ys.iter().all(|y| y.abs() < 0.12 + 1e-3), "flag y {ys:?}");
    }

    /// A filled arrowhead is marked for the PDF's outline; an open one isn't a fill.
    #[test]
    fn filled_arrowheads_are_marked() {
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.fills.push(Fill2 { points: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]] });
        g.arrow_as([50.0, 50.0], [1.0, 0.0], 3.0, super::ArrowType::Filled);
        g.arrow_as([60.0, 50.0], [1.0, 0.0], 3.0, super::ArrowType::Open);
        assert_eq!(g.outlined_fills, vec![1]);
    }

    /// Live's nine inspection shapes: a double circle is two rings in the
    /// border colour, a hexagon six corners.
    #[test]
    fn inspection_bubble_shapes() {
        use super::super::InspectionShape as S;
        let style = |shape| InspectionStyle { shape, text_height: 2.5, border: 1.2, chars: 2, color: Some([0, 0, 200]), solid: false, font: None, text_color: None, fill_color: None };
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.inspection_bubble([50.0, 50.0], 3, &style(S::DoubleCircle), 1);
        assert_eq!(g.lines.len(), 2);
        assert!((0..2).all(|i| g.line_color(i) == Some([0, 0, 200])));
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.inspection_bubble([50.0, 50.0], 3, &style(S::Hexagon), 1);
        assert_eq!((g.lines.len(), g.lines[0].points.len()), (1, 6));
        assert_eq!(serde_json::from_str::<S>("\"Oval\"").ok(), Some(S::Circle), "an older document's Oval reads as Circle");
    }

    /// Tables › Revision callouts: the border shape, fit and text height;
    /// font and colour over the callout's lines and text.
    #[test]
    fn revision_callout_shape_fit_and_text() {
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.revision_callout([50.0, 50.0], "A".into(), 3.0, 1);
        assert_eq!((g.lines.len(), g.lines[0].points.len(), g.texts[0].height), (1, 3, 3.0), "the default triangle");
        let span = |g: &SheetGeometry| g.lines[0].points.iter().map(|p| p[0]).fold(f64::MIN, f64::max) - g.lines[0].points.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
        let mut g = SheetGeometry::new(100.0, 100.0);
        g.style.revision_callout = RevisionCalloutStyle { shape: super::super::CalloutBorder::Rectangle, chars: 0, font: None, text: super::super::RowText { height: Some(5.0), bold: true, italic: false, color: Some([200, 0, 0]) } };
        g.revision_callout([50.0, 50.0], "A".into(), 3.0, 1);
        let tight = span(&g);
        assert_eq!((g.lines[0].points.len(), g.texts[0].height), (4, 5.0));
        g.revision_spans(0..1, 0..1);
        assert_eq!((g.line_color(0), g.text_color(0)), (Some([200, 0, 0]), Some([200, 0, 0])));
        assert!(g.fonts.last().is_some_and(|f| f.font.bold && f.font.family == DRAWING_DEFAULT_FONT));
        let mut g2 = SheetGeometry::new(100.0, 100.0);
        g2.style.revision_callout.shape = super::super::CalloutBorder::Rectangle;
        g2.style.revision_callout.chars = 4;
        g2.style.revision_callout.text.height = Some(5.0);
        g2.revision_callout([50.0, 50.0], "A".into(), 3.0, 1);
        assert!(span(&g2) > tight + 5.0, "4 characters wide");
    }
}
