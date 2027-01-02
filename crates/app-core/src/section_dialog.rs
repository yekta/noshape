//! Onshape's Section view dialog, shared by the Part Studio and the
//! assembly (Help View: "Available in: Part Studio, Assembly"). Measured on
//! live part-studio/70-71: 220 px at the feature dialog's place; a 29 px
//! header "Section view" ✓ ✕; Standard | Intersection tabs (2 px blue / 1 px
//! `#d7d7d7` underlines on one baseline); the "Section planes" field with the
//! plane button flush after it, 3 px in, 7 px under the tabs; 5 px under it
//! the unlabelled Exclude | Include select ("Selection type", 194 px from the
//! dialog's left edge), then "Items to exclude" (or include); the help ?
//! 4 px from the right (live2 sv1212 dlg1, 12-12: the Exclude | Include tabs
//! became that select, the Standard | Intersection tabs are new).
//! The host view keeps the state and handles each [`Action`].

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// What the dialog shows.
pub struct Props {
    /// Include picked in the Selection type select (else Exclude).
    pub include: bool,
    /// The Intersection tab (else Standard).
    pub intersection: bool,
    /// The Selection type select ([`selection_select`]); the host keeps it while the dialog is open.
    pub select: Option<Entity<crate::os_select::OsSelect>>,
    /// The "Items" field takes picks (else "Section planes").
    pub items_active: bool,
    /// Each plane's number and direction name ("Top"; empty once turned).
    pub planes: Vec<(usize, String)>,
    /// The plane the manipulator drives (its chip is bold).
    pub active: usize,
    /// Excluded / included items' names.
    pub items: Vec<String>,
    /// The "Select default plane" popup, when open.
    pub popup: Option<PlanePopup>,
}

/// The dialog as the interaction suite records it (tests/ui-parity/README.md), as live's feature dialogs: its tabs,
/// its two query fields, its ✓ (enabled from the start, live ui-parity section-view-edit).
pub fn state(p: &Props) -> serde_json::Value {
    let planes: Vec<String> = p.planes.iter().map(|(n, l)| if l.is_empty() { format!("Section plane {n}") } else { format!("Section plane {n} ({l})") }).collect();
    serde_json::json!({
        "title": "Section view", "titleState": "ok", "kind": "feature",
        "tabs": [{ "label": "Standard", "selected": !p.intersection }, { "label": "Intersection", "selected": p.intersection }],
        "fields": [
            { "label": "Section planes", "kind": "query", "items": planes, "active": !p.items_active, "state": "ok" },
            { "label": null, "kind": "enum", "text": if p.include { "Include" } else { "Exclude" }, "state": "ok" },
            { "label": if p.include { "Items to include" } else { "Items to exclude" }, "kind": "query", "items": p.items, "active": p.items_active, "state": "ok" },
        ],
        "error": null, "ok": "enabled",
    })
}

/// Live's message when a fourth plane is picked.
pub const MAX_PLANES_REACHED: &str = "Maximum number of section planes reached. Remove a section plane to add another.";

/// The number a new section plane takes: the lowest one free (live 11-02: with plane 1 removed the other stays
/// "Section plane 2 (Front)", and Top added again is "Section plane 1 (Top)").
pub fn next_plane_number(used: impl IntoIterator<Item = usize> + Clone) -> usize {
    (1..).find(|n| !used.clone().into_iter().any(|u| u == *n)).unwrap_or(1)
}

/// The "Select default plane" popup (live behaviours "Select default
/// plane", ui-snapv/25): a 308 px HUD right of the plane button with a
/// drag handle, [Select a plane ▾] (Top | Front | Right), Flip plane, a
/// green ✓ ("Commit current plane") and ✕ ("Cancel").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanePopup {
    /// Its plane list is open.
    pub list_open: bool,
    /// How far its handle moved it from its place beside the dialog.
    pub moved: Point<Pixels>,
}

/// What the user did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Accept,
    Cancel,
    /// The Selection type select: `true` Include.
    Include(bool),
    /// A tab: `true` Intersection.
    Intersection(bool),
    /// A field was clicked: `true` the Items field.
    ItemsActive(bool),
    RemovePlane(usize),
    RemoveItem(usize),
    /// The plane button beside "Section planes".
    PlaneButton,
    /// The popup's [Select a plane ▾] (opens or closes its list).
    PopupList,
    /// A default plane from the popup's list: 0 Top, 1 Front, 2 Right.
    PopupPick(usize),
    PopupFlip,
    PopupCommit,
    PopupCancel,
    /// The popup's handle: how far it stands from its place now.
    PopupMoved(Point<Pixels>),
}

/// The Selection type select for `view` (Exclude | Include); a pick runs [`Action::Include`] through `on`.
pub fn selection_select<V: 'static>(view: &Entity<V>, on: fn(&mut V, Action, &mut Window, &mut Context<V>), cx: &mut App) -> Entity<crate::os_select::OsSelect> {
    let v = view.clone();
    cx.new(move |cx| {
        let mut s = crate::os_select::OsSelect::new("sec-selection-type");
        s.set_items(vec![("exclude".into(), "Exclude".into()), ("include".into(), "Include".into())], "exclude");
        s.set_on_pick(move |id, w, cx| {
            let include = id.as_ref() == "include";
            v.update(cx, |this, cx| on(this, Action::Include(include), w, cx));
        });
        // Its focusser: a pick leaves the keyboard on the select (live sec386-include s10: an empty input).
        let _ = s.focus_handle(cx);
        s
    })
}

/// Whether the Selection type select has the keyboard (closed after a pick, or open).
pub fn select_focused(select: Option<&Entity<crate::os_select::OsSelect>>, window: &Window, cx: &App) -> bool {
    select.is_some_and(|s| s.read(cx).has_focus(window) || s.read(cx).is_open())
}

/// The dialog for `view`; `on` runs each action on it. `key` names the
/// panel for dragging and its saved position (`ui::panel_title`).
pub fn render<V: 'static>(props: Props, key: &'static str, view: &Entity<V>, on: fn(&mut V, Action, &mut Window, &mut Context<V>), cx: &App) -> AnyElement {
    let act = |a: Action| {
        let v = view.clone();
        move |_: &ClickEvent, w: &mut Window, cx: &mut App| v.update(cx, |this, cx| on(this, a, w, cx))
    };
    let tab = |label: &'static str, on_tab: bool, intersection: bool| {
        noshape_ui::section_tab(div().id(label), on_tab, label)
            .on_click(act(Action::Intersection(intersection)))
            .map(|d| crate::ui_script::mark(d, move || format!("tab:{label}")))
    };
    // The × by its box and row for the parity suite (live sec386-remove-x s10: "button:x:Section planes:0").
    let chip = |id: SharedString, label: String, bold: bool, remove: Action, x_mark: String| {
        // Live (part-studio/71): the × is always shown.
        let cross = div().id(SharedString::from(format!("{id}-x"))).cursor_pointer();
        let (row, cross) = if noshape_ui::floating() {
            (crate::os_ui::query_row(id, label), crate::os_ui::query_x(cross))
        } else {
            let row = h_flex().id(id).h(noshape_ui::text_line(22.)).px(noshape_ui::spaced(6.)).text_size(noshape_ui::pane_text(12.)).text_color(noshape_ui::role::text_primary()).child(div().flex_1().min_w_0().truncate().child(label));
            (row, cross.child(crate::ui::glyph("ui-clear", 9., noshape_ui::role::icon_faint())))
        };
        row.when(bold, |d| d.font_weight(noshape_ui::bold()))
            .child(
                crate::ui_script::mark(cross, move || x_mark)
                    .on_click({
                        let a = act(remove);
                        move |e, w, cx| {
                            cx.stop_propagation();
                            a(e, w, cx)
                        }
                    }),
            )
            .into_any_element()
    };
    let floating = noshape_ui::floating();
    let field = |id: &'static str, caption: String, on_field: bool, rows: Vec<AnyElement>, items: bool| {
        if floating {
            let mark_name = format!("field:{caption}");
            let field = crate::os_ui::query_box(id, caption, on_field, rows).flex_1().min_w_0().on_click(act(Action::ItemsActive(items)));
            return crate::ui_script::mark(field, || mark_name);
        }
        let empty = rows.is_empty();
        let mark_name = format!("field:{caption}");
        v_flex()
            .id(id)
            .flex_1()
            // Long chips end in "…" instead of widening the dialog (live).
            .min_w_0()
            // Live part-studio/70-71: 27 px empty, 42 px with one chip.
            .min_h(noshape_ui::item_height(27.))
            .when(empty, |d| d.justify_center())
            .map(|d| noshape_ui::section_field(d, on_field))
            .cursor_pointer()
            .child(div().px(noshape_ui::spaced(6.)).when(empty, |d| d.text_size(noshape_ui::text_step(12.))).when(!empty, |d| d.pt(noshape_ui::spaced(2.)).text_size(noshape_ui::text_step(10.))).text_color(noshape_ui::role::text_secondary()).child(caption))
            .children(rows)
            .on_click(act(Action::ItemsActive(items)))
            .map(|d| crate::ui_script::mark(d, || mark_name))
    };
    let plane_rows = props.planes.iter().enumerate().map(|(i, (n, l))| chip(SharedString::from(format!("sec-plane-{i}")), if l.is_empty() { format!("Section plane {n}") } else { format!("Section plane {n} ({l})") }, i == props.active, Action::RemovePlane(i), format!("button:x:Section planes:{i}"))).collect();
    let items_caption = if props.include { "Items to include" } else { "Items to exclude" };
    let item_rows = props.items.iter().enumerate().map(|(i, n)| chip(SharedString::from(format!("sec-item-{i}")), n.clone(), false, Action::RemoveItem(i), format!("button:x:{items_caption}:{i}"))).collect();
    let planes_field = field("sec-planes", "Section planes".into(), !props.items_active, plane_rows, false);
    let items_field = field("sec-items", items_caption.into(), props.items_active, item_rows, true);
    let inks = noshape_ui::section_plane_inks();
    let frame = inks.frame;
    let popup = props.popup.map(|pp| {
        let opt = |i: usize, label: &'static str| {
            div()
                .id(SharedString::from(format!("sec-pop-{label}")))
                .debug_selector(move || format!("sec-pop-{label}"))
                .h(noshape_ui::item_height(26.))
                .px(noshape_ui::menu_text_side(8.))
                .flex()
                .items_center()
                .text_size(noshape_ui::text_step(14.))
                .text_color(noshape_ui::role::text_primary())
                .cursor_pointer()
                .map(if noshape_ui::floating() { noshape_ui::menu_row } else { noshape_ui::list_item })
                .hover(|d| d.bg(noshape_ui::role::row_hover()))
                .child(label)
                .on_click(act(Action::PopupPick(i)))
        };
        let square = || div().size(noshape_ui::dot(6.)).border_1().border_color(inks.dot);
        let button = |id: &'static str, tip: &'static str, a: Action| noshape_ui::field_button(div().id(id).debug_selector(move || id.into()), noshape_ui::t().radius.control).cursor_pointer().tooltip(crate::ui::tooltip(tip)).on_click(act(a));
        let bar = h_flex().id("sec-pop-handle").debug_selector(|| "sec-pop-handle".into()).h(noshape_ui::text_line(16.)).justify_center();
        let bar = match floating {
            true => noshape_ui::grip(bar),
            false => bar.gap(noshape_ui::between(1.)).border_b_1().border_color(frame).child(square()).child(square()).child(square()),
        };
        let (standing, beside) = (crate::ui::CardPlace::default(), std::rc::Rc::new(std::cell::Cell::new(Point::default())));
        let handle = crate::ui::card_handle("section-plane-popup", bar, &standing, {
            let (v, beside) = (view.clone(), beside.clone());
            move |m, w, cx| v.update(cx, |this, cx| on(this, Action::PopupMoved(m.to - beside.get()), w, cx))
        });
        let card = v_flex()
            .id("sec-plane-popup")
            .debug_selector(|| "sec-plane-popup".into())
            .occlude()
            .w(noshape_ui::text_width(308.))
            .map(noshape_ui::form_edge)
            .map(noshape_ui::section_plane)
            .child(handle)
            .child(
                h_flex()
                    .map(noshape_ui::section_plane_row)
                    .child(
                        v_flex()
                            .relative()
                            .map(|d| if floating { d.flex_1().min_w_0() } else { d.w(noshape_ui::text_width(203.)) })
                            .child(
                                h_flex()
                                    .id("sec-pop-select")
                                    .debug_selector(|| "sec-pop-select".into())
                                    .map(|d| match floating {
                                        true => noshape_ui::select_box(d, false),
                                        false => d.h(noshape_ui::item_height(26.)).px(noshape_ui::spaced(6.)).border_b_1().border_color(inks.line).cursor_pointer(),
                                    })
                                    .child(div().flex_1().text_size(noshape_ui::text_step(14.)).text_color(noshape_ui::placeholder_ink(inks.ink)).child("Select a plane"))
                                    .child(crate::ui::glyph("ui-caret-down", 12., noshape_ui::role::text_primary()))
                                    .on_click(act(Action::PopupList)),
                            )
                            .when(pp.list_open, |d| {
                                let list = noshape_ui::under(v_flex().absolute().occlude().debug_selector(|| "sec-pop-list".into()), 27.).left_0().w_full().map(noshape_ui::section_plane_list).child(opt(0, "Top")).child(opt(1, "Front")).child(opt(2, "Right"));
                                // Deferred, or the card's own line is drawn across it.
                                if floating { d.child(deferred(list)) } else { d.child(list) }
                            }),
                    )
                    .child(button("sec-pop-flip", "Flip plane", Action::PopupFlip).border_1().border_color(frame).hover(|d| d.bg(noshape_ui::role::state_hover())).map(noshape_ui::pane_button).child(crate::assets::icon("flip-direction", 20., cx)))
                    .child(button("sec-pop-ok", "Commit current plane", Action::PopupCommit).bg(inks.accept).map(|d| noshape_ui::page_accept_box(d, false)).child(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 20., cx))))
                    .child(button("sec-pop-cancel", "Cancel", Action::PopupCancel).when(!floating, |d| d.border_1().border_color(frame).hover(|d| d.bg(noshape_ui::role::state_hover()))).map(noshape_ui::page_cancel_box).child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 20., cx)))),
            );
        // Live ui-snapv/25: 14 px right of the plane button, 69 px below the dialog's top.
        let place = div().absolute().left(noshape_ui::dialog_width(220.) + noshape_ui::spaced(11.)).top(noshape_ui::spaced(71.));
        let card = div().relative().child(card).child(crate::ui::card_probe(&standing));
        place
            .child(canvas(move |place, _, _| beside.set(place.origin), |_, _, _, _| {}).absolute().top_0().left_0())
            .child(deferred(anchored().offset(pp.moved).snap_to_window_with_margin(noshape_ui::window_room()).child(card)))
    });
    v_flex()
        .id("section-dialog")
        .occlude()
        .relative()
        .children(popup)
        .child(crate::ui::panel_probe(key))
        .w(noshape_ui::dialog_width(220.))
        .bg(noshape_ui::role::form_fill())
        .map(noshape_ui::form_edge)
        .child(
            noshape_ui::form_header()
                .child(crate::ui::panel_title(key, noshape_ui::form_title(div()).text_color(noshape_ui::role::text_primary()).child("Section view")))
                .child(crate::ui_script::mark(div().id("sec-ok").map(|d| noshape_ui::accept_box(d, false, false)).cursor_pointer().child(noshape_ui::accept_sign(crate::assets::icon("dialog-ok", 24., cx))).on_click(act(Action::Accept)), || "button:ok".into()))
                .child(crate::ui_script::mark(div().id("sec-cancel").map(|d| noshape_ui::cancel_box(d, true)).cursor_pointer().child(noshape_ui::cancel_sign(crate::assets::icon("dialog-cancel", 24., cx))).on_click(act(Action::Cancel)), || "button:cancel".into())),
        )
        .child(noshape_ui::section_tabs([tab("Standard", !props.intersection, false), tab("Intersection", props.intersection, true)]))
        .child(
            // Live part-studio/71: fields 3 px in, 7 px under the tabs, 5 px
            // apart; the plane button right after the field.
            v_flex()
                .px(noshape_ui::section_side())
                .pt(noshape_ui::spaced(7.))
                .gap(px(if floating { noshape_ui::t().form.gap } else { 5. }))
                .child(
                    h_flex().joined().items_start().when(floating, |d| d.gap(px(noshape_ui::t().space.xs))).child(planes_field).child(
                        // Live (part-studio/71): a 20 px plane sprite in the 26 px side button.
                        div()
                            .id("sec-view-plane")
                            .map(|d| noshape_ui::field_button(d, 0.))
                            .cursor_pointer()
                            .when(!floating, |d| d.hover(|d| d.bg(noshape_ui::role::state_hover())))
                            .map(|d| noshape_ui::beside_picks(noshape_ui::pane_flip(d, false)))
                            .tooltip(crate::ui::tooltip("Select default plane"))
                            .child(crate::assets::icon("plane", 20., cx))
                            .on_click(act(Action::PlaneButton)),
                    ),
                )
                .children(props.select.map(|s| {
                    // Live sv1212 dlg1: 194 × 26 from the dialog's left edge, 5 px under Section planes; "Selection type" on hover.
                    div().id("sec-selection-type-box").map(noshape_ui::section_select).tooltip(crate::ui::tooltip("Selection type")).child(s)
                }))
                // Live sv1212 dlg1: Items 7 px under the select, the help ? 9 px under Items and 4 px above the bottom.
                .child(items_field.when(!floating, |d| d.mt(noshape_ui::spaced(2.))))
                .child(h_flex().justify_end().when(!floating, |d| d.mt(noshape_ui::spaced(8.)).mb(noshape_ui::spaced(3.))).when(floating, |d| d.pb(px(noshape_ui::t().space.sm))).child(crate::ui::help_sign("Section view", 15.6, noshape_ui::role::icon_help()))),
        )
        .into_any_element()
}
