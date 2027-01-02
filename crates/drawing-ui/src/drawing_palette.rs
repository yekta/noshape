//! Drawing editor: Onshape's dimension palette and the hole callout panel
//! (double-click a dimension or a hole / thread callout, or the dimension's
//! Edit…; live drawing/15, 460–467, dom/drawing-dimension-edit-dialog.txt,
//! drawing-hole-callout-*): a floating editor beside the annotation.
//!
//! Rows: text above; [prefix] [value + precision ▾ (dimension) | count ▾ +
//! the callout, read only (hole)] [tolerance ▾ (dimension)] [units ▾]
//! [suffix]; text below; [Ø ▾ symbols] and the toggles (dimension:
//! inspection oval, dual ▾, reset text position, parentheses, radius /
//! diameter; above them, with a dual shown, the dual row: its precision ▾,
//! units ▾ and Show/hide units; hole: (XX), dual ▾, ☐ Override precision/tolerance);
//! then the tolerance's values (Symmetrical / Deviation / Limits with ±
//! buttons) or Fit options (fit type, hole class, shaft class, standard,
//! fit precision, stacking).
//!
//! Model: everything edits `Annotation::format` (`DimFormat`: above,
//! below, prefix, suffix, precision, units, show_units, tolerance, fit,
//! reference, inspection_frame, dual, count) plus `Annotation::hole`
//! (`HoleCalloutOpts`) and, for linear dimensions, `override_text`.
//! Changes preview at once; Enter or a click on the sheet keeps them, Esc
//! puts them back (one undo step).

use crate::drawing_view::*;
use crate::os_ui::OsDropdownExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::drawing::{Annotation, AnnotationKind, DimUnits, FitMode, FitStacking, FitType, HoleCount, HoleValue, Tolerance};

/// The symbols list (live drawing/461; D32).
pub const SYMBOLS: [&str; 14] = ["°", "Ø", "℄", "⌵", "↧", "⌴", "▢", "⌒", "±", "Ⓤ", "Ⓘ", "✟", "✝", "▷"];
/// Precision list: label and decimals (None: the drawing's).
pub use noshape_ops::drawing::PRECISIONS;
/// The word a Max or Min tolerance shows beside the palette's tolerance button.
fn limit_word(tol: &'static str) -> Option<&'static str> {
    matches!(tol, "MAX" | "MIN").then_some(tol)
}

/// Tolerance lists (D35; hole callouts have no Basic).
pub use noshape_ops::drawing::{DIM_TOLERANCES, HOLE_TOLERANCES};

/// The palette's Precision list as live's (behaviours D31): 0 to 6 decimals, the drawing's own ("0.12 (Drawing)")
/// right after the row of the same decimals; in fractional inches or feet and inches 0" to 1/256" (live numfmt-1118:
/// `0" · 1/2" · 1/4" · 1/8" · 1/8" (Drawing) · 1/16" …`, the digits picking the denominator).
fn precision_list(own: u8, fractional: bool) -> Vec<(String, Option<u8>)> {
    let example = |k: u8| match (fractional, k) {
        (true, 0) => "0\"".to_string(),
        (true, k) => format!("1/{}\"", 1u32 << k),
        (false, 0) => "0".to_string(),
        (false, k) => format!("0.{}", &"123456"[..k as usize]),
    };
    let last = if fractional { 8 } else { 6 };
    let mut out = Vec::new();
    for k in 0..=last {
        out.push((example(k), Some(k)));
        if k == own.min(last) {
            out.push((format!("{} (Drawing)", example(k)), None));
        }
    }
    out
}

impl PaletteDlg {
    /// Open it at `at` (editor px; the launcher puts it over itself).
    pub fn set_at(&mut self, at: [f32; 2]) {
        self.at = Some(at);
    }
}

/// The open palette.
pub struct PaletteDlg {
    pub id: u64,
    /// The annotations' texts as committed when it opened: what live's recorder reads while it is open (its drawing
    /// data changes on close, live2 drw-dimension-dblclick-precision; ui-parity runs only).
    pub committed: Vec<(u64, String)>,
    /// A hole callout (else a dimension).
    pub hole: bool,
    /// Text above and below: several lines (live's textareas).
    pub above: Entity<TextareaState>,
    pub prefix: Entity<InputState>,
    /// The value (dimensions; typing overrides a linear dimension's text).
    pub value: Entity<InputState>,
    pub suffix: Entity<InputState>,
    pub below: Entity<TextareaState>,
    /// Tolerance values: Symmetrical `tol_a`; Deviation / Limits upper,
    /// lower (the callout's units).
    pub tol_a: Entity<InputState>,
    pub tol_b: Entity<InputState>,
    /// The field symbols go into (0 above, 1 prefix, 2 suffix, 3 below).
    pub target: u8,
    /// The tolerance list entry.
    pub tol: &'static str,
    /// Where it opened (editor px); it stays there while the text changes.
    pub(crate) at: Option<[f32; 2]>,
    /// A click went into it: from then on its halo keeps it open (live2 dim-palette-halo).
    pub(crate) touched: bool,
    /// The value box's text at a new precision, set on the next render (live2 drw-dimension-dblclick-precision: an
    /// untyped value follows the precision picked, 1.575 -> 1.6).
    retext: Option<String>,
    pub orig: Annotation,
    /// The edited annotation; on a hole callout its format's precision /
    /// tolerance are the selected value's (`hole_sel`), the hole Ø's kept in
    /// `diam` meanwhile (see [`PaletteDlg::annotation`]).
    pub cur: Annotation,
    /// Hole callouts: the value Override precision/tolerance edits (live
    /// 1707: the hole Ø at first, a click in the preview selects another).
    pub hole_sel: HoleValue,
    diam: (Option<u8>, Tolerance),
    /// The other selected dimensions / callouts (live request 1744: one
    /// palette for the selection), as they were; `base` the palette as
    /// opened; `varies`: the value, precision, tolerance differ among them.
    pub others: Vec<Annotation>,
    base: Annotation,
    varies: Varies,
    _subs: Vec<Subscription>,
}

/// What reads «Varies» in a multi-selection palette.
#[derive(Clone, Copy, Default)]
struct Varies {
    value: bool,
    precision: bool,
    tolerance: bool,
}

/// Live: a field the selected annotations differ in.
const VARIES: &str = "\u{ab}Varies\u{bb}";

impl PaletteDlg {
    /// The annotation as edited: on a hole callout with another value
    /// selected, the fields' precision / tolerance go to that value.
    pub fn annotation(&self) -> Annotation {
        let mut a = self.cur.clone();
        if self.hole && self.hole_sel != HoleValue::Diameter {
            let (p, t) = (a.format.precision, a.format.tolerance.clone());
            a.hole.get_or_insert_with(Default::default).set_value(self.hole_sel, p, t);
            (a.format.precision, a.format.tolerance) = self.diam.clone();
        }
        if a.hole.as_deref().is_some_and(|o| *o == Default::default()) {
            a.hole = None;
        }
        a
    }
}

impl PaletteDlg {
    /// Every annotation the palette edits, as edited: one, or the selection
    /// with the fields changed in the palette (the rest keep their own).
    pub fn targets(&self) -> Vec<Annotation> {
        let cur = self.annotation();
        if self.others.is_empty() {
            return vec![cur];
        }
        std::iter::once(&self.orig).chain(&self.others).map(|a| a.with_changes(&self.base, &cur)).collect()
    }

    /// The precision / tolerance lists read «Varies» while untouched.
    fn varies_precision(&self) -> bool {
        self.varies.precision && self.cur.format.precision == self.base.format.precision
    }

    fn varies_tolerance(&self) -> bool {
        self.varies.tolerance && self.tol == tol_name(&self.base)
    }
}

use noshape_ops::drawing::tolerance_name as tol_name;

impl DrawingEditor {
    /// Double-click / Edit… on a dimension.
    pub fn open_dim_palette(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.open_palette(id, false, window, cx);
    }

    /// Double-click on a hole callout.
    pub fn open_hole_callout(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.open_palette(id, true, window, cx);
    }

    fn open_palette(&mut self, id: u64, hole: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.current_sheet().annotations.iter().find(|x| x.id == id).cloned() else { return };
        // The rest of a selection of the same kind (live request 1744).
        let same = |x: &Annotation| if hole { matches!(x.kind, AnnotationKind::HoleCallout { .. }) } else { x.kind.is_dimension() };
        let others: Vec<Annotation> = if self.selection.contains(&Sel::Annotation(id)) {
            self.selection
                .iter()
                .filter_map(|s| if let Sel::Annotation(o) = s { Some(*o) } else { None })
                .filter(|o| *o != id)
                .filter_map(|o| self.current_sheet().annotations.iter().find(|x| x.id == o).cloned())
                .filter(same)
                .collect()
        } else {
            Vec::new()
        };
        let u = noshape_model::drawing::format::length_units(&self.drawing, &a.format);
        let num = |m: f64| noshape_model::drawing::format::format_number(m / u.meters(), None, 4);
        let (ta, tb) = match &a.format.tolerance {
            Tolerance::Symmetric { value } => (num(*value), String::new()),
            Tolerance::Deviation { upper, lower } | Tolerance::Limits { upper, lower } => (num(*upper), num(*lower)),
            _ => (String::new(), String::new()),
        };
        let value_of = |a: &Annotation| {
            let rotation = a.kind.view().and_then(|v| self.placement(v)).map(|p| p.rotation).unwrap_or(0.0);
            match (&a.kind, &a.format.value) {
                (AnnotationKind::LinearDimension { override_text: Some(t), .. }, _) => t.clone(),
                (_, Some(t)) => t.clone(),
                (k, None) => k.measured(rotation).map(|m| noshape_model::drawing::format::format_len(&self.drawing, &noshape_model::drawing::DimFormat { show_units: false, ..a.format.clone() }, m)).unwrap_or_default(),
            }
        };
        // Live request 1744: «Varies» in the value, prefix / suffix (and
        // the text above / below) empty, where the selection differs.
        let differ = |f: &dyn Fn(&Annotation) -> String| others.iter().any(|o| f(o) != f(&a));
        let varies = Varies {
            value: differ(&value_of),
            precision: others.iter().any(|o| o.format.precision != a.format.precision),
            tolerance: others.iter().any(|o| o.format.tolerance != a.format.tolerance),
        };
        let text = |f: &dyn Fn(&Annotation) -> String| if differ(f) { String::new() } else { f(&a) };
        let value_text = if varies.value { VARIES.to_string() } else { value_of(&a) };
        let (ta, tb) = if varies.tolerance { (String::new(), String::new()) } else { (ta, tb) };
        let area = |text: String, window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| TextareaState::new(window, cx).rows(1).default_value(text));
        let above = area(text(&|a| a.format.above.clone()), window, cx);
        let prefix = self.input(&text(&|a| a.format.prefix.clone()), window, cx);
        let value = self.input(&value_text, window, cx);
        let suffix = self.input(&text(&|a| a.format.suffix.clone()), window, cx);
        let below = area(text(&|a| a.format.below.clone()), window, cx);
        let tol_a = self.input(&ta, window, cx);
        let tol_b = self.input(&tb, window, cx);
        // Live: the prefix box has the focus.
        // Live 15: the prefix box has the focus. Set it after the double
        // click's own focus handling.
        let first = prefix.clone();
        window.defer(cx, move |window, cx| first.update(cx, |s, cx| s.focus(window, cx)));
        let mut subs = Vec::new();
        for (k, st) in [(1u8, &prefix), (2, &suffix), (4, &tol_a), (5, &tol_b), (6, &value)] {
            subs.push(cx.subscribe(st, move |this: &mut Self, _, ev: &InputEvent, cx| this.palette_input(k, ev, cx)));
        }
        for (k, st) in [(0u8, &above), (3, &below)] {
            subs.push(cx.subscribe(st, move |this: &mut Self, _, ev: &InputEvent, cx| this.palette_input(k, ev, cx)));
        }
        let tol = tol_name(&a);
        let diam = (a.format.precision, a.format.tolerance.clone());
        let multi = !others.is_empty();
        let committed = if crate::ui_script::active() { self.ui_annotations().into_iter().map(|(id, _, t)| (id, t)).collect() } else { Vec::new() };
        self.palette = Some(PaletteDlg { id, committed, hole, above, prefix, value, suffix, below, tol_a, tol_b, target: 1, tol, at: None, touched: false, retext: None, orig: a.clone(), base: a.clone(), cur: a, hole_sel: HoleValue::Diameter, diam, others, varies, _subs: subs });
        // Several: what the palette shows as opened is the base the edits are
        // measured from.
        if multi {
            self.palette_from_inputs(cx);
            if let Some(d) = &mut self.palette {
                d.base = d.annotation();
            }
        }
        self.tool = Tool::Select;
        cx.notify();
    }

    /// A palette field changed (`k`: 0 above, 1 prefix, 2 suffix, 3 below, then the tolerance's and the value), or Enter:
    /// it makes the edit, in Text above / below with the line break it adds (live drw-dimension-text-above-below: "REF\n").
    fn palette_input(&mut self, k: u8, ev: &InputEvent, cx: &mut Context<Self>) {
        match ev {
            InputEvent::Change => {
                if let Some(d) = self.palette.as_mut().filter(|_| k < 4) {
                    d.target = k;
                }
                self.palette_from_inputs(cx);
            }
            InputEvent::PressEnter { .. } => {
                if matches!(k, 0 | 3) {
                    self.palette_from_inputs(cx);
                }
                self.commit_palette(cx);
            }
            _ => {}
        }
    }

    /// Read the text fields into the edited annotation and preview it.
    fn palette_from_inputs(&mut self, cx: &mut Context<Self>) {
        let u = self.palette.as_ref().map(|d| noshape_model::drawing::format::length_units(&self.drawing, &d.cur.format));
        // The measured value: a typed one different from it overrides (an
        // existing override stays while other fields change).
        let measured = self.palette.as_ref().map(|d| self.palette_measured(d));
        let Some(d) = &mut self.palette else { return };
        let Some(u) = u else { return };
        let val = |st: &Entity<InputState>| st.read(cx).value().to_string();
        let m = |st: &Entity<InputState>| val(st).trim().replace('−', "-").parse::<f64>().ok().map(|v| v * u.meters());
        let f = &mut d.cur.format;
        f.above = d.above.read(cx).value().to_string();
        f.below = d.below.read(cx).value().to_string();
        f.prefix = val(&d.prefix);
        f.suffix = val(&d.suffix);
        let was_fit = matches!(f.tolerance, noshape_model::drawing::Tolerance::Fit { .. });
        noshape_ops::drawing::set_tolerance(f, d.tol, m(&d.tol_a).unwrap_or(0.0), m(&d.tol_b).unwrap_or(0.0));
        // A hole callout's new fit is a Clearance one with no class yet (live2 drw-hcallout-fit: Fit › Clearance,
        // None, "⌀.197 THRU"; a dimension's starts User defined).
        if let (true, false, noshape_model::drawing::Tolerance::Fit { hole, .. }) = (d.hole, was_fit, &mut f.tolerance) {
            hole.clear();
            f.fit.fit_type = noshape_model::drawing::FitType::Clearance;
        }
        // A typed value overrides the dimension's text (D39).
        let typed = d.retext.clone().unwrap_or_else(|| val(&d.value));
        if typed == VARIES {
            self.palette_preview(cx);
            return;
        }
        let over = (typed.trim() != measured.unwrap_or_default().trim() && !typed.trim().is_empty()).then(|| typed.clone());
        match &mut d.cur.kind {
            AnnotationKind::LinearDimension { override_text, .. } => *override_text = over,
            AnnotationKind::HoleCallout { .. } => {}
            _ => d.cur.format.value = over,
        }
        self.palette_preview(cx);
    }

    /// A click on a value of the hole callout preview (Override
    /// precision/tolerance, live 1707): the fields switch to that value's
    /// own precision and tolerance; the one left keeps its settings.
    fn select_hole_value(&mut self, k: HoleValue, window: &mut Window, cx: &mut Context<Self>) {
        let u = self.palette.as_ref().map(|d| noshape_model::drawing::format::length_units(&self.drawing, &d.cur.format));
        let Some(d) = &mut self.palette else { return };
        let Some(u) = u else { return };
        if d.hole_sel == k {
            return;
        }
        let a = d.annotation();
        let (p, t) = match k {
            HoleValue::Diameter => (a.format.precision, a.format.tolerance.clone()),
            _ => a.hole.as_deref().and_then(|o| o.value(k)).map(|o| (o.precision, o.tolerance.clone())).unwrap_or((None, Tolerance::None)),
        };
        d.diam = (a.format.precision, a.format.tolerance.clone());
        d.cur = a;
        (d.cur.format.precision, d.cur.format.tolerance) = (p, t);
        d.hole_sel = k;
        d.tol = tol_name(&d.cur);
        let num = |m: f64| noshape_model::drawing::format::format_number(m / u.meters(), None, 4);
        let (ta, tb) = match &d.cur.format.tolerance {
            Tolerance::Symmetric { value } => (num(*value), String::new()),
            Tolerance::Deviation { upper, lower } | Tolerance::Limits { upper, lower } => (num(*upper), num(*lower)),
            _ => (String::new(), String::new()),
        };
        let (sa, sb) = (d.tol_a.clone(), d.tol_b.clone());
        sa.update(cx, |s, cx| s.set_value(ta, window, cx));
        sb.update(cx, |s, cx| s.set_value(tb, window, cx));
        self.palette_from_inputs(cx);
    }

    /// The dimension's measured value as its value box shows it at the palette's current format.
    fn palette_measured(&self, d: &PaletteDlg) -> String {
        let rotation = d.orig.kind.view().and_then(|v| self.placement(v)).map(|p| p.rotation).unwrap_or(0.0);
        let fmt = noshape_model::drawing::DimFormat { show_units: false, value: None, ..d.cur.format.clone() };
        d.orig.kind.measured(rotation).map(|m| noshape_model::drawing::format::format_len(&self.drawing, &fmt, m)).unwrap_or_default()
    }

    /// Change the edited annotation (dropdowns, toggles) and preview it.
    /// A pick in one of its lists or toggles: made at once, so Esc closing the palette keeps it (live: a precision
    /// picked stays after Esc, behaviours "Dimension palette opened by double-click", drw-hole-callout-palette).
    pub(crate) fn edit_palette(&mut self, f: impl FnOnce(&mut PaletteDlg), cx: &mut Context<Self>) {
        let before = self.palette.as_ref().map(|d| self.palette_measured(d));
        if let Some(d) = &mut self.palette {
            f(d);
        }
        if let Some(d) = &self.palette
            && !d.hole
            && before.as_deref() == Some(d.retext.clone().unwrap_or_else(|| d.value.read(cx).value().to_string()).as_str())
        {
            let after = self.palette_measured(d);
            if let Some(d) = &mut self.palette {
                d.retext = Some(after);
            }
        }
        self.palette_from_inputs(cx);
        self.commit_palette(cx);
    }

    fn palette_preview(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.palette else { return };
        let mut dr = self.drawing.clone();
        for t in d.targets() {
            if let Some(a) = dr.sheets[self.sheet].annotations.iter_mut().find(|a| a.id == t.id) {
                *a = t;
            }
        }
        self.set_preview(Some(dr), cx);
        cx.notify();
    }

    /// Enter in one of the palette's boxes: its edits are made, the palette stays open (live2 drw-dimension-tolerance-
    /// symmetrical step 14).
    fn commit_palette(&mut self, cx: &mut Context<Self>) {
        let Some(d) = &self.palette else { return };
        let targets = d.targets();
        if !targets.iter().any(|t| std::iter::once(&d.orig).chain(&d.others).any(|o| o.id == t.id && o != t)) {
            return;
        }
        let name = if d.hole { "Edit hole callout" } else { "Edit dimension" };
        self.set_preview(None, cx);
        let made = targets.clone();
        self.edit_sheet(name, cx, |s| {
            for t in made {
                if let Some(a) = s.annotations.iter_mut().find(|a| a.id == t.id) {
                    *a = t;
                }
            }
        });
        let Some(d) = &mut self.palette else { return };
        let mut made = targets.into_iter();
        if let Some(first) = made.next() {
            d.orig = first;
        }
        d.others = made.collect();
        cx.notify();
    }

    /// Close the palette, its edits made (Esc and a click away alike: live dp142, dp213-value-escape).
    pub fn close_palette(&mut self, cx: &mut Context<Self>) {
        self.launcher.opened = false;
        let Some(d) = self.palette.take() else { return };
        self.set_preview(None, cx);
        let targets = d.targets();
        let changed = targets.iter().any(|t| std::iter::once(&d.orig).chain(&d.others).any(|o| o.id == t.id && o != t));
        if changed {
            self.edit_sheet(if d.hole { "Edit hole callout" } else { "Edit dimension" }, cx, |s| {
                for t in targets {
                    if let Some(a) = s.annotations.iter_mut().find(|a| a.id == t.id) {
                        *a = t;
                    }
                }
            });
        }
        cx.notify();
    }

    /// Where the palette sits (editor px): its left edge just right of the annotation's text, its main row starting at
    /// the text's centre line, 42 px below its top (live2 dim-palette-halo: a 407 x 133 popup at y 594 for text centred
    /// at 636.5).
    pub(crate) fn palette_at(&self, id: u64) -> [f32; 2] {
        const MAIN_ROW: f64 = 42.;
        let Some(b) = &self.built else { return [200., 120.] };
        let picks = self.picks_of(Sel::Annotation(id));
        let (mut x, mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for t in b.geometry.texts.iter().filter(|t| picks.contains(&t.pick)) {
            use noshape_model::drawing::sheet::Anchor;
            let w = noshape_model::drawing::font::text_width(&t.text, t.height);
            let (dx, dy) = match t.anchor {
                Anchor::BottomLeft => (w, 0.),
                Anchor::BottomCenter => (w / 2., 0.),
                Anchor::Center => (w / 2., -t.height / 2.),
                Anchor::TopLeft => (w, -t.height),
                Anchor::TopCenter => (w / 2., -t.height),
            };
            x = x.max(t.pos[0] + dx);
            lo = lo.min(t.pos[1] + dy);
            hi = hi.max(t.pos[1] + dy + t.height);
        }
        if !x.is_finite() {
            return [200., 120.];
        }
        let s = self.size_px();
        let px_x = (x - self.center[0]) * self.zoom + s[0] / 2.0;
        let px_mid = (self.center[1] - (lo + hi) / 2.0) * self.zoom + s[1] / 2.0;
        [(px_x as f32).clamp(0., (s[0] as f32 - 500.).max(0.)), ((px_mid - MAIN_ROW) as f32).clamp(0., (self.page_px()[1] as f32 - 200.).max(0.))]
    }

    pub fn render_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if let Some((st, t)) = self.palette.as_mut().and_then(|d| Some((d.value.clone(), d.retext.take()?))) {
            st.update(cx, |s, cx| s.set_value(t, window, cx));
        }
        let d = self.palette.as_ref()?;
        let ink = noshape_ui::role::text_primary();
        let ed = cx.entity();
        let at = d.at.unwrap_or_else(|| self.palette_at(d.id));
        if d.at.is_none()
            && let Some(p) = &mut self.palette
        {
            p.at = Some(at);
        }
        let d = self.palette.as_ref()?;
        let hole = d.hole;
        let opts = d.cur.hole.as_deref().cloned().unwrap_or_default();
        let fmt = d.cur.format.clone();
        let sheet = self.current_sheet();
        let units = fmt.units;
        // Live numfmt-1118: the drawing's units in brackets ("(in)"), a unit picked bare ("ft in").
        let unit_label = match units {
            None => format!("({})", noshape_model::drawing::format::length_units(&self.drawing, &fmt).symbol()),
            Some(u) if u.symbol().is_empty() => "ft in".to_string(),
            Some(u) => u.symbol().to_string(),
        };
        // Live's recorder reads the dimension palette's one text, its unit (live2 drw-dimension-edit: "(in)"), then an
        // open drop-down's rows (live2 drw-dimension-dblclick-precision: "(in)", "0", "0.1", …).
        // Since 2026-11-15.1 it reads the palette's fields, the value as "Quantity" (live2 drw-dimension-dblclick-precision
        // 11-15); the runner takes `old` for older takes.
        if !hole && crate::ui_script::active() {
            let rows: Vec<serde_json::Value> = crate::os_menu::ui_state(cx).and_then(|l| l["rows"].as_array().cloned()).unwrap_or_default();
            let text: Vec<serde_json::Value> = std::iter::once(serde_json::json!(unit_label)).chain(rows).collect();
            let value = |st: &Entity<InputState>| st.read(cx).value().to_string();
            let fields = serde_json::json!([
                { "label": "Text above", "kind": "input", "value": d.above.read(cx).value().to_string() },
                { "label": "Prefix", "kind": "input", "value": value(&d.prefix) },
                { "label": "Quantity", "kind": "combo", "value": value(&d.value) },
                { "label": "Value", "kind": "text", "value": limit_word(d.tol) },
                { "label": "Units", "kind": "select", "value": unit_label },
                { "label": "Suffix", "kind": "input", "value": value(&d.suffix) },
                { "label": "Text below", "kind": "input", "value": d.below.read(cx).value().to_string() },
            ]);
            crate::ui_script::note_dialog(|| serde_json::json!({
                "kind": "palette",
                "title": "Dimension palette",
                "fields": fields,
                "old": { "kind": "drawing-panel", "title": unit_label, "text": text },
            }));
        }
        // A focused box: live's 1 px rgba(82,168,236,.8) border with an 8 px
        // rgba(82,168,236,.6) glow (dom/drawing-dimension-edit-dialog.txt).
        let focus_id = [&d.prefix, &d.value, &d.suffix, &d.tol_a, &d.tol_b].into_iter().find(|st| st.read(cx).focus_handle(cx).is_focused(window)).map(|st| st.entity_id());
        // The new look's boxes and buttons are all md high.
        let tall = |own: f32| f32::from(noshape_ui::md(own));
        let gap = |own: f32| px(noshape_ui::row_gap(own));
        let boxed = |on: bool, w: Option<f32>, h: f32, input: AnyElement| {
            let b = div()
                .h(px(h))
                .border_1()
                .border_color(match on {
                    true if noshape_ui::floating() => noshape_ui::role::accent_fill().into(),
                    true => Hsla::from(noshape_ui::role::drawing_search_focus()),
                    false => noshape_ui::role::drawing_search_line().into(),
                })
                .when(on && !noshape_ui::floating(), |e| e.shadow(noshape_ui::shade(&noshape_ui::t().drawing.search_glow)))
                .rounded(noshape_ui::corner(4.))
                .bg(crate::drawing_view::panel_ground())
                .flex()
                .items_center()
                .px(noshape_ui::spaced(3.))
                .map(noshape_ui::input_box)
                // Live: the text fields are 14 px `#555` (dom/drawing-dimension-edit-dialog.txt).
                .text_color(noshape_ui::ink(noshape_ui::role::text_label()))
                .child(input);
            match w {
                Some(w) => b.w(px(w)),
                None => b.w_full(),
            }
        };
        let field = |st: &Entity<InputState>, w: Option<f32>, h: f32| {
            let input = Input::new(st).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).appearance(false).xsmall().px(noshape_ui::typed_side(4.));
            boxed(focus_id == Some(st.entity_id()), w, h, input.into_any_element())
        };
        // Live's textareas, 22 px high whatever they hold (dom/drawing-dimension-edit-dialog.txt).
        let area_id = [&d.above, &d.below].into_iter().find(|st| st.read(cx).focus_handle(cx).is_focused(window)).map(|st| st.entity_id());
        let area = |st: &Entity<TextareaState>| {
            noshape_ui::tab_leaves(boxed(area_id == Some(st.entity_id()), None, tall(22.), Textarea::new(st).appearance(false).h(noshape_ui::xs(20.)).text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).into_any_element()))
        };
        type Act = std::rc::Rc<dyn Fn(&mut PaletteDlg)>;
        // Live 463, 466: a white combo, 1 px `#ccc`, radius 4: the value and a
        // 20 px caret cell with its own left rule (`h` 28, or the hole
        // callout's 54 px count / units).
        let combo = |id: &'static str, label: AnyElement, w: f32, h: f32, items: Vec<(String, bool, Act)>| -> AnyElement {
            let ed = ed.clone();
            Button::new(id)
                .ghost()
                .w(px(w))
                .h(px(h))
                .p_0()
                .bg(crate::drawing_view::panel_ground())
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .rounded(noshape_ui::corner(4.))
                .map(noshape_ui::input_box)
                .child(
                    h_flex()
                        .size_full()
                        .child(div().flex_1().min_w_0().flex().justify_center().child(label))
                        .child(div().w(noshape_ui::length::slot_sm()).h_full().flex_none().flex().items_center().justify_center().border_l_1().border_color(noshape_ui::rule(noshape_ui::role::border_field())).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::drawing_field_ink()))),
                )
                .os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                // As wide as the button, or as the longest row (a browser
                // select; "Fit with tolerance" ran out of a 45 px list).
                m = m.min_width(widest(&items));
                for (l, on, f) in &items {
                    let (e, f) = (ed.clone(), f.clone());
                    m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_palette(|d| f(d), cx))));
                }
                m
            })
            .into_any_element()
        };
        let menu = |id: &'static str, label: AnyElement, w: f32, items: Vec<(String, bool, Act)>| combo(id, label, w, tall(28.), items);
        let menu_tall = |id: &'static str, label: AnyElement, w: f32, h: f32, items: Vec<(String, bool, Act)>| combo(id, label, w, h, items);
        let small = |s: String| div().text_size(noshape_ui::text_step(12.)).text_color(ink).child(s).into_any_element();
        // Units (D34): the drawing's entry "… (Drawing)" in the list.
        let mut unit_items: Vec<(String, bool, Act)> = DimUnits::ALL.iter().map(|&u| (u.name().to_string(), units == Some(u), std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.units = Some(u)) as Act)).collect();
        let drawing_units = if self.drawing.units_mm { "Millimeters (Drawing)" } else { "Inches (Drawing)" };
        unit_items.insert(if self.drawing.units_mm { 1 } else { 4 }, (drawing_units.to_string(), units.is_none(), std::rc::Rc::new(|d: &mut PaletteDlg| d.cur.format.units = None) as Act));
        // Live: the drawing's own entry follows its Dual setting (asb 10-24:
        // Single unit | Dual unit | Dual unit (Drawing); drawing/461 with dual
        // off: Single unit | Single unit (Drawing) | Dual unit).
        let entries: [(&str, Option<bool>); 3] = if self.drawing.props.dual.show {
            [("Single unit", Some(false)), ("Dual unit", Some(true)), ("Dual unit (Drawing)", None)]
        } else {
            [("Single unit", Some(false)), ("Single unit (Drawing)", None), ("Dual unit", Some(true))]
        };
        let dual_items: Vec<(String, bool, Act)> = entries
            .iter()
            .map(|&(l, v)| (l.to_string(), fmt.dual == v, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.dual = v) as Act))
            .collect();
        let precision = fmt.precision;
        let angular = matches!(d.cur.kind, AnnotationKind::AngularDimension { .. });
        let props = &self.drawing.props;
        let own = if angular { props.angular_precision.unwrap_or(1) } else { props.precision.unwrap_or(3) };
        let fractional = !angular && matches!(noshape_model::drawing::format::length_units(&self.drawing, &fmt), noshape_model::drawing::DimUnits::InchFraction | noshape_model::drawing::DimUnits::FeetInches);
        let precisions = precision_list(own, fractional);
        let prec_items: Vec<(String, bool, Act)> = precisions.iter().map(|(l, v)| { let v = *v; (l.clone(), precision == v, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.precision = v) as Act) }).collect();
        let prec_label = if d.varies_precision() { VARIES.to_string() } else { precisions.iter().find(|x| x.1 == precision).map(|x| x.0.clone()).unwrap_or_default() };
        // Live 1744: a tolerance the selection differs in: «Varies», no field.
        let tol = if d.varies_tolerance() { VARIES } else { d.tol };
        // A hole callout's values other than the hole Ø take no fits (live
        // 1707: None … MAX).
        let tol_list: &'static [&'static str] = match (hole, d.hole_sel) {
            (true, HoleValue::Diameter) => &HOLE_TOLERANCES,
            (true, _) => &HOLE_TOLERANCES[..6],
            _ => &DIM_TOLERANCES,
        };
        let tol_items: Vec<(String, bool, Act)> = tol_list.iter().map(|&l| (l.to_string(), tol == l, std::rc::Rc::new(move |d: &mut PaletteDlg| d.tol = l) as Act)).collect();
        let symbols = {
            let ed = ed.clone();
            Button::new("dp-sym").ghost().w(noshape_ui::text_width(45.)).h(px(tall(30.))).p_0().border_1().border_color(noshape_ui::role::border_field()).rounded(noshape_ui::corner(4.)).map(noshape_ui::choice_value).map(noshape_ui::input_box).child(h_flex().gap(noshape_ui::between(5.)).child(div().text_size(noshape_ui::text_step(20.)).text_color(ink).child("Ø")).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::drawing_field_ink()))).os_dropdown_menu("dp-sym-dd", true, move |mut m, _, _| {
                for s in SYMBOLS {
                    let e = ed.clone();
                    m = m.item(crate::os_menu::OsMenuItem::new(s).on_click(move |_, window, cx| {
                        e.update(cx, |t, cx| {
                            let Some(d) = &t.palette else { return };
                            match d.target {
                                k @ (0 | 3) => {
                                    let st = if k == 0 { d.above.clone() } else { d.below.clone() };
                                    st.update(cx, |st, cx| {
                                        let v = format!("{}{s}", st.value());
                                        st.set_value(v, window, cx)
                                    });
                                }
                                k => {
                                    let st = if k == 2 { d.suffix.clone() } else { d.prefix.clone() };
                                    st.update(cx, |st, cx| {
                                        let v = format!("{}{s}", st.value());
                                        st.set_value(v, window, cx)
                                    });
                                }
                            }
                            t.palette_from_inputs(cx);
                        })
                    }));
                }
                m
            })
            .into_any_element()
        };
        // Live palette buttons: 30 px tall, 1 px #ccc border, 4 px radius;
        // a ▾ list when `items` isn't empty (`right` rounds only the right
        // side, the value combo's caret).
        let pbutton = |id: &'static str, content: AnyElement, w: f32, items: Vec<(String, bool, Act)>, right: bool| -> AnyElement {
            let ed = ed.clone();
            Button::new(id)
                .ghost()
                .w(px(w))
                .h(px(tall(30.)))
                .p_0()
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .map(noshape_ui::pane_press)
                .when(right, |b| b.rounded_r(noshape_ui::corner(4.)).rounded_l(gpui_kit::px(0.)))
                .when(!right, |b| b.rounded(noshape_ui::corner(4.)))
                // Live: the content and an 8 x 4 black caret.
                .child(h_flex().gap(noshape_ui::between(3.)).child(content).child(crate::os_ui::glyph(crate::os_ui::GLYPH_CARET, 8., noshape_ui::role::drawing_field_ink())))
                .os_dropdown_menu(SharedString::from(format!("{id}-dd")), true, move |mut m, _, _| {
                    // Esc closes the list and the palette together (live2 drw-dimension-palette-esc-twice).
                    let shut = ed.clone();
                    m = m.min_width(widest(&items)).on_first_escape(move |window, cx| {
                        shut.update(cx, |t, cx| t.close_palette(cx));
                        window.dispatch_action(Box::new(crate::os_menu::MenuDismiss), cx);
                    });
                    for (l, on, f) in &items {
                        let (e, f) = (ed.clone(), f.clone());
                        m = m.item(crate::os_menu::OsMenuItem::new(l.clone()).checked(*on).on_click(move |_, _, cx| e.update(cx, |t, cx| t.edit_palette(|d| f(d), cx))));
                    }
                    m
                })
                .into_any_element()
        };
        let icon_toggle = |id: &'static str, content: AnyElement, tip: &'static str, on: bool, f: fn(&mut PaletteDlg), cx: &mut Context<Self>| -> AnyElement {
            crate::ui_script::mark(div(), move || format!("button:{tip}"))
                .id(id)
                .size(px(tall(30.)))
                .flex()
                .items_center()
                .justify_center()
                .rounded(noshape_ui::corner(4.))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .when(on, |e| e.bg(noshape_ui::role::surface_tool_on()))
                .cursor_pointer()
                .map(|e| noshape_ui::pane_toggle(e, on))
                .child(content)
                .tooltip(crate::ui::tooltip(tip))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.edit_palette(f, cx)))
                .into_any_element()
        };
        // A dual shown: the bracketed row's units (live2 behaviours "studios (11-17, low)").
        let dual_shown = fmt.dual.unwrap_or(self.drawing.props.dual.show) && !matches!(d.cur.kind, AnnotationKind::AngularDimension { .. });
        let dual_unit_label = {
            let du = noshape_model::drawing::format::dual_units(&self.drawing, &fmt);
            if du.symbol().is_empty() { "(ft-in)".to_string() } else { format!("({})", du.symbol()) }
        };
        // The middle row.
        // Under Override, the selected value as shown (live drw-hcallout-fit: the Precision combo reads ".197").
        let mut hole_value = String::new();
        let middle = if hole {
            let n = noshape_model::drawing::build::hole_callout_count(sheet, &self.sources, &d.cur).unwrap_or(1);
            let eff = d.annotation();
            let core = Annotation { format: noshape_model::drawing::DimFormat { prefix: String::new(), suffix: String::new(), above: String::new(), below: String::new(), reference: false, ..eff.format.clone() }, ..eff };
            // Its values: with Override, a click selects one (orange).
            let sel = opts.override_tol.then_some(d.hole_sel);
            let mut preview = Vec::new();
            let lines = noshape_model::drawing::build::hole_callout_preview(&self.drawing, sheet, &self.sources, &core).unwrap_or_default();
            hole_value = lines.iter().flatten().find(|r| r.1 == Some(d.hole_sel)).map(|r| r.0.clone()).unwrap_or_default();
            // Live's recorder (2026-11-15.1, live drw-hole-callout-palette): the palette's fields, the value as one text
            // and, under Override, the selected value at its precision.
            if crate::ui_script::active() {
                // (The count is its Quantity's, not the value's.)
                let count = format!("{n}{} ", self.drawing.props.hole_indicator);
                // The primary callout only: a dual's bracketed lines aren't in the field (live2 drw-hcallout-palette-dual).
                let single = Annotation { format: noshape_model::drawing::DimFormat { dual: Some(false), ..core.format.clone() }, ..core.clone() };
                let primary = noshape_model::drawing::build::hole_callout_preview(&self.drawing, sheet, &self.sources, &single).unwrap_or_default();
                let value = primary.iter().map(|l| l.iter().map(|r| r.0.as_str()).collect::<String>()).collect::<Vec<_>>().join(" ");
                let value = value.strip_prefix(&count).map(str::to_string).unwrap_or(value);
                let picked = hole_value.clone();
                let text = |st: &Entity<InputState>| st.read(cx).value().to_string();
                let mut fields = vec![
                    serde_json::json!({ "label": "Text above", "kind": "input", "value": d.above.read(cx).value().to_string() }),
                    serde_json::json!({ "label": "Prefix", "kind": "input", "value": text(&d.prefix) }),
                    serde_json::json!({ "label": "Quantity", "kind": "combo", "value": format!("{n}{}", self.drawing.props.hole_indicator) }),
                    serde_json::json!({ "label": "Value", "kind": "text", "value": value }),
                    // With its dual shown, the bracketed row above holds the first Units list (live2 behaviours
                    // "studios (11-17, low)": "(mm)" after Dual unit).
                    serde_json::json!({ "label": "Units", "kind": "select", "value": if dual_shown { dual_unit_label.clone() } else { unit_label.clone() } }),
                    serde_json::json!({ "label": "Suffix", "kind": "input", "value": text(&d.suffix) }),
                    serde_json::json!({ "label": "Text below", "kind": "input", "value": d.below.read(cx).value().to_string() }),
                    serde_json::json!({ "label": "Override precision/tolerance", "kind": "checkbox", "value": opts.override_tol }),
                ];
                if opts.override_tol {
                    fields.push(serde_json::json!({ "label": "Precision", "kind": "combo", "value": picked }));
                }
                // The override row's Tolerance button tip as `texts` (the drawing matrix; live dom drawing-hole-callout-fit).
                let texts: &[&str] = if opts.override_tol { &["Tolerance"] } else { &[] };
                crate::ui_script::note_dialog(|| serde_json::json!({ "kind": "palette", "title": "Dimension palette", "fields": fields, "texts": texts }));
            }
            // The count is the Quantity's, not in the callout body (live drw-hcallout-fit 12: "3X" ▾ beside "⌀.197 THRU").
            let mut lines = lines;
            let count = format!("{n}{}", self.drawing.props.hole_indicator);
            if let Some(first) = lines.first_mut().and_then(|l| l.first_mut())
                && let Some(rest) = first.0.strip_prefix(&count)
            {
                first.0 = rest.trim_start().to_string();
            }
            for (li, runs) in lines.into_iter().enumerate() {
                let mut line = h_flex();
                for (ri, (text, k)) in runs.into_iter().enumerate() {
                    let mut run = div().id(SharedString::from(format!("dp-hv-{li}-{ri}"))).child(text);
                    if let (Some(k), Some(s)) = (k, sel) {
                        run = run.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, window, cx| this.select_hole_value(k, window, cx))).map(|d| noshape_ui::answering(d, k == s));
                        if k == s {
                            run = run.bg(noshape_ui::chosen(noshape_ui::role::drawing_found())).text_color(noshape_ui::role::text_primary());
                        }
                    }
                    line = line.child(run);
                }
                preview.push(line);
            }
            let counts: Vec<(String, bool, Act)> = HoleCount::ALL.iter().map(|&c| (c.name().to_string(), opts.count == c, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.hole.get_or_insert_with(Default::default).count = c) as Act)).collect();
            // One line of callout: 30 px fields (live drw-hcallout-fit 12), taller for a counterbore's lines.
            let row_h = if preview.len() <= 1 { tall(30.) } else { 54. };
            h_flex()
                .gap(gap(4.))
                .h(px(if noshape_ui::floating() { row_h } else { row_h + 2. }))
                .child(crate::ui_script::mark(field(&d.prefix, Some(80.), row_h), || "field:Prefix".into()))
                // Live drawing-hole-callout-panel: "Count type: <type>".
                .child(crate::ui_script::mark(div().id("dp-count-tip"), || "dropdown:Count type".into()).tooltip(crate::ui::tooltip(format!("Count type: {}", opts.count.name()))).child(menu_tall("dp-count", small(format!("{n}{}", self.drawing.props.hole_indicator)), 104., row_h, counts)))
                .child(v_flex().w(noshape_ui::text_width(145.)).h(px(row_h)).px(noshape_ui::spaced(10.)).justify_center().rounded(px(noshape_ui::t().radius.small)).bg(noshape_ui::role::drawing_symbol_name()).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_unit()).children(preview))
                .child(crate::ui_script::mark(div().id("dp-hunits-tip"), || "dropdown:Units".into()).tooltip(crate::ui::tooltip("Dimension units")).child(menu_tall("dp-units", small(unit_label), 58., row_h, unit_items)))
                .child(crate::ui_script::mark(field(&d.suffix, Some(80.), row_h), || "field:Suffix".into()))
        } else {
            // Live drawing/15 (dom/drawing-dimension-edit-dialog.txt): prefix
            // 80, the value 85 + ▾ 20 (precision), the tolerance icon 45, the
            // units 60, suffix 80; 30 px tall, 2 px apart.
            let value_combo = h_flex()
                .h(px(tall(30.)))
                .ml(noshape_ui::nudge(10.))
                .child(div().w(noshape_ui::text_width(85.)).h(px(tall(30.))).border_1().border_color(noshape_ui::role::border_divider()).rounded_l(noshape_ui::corner(4.)).bg(crate::drawing_view::panel_ground()).flex().items_center().px(noshape_ui::spaced(6.)).text_color(noshape_ui::ink(noshape_ui::role::text_label())).map(noshape_ui::input_box).child(Input::new(&d.value).appearance(false).xsmall().text_size(noshape_ui::text_step(14.)).text_center()))
                .child(crate::ui_script::mark(div().id("dp-prec-tip"), { let t = format!("Precision: {prec_label}"); move || format!("button:{t}") }).tooltip(crate::ui::tooltip(format!("Precision: {prec_label}"))).child(pbutton("dp-prec", div().into_any_element(), 20., prec_items.clone(), true)));
            let tol_icon = v_flex()
                .items_center()
                .line_height(noshape_ui::text_line(8.))
                .child(div().text_size(noshape_ui::picture_text(7.)).text_color(noshape_ui::role::text_rounding()).child("+0.01"))
                .child(div().text_size(noshape_ui::text_step(10.)).text_color(ink).child("1.500"))
                .child(div().text_size(noshape_ui::picture_text(7.)).text_color(noshape_ui::role::text_rounding()).child("−0.01"))
                .into_any_element();
            h_flex()
                .gap(gap(2.))
                .h(noshape_ui::md(32.))
                .child(crate::ui_script::mark(field(&d.prefix, Some(80.), tall(30.)), || "field:Prefix".into()))
                .child(crate::ui_script::mark(value_combo, || "field:Quantity".into()))
                // Live drawing-hole-callout-panel: "Tolerance: <type>".
                .child(crate::ui_script::mark(div().ml(noshape_ui::nudge(3.)).id("dp-tol-tip").debug_selector(|| "dp-tol-tip".into()), { let t = format!("Tolerance: {tol}"); move || format!("button:{t}") }).tooltip(crate::ui::tooltip(format!("Tolerance: {tol}"))).child(pbutton("dp-tol", tol_icon, noshape_ui::padded_side(45., 52.), tol_items.clone(), false)))
                .children(limit_word(d.tol).map(|w| div().debug_selector(|| "dp-limit-word".into()).w(noshape_ui::text_width(33.)).pl(noshape_ui::spaced(5.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).child(w)))
                .child(crate::ui_script::mark(crate::ui_script::mark(div().ml(noshape_ui::nudge(4.)).debug_selector(|| "dp-units".into()).id("dp-units-tip"), || "button:Dimension units".into()), || "dropdown:Units".into()).tooltip(crate::ui::tooltip("Dimension units")).child(pbutton("dp-units", div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(ink).child(unit_label).into_any_element(), 60., unit_items, false)))
                .child(crate::ui_script::mark(div().ml(noshape_ui::nudge(4.)).child(field(&d.suffix, Some(80.), tall(30.))), || "field:Suffix".into()))
        };
        // The dual row (live asbdd-9, a dimension showing its dual): "[ 0.39 ▾
        // (in) ▾ 👁 ]" on grey, the value read only; precision, units and
        // Show/hide units are this dimension's ("(Drawing)": Drawing
        // properties › Dual).
        // A hole callout's (live2 behaviours "studios (11-17, low)"): "[ Ø5.00 THRU (mm)▾ 👁 ]", its dual callout
        // without the count, no precision list.
        let dual_row = if dual_shown {
            use noshape_model::drawing::format as nf;
            let rotation = d.cur.kind.view().and_then(|v| self.placement(v)).map(|p| p.rotation).unwrap_or(0.0);
            let value = if hole {
                let lines = noshape_model::drawing::build::hole_callout_preview(&self.drawing, sheet, &self.sources, &d.annotation()).unwrap_or_default();
                let n = noshape_model::drawing::build::hole_callout_count(sheet, &self.sources, &d.cur).unwrap_or(1);
                let count = format!("{n}{} ", self.drawing.props.hole_indicator);
                let dual: Vec<String> = lines.iter().map(|l| l.iter().map(|r| r.0.as_str()).collect::<String>()).filter(|t| t.starts_with('[') || t.ends_with(']')).collect();
                let joined = dual.join(" ");
                let body = joined.trim_start_matches('[').trim_end_matches(']').trim();
                body.strip_prefix(&count).unwrap_or(body).to_string()
            } else {
                d.cur.kind.measured(rotation).map(|m| nf::dual_value(&self.drawing, &fmt, m)).unwrap_or_default()
            };
            let du = nf::dual_units(&self.drawing, &fmt);
            let drawing_du = self.drawing.props.dual.units_for(!nf::length_units(&self.drawing, &fmt).imperial());
            let dprec = fmt.dual_fmt.precision;
            let prec_items: Vec<(String, bool, Act)> = PRECISIONS.iter().map(|&(l, v)| (l.to_string(), dprec == v, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.dual_fmt.precision = v) as Act)).collect();
            let own = fmt.dual_fmt.units;
            let mut unit_items: Vec<(String, bool, Act)> = DimUnits::ALL.iter().map(|&u| (u.name().to_string(), own == Some(u), std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.dual_fmt.units = Some(u)) as Act)).collect();
            let at = DimUnits::ALL.iter().position(|&u| u == drawing_du).map_or(0, |i| i + 1);
            unit_items.insert(at, (format!("{} (Drawing)", drawing_du.name()), own.is_none(), std::rc::Rc::new(|d: &mut PaletteDlg| d.cur.format.dual_fmt.units = None) as Act));
            let unit_label = if du.symbol().is_empty() { "(ft-in)".to_string() } else { format!("({})", du.symbol()) };
            let shown = nf::dual_shows_unit(&self.drawing, &fmt);
            let bracket = |s: &'static str| div().w(noshape_ui::text_width(14.)).flex().justify_center().text_size(noshape_ui::text_step(28.)).font_weight(noshape_ui::light()).text_color(noshape_ui::role::text_mark()).child(s);
            let eye = crate::ui_script::mark(div(), || "button:Show/hide units".into())
                .id("dp-dual-units")
                .size(px(tall(30.)))
                .flex()
                .items_center()
                .justify_center()
                .rounded(noshape_ui::corner(4.))
                .border_1()
                .border_color(noshape_ui::role::border_field())
                .when(shown, |e| e.bg(noshape_ui::role::surface_tool_on()))
                .cursor_pointer()
                .map(|e| noshape_ui::pane_toggle(e, shown))
                .child(crate::ui::glyph("eye", 16., ink))
                .tooltip(crate::ui::tooltip("Show/hide units"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.edit_palette(move |d| d.cur.format.dual_fmt.show_unit = Some(!shown), cx)));
            Some(
                h_flex()
                    .h(noshape_ui::md(34.))
                    .pl(noshape_ui::spaced(70.))
                    .gap(noshape_ui::between(2.))
                    .bg(noshape_ui::head_fill(noshape_ui::role::surface_group()))
                    .child(bracket("["))
                    .child(
                        h_flex()
                            .h(px(tall(30.)))
                            .ml(noshape_ui::spaced(4.))
                            .child(div().w(noshape_ui::text_width(if hole { 180. } else { 85. })).h(px(tall(30.))).border_1().border_color(noshape_ui::role::border_divider()).rounded_l(noshape_ui::corner(4.)).when(hole, |e| e.rounded_r(noshape_ui::corner(4.))).bg(noshape_ui::role::surface_well()).map(noshape_ui::input_box).flex().items_center().justify_center().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::role::text_hint()).child(value))
                            .when(!hole, |e| e.child(pbutton("dp-dual-prec", div().into_any_element(), 20., prec_items, true))),
                    )
                    .child(div().w(noshape_ui::text_width(50.)))
                    .child(pbutton("dp-dual-unit", div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).text_color(ink).child(unit_label).into_any_element(), 60., unit_items, false))
                    .child(eye)
                    .child(bracket("]"))
                    .into_any_element(),
            )
        } else {
            None
        };
        // The toggles row.
        let radial = matches!(d.cur.kind, AnnotationKind::RadialDimension { .. });
        // A hole callout's Override box, after the fit toggles (live2 drw-hcallout-fit 26).
        let mut hole_override: Option<AnyElement> = None;
        let mut toggles = h_flex().joined().gap(noshape_ui::spaced(if hole { 4. } else { 2. })).child(crate::ui_script::wrap(div().id("dp-sym-tip").tooltip(crate::ui::tooltip("Insert symbol")).child(symbols).into_any_element(), || "button:Symbols".into()));
        if hole {
            // Live (behaviours "Hole callout palette (single)"): symbol · inspection · dual dimension · Override (no
            // Parentheses).
            let blue = noshape_ui::role::text_rounding();
            let oval = div().px(noshape_ui::spaced(3.)).rounded(noshape_ui::round()).border_1().border_color(blue).text_size(noshape_ui::text_step(11.)).text_color(ink).child("XX").into_any_element();
            // Live 460: the dimension palette's stacked [XX] over x.xx, 45 px.
            let dual = v_flex().items_center().line_height(noshape_ui::text_line(11.)).child(div().text_size(noshape_ui::text_step(12.)).text_color(blue).child("[XX]")).child(div().text_size(noshape_ui::picture_text(8.)).text_color(ink).child("x.xx")).into_any_element();
            toggles = toggles.child(icon_toggle("dp-insp", oval, "Inspection dimension", fmt.inspection_frame, |d| d.cur.format.inspection_frame = !d.cur.format.inspection_frame, cx)).child(crate::ui_script::mark(div().id("dp-dual-tip"), || "dropdown:Dual dimension".into()).tooltip(crate::ui::tooltip("Dual dimension")).child(pbutton("dp-dual", dual, noshape_ui::padded_side(45., 52.), dual_items, false)));
            hole_override = Some(
                div().pl(noshape_ui::spaced(8.)).child(crate::drawing_chrome::DrCheckbox::new("dp-override").inline().label("Override precision/tolerance").checked(opts.override_tol).tooltip("Click to override the precision and tolerance from the hole feature").on_click(cx.listener(|this, v: &bool, _, cx| {
                    let v = *v;
                    this.edit_palette(|d| d.cur.hole.get_or_insert_with(Default::default).override_tol = v, cx)
                })))
                .into_any_element(),
            );
        } else {
            // Live drawing/15: [Ø ▾] 45, reset text position, parentheses,
            // inspection dimension (30 each), [XX] x.xx ▾ dual 45; plus the
            // radius / diameter toggle on radial dimensions.
            let blue = noshape_ui::role::text_rounding();
            let reset = h_flex().gap(noshape_ui::between(1.)).child(div().text_size(noshape_ui::picture_text(9.)).text_color(blue).child("←")).child(div().text_size(noshape_ui::text_step(13.)).text_color(ink).child("X")).child(div().text_size(noshape_ui::picture_text(9.)).text_color(blue).child("→")).into_any_element();
            let parens = h_flex().text_size(noshape_ui::text_step(13.)).child(div().text_color(blue).child("(")).child(div().text_color(ink).child("XX")).child(div().text_color(blue).child(")")).into_any_element();
            // (Greyed under a Basic tolerance, live hm1222-paltol.)
            let (rule, word) = if d.tol == "Basic" { (noshape_ui::role::text_hint(), noshape_ui::role::text_hint()) } else { (blue, ink) };
            let oval = div().px(noshape_ui::spaced(3.)).rounded(noshape_ui::round()).border_1().border_color(rule).text_size(noshape_ui::text_step(11.)).text_color(word).child("XX").into_any_element();
            let dual = v_flex().items_center().line_height(noshape_ui::text_line(11.)).child(div().text_size(noshape_ui::text_step(12.)).text_color(blue).child("[XX]")).child(div().text_size(noshape_ui::picture_text(8.)).text_color(ink).child("x.xx")).into_any_element();
            toggles = toggles
                .child(icon_toggle("dp-reset", reset, "Reset text position", false, |d| {
                    if let AnnotationKind::RadialDimension { angle, .. } = &mut d.cur.kind {
                        *angle = std::f64::consts::FRAC_PI_4;
                    }
                }, cx))
                .child(icon_toggle("dp-paren", parens, "Parentheses", fmt.reference, |d| d.cur.format.reference = !d.cur.format.reference, cx))
                .child(icon_toggle("dp-insp", oval, "Inspection dimension", fmt.inspection_frame, |d| d.cur.format.inspection_frame = !d.cur.format.inspection_frame, cx))
                .child(crate::ui_script::wrap(pbutton("dp-dual", dual, noshape_ui::padded_side(45., 52.), dual_items, false), || "dropdown:Dual dimension".into()))
                .when(radial, |e| {
                    e.child(icon_toggle("dp-rd", div().text_size(noshape_ui::text_step(12.)).text_color(ink).child("R/Ø").into_any_element(), "Toggle Radius/Diameter dimension", false, |d| {
                        if let AnnotationKind::RadialDimension { diameter, .. } = &mut d.cur.kind {
                            *diameter = !*diameter;
                        }
                    }, cx))
                });
        }
        // Tolerance values / Fit options (hole callouts: under Override).
        let show_tol = !hole || opts.override_tol;
        let flip = |id: &'static str, upper: bool, cx: &mut Context<Self>| {
            div().id(id).w(px(tall(20.))).h(px(tall(26.))).flex().items_center().justify_center().border_1().border_color(noshape_ui::role::border_field()).rounded(px(noshape_ui::t().radius.small)).map(|d| noshape_ui::pane_push(d, true)).cursor_pointer().text_size(noshape_ui::text_step(12.)).child("±").on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                // "+" / "-": flip one value's sign (+/+ or -/- tolerances).
                let Some(d) = &this.palette else { return };
                let st = if upper { d.tol_a.clone() } else { d.tol_b.clone() };
                st.update(cx, |st, cx| {
                    let v = st.value().to_string();
                    let t = v.trim();
                    let flipped = match t.strip_prefix('-').or_else(|| t.strip_prefix('−')) {
                        Some(r) => r.to_string(),
                        None => format!("-{t}"),
                    };
                    st.set_value(flipped, window, cx)
                });
                this.palette_from_inputs(cx);
            }))
        };
        let fit = matches!(tol, "Fit" | "Fit with tolerance" | "Fit (Tolerance only)");
        let fo = fmt.fit.clone();
        // A hole callout's default is Annotations › Hole/thread callouts › Fit standard, a dimension's Dimensions ›
        // Fit standard.
        let ansi_default = if hole { self.drawing.hole_fit_ansi() } else { self.drawing.dim_fit_ansi() };
        let standard = match fo.iso {
            Some(true) => "ISO",
            Some(false) => "ANSI",
            None if ansi_default => "ANSI",
            None => "ISO",
        };
        let (hole_class, shaft_class) = match &fmt.tolerance {
            Tolerance::Fit { hole, shaft } => (hole.clone(), shaft.clone()),
            _ => (String::new(), String::new()),
        };
        let fit_parts = || -> (Vec<AnyElement>, AnyElement, AnyElement) {
            let type_items: Vec<(String, bool, Act)> = FitType::ALL.iter().map(|&t| (t.name().to_string(), fo.fit_type == t, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.fit.fit_type = t) as Act)).collect();
            let hole_items: Vec<(String, bool, Act)> = std::iter::once("None")
                .chain(noshape_model::fits::hole_classes(standard, fo.fit_type.name()))
                .map(|c| {
                    let v = if c == "None" { String::new() } else { c.to_string() };
                    (c.to_string(), hole_class == v, std::rc::Rc::new(move |d: &mut PaletteDlg| if let Tolerance::Fit { hole, .. } = &mut d.cur.format.tolerance { *hole = v.clone() }) as Act)
                })
                .collect();
            let shaft_items: Vec<(String, bool, Act)> = noshape_model::fits::shaft_classes(standard, fo.fit_type.name(), &hole_class)
                .into_iter()
                .map(|c| {
                    let v = if c == "None" { String::new() } else { c.to_string() };
                    (c.to_string(), shaft_class == v, std::rc::Rc::new(move |d: &mut PaletteDlg| if let Tolerance::Fit { shaft, .. } = &mut d.cur.format.tolerance { *shaft = v.clone() }) as Act)
                })
                .collect();
            let std_items: Vec<(String, bool, Act)> = [(if ansi_default { "ANSI (Drawing)" } else { "ISO (Drawing)" }, None), ("ISO", Some(true)), ("ANSI", Some(false))]
                .iter()
                .map(|&(l, v)| (l.to_string(), fo.iso == v, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.fit.iso = v) as Act))
                .collect();
            let fprec_items: Vec<(String, bool, Act)> = PRECISIONS.iter().map(|&(l, v)| (l.to_string(), fo.precision == v, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.fit.precision = v) as Act)).collect();
            let stack_items: Vec<(String, bool, Act)> = FitStacking::ALL.iter().map(|&s| (s.name().to_string(), fo.stacking == s, std::rc::Rc::new(move |d: &mut PaletteDlg| d.cur.format.fit.stacking = s) as Act)).collect();
            let or_none = |s: &str| if s.is_empty() { "None".to_string() } else { s.to_string() };
            // Live (help drawing_dimensions / hole_thread_callout, drawing.md
            // D36 / A58): a toggle beside the stacking list shows or hides the
            // hole class (dimensions) or the shaft class (hole callouts).
            let (tip, shown, flip): (&'static str, bool, fn(&mut PaletteDlg)) = if hole {
                // Live's hole callout panel (dom drawing-hole-callout-panel,
                // btnShaftOption) names it "Toggle stacked visibility".
                ("Toggle stacked visibility", !fo.hide_shaft, |d| d.cur.format.fit.hide_shaft = !d.cur.format.fit.hide_shaft)
            } else {
                ("Toggle hole class visibility", !fo.hide_hole, |d| d.cur.format.fit.hide_hole = !d.cur.format.fit.hide_hole)
            };
            let vis = {
                let ed = ed.clone();
                crate::ui_script::mark(div(), move || format!("button:{tip}"))
                    .id("dp-fit-vis")
                    .h(px(tall(28.)))
                    .px(noshape_ui::spaced(6.))
                    .flex()
                    .items_center()
                    .rounded(noshape_ui::corner(4.))
                    .border_1()
                    .border_color(noshape_ui::role::border_field())
                    .when(shown, |e| e.bg(noshape_ui::role::surface_tool_on()))
                    .cursor_pointer()
                    .text_size(noshape_ui::text_step(12.))
                    .text_color(ink)
                    .map(|e| noshape_ui::pane_toggle(e, shown))
                    .child(if hole {
                        v_flex().items_center().line_height(noshape_ui::text_line(9.)).child(div().text_size(noshape_ui::text_step(10.)).underline().child("XX")).child(div().text_size(noshape_ui::picture_text(8.)).child("xx")).into_any_element()
                    } else {
                        div().child("H7").into_any_element()
                    })
                    .tooltip(crate::ui::tooltip(tip))
                    .on_click(move |_, _, cx| ed.update(cx, |t, cx| t.edit_palette(flip, cx)))
            };
            // Each list named and tipped as live's (live2 drw-hcallout-palette-fit-tips: the fit's kind "Fit type").
            let tipped = |id: &'static str, tip: &'static str, el: AnyElement| crate::ui_script::mark(div().id(id), move || format!("dropdown:{tip}")).tooltip(crate::ui::tooltip(tip)).child(el);
            // A hole callout's (live drw-hcallout-fit 26): Fit type, Hole class, Fit standard after the tolerance in one
            // row, no shaft class; its stacked-visibility toggle and stacking list beside the dual dimension.
            let (type_w, hole_w, std_w) = if hole { (102., 66., 150.) } else { (98., 58., 110.) };
            let mut lists: Vec<AnyElement> = vec![
                tipped("dp-fit-type-tip", "Fit type", menu("dp-fit-type", small(fo.fit_type.name().into()), type_w, type_items)).into_any_element(),
                crate::ui_script::wrap(tipped("dp-fit-hole-tip", "Hole class", menu("dp-fit-hole", small(or_none(&hole_class)), hole_w, hole_items)).into_any_element(), || "dropdown:Hole fit".into()),
            ];
            if !hole {
                lists.push(menu("dp-fit-shaft", small(or_none(&shaft_class)), 58., shaft_items));
            }
            lists.push(tipped("dp-fit-std-tip", "Fit standard", menu("dp-fit-std", small(match fo.iso {
                None => format!("{standard} (Drawing)"),
                Some(_) => standard.to_string(),
            }), std_w, std_items)).into_any_element());
            if fo.mode != FitMode::Fit {
                lists.push(tipped("dp-fit-prec-tip", "Fit tolerance precision", menu("dp-fit-prec", small(PRECISIONS.iter().find(|x| x.1 == fo.precision).map(|x| x.0).unwrap_or("(Drawing)").to_string()), 80., fprec_items)).into_any_element());
            }
            let stack = menu("dp-fit-stack", if hole { div().into_any_element() } else { small("H7/g6".into()) }, if hole { 20. } else { 58. }, stack_items);
            (lists, vis.into_any_element(), stack)
        };
        // A hole callout's (live drw-hcallout-fit 16 / 20): the Precision combo reads the value as shown, greyed; the
        // Tolerance list is live's icon, 1.500 between +0.01 and −0.01.
        let tol_icon = v_flex().items_center().line_height(noshape_ui::text_line(7.)).child(div().text_size(noshape_ui::picture_text(6.)).text_color(noshape_ui::role::text_rounding()).child("+0.01")).child(div().text_size(noshape_ui::text_step(10.)).line_height(noshape_ui::text_line(10.)).text_color(ink).debug_selector(|| "dp-htol-text".into()).child("1.500")).child(div().text_size(noshape_ui::picture_text(6.)).text_color(noshape_ui::role::text_rounding()).child("−0.01")).into_any_element();
        let hole_prec = if hole_value.is_empty() { small(prec_label.clone()) } else { div().text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_hint()).child(hole_value.clone()).into_any_element() };
        let (fit_lists, fit_vis, fit_stack) = if show_tol && fit { let (l, v, s) = fit_parts(); (l, Some(v), Some(s)) } else { (Vec::new(), None, None) };
        let (row_fits, fit_row) = if hole {
            toggles = toggles.children(fit_vis).children(fit_stack).children(hole_override.take());
            (fit_lists, None)
        } else {
            (Vec::new(), (!fit_lists.is_empty()).then(|| h_flex().joined().gap(gap(3.)).pt(noshape_ui::nudge(3.)).children(fit_lists).children(fit_vis).children(fit_stack).into_any_element()))
        };
        let tol_row = h_flex().joined()
            .gap(gap(4.))
            .pt(noshape_ui::nudge(3.))
            .when(hole, |e| {
                e.child(crate::ui_script::wrap(menu("dp-hprec", hole_prec, 106., prec_items), || "dropdown:Precision".into()))
                    .child(crate::ui_script::wrap(div().id("dp-htol-tip").debug_selector(|| "dp-htol-tip".into()).tooltip(crate::ui::tooltip("Tolerance")).child(menu("dp-htol", tol_icon, noshape_ui::padded_side(44., 60.), tol_items)).into_any_element(), || "dropdown:Tolerance".into()))
                    .children(row_fits)
            })
            .when(matches!(tol, "Symmetrical" | "Deviation" | "Limits"), |e| e.child(crate::ui_script::wrap(field(&d.tol_a, Some(70.), tall(26.)).into_any_element(), || "field:Tolerance".into())))
            .when(matches!(tol, "Deviation" | "Limits"), |e| e.child(flip("dp-flip-a", true, cx)).child(field(&d.tol_b, Some(70.), tall(26.))).child(flip("dp-flip-b", false, cx)));
        let (touched, tol_word) = (d.touched, d.tol);
        let standing = crate::ui::CardPlace::within(Bounds { origin: self.bounds.origin, size: self.page });
        let palette = v_flex()
                .id("dr-dim-palette")
                .debug_selector(|| "dr-dim-palette".into())
                // Esc in any of its fields closes it, keeping what was typed (live dp213-value-escape: 2 stays).
                .capture_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                    if e.keystroke.key == "escape" {
                        this.close_palette(cx);
                        cx.stop_propagation();
                    }
                }))
                // Opened from the launcher: leaving it closes it (live), but
                // not into its own open list (qa DIM-PALETTE-DROPDOWN-COLLAPSE).
                .on_hover(cx.listener(|this, hovered: &bool, window, cx| {
                    if !*hovered && !cx.has_active_drag() && !crate::os_menu::open_in(window, cx) {
                        this.launcher_palette_left(cx);
                    }
                }))
                // (Live hm1222-paltol: 407 px, 35 more with the word MAX or MIN after the tolerance button.)
                .w(noshape_ui::text_width(if hole { 497. } else if limit_word(d.tol).is_some() { 442. } else { 407. }))
                // Live: 1 px body padding, rows 2 px apart (hole callouts 3).
                .p(noshape_ui::spaced(if hole { 3. } else { 1. }))
                .gap(gap(if hole { 3. } else { 2. }))
                .bg(noshape_ui::role::form_fill())
                // Live 15: 6 px corners, 1 px grey border.
                .rounded(noshape_ui::corner(6.))
                .border_1()
                .border_color(noshape_ui::role::border_swatch())
                .map(noshape_ui::drawing_card)
                // Its longest row's boxes and the gaps between them.
                .map(|d| noshape_ui::drawing_palette(d, if hole { 467. + 4. * 8. } else if limit_word(tol_word).is_some() { 410. + 5. * 8. } else { 377. + 4. * 8. }))
                .text_color(ink)
                .capture_any_mouse_down(cx.listener(|this, _, _, cx| {
                    if let Some(p) = this.palette.as_mut().filter(|p| !p.touched) {
                        p.touched = true;
                        this.redraw(cx);
                    }
                }))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .map(|d| Self::over_sheet(d, cx))
                .on_mouse_up(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(crate::ui::card_handle("drawing-dimension-palette", h_flex().id("dr-dim-handle").debug_selector(|| "dr-dim-handle".into()).h(noshape_ui::text_line(13.)).justify_center().map(|d| if noshape_ui::floating() { noshape_ui::grip(d) } else { d.border_b_1().border_color(noshape_ui::role::drawing_grip_rule()).child(div().text_size(noshape_ui::picture_text(8.)).text_color(noshape_ui::role::text_sign()).child("▫▫▫")) }), &standing, {
                    let view = cx.entity();
                    move |m, _, cx| view.update(cx, |this, cx| {
                        if let Some(at) = this.palette.as_mut().and_then(|p| p.at.as_mut()) {
                            *at = [at[0] + f32::from(m.by.x), at[1] + f32::from(m.by.y)];
                        }
                        this.redraw(cx);
                    })
                }))
                .child(crate::ui_script::mark(area(&d.above), || "field:Text above".into()))
                .children(dual_row)
                .child(middle)
                .child(crate::ui_script::mark(area(&d.below), || "field:Text below".into()))
                .child(toggles)
                .when(show_tol && (hole || tol != "None") && tol != VARIES, |e| e.child(tol_row))
                .children(fit_row);
        // Live's halo (40 px left, 20 right, 30 above and below): a click there closes a palette not yet clicked into,
        // and is swallowed once it has been (live2 dim-palette-halo: after a Precision pick or a click into Prefix).
        Some(
            div()
                .id("dr-dim-palette-halo")
                .absolute()
                .left(px(at[0] - 40.))
                .top(px(at[1] - 30.))
                .pl(noshape_ui::spaced(40.))
                .pr(noshape_ui::spaced(20.))
                .py(noshape_ui::spaced(30.))
                // Its own dimension under the halo takes the click as on the sheet (live drw-dimension-hover-matrix d7: a
                // double-click on the dragged text, beside the palette, keeps it).
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    if this.on_palette_dimension(e.position, cx) {
                        return;
                    }
                    cx.stop_propagation();
                    if !touched {
                        this.close_palette(cx);
                    }
                }))
                .on_mouse_up(MouseButton::Left, cx.listener(|this, e: &MouseUpEvent, _, cx| {
                    if !this.on_palette_dimension(e.position, cx) {
                        cx.stop_propagation();
                    }
                }))
                .child(div().relative().child(palette).child(crate::ui::card_probe(&standing)))
                .into_any_element(),
        )
    }
}

impl DrawingEditor {
    /// The pointer on the open palette's own dimension.
    fn on_palette_dimension(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.palette.as_ref().filter(|p| !p.hole).map(|p| p.id) else { return false };
        self.cursor = self.to_sheet(self.local(at));
        self.update_hover(cx);
        self.hover.and_then(|h| self.sel_of_pick(h)) == Some(Sel::Annotation(id))
    }
}

/// A select list's width for its longest row (13 px text, the row's padding).
fn widest<T, U>(items: &[(String, T, U)]) -> f32 {
    items.iter().map(|i| i.0.chars().count()).max().unwrap_or(0) as f32 * 7.5 + 24.0
}
