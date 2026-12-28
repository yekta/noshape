//! Assembly tool search (Alt+C, "Search tools…" at the end of the
//! toolbar): Onshape's 600 px popover with the matching assembly tools on
//! the left and the selected tool's icon, name and description on the
//! right (same look as the Part Studio's).

use super::*;
use gpui_kit::component::input::InputEvent;
use noshape_ops::tool_search::ASSEMBLY_TOOLS;

type Run = fn(&mut AssemblyView, &mut Window, &mut Context<AssemblyView>);

/// What each toolbar tool does, in the order of
/// `noshape_ops::tool_search::ASSEMBLY_TOOLS` (their icons, names and
/// shortcuts, shared with the agent API's ui_search_tools).
const RUNS: &[Run] = &[
    |t, _, cx| t.open_reference_manager(None, cx),
    |t, w, cx| t.toggle_insert(w, cx),
    |t, w, cx| t.open_mc(None, w, cx),
    |t, w, cx| t.start_mate(MateType::Fastened, w, cx),
    |t, w, cx| t.start_mate(MateType::Revolute, w, cx),
    |t, w, cx| t.start_mate(MateType::Slider, w, cx),
    |t, w, cx| t.start_mate(MateType::Planar, w, cx),
    |t, w, cx| t.start_mate(MateType::Cylindrical, w, cx),
    |t, w, cx| t.start_mate(MateType::PinSlot, w, cx),
    |t, w, cx| t.start_mate(MateType::Ball, w, cx),
    |t, w, cx| t.start_mate(MateType::Parallel, w, cx),
    |t, _, cx| t.create_group(cx),
    |t, w, cx| t.toggle_snap(w, cx),
    |t, _, cx| t.toggle_show_mates_mode(cx),
    |t, w, cx| t.open_pattern(PatternDialogKind::Replicate, w, cx),
    |t, _, cx| t.replace_selected(cx),
    |t, w, cx| t.open_pattern(PatternDialogKind::Linear, w, cx),
    |t, w, cx| t.open_pattern(PatternDialogKind::Circular, w, cx),
    |t, w, cx| t.open_pattern(PatternDialogKind::Mirror, w, cx),
    |t, w, cx| t.open_relation(RelationType::Gear, None, w, cx),
    |t, w, cx| t.open_relation(RelationType::RackAndPinion, None, w, cx),
    |t, w, cx| t.open_relation(RelationType::Screw, None, w, cx),
    |t, w, cx| t.open_relation(RelationType::Linear, None, w, cx),
    |t, w, cx| t.toggle_display_states(w, cx),
    |t, _, cx| t.open_ps_in_context(false, cx),
    |t, w, cx| t.start_mate(MateType::Tangent, w, cx),
    |t, w, cx| t.start_mate(MateType::Width, w, cx),
];

/// (icon, name, shortcut); the description is live's, by name
/// (`tool_text::ASSEMBLY`).
struct AsmTool(&'static str, &'static str, Option<&'static str>);

fn tool(i: usize) -> AsmTool {
    let (icon, name, key) = ASSEMBLY_TOOLS[i];
    AsmTool(icon, name, key)
}

/// Onshape's tool search ranking (live dom/assembly-tool-search.txt): names
/// starting with the text, then names containing it, then names holding
/// its letters in order; shorter names first within each tier, then the
/// toolbar order; at most 10 results.
/// A toolbar tool's description (its tooltip's second line), by icon.
pub(super) fn tool_description(icon: &str) -> &'static str {
    let title = ASSEMBLY_TOOLS.iter().find(|t| t.0 == icon).map_or("", |t| t.1);
    crate::tool_text::assembly_description(title).unwrap_or_default()
}

fn matching(query: &str) -> Vec<usize> {
    noshape_ops::tool_search::assembly_rank(&ASSEMBLY_TOOLS.iter().map(|t| t.1).collect::<Vec<_>>(), query)
}

impl AssemblyView {
    pub(super) fn open_tool_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ui.tool_search.is_some() {
            return;
        }
        let st = cx.new(|cx| InputState::new(window, cx));
        let sub = cx.subscribe_in(&st, window, |this: &mut Self, st, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => {
                this.ui.tool_query = st.read(cx).value().to_string();
                this.ui.tool_sel = 0;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let m = matching(&this.ui.tool_query);
                if let Some(&i) = m.get(this.ui.tool_sel).or(m.first()) {
                    this.run_tool(i, window, cx);
                }
            }
            _ => {}
        });
        // Focus once the field exists (focusing before its first paint is lost).
        let st2 = st.clone();
        window.defer(cx, move |window, cx| st2.update(cx, |s, cx| s.focus(window, cx)));
        self.ui.tool_query.clear();
        self.ui.tool_sel = 0;
        self.ui.tool_search = Some((st, sub));
        cx.notify();
    }

    pub(super) fn close_tool_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ui.tool_search = None;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// The icon of the tool the search has selected, for the yellow toolbar
    /// highlight ("Highlight tool in toolbar").
    pub(super) fn search_found_icon(&self) -> Option<&'static str> {
        if self.ui.tool_search.is_none() || self.ui.tool_no_highlight {
            return None;
        }
        let m = matching(&self.ui.tool_query);
        m.get(self.ui.tool_sel).or(m.first()).map(|&i| ASSEMBLY_TOOLS[i].0)
    }

    fn run_tool(&mut self, i: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.close_tool_search(window, cx);
        RUNS[i](self, window, cx);
    }

    pub(super) fn render_tool_search(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (st, _) = self.ui.tool_search.as_ref()?;
        let st = st.clone();
        let pal = p();
        let items = matching(&self.ui.tool_query);
        let sel = self.ui.tool_sel.min(items.len().saturating_sub(1));
        let chip = |t: &str| div().px(noshape_ui::spaced(3.)).h(noshape_ui::text_line(18.)).flex().items_center().border_1().border_color(noshape_ui::role::border_control()).rounded(px(noshape_ui::t().radius.small)).bg(noshape_ui::role::surface_quiet()).map(noshape_ui::key_chip).text_size(noshape_ui::text_step(11.)).text_color(pal.text).child(t.to_string());
        let rows: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(row, &i)| {
                let t = tool(i);
                h_flex()
                    .id(SharedString::from(format!("atool-{row}")))
                    .h(noshape_ui::pane_row(34.))
                    .flex_none()
                    .px(noshape_ui::spaced(4.))
                    .gap(noshape_ui::spaced(6.))
                    .rounded(px(noshape_ui::t().radius.small))
                    .cursor_pointer()
                    .map(|d| noshape_ui::pane_line(d, row == sel, true, [pal.accent_soft, pal.row_hover]))
                    .map(noshape_ui::finder_row)
                    .on_hover(cx.listener(move |this, h: &bool, _, cx| {
                        if *h && this.ui.tool_sel != row {
                            this.ui.tool_sel = row;
                            cx.notify();
                        }
                    }))
                    .child(crate::assets::icon(&icon_path(t.0), 20., cx))
                    .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::pane_text(14.)).text_color(pal.text).child(t.1))
                    .children(t.2.map(|s| h_flex().map(noshape_ui::finder_keys).children(s.split('+').map(chip))))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| this.run_tool(i, window, cx)))
                    .into_any_element()
            })
            .collect();
        let detail = items.get(sel).map(|&i| {
            let t = tool(i);
            v_flex()
                .flex_1()
                .min_w_0()
                .pl(noshape_ui::spaced(12.))
                .pt(noshape_ui::spaced(4.))
                .gap(noshape_ui::spaced(10.))
                .map(noshape_ui::finder_detail)
                .child(h_flex().gap(noshape_ui::spaced(6.)).child(crate::assets::icon(&icon_path(t.0), 28., cx)).child(div().text_size(noshape_ui::name_size(18.)).font_weight(noshape_ui::semibold()).text_color(pal.text).child(t.1)))
                .child(div().text_size(noshape_ui::pane_text(14.)).when(!noshape_ui::floating(), |d| d.line_height(noshape_ui::text_line(21.))).text_color(pal.text).child(crate::ui::tool_description(crate::tool_text::assembly_description(t.1).unwrap_or_default())))
        });
        let n = items.len();
        // "Did you mean:" + a pill per tool the search stands for (as in the
        // Part Studio, bundle CommandSuggestions); a pill searches for it.
        let suggested = crate::tool_synonyms::suggestions(crate::tool_synonyms::ASSEMBLY, &self.ui.tool_query, n > 0);
        let st3 = st.clone();
        let suggestions = (!suggested.is_empty() && !self.ui.tool_query.trim().is_empty()).then(|| {
            h_flex()
                .px(noshape_ui::spaced(14.))
                .pt(noshape_ui::spaced(10.))
                // Live menus/tool-search-export.png: 24 px down to the results.
                .pb(noshape_ui::spaced(24.))
                .gap(noshape_ui::spaced(10.))
                .map(noshape_ui::finder_guesses)
                .child(div().text_size(noshape_ui::pane_text(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Did you mean:"))
                .children(suggested.into_iter().enumerate().map(|(i, name)| {
                    let st = st3.clone();
                    div()
                        .id(SharedString::from(format!("asm-suggest-{i}")))
                        .px(noshape_ui::spaced(10.))
                        .h(noshape_ui::item_height(30.))
                        .flex()
                        .items_center()
                        .rounded(noshape_ui::round())
                        .border_1()
                        .border_color(noshape_ui::role::border_strong())
                        .bg(noshape_ui::role::surface_panel())
                        .cursor_pointer()
                        .hover(|d| d.bg(noshape_ui::button_pointed(noshape_ui::role::surface_band())))
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(pal.text)
                        .map(noshape_ui::pane_button)
                        .child(name)
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _: &MouseDownEvent, window, cx| {
                            st.update(cx, |s, cx| s.set_value(name, window, cx));
                            this.ui.tool_query = name.to_string();
                            this.ui.tool_sel = 0;
                            cx.notify();
                        }))
                }))
        });
        Some(
            div()
                .id("asm-tool-search")
                .absolute()
                .top(noshape_ui::spaced(10.))
                .right(px(noshape_ui::pane_margin()))
                .w(noshape_ui::length::finder())
                .occlude()
                .bg(noshape_ui::role::surface_quiet())
                .map(noshape_ui::finder)
                .on_mouse_down_out(cx.listener(|this, _: &MouseDownEvent, window, cx| this.close_tool_search(window, cx)))
                .capture_key_down(cx.listener(move |this, ev: &KeyDownEvent, window, cx| {
                    match ev.keystroke.key.as_str() {
                        "escape" => this.close_tool_search(window, cx),
                        "down" if n > 0 => this.ui.tool_sel = (this.ui.tool_sel + 1).min(n - 1),
                        "up" => this.ui.tool_sel = this.ui.tool_sel.saturating_sub(1),
                        _ => return,
                    }
                    cx.stop_propagation();
                    cx.notify();
                }))
                .child(
                    div().bg(noshape_ui::role::surface_panel()).p(noshape_ui::spaced(6.)).map(noshape_ui::finder_field).child(
                        div()
                            .relative()
                            .rounded(noshape_ui::corner(2.))
                            .border_1()
                            .border_color(pal.focus)
                            .map(noshape_ui::input_box)
                            .child(crate::ui::input_with_placeholder(&st, "Search tools", cx).appearance(false).cleanable(true).text_size(noshape_ui::pane_text(14.)).pl(noshape_ui::spaced(5.))),
                    ),
                )
                .when(self.ui.tool_query.trim().is_empty(), |d| d.child(div().h(noshape_ui::lg(42.)).flex().items_center().justify_center().text_size(noshape_ui::pane_text(14.)).font_weight(noshape_ui::bold()).text_color(pal.text).child("Start typing to search tools")))
                .children(suggestions)
                .when(!self.ui.tool_query.trim().is_empty() && n == 0, |d| {
                    d.child(noshape_ui::empty_line(div().h(noshape_ui::lg(42.)).flex().items_center().justify_center().text_size(noshape_ui::pane_text(14.)).text_color(pal.text)).child("No items match your search"))
                })
                .when(!self.ui.tool_query.trim().is_empty() && n > 0, |d| {
                    d.child(
                        h_flex()
                            .items_start()
                            .px(noshape_ui::spaced(10.))
                            .py(noshape_ui::spaced(14.))
                            .map(noshape_ui::finder_body)
                            .child(v_flex().w(noshape_ui::length::finder_list()).flex_none().when(!noshape_ui::floating(), |d| d.gap(noshape_ui::spaced(2.))).children(rows))
                            .children((!noshape_ui::floating()).then(|| div().w(noshape_ui::hairline()).ml(noshape_ui::spaced(12.)).h(noshape_ui::text_line(142.)).bg(noshape_ui::role::border_field())))
                            .children(detail),
                    )
                })
                .child(
                    h_flex()
                        .h(noshape_ui::md(34.))
                        .px(noshape_ui::spaced(5.))
                        .gap(noshape_ui::spaced(2.))
                        .bg(noshape_ui::role::surface_well())
                        .map(noshape_ui::finder_foot)
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(pal.text_muted)
                        .child("Return to this dialog at any time by pressing")
                        .child(div().w(noshape_ui::spaced(3.)))
                        .child(chip("alt/⌥"))
                        .child(chip("c"))
                        .child(div().flex_1())
                        .child(crate::ui::os_checkbox("atool-highlight", "Highlight tool in toolbar", !self.ui.tool_no_highlight).text_size(noshape_ui::text_step(12.)).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.ui.tool_no_highlight = !this.ui.tool_no_highlight;
                            cx.notify();
                        })))
                        // Live tool-search-01: the help mark after the checkbox, as the Part Studio's.
                        .child(crate::ui::help_mark(noshape_ui::role::icon_help_faint()).ml(noshape_ui::spaced(6.))),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    /// Every assembly tool shows live's description.
    #[test]
    fn every_tool_has_its_live_description() {
        assert_eq!(super::RUNS.len(), super::ASSEMBLY_TOOLS.len(), "a run per tool");
        for t in super::ASSEMBLY_TOOLS {
            assert!(crate::tool_text::assembly_description(t.1).is_some(), "{}", t.1);
        }
        assert!(!super::tool_description("tangent-mate").is_empty() && !super::tool_description("width-mate").is_empty());
    }

    use super::matching;

    #[test]
    fn tool_search_ranks_like_onshape() {
        let names = |q: &str| matching(q).into_iter().map(|i| super::ASSEMBLY_TOOLS[i].1).collect::<Vec<_>>();
        assert!(names("").is_empty());
        // Live order (dom/assembly-tool-search.txt).
        assert_eq!(names("mate"), vec!["Mate connector", "Ball mate", "Slider mate", "Planar mate", "Fastened mate", "Revolute mate", "Pin slot mate", "Parallel mate", "Show mates mode", "Cylindrical mate"]);
        assert_eq!(names("pattern"), vec!["Assembly linear pattern", "Assembly circular pattern", "Update all references to latest versions"]);
        assert_eq!(names("gear"), vec!["Gear relation"]);
        assert_eq!(names("insert"), vec!["Insert"]);
        assert_eq!(names("group"), vec!["Group"]);
        assert_eq!(names("context"), vec!["Create Part Studio in context"]);
        assert_eq!(names("display"), vec!["Display states"]);
        // ASM-TOOLSEARCH (live dom/ui-e-search-live-assembly.json).
        assert_eq!(names("Tangent mate"), vec!["Tangent mate"]);
        assert_eq!(names("tangent"), vec!["Tangent mate"]);
        assert_eq!(names("Width mate"), vec!["Width mate"]);
    }
}

