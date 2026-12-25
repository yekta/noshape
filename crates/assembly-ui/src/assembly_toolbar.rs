//! The assembly toolbar as tool sets, and its right-click menu (live
//! assembly/331z): Customize toolbar… (`toolbar_customize`, shared with the
//! Part Studio) / Hide "Search tools". Saved in the config directory
//! (`assembly_toolbar.json`).

use super::*;
use gpui_kit::component::menu::DropdownMenu as _;

// The tool sets, the user's toolbar and its file (shared with the agent
// API's ui_toolbar).
pub use noshape_ops::prefs::{ASM_SHORTCUT_EXTRAS as SHORTCUT_EXTRAS, ASM_TOOLSETS as TOOLSETS, AsmToolbarPrefs, asm_tool_info as tool_info};

/// Every tool the S toolbar can hold (Preferences › Shortcut toolbars ›
/// Assembly, live's 30): (id, name, icon), in list order; the toolbar shows
/// the ticked ones in this order.
pub fn shortcut_catalog() -> Vec<(&'static str, &'static str, &'static str)> {
    TOOLSETS
        .iter()
        .flat_map(|s| s.iter())
        .map(|id| {
            let (name, icon) = tool_info(id);
            (*id, name, icon)
        })
        .chain(SHORTCUT_EXTRAS)
        .collect()
}


/// Live's toolbar fit (client `Toolbar` component; see the Part Studio's
/// `toolbar_collapse_from`): the longest run of tool sets from the left that
/// fits stays expanded. Onshape's widths: a tool 34 px, "Insert" 78, 4 px
/// per set; a collapsed set 56 (38 for one tool); Undo / Redo 70, "Search
/// tools…" 173, 7 at the end; room = the window minus 40. Live (bundle
/// model): everything fits from 1284 px; at 1280 Display states collapses.
/// Second, the index from which sets are left out.
pub(super) fn collapse_from(sets: &[(usize, Vec<&'static str>)], search_hidden: bool, viewport_w: f32) -> (usize, usize) {
    let gap = noshape_ui::toolbar_set_gap();
    let widths: Vec<(f32, f32)> = sets
        .iter()
        .map(|(_, ids)| {
            let tool = |id: &str| if id == "tb-insert" { 78. } else { 34. };
            // ("Insert" keeps its name on a collapsed set; the new look counts it.)
            let face = if noshape_ui::floating() { ids.first().map_or(0., |id| tool(id)) } else { 34. };
            (gap + ids.iter().map(|id| tool(id)).sum::<f32>(), gap + face + if ids.len() > 1 { 18. } else { 0. })
        })
        .collect();
    let fixed = 70. + if search_hidden { 0. } else { crate::ui::search_tools_w() } + 7.;
    let room = noshape_ui::toolbar_room(viewport_w);
    let collapse_from = (0..=widths.len())
        .rev()
        .find(|&k| fixed + widths[..k].iter().map(|w| w.0).sum::<f32>() + widths[k..].iter().map(|w| w.1).sum::<f32>() <= room)
        .unwrap_or(0);
    (collapse_from, noshape_ui::toolbar_sets(fixed, widths.iter().map(|w| w.1), room))
}

impl AssemblyView {
    /// Right-click the toolbar (live 331z): Customize toolbar… · Hide / Show "Search tools".
    pub(super) fn toolbar_menu(&self, view: Entity<Self>) -> impl Fn(crate::os_menu::OsMenu, &mut Window, &mut Context<crate::os_menu::OsMenu>) -> crate::os_menu::OsMenu + 'static {
        let hidden = self.ui.tb_prefs.hide_search;
        move |m, _, _| {
            let (v1, v2) = (view.clone(), view.clone());
            m.list_no_icons()
                .item(crate::os_menu::OsMenuItem::new("Customize toolbar…").on_click(move |_, window, cx| v1.update(cx, |this, cx| this.start_toolbar_customize(window, cx))))
                .item(crate::os_menu::OsMenuItem::new(if hidden { "Show \"Search tools\"" } else { "Hide \"Search tools\"" }).on_click(move |_, _, cx| {
                    v2.update(cx, |this, cx| {
                        this.ui.tb_prefs.hide_search = !this.ui.tb_prefs.hide_search;
                        this.ui.tb_prefs.save();
                        cx.notify();
                    })
                }))
        }
    }

    /// Runs a toolbar tool by id (the S shortcut toolbar).
    pub(super) fn run_toolbar_tool(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        match id {
            "tb-update-refs" => {
                if self.has_newer_references(cx) {
                    self.open_reference_manager(None, cx);
                }
            }
            "tb-insert" => self.toggle_insert(window, cx),
            "tb-mc" => self.open_mc(None, window, cx),
            "tb-fastened" => self.start_mate(MateType::Fastened, window, cx),
            "tb-revolute" => self.start_mate(MateType::Revolute, window, cx),
            "tb-slider" => self.start_mate(MateType::Slider, window, cx),
            "tb-planar" => self.start_mate(MateType::Planar, window, cx),
            "tb-cyl" => self.start_mate(MateType::Cylindrical, window, cx),
            "tb-pinslot" => self.start_mate(MateType::PinSlot, window, cx),
            "tb-ball" => self.start_mate(MateType::Ball, window, cx),
            "tb-parallel" => self.start_mate(MateType::Parallel, window, cx),
            "tb-tangent" => self.start_mate(MateType::Tangent, window, cx),
            "tb-width" => self.start_mate(MateType::Width, window, cx),
            "tb-group" => self.create_group(cx),
            "tb-snap" => self.toggle_snap(window, cx),
            "tb-show-mates" => self.toggle_show_mates_mode(cx),
            "tb-replicate" => self.open_pattern(PatternDialogKind::Replicate, window, cx),
            "tb-replace" => self.replace_selected(cx),
            "tb-linpat" => self.open_pattern(PatternDialogKind::Linear, window, cx),
            "tb-circpat" => self.open_pattern(PatternDialogKind::Circular, window, cx),
            "tb-mirror" => self.open_pattern(PatternDialogKind::Mirror, window, cx),
            "tb-gear" => self.open_relation(RelationType::Gear, None, window, cx),
            "tb-rack" => self.open_relation(RelationType::RackAndPinion, None, window, cx),
            "tb-screw" => self.open_relation(RelationType::Screw, None, window, cx),
            "tb-linear" => self.open_relation(RelationType::Linear, None, window, cx),
            "tb-display-states" => self.toggle_display_states(window, cx),
            "tb-ps-in-context" => self.open_ps_in_context(false, cx),
            "tb-section" => self.toggle_section(window, cx),
            "tb-mass" => self.toggle_mass(window, cx),
            "tb-measure" => self.toggle_measure(cx),
            _ => {}
        }
    }

    pub(super) fn start_toolbar_customize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (order, removed) = (self.ui.tb_prefs.order.clone(), self.ui.tb_prefs.removed.clone());
        self.ui.tb_custom = Some(crate::toolbar_customize::Customize::new(TOOLSETS.len(), &order, &removed, window, cx));
        cx.notify();
    }

    /// The prefs the toolbar shows (the draft while customizing).
    pub(super) fn toolbar_prefs(&self) -> AsmToolbarPrefs {
        match &self.ui.tb_custom {
            Some(c) => AsmToolbarPrefs { order: c.order.clone(), removed: c.removed.clone(), hide_search: self.ui.tb_prefs.hide_search, shortcut_tools: self.ui.tb_prefs.shortcut_tools.clone() },
            None => self.ui.tb_prefs.clone(),
        }
    }

    /// One tool set; in customize mode its tools drag and it gets its sled
    /// (`toolbar_customize`).
    pub(super) fn render_toolset(&self, set: usize, tools: Vec<AnyElement>, ids: Vec<&'static str>, collapsed: bool, cx: &mut Context<Self>) -> AnyElement {
        // A collapsed set (narrow window): its first tool with a ▾ listing
        // every tool of the set (as the Part Studio's); a single tool stays
        // (Insert loses its label in Onshape; ours keeps it).
        if collapsed && tools.len() > 1 && self.ui.tb_custom.is_none() {
            let view = cx.entity();
            let update_enabled = self.has_newer_references(cx);
            let face = tools.into_iter().next();
            let caret = crate::ui::tool_caret(SharedString::from(format!("asm-tbm-{set}")), cx).dropdown_menu(move |mut menu, window, _| {
                menu = crate::ui::fit_split_menu(menu.min_w(px(180.)), window);
                for id in &ids {
                    let (name, icon) = tool_info(id);
                    let (v, id) = (view.clone(), *id);
                    menu = menu.item(crate::ui::menu_tool_item(name, icon, None).disabled(id == "tb-update-refs" && !update_enabled).on_click(move |_, window, cx| v.update(cx, |this, cx| this.run_toolbar_tool(id, window, cx))));
                }
                menu
            });
            return crate::ui::tool_group(SharedString::from(format!("asm-tbg-{set}")), div().children(face), caret).into_any_element();
        }
        // Live 1.222: 32 px buttons 2 px apart (34 px pitch, as the Part
        // Studio's toolbar).
        if self.ui.tb_custom.is_none() {
            return h_flex().gap(px(2.)).children(tools).into_any_element();
        }
        let mut row = h_flex().gap(px(2.));
        for (el, id) in tools.into_iter().zip(ids) {
            let Some(one) = TOOLSETS[set].iter().find(|t| **t == id) else { continue };
            row = row.child(crate::toolbar_customize::tool(el, std::slice::from_ref(one), crate::assets::icon_path(tool_info(id).1), cx));
        }
        crate::toolbar_customize::toolset(set, row, true, |v: &mut Self| v.ui.tb_custom.as_mut(), cx)
    }

    /// Customize toolbar's "Tools" panel, 10 px under the toolbar (the
    /// sleds hang there) at the left (live 340).
    pub(super) fn render_tb_custom_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        static TOOLS: std::sync::OnceLock<Vec<crate::toolbar_customize::PanelTool>> = std::sync::OnceLock::new();
        let tools = TOOLS.get_or_init(|| {
            TOOLSETS
                .iter()
                .flat_map(|s| s.iter())
                .map(|id| {
                    let (label, icon) = tool_info(id);
                    crate::toolbar_customize::PanelTool { ids: std::slice::from_ref(id), label: label.into(), icon: crate::assets::icon_path(icon) }
                })
                .collect()
        });
        let panel = crate::toolbar_customize::panel(
            self,
            tools,
            |v: &mut Self| v.ui.tb_custom.as_mut(),
            |v: &mut Self, saved, cx| {
                if let Some((order, removed)) = saved {
                    v.ui.tb_prefs.order = order;
                    v.ui.tb_prefs.removed = removed;
                    v.ui.tb_prefs.save();
                }
                v.ui.tb_custom = None;
                cx.notify();
            },
            window,
            cx,
        )?;
        Some(div().absolute().top(px(10.)).left_0().child(panel).into_any_element())
    }
}
