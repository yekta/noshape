//! Onshape's "Insert Variable Studio" dialog: pick a whole Variable Studio
//! table or single variables to insert into a Variable Studio or into a Part
//! Studio / Assembly Variable table. Clicking a row inserts it right away
//! (Onshape: "your selection is made available immediately"); inserted
//! entries show a check.

use crate::doc_model::{DocEvent, DocModel};
use crate::os_ui as os;
use crate::readonly_cells::ReadonlyCells;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_model::TabContent;
use noshape_model::document::TabId;
use noshape_model::variables::{self as vars, StudioRef};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

/// Where the chosen tables go.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InsertTarget {
    /// Another Variable Studio (its "Insert Variable Studio" button).
    Studio(TabId),
    /// A Part Studio's or Assembly's Variable table.
    Element(TabId),
}

/// Apply `r` (or remove the reference when None) to the target.
pub fn set_ref(doc: &Entity<DocModel>, target: InsertTarget, studio: TabId, r: Option<StudioRef>, cx: &mut App) {
    let tab = match target {
        InsertTarget::Studio(t) | InsertTarget::Element(t) => t,
    };
    // A pick in the open Insert dialog makes Undo available again (live vi214-move-down s7); Update holds it.
    let picked_in_insert = PREVIEW.with(|p| p.borrow().is_some()) && !UPDATING.with(Cell::get);
    doc.update(cx, |d, cx| {
        d.edit_tab(tab, noshape_ops::variable_studio::reference_description(r.is_some()), cx, |c| noshape_ops::variable_studio::set_reference(c, studio, r));
        if picked_in_insert {
            d.undo_held = false;
        }
    });
}

/// Other documents' places (live 2323: Recent, then the documents page's). Shared with me and Public are cloud
/// places: they list nothing here.
const PLACES: [&str; 6] = ["Recent", "Owned by me", "Recently opened", "Created by me", "Shared with me", "Public"];

/// Dialog state kept across re-renders.
#[derive(Default)]
struct DialogState {
    /// Other documents: the place picked (`PLACES`), None: the list of places.
    place: Option<usize>,
    /// Edit reference…: "Update Variable Studio" (live 2323), Undo held while it's open.
    update: bool,
    /// Studios folded or unfolded with their caret, or unfolded by a pick: the others as listed (live: a lone studio
    /// expanded, several folded, vs-insert-dialog / vs-ps-shadowed).
    toggled: HashSet<(Option<std::path::PathBuf>, TabId)>,
    /// A studio picked among several: the list shows only it, the header a ‹ back (live vs-ps-shadowed step 4).
    drilled: Option<(Option<std::path::PathBuf>, TabId)>,
    other: bool,
    /// Other documents: the chosen document and version (microversion).
    document: Option<std::path::PathBuf>,
    version: Option<String>,
    error: Option<String>,
    /// Configured studios: the configuration box open, and the values picked
    /// in it (help config-insert-vs-01).
    config_open: HashSet<(Option<std::path::PathBuf>, TabId)>,
    config_values: std::collections::HashMap<(Option<std::path::PathBuf>, TabId), noshape_model::configuration::ConfigValues>,
    /// The version graph is open; this document at a version (microversion,
    /// label) instead of Main.
    graph: bool,
    own_version: Option<(String, String)>,
    /// Insert: the studios already inserted when it opened. They show unticked until picked (live
    /// vi145-vs-insert-twice: the dialog opens with nothing picked).
    held: HashSet<(Option<std::path::PathBuf>, TabId)>,
}

/// Whether `r` points at `studio` (of `external`'s document, or this one).
fn same_source(r: &StudioRef, studio: TabId, external: &Option<vars::ExternalStudio>) -> bool {
    r.studio == studio && r.external.as_ref().map(|e| &e.path) == external.as_ref().map(|e| &e.path)
}

/// The current reference to a studio in the target, if any.
fn current_ref(doc: &noshape_model::Document, target: InsertTarget, studio: TabId, external: &Option<vars::ExternalStudio>) -> Option<StudioRef> {
    match target {
        InsertTarget::Studio(t) => match &doc.tab(t)?.content {
            TabContent::VariableStudio(v) => v.inserted.iter().find(|r| same_source(r, studio, external)).cloned(),
            _ => None,
        },
        // One there only through "Insert into all…" isn't ticked (live vs-ps-shadowed).
        InsertTarget::Element(e) => vars::element_studios(doc, e).into_iter().find(|r| same_source(r, studio, external) && (r.external.is_some() || !vars::is_auto_referenced(doc, e, studio))),
    }
}

/// The target's whole-studio references, as `current_ref` finds them.
fn whole_refs(doc: &noshape_model::Document, target: InsertTarget) -> Vec<StudioRef> {
    let refs = match target {
        InsertTarget::Studio(t) => match doc.tab(t).map(|t| &t.content) {
            Some(TabContent::VariableStudio(v)) => v.inserted.clone(),
            _ => Vec::new(),
        },
        InsertTarget::Element(e) => vars::element_studios(doc, e),
    };
    refs.into_iter().filter(|r| r.variables.is_none() && current_ref(doc, target, r.studio, &r.external).is_some()).collect()
}

/// Rows for the studios of `src` (this document, or another document's
/// version when `external` is set): a studio row inserts or removes the
/// whole table; its caret lists the variables to insert singly.
#[derive(Clone, Copy)]
struct Rows<'a> {
    doc: &'a Entity<DocModel>,
    target: InsertTarget,
    state: &'a Rc<RefCell<DialogState>>,
    /// This document (where the target is).
    current: &'a noshape_model::Document,
    /// "Search Variable Studios" (lowercase): studios whose name or a
    /// variable matches.
    query: &'a str,
}

/// A studio or variable of the list: 40 px high in Classic, from edge to edge.
fn list_line<E: Styled>(row: E) -> E {
    if noshape_ui::floating() { row.h(noshape_ui::md(32.)).mx(px(noshape_ui::t().row.side)) } else { row.h(noshape_ui::lg(40.)) }
}

/// Its fill, from `left` on in Classic.
fn list_fill(left: f32) -> Div {
    let place = div().absolute();
    if noshape_ui::floating() { noshape_ui::row_fill(place) } else { place.left(noshape_ui::spaced(left)).top_0().bottom_0().right_0() }
}

fn studio_rows(ctx: &Rows, src: &noshape_model::Document, external: Option<vars::ExternalStudio>, cx: &App, rows: &mut Vec<AnyElement>) {
    let Rows { doc, target, state, current, query } = *ctx;
    let own = match target {
        InsertTarget::Studio(t) if external.is_none() => Some(t),
        _ => None,
    };
    let studios: Vec<(TabId, String, Vec<String>, vars::VsConfiguration)> = src
        .ordered_tabs()
        .into_iter()
        .filter(|t| Some(t.id) != own)
        .filter_map(|t| match &t.content {
            TabContent::VariableStudio(v) => Some((t.id, t.name.clone(), vars::studio_variable_names(src, t.id), v.configuration.clone())),
            _ => None,
        })
        .filter_map(|(id, name, vars, cfg)| {
            // Live: a search matching variables lists the studio with only those (ui-parity vs-insert-search-variable).
            if query.is_empty() || name.to_lowercase().contains(query) {
                return Some((id, name, vars, cfg));
            }
            let vars: Vec<String> = vars.into_iter().filter(|v| v.to_lowercase().contains(query)).collect();
            (!vars.is_empty()).then_some((id, name, vars, cfg))
        })
        .collect();
    // Live: a search that matches nothing leaves the list empty, no notice.
    if studios.is_empty() && !query.is_empty() {
        return;
    }
    if studios.is_empty() {
        let msg = if external.is_some() { "This version has no Variable Studios." } else { "There are no other Variable Studios in this document." };
        rows.push(os::info_box(msg).m(noshape_ui::spaced(10.)).into_any_element());
        return;
    }
    let path = external.as_ref().map(|e| e.path.clone());
    let several = studios.len() > 1;
    let drilled = state.borrow().drilled.clone().filter(|k| k.0 == path && studios.iter().any(|s| s.0 == k.1));
    let studios: Vec<_> = studios.into_iter().filter(|s| drilled.as_ref().is_none_or(|k| k.1 == s.0)).collect();
    let lone = studios.len() == 1;
    for (id, name, names, cfg) in studios {
        let cur = current_ref(current, target, id, &external);
        let key = (path.clone(), id);
        let whole = cur.as_ref().is_some_and(|r| r.variables.is_none()) && !state.borrow().held.contains(&key);
        let open = (lone) != state.borrow().toggled.contains(&key);
        let cfg_key = key.clone();
        let (doc1, st, ext1) = (doc.clone(), state.clone(), external.clone());
        let (open_mark, more_mark) = (format!("button:Configuration inputs:{name}"), format!("caret:Configuration inputs:{name}"));
        let (configured, st_pick, key_pick, doc) = (!cfg.is_empty(), state.clone(), key.clone(), doc.clone());
        rows.push(
            h_flex()
                .id(SharedString::from(format!("ivs-{}-{id}", path.as_ref().map(|p| p.display().to_string()).unwrap_or_default())))
                // Live (dom/dialog-insert-variable-studio): 40 px rows; the
                // expander at x 4, the 50x30 studio icon at x 30, the name
                // (13.33 px, weight 300) at x 96.
                .map(list_line)
                .flex_none()
                .pl(noshape_ui::tree_side(4., 0))
                .pr(noshape_ui::spaced(4.))
                .text_size(noshape_ui::text_step(13.33))
                .font_weight(noshape_ui::light())
                .text_color(noshape_ui::role::text_primary())
                .cursor_pointer()
                .relative()
                .group(SharedString::from(format!("ivs-row-{id}")))
                .map(|d| {
                    let row = (name.clone(), whole);
                    crate::ui_script::note_field(|| serde_json::json!({ "label": row.0, "kind": "boolean", "checked": row.1, "child": false }));
                    crate::ui_script::mark(d, || format!("panel_row:{}", row.0))
                })
                .tooltip(crate::ui::user_tooltip(name.clone()))
                // Live 159: the picked studio light blue from x 18 (not under
                // the expander), no check mark.
                .child(
                    list_fill(18.)
                        .when(whole, |d| d.bg(noshape_ui::role::state_selected()))
                        .when(!whole, |d| d.group_hover(SharedString::from(format!("ivs-row-{id}")), |d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))),
                )
                .child(
                    div()
                        .id(SharedString::from(format!("ivs-caret-{id}")))
                        .w(noshape_ui::length::glyph_xs())
                        .h(noshape_ui::sm(22.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .map(noshape_ui::tree_sign)
                        .map(|d| noshape_ui::row_fold(d, crate::ui::fold_arrow(open, crate::ui::glyph(if open { "ui-chevron-down" } else { "ui-chevron-right" }, 10., noshape_ui::role::text_primary()))))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            let mut s = st.borrow_mut();
                            if !s.toggled.remove(&key) {
                                s.toggled.insert(key.clone());
                            }
                            window.refresh();
                        }),
                )
                .child(div().ml(noshape_ui::spaced(16.)).w(noshape_ui::text_width(50.)).h(noshape_ui::md(30.)).flex_none().flex().items_center().justify_center().map(noshape_ui::tree_sign).child(crate::assets::icon("variable-studio", if noshape_ui::floating() { 20. } else { 30. }, cx)))
                .child(div().ml(noshape_ui::tree_gap(16.)).flex_1().min_w_0().truncate().child(crate::ui::user_text(name)))
                // A configured studio: [▦ ▾] opens its configuration box.
                .when(!cfg.is_empty(), |d| {
                    let (st, key) = (state.clone(), cfg_key.clone());
                    d.child(
                        h_flex()
                            .id(SharedString::from(format!("ivs-cfg-{id}")))
                            .h(noshape_ui::item_height(26.))
                            .rounded(px(noshape_ui::t().radius.control))
                            .border_1()
                            .border_color(noshape_ui::role::border_control())
                            .bg(noshape_ui::role::surface_panel())
                            .map(noshape_ui::pane_button)
                            // ▦ "Set to last viewed configuration" (live vs-insert-config-expand).
                            .child(div().id(SharedString::from(format!("ivs-cfg-open-{id}"))).map(|d| crate::ui_script::mark(d, || open_mark)).px(noshape_ui::spaced(5.)).h_full().flex().items_center().when(noshape_ui::floating(), |d| noshape_ui::pane_half(d, true, noshape_ui::role::border_control())).tooltip(crate::ui::tooltip("Set to last viewed configuration")).child(crate::assets::icon("configuration", 18., cx)).on_click({
                                let (st, key, cfg, doc) = (st.clone(), key.clone(), cfg.clone(), doc.clone());
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    set_config(&st, &key, &cfg, true, &doc, cx);
                                    window.refresh();
                                }
                            }))
                            // Live vs-926: Set to last viewed / Reset to default.
                            .child(div().id(SharedString::from(format!("ivs-cfg-more-{id}"))).map(|d| crate::ui_script::mark(d, || more_mark)).w(noshape_ui::length::slot_sm()).h_full().flex().items_center().justify_center().border_l_1().border_color(noshape_ui::role::border_control()).map(noshape_ui::split_arrow).child(crate::ui::menu_arrow("drawing-tool-caret", 12., noshape_ui::role::text_primary())).on_click({
                                let (st, key, cfg, doc) = (st.clone(), key.clone(), cfg.clone(), doc.clone());
                                move |e: &ClickEvent, window, cx| {
                                    cx.stop_propagation();
                                    let (st, key, cfg, doc) = (st.clone(), key.clone(), cfg.clone(), doc.clone());
                                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                                        let item = |label: &'static str, last: bool| {
                                            let (st, key, cfg, doc) = (st.clone(), key.clone(), cfg.clone(), doc.clone());
                                            crate::os_menu::OsMenuItem::new(label).on_click(move |_, window, cx| {
                                                set_config(&st, &key, &cfg, last, &doc, cx);
                                                window.refresh();
                                            })
                                        };
                                        m.item(item("Set to last viewed", true)).item(item("Reset to default", false))
                                    });
                                    crate::os_menu::open(e.position(), menu, window, cx);
                                }
                            })),
                    )
                })
                .on_click(move |_, window, cx| {
                    // A pick unfolds the studio (live vs-ps-shadowed); among several it drills into it; a configured
                    // one shows its inputs (live assembly/592: inline under the row).
                    {
                        let mut s = st_pick.borrow_mut();
                        s.held.remove(&key_pick);
                        if several {
                            // Drilled into, it is the lone studio listed: unfolded.
                            s.drilled = Some(key_pick.clone());
                            s.toggled.remove(&key_pick);
                        }
                        if !several && !open && !s.toggled.remove(&key_pick) {
                            s.toggled.insert(key_pick.clone());
                        }
                        if configured {
                            s.config_open.insert(key_pick.clone());
                        }
                    }
                    set_ref(&doc1, target, id, if whole { None } else { Some(StudioRef { studio: id, variables: None, external: ext1.clone(), config: Default::default() }) }, cx);
                    window.refresh();
                })
                .into_any_element(),
        );
        if state.borrow().config_open.contains(&cfg_key) {
            rows.push(config_box(ctx, id, &cfg_key, &cfg, external.clone()));
        }
        if open {
            for n in &names {
                // Live: with the whole studio picked only its row is highlighted.
                let picked = cur.as_ref().and_then(|r| r.variables.as_ref()).is_some_and(|v| v.contains(n));
                let (doc2, cur2, n2, ext2) = (doc.clone(), cur.clone(), n.clone(), external.clone());
                let row = (n.clone(), picked);
                crate::ui_script::note_field(|| serde_json::json!({ "label": row.0, "kind": "boolean", "checked": row.1, "child": true }));
                rows.push(
                    h_flex()
                        .id(SharedString::from(format!("ivs-{id}-{n}")))
                        // Live: 40 px, the 20 px variable icon at x 80, the name at x 114.
                        .map(list_line)
                        .flex_none()
                        .pl(noshape_ui::tree_side(80., 2) + noshape_ui::tree_gap(0.))
                        .pr(noshape_ui::spaced(4.))
                        .text_size(noshape_ui::text_step(13.33))
                        .font_weight(noshape_ui::light())
                        .text_color(noshape_ui::role::text_primary())
                        .cursor_pointer()
                        .relative()
                        .group(SharedString::from(format!("ivs-var-{id}-{n}")))
                        // Live: the item (and its highlight) starts at x 40.
                        .child(
                            list_fill(40.)
                                .when(picked, |d| d.bg(noshape_ui::role::state_selected()))
                                .when(!picked, |d| d.group_hover(SharedString::from(format!("ivs-var-{id}-{n}")), |d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))),
                        )
                        // Live (part-studio/158, dom/dialog-insert-variable-studio):
                        // "(x) width", the 20 px variable icon 14 px before the name.
                        .child(div().flex_none().mr(noshape_ui::tree_gap(14.)).child(crate::assets::icon("variable", 20., cx)))
                        .child(div().flex_1().truncate().child(n.clone()))
                        .on_click(move |_, window, cx| {
                            // Toggle one variable; over a whole-table pick it
                            // picks just this one.
                            let list = match &cur2 {
                                Some(StudioRef { variables: Some(v), .. }) => {
                                    let mut v = v.clone();
                                    match v.iter().position(|x| *x == n2) {
                                        Some(i) => {
                                            v.remove(i);
                                        }
                                        None => v.push(n2.clone()),
                                    }
                                    v
                                }
                                _ => vec![n2.clone()],
                            };
                            let next = (!list.is_empty()).then(|| StudioRef { studio: id, variables: Some(list), external: ext2.clone(), config: Default::default() });
                            set_ref(&doc2, target, id, next, cx);
                            window.refresh();
                        })
                        .into_any_element(),
                );
            }
        }
    }
}

/// A configured studio's inputs in the dialog (help config-insert-vs-01):
/// a select per list, a checkbox per checkbox, the value of a configuration
/// variable, then [Generate], which inserts the studio in that configuration.
/// Set to last viewed (the configuration the studio shows) or Reset to default; a toast when the picked values
/// already are those (live vs-insert-set-last-viewed / -reset-default).
fn set_config(state: &Rc<RefCell<DialogState>>, key: &(Option<std::path::PathBuf>, TabId), cfg: &vars::VsConfiguration, last: bool, doc: &Entity<DocModel>, cx: &mut App) {
    let target = if last { cfg.active.clone() } else { Default::default() };
    let current = state.borrow().config_values.get(key).cloned().unwrap_or_default();
    if cfg.inputs.iter().all(|i| cfg.value_of(&current, &i.id) == cfg.value_of(&target, &i.id)) {
        let what = if last { "last viewed" } else { "default" };
        let message = format!("Configuration parameters already match {what} value.");
        doc.update(cx, |_, cx| cx.emit(DocEvent::Info(message)));
        return;
    }
    let mut s = state.borrow_mut();
    s.config_values.insert(key.clone(), target);
    s.config_open.insert(key.clone());
}

fn config_box(ctx: &Rows, id: TabId, key: &(Option<std::path::PathBuf>, TabId), cfg: &vars::VsConfiguration, external: Option<vars::ExternalStudio>) -> AnyElement {
    use noshape_model::configuration::ConfigInputKind;
    let (doc, target, state) = (ctx.doc.clone(), ctx.target, ctx.state.clone());
    let values = state.borrow().config_values.get(key).cloned().unwrap_or_default();
    let mut col = v_flex().pl(noshape_ui::spaced(46.)).pr(noshape_ui::spaced(10.)).pb(noshape_ui::spaced(8.)).gap(noshape_ui::between(4.)).map(noshape_ui::config_column).text_size(noshape_ui::text_step(13.33)).text_color(noshape_ui::role::text_primary());
    for input in &cfg.inputs {
        let chosen = cfg.value_of(&values, &input.id).unwrap_or_default();
        let (st, k, iid) = (state.clone(), key.clone(), input.id.clone());
        let row: AnyElement = match &input.kind {
            ConfigInputKind::List { options, .. } => {
                let label = options.iter().find(|o| o.id == chosen).map(|o| o.name.clone()).unwrap_or_default();
                let opts = options.clone();
                if noshape_ui::floating() {
                    let ids: Vec<String> = options.iter().map(|o| o.id.clone()).collect();
                    let at = ids.iter().position(|o| *o == chosen).unwrap_or(0);
                    let field = os::user_select_field(SharedString::from(format!("ivs-in-{id}-{}", input.id)), options.iter().map(|o| o.name.clone()).collect(), at, move |i, window, _| {
                        let Some(oid) = ids.get(i) else { return };
                        st.borrow_mut().config_values.entry(k.clone()).or_default().0.insert(iid.clone(), oid.clone());
                        window.refresh();
                    });
                    col = col.child(os::config_row(input.name.clone(), field));
                    continue;
                }
                h_flex()
                    .id(SharedString::from(format!("ivs-in-{id}-{}", input.id)))
                    .h(noshape_ui::md(28.))
                    .gap(noshape_ui::between(6.))
                    .child(div().flex_none().text_color(noshape_ui::role::text_secondary()).child(crate::ui::user_text(input.name.clone())))
                    .child(
                        h_flex()
                            .flex_1()
                            .h(noshape_ui::md(26.))
                            .border_b_1()
                            .border_color(noshape_ui::role::border_field())
                            .map(noshape_ui::input_box)
                            .cursor_pointer()
                            .child(div().flex_1().text_size(noshape_ui::text_step(14.)).child(label))
                            .child(crate::ui::menu_arrow("ui-caret-down", 10., noshape_ui::role::text_primary())),
                    )
                    .on_click(move |e: &ClickEvent, window, cx| {
                        let (st, k, iid, opts) = (st.clone(), k.clone(), iid.clone(), opts.clone());
                        let chosen = chosen.clone();
                        let menu = crate::os_menu::OsMenu::build(window, cx, move |mut m, _, _| {
                            m = m.select_list(200.);
                            for o in &opts {
                                let (st, k, iid, oid) = (st.clone(), k.clone(), iid.clone(), o.id.clone());
                                m = m.item(crate::os_menu::OsMenuItem::new(o.name.clone()).checked(o.id == chosen).on_click(move |_, window, _| {
                                    st.borrow_mut().config_values.entry(k.clone()).or_default().0.insert(iid.clone(), oid.clone());
                                    window.refresh();
                                }));
                            }
                            m
                        });
                        crate::os_menu::open(e.position(), menu, window, cx);
                    })
                    .into_any_element()
            }
            ConfigInputKind::Checkbox { .. } => {
                let on = chosen == "true";
                os::checkbox(SharedString::from(format!("ivs-in-{id}-{}", input.id)), input.name.clone(), on)
                    .on_click(move |_, window, _| {
                        st.borrow_mut().config_values.entry(k.clone()).or_default().0.insert(iid.clone(), (!on).to_string());
                        window.refresh();
                    })
                    .into_any_element()
            }
            _ => h_flex().h(noshape_ui::md(28.)).child(div().flex_1().text_color(noshape_ui::role::text_secondary()).child(crate::ui::user_text(input.name.clone()))).child(chosen).into_any_element(),
        };
        col = col.child(row);
    }
    let k = key.clone();
    // Disabled until an input changes (live vs-925).
    let changed = state.borrow().config_values.get(key).is_some_and(|v| !v.is_empty());
    col.child(
        div().pt(noshape_ui::spaced(4.)).child(
            div()
                .id(SharedString::from(format!("ivs-generate-{id}")))
                .when(!changed, |d| d.opacity(noshape_ui::greyed(0.5)))
                .h(noshape_ui::item_height(30.))
                .px(noshape_ui::spaced(10.))
                .flex()
                .items_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::state_hover())))
                .text_size(noshape_ui::text_step(14.))
                .map(noshape_ui::pane_button)
                .child("Generate")
                .on_click(move |_, window, cx| {
                    if !changed {
                        return;
                    }
                    let config = state.borrow().config_values.get(&k).cloned().unwrap_or_default();
                    set_ref(&doc, target, id, Some(StudioRef { studio: id, variables: None, external: external.clone(), config }), cx);
                    window.refresh();
                }),
        ),
    )
    .into_any_element()
}

thread_local! {
    /// The open dialog's host and the studios it had before: any other it
    /// shows is a preview until ✓.
    static PREVIEW: RefCell<Option<(TabId, Vec<TabId>)>> = const { RefCell::new(None) };
    /// The open dialog is Edit reference…'s "Update Variable Studio".
    static UPDATING: Cell<bool> = const { Cell::new(false) };
}

/// `studio` is only previewed in `host` (the dialog open, not yet ✓): live
/// draws its table without a title.
pub fn previewing(host: TabId, studio: TabId) -> bool {
    PREVIEW.with(|p| p.borrow().as_ref().is_some_and(|(h, before)| *h == host && studio != host && !before.contains(&studio)))
}

fn host_studios(doc: &noshape_model::Document, target: InsertTarget) -> (TabId, Vec<TabId>) {
    let (host, refs) = match target {
        InsertTarget::Studio(t) => (t, doc.tab(t).and_then(|t| match &t.content {
            TabContent::VariableStudio(v) => Some(v.inserted.clone()),
            _ => None,
        }).unwrap_or_default()),
        InsertTarget::Element(e) => (e, vars::element_studios(doc, e)),
    };
    (host, refs.iter().filter(|r| r.external.is_none()).map(|r| r.studio).collect())
}

fn end_preview(doc: &Entity<DocModel>, cx: &mut App) {
    PREVIEW.with(|p| p.borrow_mut().take());
    UPDATING.with(|u| u.set(false));
    doc.update(cx, |d, cx| {
        d.undo_held = false;
        cx.notify();
    });
}

/// Edit reference… on `studio`'s table in `target`: the dialog as "Update Variable Studio", the studio's table a
/// preview until ✓, Undo held while it's open (live 2323, vs-inserted-edit-reference).
pub fn open_update(doc: Entity<DocModel>, target: InsertTarget, studio: TabId, window: &mut Window, cx: &mut App) {
    // Only the edited studio, its variables listed (live vi214-edit-reference s15).
    open_with(doc.clone(), target, DialogState { update: true, drilled: Some((None, studio)), ..Default::default() }, window, cx);
    PREVIEW.with(|p| {
        if let Some((_, before)) = p.borrow_mut().as_mut() {
            before.retain(|s| *s != studio);
        }
    });
    doc.update(cx, |d, cx| {
        d.undo_held = true;
        cx.notify();
    });
}

/// Open the dialog for `target`, Undo held while it's open (live vi145-vs-insert-twice s11).
pub fn open(doc: Entity<DocModel>, target: InsertTarget, window: &mut Window, cx: &mut App) {
    let held = whole_refs(&doc.read(cx).session.doc, target).into_iter().map(|r| (r.external.map(|e| e.path), r.studio)).collect();
    open_with(doc.clone(), target, DialogState { held, ..Default::default() }, window, cx);
    doc.update(cx, |d, cx| {
        d.undo_held = true;
        cx.notify();
    });
}

fn open_with(doc: Entity<DocModel>, target: InsertTarget, state: DialogState, window: &mut Window, cx: &mut App) {
    let state: Rc<RefCell<DialogState>> = Rc::new(RefCell::new(state));
    // ✕ (or Esc) puts the target's references back as they were.
    let before = snapshot(&doc.read(cx).session.doc, target);
    let preview = host_studios(&doc.read(cx).session.doc, target);
    let undo_mark = doc.read(cx).session.undo_len();
    PREVIEW.with(|p| *p.borrow_mut() = Some(preview));
    UPDATING.with(|u| u.set(state.borrow().update));
    let search = cx.new(|cx| gpui_kit::component::input::InputState::new(window, cx).select_on_focus(false).placeholder("Search Variable Studios"));
    window
        .subscribe(&search, cx, |_, ev: &gpui_kit::component::input::InputEvent, window, _| {
            if let gpui_kit::component::input::InputEvent::Change = ev {
                window.refresh();
            }
        })
        .detach();
    // Other documents' "Search or paste URL" (a document's path picks it).
    let url = cx.new(|cx| gpui_kit::component::input::InputState::new(window, cx).select_on_focus(false).placeholder("Search or paste URL"));
    let st_url = state.clone();
    window
        .subscribe(&url, cx, move |st, ev: &gpui_kit::component::input::InputEvent, window, cx| match ev {
            gpui_kit::component::input::InputEvent::Change => window.refresh(),
            gpui_kit::component::input::InputEvent::PressEnter { .. } => {
                let path = std::path::PathBuf::from(st.read(cx).value().trim().trim_start_matches("file://"));
                if path.extension().is_some_and(|e| e == "noshape") && path.exists() {
                    let mut s = st_url.borrow_mut();
                    s.document = Some(path);
                    s.version = None;
                    s.error = None;
                    window.refresh();
                }
            }
            _ => {}
        })
        .detach();
    let (doc_c, before_c) = (doc.clone(), before.clone());
    // Live (part-studio/158, document/47, dom/dialog-insert-variable-studio):
    // the same 300 px feature-style dialog at the top left, from a Part
    // Studio, an Assembly or a Variable Studio; not modal.
    window.open_dialog(cx, move |dialog, _, cx| {
        let title = if state.borrow().update { "Update Variable Studio" } else { "Insert Variable Studio" };
        let (current, path, doc_name, branch) = {
            let d = doc.read(cx);
            let s = &d.session;
            (s.doc.clone(), s.path.clone(), d.name(), s.store.branch(s.branch).map(|b| b.name).unwrap_or_else(|_| "Main".into()))
        };
        let other = state.borrow().other;
        let graph = state.borrow().graph && !other;
        let query = search.read(cx).value().trim().to_lowercase();
        let changed = before.is_some() && snapshot(&current, target) != before;
        let tab = |id: &'static str, label: &'static str, on: bool, st: Rc<RefCell<DialogState>>| {
            div()
                .id(id)
                .map(|d| crate::ui_script::mark(d, || format!("button:{label}")))
                .w(noshape_ui::text_width(150.))
                .h(noshape_ui::md(32.))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .text_size(noshape_ui::text_step(12.))
                .cursor_pointer()
                .when(on, |d| d.text_color(noshape_ui::role::accent_fill()).font_weight(noshape_ui::medium()))
                .when(on && !noshape_ui::floating(), |d| d.child(div().absolute().left_0().right_0().bottom_0().h(noshape_ui::strong_line()).bg(noshape_ui::role::accent_fill())))
                .when(!on, |d| d.text_color(noshape_ui::role::text_primary()))
                .map(|d| noshape_ui::pane_tab(d, on))
                .child(label)
                .on_click(move |_, window, _| {
                    st.borrow_mut().other = id == "ivs-other";
                    window.refresh();
                })
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        // The version graph opens over the list, which stays (live vs-insert-version-graph: its rows still read).
        let mut graph_rows: Vec<AnyElement> = Vec::new();
        if graph {
            version_rows(&state, &path, &mut graph_rows);
        }
        if !other {
            // This document, at Main or at a version picked in the graph.
            let at = state.borrow().own_version.clone();
            match at {
                None => studio_rows(&Rows { doc: &doc, target, state: &state, current: &current, query: &query }, &current, None, cx, &mut rows),
                Some((mv, label)) => {
                    let ext = vars::ExternalStudio { path: path.clone(), microversion: mv, version: label };
                    match vars::external_document(&ext) {
                        Some(src) => studio_rows(&Rows { doc: &doc, target, state: &state, current: &current, query: &query }, &src, Some(ext), cx, &mut rows),
                        None => rows.push(os::info_box("This version could not be read.").m(noshape_ui::spaced(10.)).into_any_element()),
                    }
                }
            }
        } else {
            let chosen = state.borrow().document.clone();
            let url_q = url.read(cx).value().trim().to_lowercase();
            let place = state.borrow().place;
            match chosen {
                None if place.is_none() && url_q.is_empty() => {
                    for (k, label) in PLACES.iter().enumerate() {
                        let st = state.clone();
                        crate::ui_script::note_field(|| serde_json::json!({ "label": label, "kind": "list_row" }));
                        rows.push(
                            h_flex()
                                .id(("ivs-place", k))
                                .h(noshape_ui::md(32.))
                                .px(noshape_ui::spaced(10.))
                                .gap(noshape_ui::between(8.))
                                .text_size(noshape_ui::text_step(14.))
                                .cursor_pointer()
                                .map(noshape_ui::list_item)
                                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                                .child(os::glyph(if k == 0 { os::GLYPH_DOCUMENT } else { os::GLYPH_FOLDER }, 18., noshape_ui::role::text_secondary()))
                                .child(div().flex_1().truncate().child(*label))
                                .map(|d| crate::ui_script::mark(d, move || format!("panel_row:{label}")))
                                .on_click(move |_, window, _| {
                                    st.borrow_mut().place = Some(k);
                                    window.refresh();
                                })
                                .into_any_element(),
                        );
                    }
                }
                None => {
                    // A place's documents, or the search's (all of them).
                    let me = crate::doc_files::canonical(&path);
                    let docs: Vec<std::path::PathBuf> = match place {
                        Some(0 | 2) => crate::doc_files::recent().into_iter().filter(|d| crate::doc_files::canonical(d) != me).collect(),
                        Some(4 | 5) => Vec::new(),
                        _ => crate::doc_files::other_documents(&path),
                    };
                    let name_of = |d: &std::path::Path| crate::derived::external_doc_info(d).map(|i| i.name).unwrap_or_else(|_| d.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
                    let docs: Vec<std::path::PathBuf> = docs.into_iter().filter(|d| url_q.is_empty() || name_of(d).to_lowercase().contains(&url_q)).collect();
                    let back = place.map(|k| PLACES[k].to_string()).unwrap_or_else(|| format!("Results for \"{url_q}\""));
                    let st = state.clone();
                    rows.push(
                        h_flex()
                            .id("ivs-place-back")
                            .h(noshape_ui::md(32.))
                            .px(px(noshape_ui::side_room(6.)))
                            .gap(noshape_ui::between(4.))
                            .text_size(noshape_ui::text_step(14.))
                            .font_weight(noshape_ui::medium())
                            .map(noshape_ui::quiet_box)
                            .map(noshape_ui::list_item)
                            .cursor_pointer()
                            .child(os::page_icon(os::GLYPH_BACK, 16., noshape_ui::role::text_primary(), cx))
                            .child(back)
                            .on_click(move |_, window, _| {
                                st.borrow_mut().place = None;
                                window.refresh();
                            })
                            .into_any_element(),
                    );
                    if docs.is_empty() {
                        rows.push(os::info_box("No documents.").m(noshape_ui::spaced(10.)).into_any_element());
                    }
                    for (k, d) in docs.into_iter().enumerate() {
                        let name = crate::derived::external_doc_info(&d).map(|i| i.name).unwrap_or_else(|_| d.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
                        let st = state.clone();
                        rows.push(
                            h_flex()
                                .id(("ivs-doc", k))
                                .h(noshape_ui::md(32.))
                                .px(noshape_ui::spaced(10.))
                                .gap(noshape_ui::between(6.))
                                .text_size(noshape_ui::text_step(14.))
                                .cursor_pointer()
                                .map(noshape_ui::list_item)
                                .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                                .child(os::page_icon(os::GLYPH_DOCUMENT, 18., noshape_ui::role::text_secondary(), cx))
                                .child(div().flex_1().truncate().child(crate::ui::user_text(name)))
                                .on_click(move |_, window, _| {
                                    let mut s = st.borrow_mut();
                                    s.document = Some(d.clone());
                                    s.version = None;
                                    s.error = None;
                                    window.refresh();
                                })
                                .into_any_element(),
                        );
                    }
                }
                Some(d) => {
                    let info = crate::derived::external_doc_info(&d).ok();
                    let name = info.as_ref().map(|i| i.name.clone()).unwrap_or_default();
                    // Onshape inserts from a version; "Current state" is not offered.
                    let versions: Vec<crate::derived::VersionChoice> = info.map(|i| i.versions.into_iter().filter(|v| v.label != "Current state").collect()).unwrap_or_default();
                    let st = state.clone();
                    rows.push(
                        h_flex()
                            .id("ivs-back")
                            .h(noshape_ui::md(32.))
                            .px(px(noshape_ui::side_room(6.)))
                            .gap(noshape_ui::between(4.))
                            .text_size(noshape_ui::text_step(14.))
                            .font_weight(noshape_ui::medium())
                            .map(noshape_ui::quiet_box)
                            .map(noshape_ui::list_item)
                            .cursor_pointer()
                            .child(os::page_icon(os::GLYPH_BACK, 16., noshape_ui::role::text_primary(), cx))
                            .child(crate::ui::user_text(name))
                            .on_click(move |_, window, _| {
                                st.borrow_mut().document = None;
                                window.refresh();
                            })
                            .into_any_element(),
                    );
                    if versions.is_empty() {
                        // Onshape: "If no version exists, you are prompted to create one."
                        let (st, d2) = (state.clone(), d.clone());
                        rows.push(os::info_box("This document has no versions. Create a version to insert its Variable Studios.").m(noshape_ui::spaced(10.)).into_any_element());
                        rows.push(
                            div()
                                .px(noshape_ui::spaced(10.))
                                .child(os::primary_button("ivs-create-version", "Create version").on_click(move |_, window, _| {
                                    let r = (|| -> anyhow::Result<()> {
                                        let mut store = noshape_store::Document::open(&d2)?;
                                        let head = store.head(store.default_branch()?)?;
                                        store.create_version(head, "V1", "")?;
                                        Ok(())
                                    })();
                                    st.borrow_mut().error = r.err().map(|e| format!("{e:#}"));
                                    window.refresh();
                                }))
                                .into_any_element(),
                        );
                        if let Some(e) = state.borrow().error.clone() {
                            rows.push(div().p(noshape_ui::spaced(10.)).text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::form_error()).child(e).into_any_element());
                        }
                    } else {
                        let chosen_mv = state.borrow().version.clone().unwrap_or_else(|| versions[0].microversion.to_string());
                        let label = versions.iter().find(|v| v.microversion.to_string() == chosen_mv).map(|v| v.label.clone()).unwrap_or_default();
                        let mut vrow = h_flex().joined().px(noshape_ui::spaced(10.)).py(noshape_ui::spaced(4.)).gap(noshape_ui::between(4.)).flex_wrap().text_size(noshape_ui::text_step(13.)).child(div().text_color(noshape_ui::role::text_secondary()).child("Version:"));
                        for v in &versions {
                            let (st, mv) = (state.clone(), v.microversion.to_string());
                            let on = mv == chosen_mv;
                            vrow = vrow.child(
                                div()
                                    .id(SharedString::from(format!("ivs-v-{mv}")))
                                    .px(noshape_ui::spaced(6.))
                                    .rounded(px(noshape_ui::t().radius.control))
                                    .cursor_pointer()
                                    .when(on, |d| d.bg(noshape_ui::role::state_selected()).font_weight(noshape_ui::medium()))
                                    .map(|d| noshape_ui::apart_down(d, 0.))
                                    .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
                                    .child(crate::ui::user_text(v.label.clone()))
                                    .on_click(move |_, window, _| {
                                        st.borrow_mut().version = Some(mv.clone());
                                        window.refresh();
                                    }),
                            );
                        }
                        rows.push(vrow.into_any_element());
                        let ext = vars::ExternalStudio { path: d.clone(), microversion: chosen_mv.clone(), version: label };
                        match vars::external_document(&ext) {
                            Some(src) => studio_rows(&Rows { doc: &doc, target, state: &state, current: &current, query: &query }, &src, Some(ext), cx, &mut rows),
                            None => rows.push(os::info_box("This version could not be read.").m(noshape_ui::spaced(10.)).into_any_element()),
                        }
                    }
                }
            }
        }
        let square = |id: &'static str, icon: &'static str, tip: &'static str, on: bool| {
            div()
                .id(id)
                .size(noshape_ui::item_height(30.))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .cursor_pointer()
                .when(on, |d| d.bg(noshape_ui::role::surface_band()))
                .when(!on || !noshape_ui::floating(), |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                .map(|d| noshape_ui::pane_switch(d, on))
                .tooltip(crate::ui::tooltip(tip))
                .child(crate::assets::icon(icon, 20., cx))
        };
        let own_label = state.borrow().own_version.as_ref().map(|(_, l)| l.clone()).unwrap_or(branch);
        let (st_g, doc_v) = (state.clone(), doc.clone());
        let st_back = state.clone();
        let drilled = state.borrow().drilled.is_some();
        let document_row = h_flex()
            .h(noshape_ui::lg(40.))
            .flex_none()
            .pl(px(noshape_ui::side_room(6.)))
            .pr(px(noshape_ui::side_room(5.)))
            .joined()
            .gap(noshape_ui::between(6.))
            .map(|d| noshape_ui::document_row_over_line(d, noshape_ui::side_room(0.), noshape_ui::role::surface_well()))
            // Drilled into a studio: ‹ back to the list (live 4-step4).
            .when(drilled, |d| {
                d.child(div().id("ivs-drill-back").map(noshape_ui::quiet_icon).map(|d| crate::ui_script::mark(d, || "button:Back".into())).flex_none().cursor_pointer().child(crate::ui::glyph("ui-chevron-left", 14., noshape_ui::role::text_primary())).on_click(move |_, window, _| {
                    st_back.borrow_mut().drilled = None;
                    window.refresh();
                }))
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .when(!drilled, |d| d.pl(noshape_ui::text_inset()))
                    .child(div().truncate().text_size(noshape_ui::text_step(14.67)).font_weight(noshape_ui::medium()).line_height(noshape_ui::text_line(19.)).text_color(noshape_ui::role::text_primary()).child(doc_name))
                    .child(h_flex().gap(noshape_ui::room(3.5)).opacity(noshape_ui::muted(0.5)).text_size(noshape_ui::text_step(12.)).line_height(noshape_ui::text_line(15.6)).text_color(noshape_ui::role::text_primary()).child(crate::ui::glyph("branch", 10., noshape_ui::role::text_primary())).child(own_label)),
            )
            .child(square("ivs-create-version", "version", "Create version…", false).map(|d| crate::ui_script::mark(d, || "button:Create version…".into())).on_click(move |_, window, cx| crate::variable_hooks::create_version(doc_v.clone(), window, cx)))
            .child(square("ivs-version-graph", "version-graph", "Version graph", graph).map(|d| crate::ui_script::mark(d, || "button:Version graph".into())).on_click(move |_, window, _| {
                let mut s = st_g.borrow_mut();
                s.graph = !s.graph;
                window.refresh();
            }));
        let (doc_ok, doc_x, before_x, st_ok) = (doc.clone(), doc.clone(), before.clone(), state.clone());
        let header = h_flex()
            .h(noshape_ui::lg(28.))
            .flex_none()
            .bg(noshape_ui::role::surface_panel())
            .map(|d| noshape_ui::line_over_fields(d, noshape_ui::role::border_subtle()))
            .map(noshape_ui::list_header)
            .child(
                // Red until a studio is picked (live: "… did not regenerate properly").
                div()
                    .id("ivs-title")
                    .flex_1()
                    .when(!noshape_ui::floating(), |d| d.pl(noshape_ui::spaced(6.)).text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::medium()))
                    .text_color(if changed { noshape_ui::role::text_primary() } else { noshape_ui::role::text_invalid() })
                    .when(!changed, |d| d.tooltip(crate::ui::tooltip(format!("{title} did not regenerate properly: Error regenerating."))))
                    .child(title),
            )
            .child(
                div()
                    .id("ivs-ok")
                    .size(noshape_ui::item_height(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(noshape_ui::role::success_fill()).when(!changed, crate::ui::disabled_accept)
                    .map(|d| noshape_ui::page_accept_box(d, !changed))
                    .child(crate::ui_script::wrap(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx)), || "button:ok".into()))
                    .on_click(move |_, window, cx| {
                        let _ = (&doc_ok, &st_ok);
                        if changed {
                            end_preview(&doc_ok, cx);
                            window.close_dialog(cx);
                            window.refresh();
                        }
                    }),
            )
            .child(
                div()
                    .id("ivs-cancel")
                    .map(|d| crate::ui_script::mark(d, || "button:cancel".into()))
                    .size(noshape_ui::item_height(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .map(noshape_ui::page_cancel_box)
                    .child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx)))
                    .on_click(move |_, window, cx| {
                        end_preview(&doc_x, cx);
                        if let Some(b) = before_x.clone() {
                            restore(&doc_x, target, b, undo_mark, cx);
                        }
                        window.close_dialog(cx);
                    }),
            );
        // Live: a 42 px search container (6 px above and below the box).
        let search_row = div().flex_none().py(noshape_ui::line_room(6.)).px(px(noshape_ui::side_room(6.))).map(|d| crate::ui_script::mark(d, || "field:Search Variable Studios".into())).child(
            crate::os_ui::search_field(&search, h_flex()
                .h(noshape_ui::item_height(30.))
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .map(noshape_ui::input_box)
                .child(gpui_kit::component::input::Input::new(&search).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::typed_side(5.))), cx),
        );
        let url_row = div().flex_none().py(noshape_ui::line_room(6.)).px(px(noshape_ui::side_room(6.))).map(|d| crate::ui_script::mark(d, || "field:Search or paste URL".into())).child(
            crate::os_ui::search_field(&url, h_flex()
                .h(noshape_ui::item_height(30.))
                .rounded(px(noshape_ui::t().radius.control))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .bg(noshape_ui::role::surface_panel())
                .map(noshape_ui::input_box)
                .child(gpui_kit::component::input::Input::new(&url).appearance(false).text_size(noshape_ui::text_step(13.33)).pl(noshape_ui::typed_side(5.)))
                .child(div().px(noshape_ui::spaced(6.)).child(os::page_icon(os::GLYPH_SEARCH, 14., noshape_ui::role::text_secondary(), cx))), cx),
        );
        let (doc_e, before_e) = (doc_c.clone(), before_c.clone());
        // The studios' rows (noted as they were built) after the search box, as `state.dialog`.
        crate::ui_script::note_dialog(|| {
            let mut fields = vec![if other { serde_json::json!({ "label": "Search or paste URL", "kind": "string", "text": url.read(cx).value().to_string() }) } else { serde_json::json!({ "label": "Search Variable Studios", "kind": "string", "text": search.read(cx).value().to_string() }) }];
            fields.extend(crate::ui_script::take_fields());
            let tabs = serde_json::json!([{ "label": "Current document", "selected": !other }, { "label": "Other documents", "selected": other }]);
            let title_state = if changed { "ok" } else { "error" };
            // Nothing picked yet: the title red and ✓ greyed (live vs-insert-other-documents).
            let ok = if changed { "enabled" } else { "disabled" };
            serde_json::json!({ "title": title, "titleState": title_state, "ok": ok, "kind": "feature", "tabs": tabs, "fields": fields, "error": null })
        });
        dialog
            .w(noshape_ui::length::pane())
            .margin_left(noshape_ui::form_place_in_window().x)
            .margin_top(noshape_ui::form_place_in_window().y)
            .overlay(false)
            .close_button(false)
            .p_0()
            .gap_0()
            .rounded_none()
            .border_0()
            .bg(noshape_ui::form_fill())
            .map(noshape_ui::form_edge)
            .on_cancel(move |_, _, cx| {
                end_preview(&doc_e, cx);
                if let Some(b) = before_e.clone() {
                    restore(&doc_e, target, b, undo_mark, cx);
                }
                true
            })
            .child(
                v_flex()
                    .h(noshape_ui::text_line(581.))
                    .child(header)
                    .child(h_flex().flex_none().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::surface_well())).map(|d| noshape_ui::source_tabs(d, noshape_ui::side_room(0.))).child(tab("ivs-current", "Current document", !other, state.clone())).child(tab("ivs-other", "Other documents", other, state.clone())))
                    .when(!other, |d| d.child(document_row).child(search_row))
                    .when(other && state.borrow().document.is_none(), |d| d.child(url_row))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .child(v_flex().id("ivs-rows").flex_1().min_h_0().overflow_y_scroll().pt(noshape_ui::spaced(1.)).children(rows))
                            .when(!graph_rows.is_empty(), |d| d.child(v_flex().id("ivs-graph").absolute().inset_0().overflow_y_scroll().pt(noshape_ui::spaced(1.)).bg(noshape_ui::role::surface_panel()).occlude().children(graph_rows))),
                    )
                    // Live: a 22 px footer under a #eaeaea rule with the ? at the right.
                    .child(
                        if noshape_ui::floating() {
                            noshape_ui::help_foot(4., false)
                        } else {
                            h_flex().h(noshape_ui::text_line(22.)).flex_none().border_t_1().border_color(noshape_ui::role::surface_band()).justify_end().pr(noshape_ui::spaced(4.))
                        }
                        .child(
                            // Live: opens help "Variable Studios" (same from every tab).
                            div().id("ivs-help").map(|d| crate::ui_script::mark(d, || "button:Insert Variable Studio help".into())).map(crate::ui::help_opens).cursor_pointer().child(crate::assets::icon("help-faint", 14., cx)).on_click(|_, _, cx| noshape_app_core::help::open("Variable Studios", cx)),
                        ),
                    ),
            )
    });
}

/// The target's references (what ✕ puts back).
#[derive(Clone, PartialEq)]
enum RefsSnapshot {
    Studio(Vec<StudioRef>),
    Element(vars::VariableStudioRefs),
}

fn snapshot(doc: &noshape_model::Document, target: InsertTarget) -> Option<RefsSnapshot> {
    match target {
        InsertTarget::Studio(t) => match &doc.tab(t)?.content {
            TabContent::VariableStudio(v) => Some(RefsSnapshot::Studio(v.inserted.clone())),
            _ => None,
        },
        InsertTarget::Element(e) => match &doc.tab(e)?.content {
            TabContent::PartStudio(ps) => Some(RefsSnapshot::Element(ps.variable_studios.clone())),
            TabContent::Assembly(a) => Some(RefsSnapshot::Element(a.variable_studios.clone())),
            _ => None,
        },
    }
}

/// Cancel: the target's references as they were when the dialog opened.
/// The preview's edits leave no undo or redo (live vs-insert-pick-cancel).
fn restore(doc: &Entity<DocModel>, target: InsertTarget, snap: RefsSnapshot, undo_mark: usize, cx: &mut App) {
    if snapshot(&doc.read(cx).session.doc, target).as_ref() == Some(&snap) {
        return;
    }
    let tab = match target {
        InsertTarget::Studio(t) | InsertTarget::Element(t) => t,
    };
    doc.update(cx, |d, cx| {
        d.edit_tab_not_undoable(tab, "Remove reference", cx, |c| match (c, &snap) {
            (TabContent::VariableStudio(v), RefsSnapshot::Studio(r)) => v.inserted = r.clone(),
            (TabContent::PartStudio(ps), RefsSnapshot::Element(r)) => ps.variable_studios = r.clone(),
            (TabContent::Assembly(a), RefsSnapshot::Element(r)) => a.variable_studios = r.clone(),
            _ => {}
        });
        d.session.forget_undo_since(undo_mark);
    });
}

/// The version graph of this document: Main, then its versions; picking
/// one lists that version's Variable Studios.
fn version_rows(state: &Rc<RefCell<DialogState>>, path: &std::path::Path, rows: &mut Vec<AnyElement>) {
    let versions: Vec<crate::derived::VersionChoice> = crate::derived::external_doc_info(path).map(|i| i.versions.into_iter().filter(|v| v.label != "Current state").collect()).unwrap_or_default();
    let chosen = state.borrow().own_version.as_ref().map(|(mv, _)| mv.clone());
    let row = |id: SharedString, label: String, on: bool, pick: Option<(String, String)>| {
        let st = state.clone();
        h_flex()
            .id(id)
            .h(noshape_ui::md(36.))
            .flex_none()
            .pl(noshape_ui::spaced(12.))
            .text_size(noshape_ui::text_step(14.))
            .text_color(noshape_ui::role::text_primary())
            .cursor_pointer()
            .when(on, |d| d.bg(noshape_ui::chosen(noshape_ui::role::accent_outline())))
            .map(noshape_ui::list_item)
            .hover(|d| d.bg(noshape_ui::pointed(noshape_ui::role::accent_soft())))
            .child(label)
            .on_click(move |_, window, _| {
                let mut s = st.borrow_mut();
                s.own_version = pick.clone();
                s.graph = false;
                window.refresh();
            })
            .into_any_element()
    };
    rows.push(row("ivs-v-main".into(), "Main".into(), chosen.is_none(), None));
    for v in versions {
        let mv = v.microversion.to_string();
        rows.push(row(SharedString::from(format!("ivs-v-{mv}")), v.label.clone(), chosen.as_deref() == Some(mv.as_str()), Some((mv, v.label))));
    }
}

/// "+" Create Variable Studio from a Part Studio's / Assembly's Variable
/// table: a new studio tab right after `element`, its table shown here at
/// once, ready for input (the first studio is inserted into all; a later
/// one, unticked, is referenced by `element`).
pub fn create_studio(doc: &Entity<DocModel>, element: TabId, cx: &mut App) {
    use noshape_ops::variable_studio as vs;
    doc.update(cx, |d, cx| {
        let mut made = None;
        d.edit_document(vs::CREATE_STUDIO_DESCRIPTION, cx, |doc| made = Some(vs::create_studio(doc, element)));
        // The element's reference to it: its own edit, undoable there (live vs-ps-table-create-studio).
        if let Some((id, true)) = made {
            d.edit_tab(element, vs::reference_description(true), cx, |c| vs::created_reference(c, id));
        }
    });
}

/// The Variable table footer of a Part Studio / Assembly: a split button
/// whose main part is "Create Variable Studio" while the document has no
/// Variable Studio (live part-studio/77) and "Insert Variable Studio" once
/// it has one (156); the ▴ menu has Insert Variable Studio and Create
/// Variable Studio (157).
pub fn panel_footer(doc: Entity<DocModel>, element: TabId, cx: &App) -> AnyElement {
    use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
    let variant = ButtonCustomVariant::new(cx).color(noshape_ui::role::surface_panel().into()).foreground(noshape_ui::role::text_primary().into()).hover(noshape_ui::button_pointed(noshape_ui::role::state_hover())).active(noshape_ui::button_pointed(noshape_ui::role::state_pressed())).shadow(false);
    let d1 = doc.clone();
    let any_studio = doc.read(cx).session.doc.tabs.iter().any(|t| matches!(t.content, TabContent::VariableStudio(_)));
    let (icon, label) = if any_studio { ("insert-variable", "Insert Variable Studio") } else { ("create-variable", "Create Variable Studio") };
    h_flex()
        .child(
            Button::new("vt-create")
                .map(|d| crate::ui_script::mark(d, move || format!("button:{label}")))
                .custom(variant)
                .h(noshape_ui::md(35.))
                .px(noshape_ui::spaced(10.5))
                .rounded_l(noshape_ui::corner(5.25))
                .rounded_r(gpui_kit::px(0.))
                .border_1()
                .border_color(noshape_ui::role::border_control())
                .map(noshape_ui::pane_button)
                .child(h_flex().gap(px(noshape_ui::icon_gap(3.))).child(crate::assets::icon(icon, 20., cx)).child(div().text_size(noshape_ui::text_step(14.)).child(label)))
                .on_click(move |_, window, cx| if any_studio { open(d1.clone(), InsertTarget::Element(element), window, cx) } else { create_studio(&d1, element, cx) }),
        )
        .child(
            Button::new("vt-more")
                .map(|d| crate::ui_script::mark(d, move || format!("caret:{label}")))
                .custom(variant)
                .h(noshape_ui::md(35.))
                .w(noshape_ui::length::caret_lg())
                .rounded_r(noshape_ui::corner(5.25))
                .rounded_l(gpui_kit::px(0.))
                .border_1()
                .border_l_0()
                .border_color(noshape_ui::role::border_control())
                .map(noshape_ui::pane_button)
                .map(noshape_ui::split_arrow)
                .child(os::split_glyph(os::GLYPH_CARET_UP, 7., noshape_ui::role::text_primary()))
                .on_click(move |e, window, cx| {
                    let (d2, d3) = (doc.clone(), doc.clone());
                    let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
                        m.dropdown()
                            .item(crate::os_menu::OsMenuItem::new("Insert Variable Studio").icon_name("insert-variable").on_click(move |_, window, cx| open(d3.clone(), InsertTarget::Element(element), window, cx)))
                            .item(crate::os_menu::OsMenuItem::new("Create Variable Studio").icon_name("create-variable").on_click(move |_, _, cx| create_studio(&d2, element, cx)))
                    });
                    crate::os_menu::open_over_pointer(e.position(), menu, window, cx);
                }),
        )
        .into_any_element()
}

/// A read-only Variable Studio table in `target` (a studio inserted into
/// another studio, or one from another document in a Part Studio /
/// Assembly panel): its title ("Variable Studio 1", plus the version for
/// another document's), Name | Variable type | Value | Description rows,
/// and the reference's "…" menu.
pub fn readonly_table(doc: &Entity<DocModel>, target: InsertTarget, r: &StudioRef, k: usize, n: usize, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
    let here = doc.read(cx).session.doc.clone();
    let src = match &r.external {
        Some(e) => vars::external_document(e)?,
        None => std::sync::Arc::new(here.clone()),
    };
    let tab = src.tab(r.studio)?;
    let TabContent::VariableStudio(studio) = &tab.content else { return None };
    let title = match &r.external {
        Some(e) => format!("{} {}", tab.name, e.version),
        None => tab.name.clone(),
    };
    let values = vars::studio_variables(&src, r.studio);
    let units = here.settings.units;
    // The Part Studio Variable table's widths (shared, live 11-02).
    let ws = crate::ui::var_col_widths();
    let wide = noshape_ui::WideTable::new(SharedString::from(format!("ro-grid-{}", r.studio)), window, cx);
    let cell = |c: usize| div().w(px(ws[c])).h(noshape_ui::md(34.)).flex_none().flex().items_center().px(noshape_ui::spaced(7.)).border_r_1().border_b_1().border_color(noshape_ui::rule(noshape_ui::role::border_control())).truncate();
    let shown: Vec<_> = studio.variables.iter().filter(|v| r.variables.as_ref().is_none_or(|l| l.contains(&v.name))).collect();
    let cells = ReadonlyCells::of(SharedString::from(format!("ro-cells-{}", r.studio)), shown.len(), window, cx);
    ReadonlyCells::show(&cells, &wide, &ws, window, cx);
    let rows: Vec<AnyElement> = shown
        .into_iter()
        .enumerate()
        .map(|(at, v)| {
            let cell = |c: usize| ReadonlyCells::cell(&cells, (at, c), cell(c).relative().debug_selector(move || format!("ro-cell-{at}-{c}")), window, cx);
            let value = values.get(&v.name).map(|q| noshape_units::format_quantity(*q, &units)).unwrap_or_default();
            let kind = match v.kind {
                Some(vars::VarKind::Length) => "Length",
                Some(vars::VarKind::Angle) => "Angle",
                Some(vars::VarKind::Number) => "Number",
                Some(vars::VarKind::FromImport) => "From import",
                _ => "Any",
            };
            h_flex()
                .border_l_1()
                .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                .bg(noshape_ui::sheet(noshape_ui::role::surface_panel()))
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::text_secondary())
                .child(wide.held(cell(0).child(crate::ui::user_text(v.name.clone()))))
                .child(wide.passing(h_flex().child(cell(1).child(kind)).child(cell(2).child(value)).child(cell(3).child(crate::ui::user_text(v.description.clone()))), ws[0]))
                .into_any_element()
        })
        .collect();
    let plain = noshape_ui::plain_look(ButtonCustomVariant::new(cx).color(gpui_kit::transparent_white()).foreground(noshape_ui::role::text_primary().into()).hover(gpui_kit::transparent_white()).active(gpui_kit::transparent_white()).shadow(false));
    let (d, studio_id, name, ext) = (doc.clone(), r.studio, tab.name.clone(), r.external.clone());
    let more = Button::new(SharedString::from(format!("ro-more-{studio_id}")))
        .custom(plain)
        .p_0()
        .map(|b| noshape_ui::icon_square(b, 25., 22.))
        .child(div().mt(noshape_ui::nudge(3.)).child(os::glyph(os::GLYPH_OVERFLOW, 20., noshape_ui::role::text_primary())))
        .on_click(move |e, window, cx| {
            let (d, ext, name) = (d.clone(), ext.clone(), name.clone());
            let menu = crate::os_menu::OsMenu::build(window, cx, move |m, _, _| {
            let (d1, d2, d3, d4) = (d.clone(), d.clone(), d.clone(), d.clone());
            let m = m.dropdown();
            let m = match &ext {
                // Onshape: Open linked document / Update linked document.
                Some(e) => {
                    let (p1, e2, d5) = (e.path.clone(), e.clone(), d.clone());
                    m.item(crate::os_menu::OsMenuItem::new("Open linked document").on_click(move |_, _, cx| {
                        let gpu = cx.global::<crate::gpu::GpuGlobal>().0.clone();
                        if let Err(e) = crate::variable_hooks::open_document_window(p1.clone(), gpu, cx) {
                            d5.update(cx, |_, cx| cx.emit(DocEvent::Error(format!("{e:#}"))));
                        }
                    }))
                        .item(crate::os_menu::OsMenuItem::new("Update linked document").on_click(move |_, window, cx| open_at_document(d4.clone(), target, e2.path.clone(), window, cx)))
                }
                None => m.item(crate::os_menu::OsMenuItem::new(format!("Switch to {name}")).on_click(move |_, window, cx| crate::actions::request_activate_tab(studio_id, window, cx))),
            };
            let m = if k > 0 { m.item(crate::os_menu::OsMenuItem::new("Move up").on_click(move |_, _, cx| move_ref(&d1, target, studio_id, false, cx))) } else { m };
            let m = if k + 1 < n { m.item(crate::os_menu::OsMenuItem::new("Move down").on_click(move |_, _, cx| move_ref(&d2, target, studio_id, true, cx))) } else { m };
            m.item(crate::os_menu::OsMenuItem::new("Remove reference").on_click(move |_, _, cx| set_ref(&d3, target, studio_id, None, cx)))
        });
            crate::os_menu::open_under_pointer(e.position(), menu, window, cx);
        });
    let head = h_flex()
        .border_l_1()
        .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
        .bg(noshape_ui::role::surface_band())
        .text_size(noshape_ui::text_step(14.))
        .font_weight(noshape_ui::bold())
        .text_color(noshape_ui::role::text_primary())
        .children(["Name", "Variable type", "Value", "Description"].into_iter().enumerate().map(|(c, h)| wide.cell(c, cell(c).debug_selector(move || format!("ro-head-{c}")).justify_center().child(h), ws[0])));
    Some(
        v_flex()
            .w_full()
            .child(
                h_flex()
                    .h(noshape_ui::md(35.))
                    .px(noshape_ui::spaced(6.))
                    .gap(noshape_ui::between(3.))
                    .bg(noshape_ui::role::surface_band())
                    .border_1()
                    .border_color(noshape_ui::rule(noshape_ui::role::border_control()))
                    .map(noshape_ui::pane_head)
                    .child(crate::ui::glyph("ui-chevron-down", 11., noshape_ui::role::text_primary()))
                    .child(div().text_size(noshape_ui::text_step(16.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child(title))
                    .child(div().flex_1())
                    .child(more),
            )
            .child(wide.table(v_flex().child(head).children(rows)))
            .into_any_element(),
    )
}

/// Move a reference up or down in its target.
pub fn move_ref(doc: &Entity<DocModel>, target: InsertTarget, studio: TabId, down: bool, cx: &mut App) {
    let tab = match target {
        InsertTarget::Studio(t) | InsertTarget::Element(t) => t,
    };
    let Some(edit) = noshape_ops::variable_studio::move_reference(&doc.read(cx).session.doc, tab, studio, down) else { return };
    doc.update(cx, |d, cx| d.edit_tab(tab, noshape_ops::variable_studio::move_table_description(down), cx, edit));
}

/// The dialog opened on another document (its "Update linked document").
fn open_at_document(doc: Entity<DocModel>, target: InsertTarget, path: std::path::PathBuf, window: &mut Window, cx: &mut App) {
    open_with(doc, target, DialogState { other: true, document: Some(path), ..Default::default() }, window, cx);
}
