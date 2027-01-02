//! Customize toolbar… (right-click the toolbar), the same in the Part Studio
//! and the assembly (live part-studio/340–347, assembly/340–343,
//! dom/customize-toolbar-*.txt, behaviours.md "Toolbar right-click"):
//! - every tool set gets a `#f5f5f5` background and, hanging under the
//!   toolbar, a 10 px `#cccccc` sled with "•••" (cursor `move`) that drags
//!   the set; Undo / Redo have none;
//! - a tool (a split tool with its whole dropdown) drags onto the 600 px
//!   "Tools" panel to leave the toolbar: it is gone from the toolbar while
//!   dragged and the panel turns into a red dashed drop zone; tools in the
//!   panel drag back onto the toolbar;
//! - footer: ☐ Show items already in toolbar · Save · Reset to default ·
//!   Cancel (Save and Reset at 25 % until there is something to do).

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::cell::Cell;

/// A tool of the Tools panel.
#[derive(Clone)]
pub struct PanelTool {
    /// The tool, as a one-tool slice of the studio's static tool lists.
    pub ids: &'static [&'static str],
    pub label: SharedString,
    /// The icon's SVG path.
    pub icon: SharedString,
}

/// How a view reaches its customize state.
pub type Field<V> = fn(&mut V) -> Option<&mut Customize>;
/// The saved tool set order and removed tools.
pub type Saved = (Vec<usize>, Vec<String>);
/// Ends customize mode: `Some` on Save, `None` on Cancel.
pub type Done<V> = fn(&mut V, Option<Saved>, &mut Context<V>);

/// The edited toolbar while customizing.
pub struct Customize {
    /// Tool set order (indices into the studio's default sets).
    pub order: Vec<usize>,
    /// Tools out of the toolbar.
    pub removed: Vec<String>,
    saved: Saved,
    pub show_all: bool,
    pub search: Entity<InputState>,
    _sub: Subscription,
}

/// Every set once, in `order` first, the missing ones appended.
pub fn full_order(order: &[usize], n: usize) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for i in order.iter().copied().filter(|i| *i < n) {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out.extend((0..n).filter(|i| !order.contains(i)));
    out
}

impl Customize {
    pub fn new<V: 'static>(n_sets: usize, order: &[usize], removed: &[String], window: &mut Window, cx: &mut Context<V>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).select_on_focus(false).revert_on_escape(false).placeholder("Search tools"));
        let sub = cx.subscribe(&search, |_, _, ev: &InputEvent, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        });
        let order = full_order(order, n_sets);
        Self { saved: (order.clone(), removed.to_vec()), order, removed: removed.to_vec(), show_all: false, search, _sub: sub }
    }

    fn changed(&self) -> bool {
        let sorted = |v: &[String]| {
            let mut v = v.to_vec();
            v.sort();
            v
        };
        self.order != self.saved.0 || sorted(&self.removed) != sorted(&self.saved.1)
    }

    fn customized(&self) -> bool {
        !self.removed.is_empty() || self.order.iter().enumerate().any(|(i, s)| i != *s)
    }

    pub fn is_removed(&self, id: &str) -> bool {
        self.removed.iter().any(|r| r == id)
    }

    /// Move set `set` before set `before` (drop a sled on a set).
    fn move_set(&mut self, set: usize, before: usize) {
        self.order.retain(|i| *i != set);
        let at = self.order.iter().position(|i| *i == before).unwrap_or(self.order.len());
        self.order.insert(at, set);
    }
}

thread_local! {
    /// The tools being dragged and whether from the toolbar (the drag value
    /// is not readable from views).
    static DRAGGED: Cell<Option<(&'static [&'static str], bool)>> = const { Cell::new(None) };
}

fn dragged(cx: &App) -> Option<(&'static [&'static str], bool)> {
    if cx.has_active_drag() { DRAGGED.with(|d| d.get()) } else { None }
}

/// Tools dragged in customize mode (a split tool brings its dropdown).
#[derive(Clone)]
pub struct ToolDrag {
    ids: &'static [&'static str],
    icon: SharedString,
}

impl Render for ToolDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Live 345: the tool's own look (icon, and ▾ for a split tool).
        h_flex()
            .h(noshape_ui::item_height(32.))
            .px(noshape_ui::spaced(6.))
            .gap(noshape_ui::between(2.))
            .child(svg().path(self.icon.clone()).size(noshape_ui::length::glyph_xl()).text_color(noshape_ui::role::text_primary()))
            .when(self.ids.len() > 1, |d| d.child(crate::ui::menu_arrow("ui-caret-down", 8., noshape_ui::role::text_primary())))
    }
}

/// A tool set dragged by its sled.
#[derive(Clone)]
pub struct ToolsetDrag {
    set: usize,
}

impl Render for ToolsetDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        sled_look(div().w(noshape_ui::text_width(40.)))
    }
}

fn sled_look(d: Div) -> Div {
    d.h(noshape_ui::length::glyph_xs())
        .bg(noshape_ui::role::border_field())
        .flex()
        .items_center()
        .justify_center()
        .text_size(noshape_ui::text_step(10.))
        .font_weight(noshape_ui::bold())
        .line_height(noshape_ui::text_line(10.))
        .text_color(noshape_ui::role::text_primary())
        .child(if noshape_ui::floating() { crate::ui::written_sign("⋯", noshape_ui::role::text_primary()) } else { "•••".into_any_element() })
}

/// A toolbar tool in customize mode: a cover drags it (cursor `move`) and
/// keeps clicks off the tool; it is gone from the toolbar while dragged.
pub fn tool(el: impl IntoElement, ids: &'static [&'static str], icon: SharedString, cx: &App) -> AnyElement {
    if dragged(cx).is_some_and(|(d, bar)| bar && d == ids) {
        return div().into_any_element();
    }
    div()
        .relative()
        .child(el)
        .child(
            div()
                .id(SharedString::from(format!("tbc-{}", ids[0])))
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                .cursor(CursorStyle::Move)
                .on_drag(ToolDrag { ids, icon }, |d, _, _, cx| {
                    DRAGGED.with(|g| g.set(Some((d.ids, true))));
                    cx.new(|_| d.clone())
                }),
        )
        .into_any_element()
}

/// One tool set in customize mode (live `div.toolset.allowDrag.customizing`,
/// 34 px in the 36 px bar): `#f5f5f5`, and with `sled` the "•••" sled
/// hanging under the bar (drawn over what is below). Drop a sled on a set
/// to put that set before it; drop a tool from the Tools panel to put it back.
pub fn toolset<V: 'static>(set: usize, content: impl IntoElement, sled: bool, field: Field<V>, cx: &mut Context<V>) -> AnyElement {
    h_flex()
        .id(SharedString::from(format!("tbset-{set}")))
        .relative()
        .h(noshape_ui::item_height(34.))
        .bg(noshape_ui::role::surface_quiet())
        .map(noshape_ui::custom_group)
        .child(content)
        .when(sled, |d| {
            d.child(deferred(
                sled_look(div())
                    .id(SharedString::from(format!("tbsled-{set}")))
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(noshape_ui::spaced(34.))
                    .map(noshape_ui::custom_handle)
                    .cursor(CursorStyle::Move)
                    .on_drag(ToolsetDrag { set }, |d, _, _, cx| cx.new(|_| d.clone()))
                    // A sled dragged along the sleds drops on this set too.
                    .on_drop(cx.listener(move |this, d: &ToolsetDrag, _, cx| {
                        if let Some(c) = field(this)
                            && d.set != set
                        {
                            c.move_set(d.set, set);
                            cx.notify();
                        }
                    })),
            ))
        })
        .map(|d| {
            noshape_ui::drops_before::<ToolsetDrag, _>(d, format!("tbset-{set}"), 0., |st| {
                st.border_l_2().border_color(noshape_ui::role::accent_fill())
            })
        })
        .on_drop(cx.listener(move |this, d: &ToolsetDrag, _, cx| {
            if let Some(c) = field(this)
                && d.set != set
            {
                c.move_set(d.set, set);
                cx.notify();
            }
        }))
        .on_drop(cx.listener(move |this, d: &ToolDrag, _, cx| {
            if let Some(c) = field(this) {
                c.removed.retain(|r| !d.ids.contains(&r.as_str()));
                cx.notify();
            }
        }))
        .into_any_element()
}

/// A footer button (live `os-button`: 30 px, radius 3, 14.67 px text 10 px
/// in; primary `#1651b0`, default white with a 1 px `#aaa` ring; 25 %
/// while disabled).
fn button(id: &'static str, label: &'static str, primary: bool, enabled: bool) -> Stateful<Div> {
    div()
        .id(id)
        .h(noshape_ui::item_height(30.))
        .px(noshape_ui::spaced(10.))
        .flex()
        .items_center()
        .rounded(px(noshape_ui::t().radius.control))
        .text_size(noshape_ui::text_step(14.67))
        .when(primary, |d| d.bg(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::text_on_accent()))
        .when(!primary, |d| d.bg(noshape_ui::role::surface_panel()).border_1().border_color(noshape_ui::role::border_control()).text_color(noshape_ui::role::text_primary()))
        .when(!enabled, |d| d.opacity(noshape_ui::faded(0.25)))
        .when(enabled, |d| d.cursor_pointer())
        .map(|d| match (primary, enabled) {
            (true, _) => noshape_ui::page_primary(d, enabled, None),
            (false, true) => noshape_ui::page_second(noshape_ui::pane_button(d)),
            (false, false) => noshape_ui::pane_button(d),
        })
        .child(label)
}

/// The "Tools" panel (live dom/customize-toolbar-part-studio.txt: 600 px,
/// `#f5f5f5`, a 43 px header and a 42 px footer on white). `tools` is every
/// tool in toolbar order; `done` ends customize mode, with the edited order
/// and removed tools on Save (None on Cancel).
pub fn panel<V: 'static>(
    view: &mut V,
    tools: &[PanelTool],
    field: Field<V>,
    done: Done<V>,
    window: &Window,
    cx: &mut Context<V>,
) -> Option<AnyElement> {
    let c = field(view)?;
    let root = v_flex()
        .id("tb-custom-panel")
        .occlude()
        .w(noshape_ui::length::finder())
        .bg(noshape_ui::role::surface_quiet())
        .text_color(noshape_ui::role::text_primary())
        .shadow(noshape_ui::cast(5., 10.))
        .map(noshape_ui::page_modal)
        // Dropping a toolbar tool here takes it out of the toolbar.
        .on_drop(cx.listener(move |this, d: &ToolDrag, _, cx| {
            if let Some(c) = field(this) {
                for id in d.ids {
                    if !c.is_removed(id) {
                        c.removed.push(id.to_string());
                    }
                }
                cx.notify();
            }
        }));
    // Live 345: while a toolbar tool is dragged, the panel is only the drop zone.
    if dragged(cx).is_some_and(|(_, bar)| bar) {
        return Some(
            root.pt(noshape_ui::spaced(10.))
                .px(noshape_ui::spaced(10.))
                .pb(noshape_ui::spaced(11.))
                .child(div().h(noshape_ui::xs(21.)).text_center().text_size(noshape_ui::text_step(14.)).line_height(noshape_ui::text_line(21.)).child("Drop items here to remove them from the toolbar"))
                .child(div().h(noshape_ui::text_line(99.)).border_1().border_dashed().border_color(noshape_ui::role::danger_fill()).map(noshape_ui::drop_zone))
                .into_any_element(),
        );
    }
    let query = c.search.read(cx).value().trim().to_lowercase();
    let (changed, customized, show_all) = (c.changed(), c.customized(), c.show_all);
    let listed: Vec<(PanelTool, bool)> =
        tools.iter().filter(|t| c.show_all || c.is_removed(t.ids[0])).filter(|t| query.is_empty() || t.label.to_lowercase().contains(&query)).map(|t| (t.clone(), !c.is_removed(t.ids[0]))).collect();
    // Live 343: three 186 px columns of 34 px rows (20 px icon, 14 px name
    // 4 px after it); tools still in the toolbar are greyed.
    let mut grid = div().flex().flex_wrap().pt(noshape_ui::spaced(10.)).pl(noshape_ui::spaced(17.)).pb(noshape_ui::spaced(6.));
    for (t, in_bar) in listed.iter().cloned() {
        let ids = t.ids;
        grid = grid.child(
            h_flex()
                .id(SharedString::from(format!("tbtool-{}", t.ids[0])))
                .w(noshape_ui::text_width(186.))
                .h(noshape_ui::item_height(34.))
                .gap(noshape_ui::between(4.))
                .when(in_bar, |d| d.opacity(noshape_ui::faded(0.4)))
                .when(!in_bar, |d| {
                    d.cursor(CursorStyle::Move).on_drag(ToolDrag { ids, icon: t.icon.clone() }, |d, _, _, cx| {
                        DRAGGED.with(|g| g.set(Some((d.ids, false))));
                        cx.new(|_| d.clone())
                    })
                })
                .child(svg().path(t.icon.clone()).size(noshape_ui::length::glyph_xl()).flex_none().text_color(noshape_ui::role::text_primary()))
                .child(div().truncate().text_size(noshape_ui::text_step(14.)).child(t.label.clone())),
        );
    }
    let body: AnyElement = if listed.is_empty() {
        // Live (dom): the bold line and the hint, centred, 62 px in all.
        v_flex()
            .pt(noshape_ui::spaced(11.))
            .pb(noshape_ui::spaced(9.))
            .items_center()
            .text_size(noshape_ui::text_step(14.))
            .line_height(noshape_ui::text_line(21.))
            .child(div().font_weight(noshape_ui::bold()).child("All items are already in the toolbar"))
            .child("Drop items here to remove them from the toolbar")
            .into_any_element()
    } else {
        // Live 343: the list scrolls; the panel ends ~100 px above the window's bottom.
        let max = (f32::from(window.viewport_size().height) - 270.).max(120.);
        div().id("tb-custom-body").max_h(px(max)).overflow_y_scroll().child(grid).into_any_element()
    };
    Some(
        root.child(
            // Live (dom): "Tools" in a 31 px box at the top of the 37 px row,
            // the 198 x 30 search box 1 px lower.
            h_flex()
                .items_start()
                .h(noshape_ui::text_line(43.))
                .pt(noshape_ui::spaced(6.))
                .px(noshape_ui::spaced(3.))
                .bg(noshape_ui::role::surface_panel())
                .shadow(noshape_ui::cast(0., 1.))
                .map(noshape_ui::pane_head)
                .map(noshape_ui::popup_bar)
                .when(noshape_ui::floating(), |d| d.items_center())
                .child(div().flex_1().p(noshape_ui::inset(5.)).pl(noshape_ui::bar_text_room(5.)).text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::bold()).line_height(noshape_ui::text_line(21.)).child("Tools"))
                .child(div().w(noshape_ui::length::finder_list()).mt(noshape_ui::inset(1.)).mr(noshape_ui::inset(3.)).child(crate::os_ui::search_field(&c.search, Input::new(&c.search).small().when(noshape_ui::floating(), |i| i.rounded(noshape_ui::corner(4.))).h(noshape_ui::item_height(30.)).text_size(noshape_ui::text_step(14.)).pl(noshape_ui::spaced(5.)), cx))),
        )
        .child(body)
        .child(
            h_flex()
                .joined()
                .h(noshape_ui::text_line(42.))
                .pt(noshape_ui::spaced(6.))
                .px(noshape_ui::spaced(3.))
                .bg(noshape_ui::role::surface_panel())
                .shadow(noshape_ui::cast(0., 1.))
                .map(noshape_ui::page_foot)
                .map(noshape_ui::popup_bar)
                .child(div().ml(noshape_ui::bar_text_room(7.) - noshape_ui::text_inset()).child(crate::os_ui::checkbox("tb-show-all", "Show items already in toolbar", show_all).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(c) = field(this) {
                        c.show_all = !c.show_all;
                    }
                    cx.notify();
                }))))
                .child(div().flex_1())
                .child(button("tb-save", "Save", true, changed).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if changed && let Some(c) = field(this) {
                        let (order, removed) = (c.order.clone(), c.removed.clone());
                        done(this, Some((order, removed)), cx);
                    }
                    cx.notify();
                })))
                .child(div().w(noshape_ui::spaced(7.)))
                .child(button("tb-reset", "Reset to default", false, customized).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(c) = field(this)
                        && customized
                    {
                        let n = c.order.len();
                        c.order = (0..n).collect();
                        c.removed.clear();
                    }
                    cx.notify();
                })))
                .child(div().w(noshape_ui::spaced(5.)))
                .child(button("tb-cancel", "Cancel", false, true).mr(noshape_ui::inset(3.)).on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    done(this, None, cx);
                    cx.notify();
                }))),
        )
        .into_any_element(),
    )
}
