//! The Notifications bell (live, behaviours "dx (2026-10-28, P3) EX11" and
//! the import flow): a bell in the navbar with a blue unread count ("9+");
//! its panel "Notifications" (Only show unread, ✕) lists the newest first,
//! each a collapsed row (blue unread dot, ⌄, bold title, the time) that
//! opens to its message: "Export completed" / "<file> was exported
//! successfully.", a failure with a red ⓘ. The header's ⋯ (live request
//! 1735): Mark all as read · Expand all · Delete all. Kept for the app's
//! session.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    pub id: u64,
    pub title: String,
    pub body: String,
    /// Seconds since the epoch.
    pub time: i64,
    pub unread: bool,
    /// Open (its message shown).
    pub open: bool,
    /// A failure (red ⓘ).
    pub failed: bool,
    /// An import's steps as they run (live: "Uploading…" → "Uploaded", …); empty: `body` is the message.
    pub steps: Vec<Step>,
    /// The last row a link (live: "Created link to <u>file</u>"): its text; the action is in [`Notifications`].
    pub link: Option<String>,
}

/// One step of a running job's entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub text: String,
    pub state: StepState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Running,
    Done,
    Failed,
}

impl Step {
    pub fn running(text: impl Into<String>) -> Self {
        Step { text: text.into(), state: StepState::Running }
    }
    pub fn done(text: impl Into<String>) -> Self {
        Step { text: text.into(), state: StepState::Done }
    }
    pub fn failed(text: impl Into<String>) -> Self {
        Step { text: text.into(), state: StepState::Failed }
    }
}

/// A link row's action.
pub type LinkAction = std::rc::Rc<dyn Fn(&mut Window, &mut App)>;

/// The session's notifications, newest first.
#[derive(Default)]
pub struct Notifications {
    pub items: Vec<Notification>,
    pub only_unread: bool,
    next: u64,
    links: std::collections::HashMap<u64, LinkAction>,
}

impl Global for Notifications {}

/// Add one (and redraw the windows: the bell's count).
pub fn push(cx: &mut App, title: impl Into<String>, body: impl Into<String>, failed: bool) {
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let n = cx.default_global::<Notifications>();
    n.next += 1;
    let id = n.next;
    n.items.insert(0, Notification { id, title: title.into(), body: body.into(), time, unread: true, open: false, failed, steps: Vec::new(), link: None });
    cx.refresh_windows();
}

/// A running job's entry (an import: "Importing <file>…" with its steps), unread at once (the bell's count is the
/// click's feedback); [`update_job`] moves it on. Returns its id.
pub fn start_job(cx: &mut App, title: impl Into<String>, steps: Vec<Step>) -> u64 {
    push(cx, title, "", false);
    let n = cx.default_global::<Notifications>();
    let id = n.next;
    if let Some(i) = n.items.iter_mut().find(|i| i.id == id) {
        i.steps = steps;
    }
    id
}

/// The job's entry now: its title, steps, whether it failed, and its last row's link (text and action).
pub fn update_job(cx: &mut App, id: u64, title: impl Into<String>, steps: Vec<Step>, failed: bool, link: Option<(String, LinkAction)>) {
    let title = title.into();
    update(cx, move |n| {
        if let Some((_, action)) = &link {
            n.links.insert(id, action.clone());
        }
        if let Some(i) = n.items.iter_mut().find(|i| i.id == id) {
            i.title = title;
            i.steps = steps;
            i.failed = failed;
            i.link = link.map(|(text, _)| text);
            i.unread = true;
        }
    });
}

/// The sign before a step of a notification: how it went.
fn step_sign(sign: &'static str, color: noshape_theme::Color) -> Div {
    let ink = noshape_ui::paint(color);
    if noshape_ui::floating() && sign != "…" {
        let t = noshape_ui::t();
        // As high as a line of the step's words, so a step on two lines keeps its sign at the first.
        return div().flex().flex_none().items_center().h(px((t.font.size.body * t.font.line.normal).round())).child(crate::ui::written_sign(sign, ink));
    }
    div().w(noshape_ui::length::glyph_xs()).flex_none().text_color(ink).font_weight(noshape_ui::bold()).child(sign)
}

fn link_action(cx: &App, id: u64) -> Option<LinkAction> {
    cx.try_global::<Notifications>().and_then(|n| n.links.get(&id).cloned())
}

pub fn unread(cx: &App) -> usize {
    cx.try_global::<Notifications>().map_or(0, |n| n.items.iter().filter(|i| i.unread).count())
}

/// The bell's badge text: the unread count, "9+" past nine.
pub fn badge(count: usize) -> Option<String> {
    match count {
        0 => None,
        1..=9 => Some(count.to_string()),
        _ => Some("9+".into()),
    }
}

/// "9:22 AM Today", else "9:22 AM Oct 31" (local time).
pub fn time_label(secs: i64, now: i64) -> String {
    use chrono::{Local, TimeZone};
    let (Some(t), Some(n)) = (Local.timestamp_opt(secs, 0).single(), Local.timestamp_opt(now, 0).single()) else { return String::new() };
    let clock = t.format("%-I:%M %p").to_string();
    if t.date_naive() == n.date_naive() { format!("{clock} Today") } else { format!("{clock} {}", t.format("%b %-d")) }
}

/// The panel as the agent API reads it (ui_notifications).
pub fn snapshot(cx: &App) -> noshape_ops::window::Notices {
    let Some(n) = cx.try_global::<Notifications>() else { return Default::default() };
    let items = n.items.iter().map(|i| noshape_ops::window::Notice { title: i.title.clone(), body: i.body.clone(), time: i.time, unread: i.unread, open: i.open, failed: i.failed, steps: i.steps.iter().map(|s| s.text.clone()).collect(), link: i.link.clone() });
    noshape_ops::window::Notices { only_unread: n.only_unread, items: items.collect() }
}

/// An agent's Only show unread or ⋮ menu item (ui_notifications), as the panel's.
pub fn act(cx: &mut App, act: noshape_ops::window::NoticeAct) {
    use noshape_ops::window::NoticeAct;
    update(cx, |n| match act {
        NoticeAct::OnlyUnread(on) => n.only_unread = on,
        NoticeAct::MarkAllRead => n.items.iter_mut().for_each(|i| i.unread = false),
        NoticeAct::ExpandAll => n.items.iter_mut().for_each(|i| i.open = true),
        NoticeAct::DeleteAll => n.items.clear(),
    });
}

fn update(cx: &mut App, f: impl FnOnce(&mut Notifications)) {
    f(cx.default_global::<Notifications>());
    cx.refresh_windows();
}

/// The Notifications bell (live: in the navbar and on the documents page, a blue unread count; EX11): `open` while its
/// panel shows; a click calls `toggle`.
pub fn bell_button(open: bool, toggle: impl Fn(&mut Window, &mut App) + 'static, cx: &App) -> AnyElement {
    let count = unread(cx);
    h_flex()
        .id("notifications-bell")
        .relative()
        .h(noshape_ui::item_height(32.))
        .px(noshape_ui::spaced(6.))
        .rounded(px(noshape_ui::t().radius.control))
        .items_center()
        .cursor_pointer()
        .hover(|d| d.bg(noshape_ui::role::border_subtle()))
        .when(open, |d| d.bg(noshape_ui::role::border_subtle()))
        .map(|d| crate::ui_script::mark(d, || "button:Notifications".into()))
        .tooltip(crate::ui::tooltip("Notifications"))
        .child(crate::assets::icon("bell", 20., cx))
        .children(badge(count).map(|b| {
            div().absolute().top(noshape_ui::spaced(2.)).right_0().min_w(noshape_ui::text_line(15.)).h(noshape_ui::text_line(15.)).px(noshape_ui::spaced(3.)).rounded(noshape_ui::round()).bg(noshape_ui::role::accent_fill()).flex().items_center().justify_center().text_size(noshape_ui::text_step(10.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::on_accent(noshape_ui::role::text_on_accent())).child(b)
        }))
        .on_click(move |_, window, cx| toggle(window, cx))
        .into_any_element()
}

/// The panel under the bell: header, then the items (a click opens one and
/// marks it read).
pub fn panel(on_close: impl Fn(&mut Window, &mut App) + 'static, cx: &App) -> AnyElement {
    let look = &noshape_ui::t().progress;
    let blue = noshape_ui::role::accent_fill();
    let (items, only_unread) = cx.try_global::<Notifications>().map_or((Vec::new(), false), |n| (n.items.clone(), n.only_unread));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let shown: Vec<Notification> = items.into_iter().filter(|i| !only_unread || i.unread).collect();
    let mut list = v_flex().id("notifications-list").flex_1().min_h_0().overflow_y_scroll();
    if shown.is_empty() {
        list = list.child(noshape_ui::empty_line(div().p(noshape_ui::spaced(16.)).px(noshape_ui::card_side_room(16.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_secondary())).child(if only_unread { "No unread notifications." } else { "No notifications." }));
    }
    for n in shown {
        let id = n.id;
        list = list.child(
            v_flex()
                .id(SharedString::from(format!("notification-{id}")))
                .px(noshape_ui::card_side_room(10.))
                .py(noshape_ui::spaced(8.))
                .gap(noshape_ui::between(4.))
                .map(|d| noshape_ui::line_below(d, noshape_ui::role::surface_well()))
                .cursor_pointer()
                .hover(|d| d.bg(noshape_ui::role::row_hover()))
                .child(
                    h_flex()
                        .gap(noshape_ui::between(6.))
                        .child(div().size(noshape_ui::dot(7.)).flex_none().rounded(noshape_ui::round()).when(n.unread, |d| d.bg(blue)))
                        .child(crate::ui::fold_arrow(n.open, crate::ui::glyph(if n.open { "ui-caret-down" } else { "ui-caret-right" }, 9., noshape_ui::role::text_primary())))
                        .when(n.failed, |d| d.child(div().size(noshape_ui::length::glyph_md()).flex_none().rounded(noshape_ui::round()).bg(noshape_ui::role::progress_failed()).flex().items_center().justify_center().text_size(noshape_ui::text_step(10.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::on_accent(noshape_ui::role::text_on_accent())).child("i")))
                        .child(div().flex_1().min_w_0().truncate().text_size(noshape_ui::text_step(13.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(n.title.clone())))
                        .child(div().flex_none().text_size(noshape_ui::text_step(11.)).text_color(noshape_ui::role::text_secondary()).child(time_label(n.time, now))),
                )
                // A job's steps: done ✓ green, running "…" grey, failed ✕ red; the link row last (live).
                .when(n.open && !n.steps.is_empty(), |d| {
                    // A long step (a failure's reason) wraps.
                    let step_row = |glyph: &'static str, color: noshape_theme::Color, text: String| h_flex().items_start().pl(noshape_ui::spaced(28.)).gap(noshape_ui::between(6.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).child(step_sign(glyph, color)).child(div().flex_1().min_w_0().child(crate::ui::user_text(text)));
                    d.children(n.steps.iter().map(|s| match s.state {
                        StepState::Done => step_row("✓", look.done, s.text.clone()),
                        StepState::Running => step_row("…", look.waiting, s.text.clone()).text_color(noshape_ui::role::text_secondary()),
                        StepState::Failed => step_row("✕", look.failed, s.text.clone()),
                    }))
                    .when_some(n.link.clone(), |d, text| {
                        let action = link_action(cx, id);
                        d.child(
                            h_flex()
                                .pl(noshape_ui::spaced(28.))
                                .gap(noshape_ui::between(6.))
                                .text_size(noshape_ui::text_step(13.))
                                .child(step_sign("✓", look.done))
                                .child(
                                    div()
                                        .id(SharedString::from(format!("notification-link-{id}")))
                                        .debug_selector(move || format!("notification-link-{id}"))
                                        .text_color(blue)
                                        .underline()
                                        .cursor_pointer()
                                        .child(crate::ui::user_text(text))
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            if let Some(a) = &action {
                                                a(window, cx);
                                            }
                                        }),
                                ),
                        )
                    })
                })
                // An import's steps (" · " apart) are rows with a green ✓ (live).
                .when(n.open && n.steps.is_empty() && n.body.contains(" · "), |d| {
                    d.children(n.body.split(" · ").map(|step| {
                        h_flex().pl(noshape_ui::spaced(28.)).gap(noshape_ui::between(6.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).child(if noshape_ui::floating() { step_sign("✓", look.done) } else { div().text_color(noshape_ui::paint(look.done)).font_weight(noshape_ui::bold()).child("✓") }).child(crate::ui::user_text(step.to_string()))
                    }))
                })
                .when(n.open && n.steps.is_empty() && !n.body.contains(" · "), |d| d.child(div().pl(noshape_ui::spaced(28.)).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::text_primary()).child(crate::ui::user_text(n.body.clone()))))
                .on_click(move |_, _, cx| {
                    update(cx, |s| {
                        if let Some(i) = s.items.iter_mut().find(|i| i.id == id) {
                            i.open = !i.open;
                            i.unread = false;
                        }
                    })
                }),
        );
    }
    v_flex()
        .id("notifications-panel")
        .w(noshape_ui::length::panel())
        .h(noshape_ui::text_line(420.))
        .bg(noshape_ui::role::surface_panel())
        .border_1()
        .border_color(noshape_ui::role::border_subtle())
        .rounded(px(noshape_ui::t().radius.popup))
        .shadow(noshape_ui::dialog_shadow(5., 10., 0.2))
        .map(noshape_ui::page_popover)
        .occlude()
        .child(
            h_flex()
                .h(noshape_ui::lg(40.))
                .flex_none()
                .px(noshape_ui::card_side_room(10.))
                .joined()
                .gap(noshape_ui::between(8.))
                .map(|d| noshape_ui::line_below(d, noshape_ui::role::border_subtle()))
                .child(div().flex_1().text_size(noshape_ui::name_size(16.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).child("Notifications"))
                .child(
                    h_flex()
                        .id("notifications-unread")
                        .gap(noshape_ui::between(5.))
                        .when(noshape_ui::switches(), |d| d.flex_row_reverse())
                        .cursor_pointer()
                        .text_size(noshape_ui::text_step(12.))
                        .text_color(noshape_ui::role::text_primary())
                        .child(noshape_ui::page_switch(div().w(noshape_ui::text_width(26.)).h(noshape_ui::length::glyph_md()).rounded(noshape_ui::round()).bg(if only_unread { blue } else { noshape_ui::role::border_swatch() }).child(div().size(noshape_ui::length::glyph_xs()).mt(noshape_ui::spaced(2.)).rounded(noshape_ui::round()).bg(noshape_ui::role::text_on_accent()).when(only_unread, |d| d.ml(noshape_ui::spaced(14.))).when(!only_unread, |d| d.ml(noshape_ui::spaced(2.)))), only_unread))
                        .child("Only show unread")
                        .map(noshape_ui::check_item)
                        .on_click(|_, _, cx| update(cx, |s| s.only_unread = !s.only_unread)),
                )
                .child(
                    div()
                        .id("notifications-more")
                        .size(noshape_ui::sm(20.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .rounded(noshape_ui::sm_corner(3.))
                        .hover(|d| d.bg(noshape_ui::role::row_hover()))
                        .text_size(noshape_ui::text_step(14.))
                        .text_color(noshape_ui::role::text_secondary())
                        .child(crate::ui::written_sign("⋯", noshape_ui::role::text_secondary()))
                        .on_click(|_, window, cx| {
                            let menu = crate::os_menu::OsMenu::build(window, cx, |m, _, _| {
                                let item = |label: &'static str, f: fn(&mut Notifications)| crate::os_menu::OsMenuItem::new(label).on_click(move |_, _, cx| update(cx, f));
                                m.dropdown()
                                    .item(item("Mark all as read", |s| s.items.iter_mut().for_each(|i| i.unread = false)))
                                    .item(item("Expand all", |s| s.items.iter_mut().for_each(|i| i.open = true)))
                                    .item(item("Delete all", |s| s.items.clear()))
                            });
                            crate::os_menu::open_anchored(window.mouse_position(), Anchor::TopRight, menu, window, cx);
                        }),
                )
                .child(div().id("notifications-close").size(noshape_ui::length::glyph_xl()).flex().items_center().justify_center().cursor_pointer().map(noshape_ui::quiet_icon).child(crate::ui::glyph("close", 12., noshape_ui::role::text_secondary())).on_click(move |_, window, cx| on_close(window, cx))),
        )
        .child(list)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    #[test]
    fn badge_counts_up_to_nine_plus() {
        assert_eq!((super::badge(0), super::badge(3), super::badge(12)), (None, Some("3".into()), Some("9+".into())));
    }
}
