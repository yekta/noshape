//! Preferences › Theming: the look (Classic, New or a theme of the user's own, docs/THEMES.md), light or dark, and
//! how a choice reaches every open window at once.

use crate::preferences_window::{ListPrefs, PreferencesView};
use crate::export_store::reason;
use crate::prefs_general::{help, section, toast, toast_error, tr};
use crate::theme::{Look, Shade};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_scene::look_choice::{asked_by_env, own_looks, shade, themes_folder};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

// ----------------------------------------------------------------- the choice

impl ListPrefs {
    pub fn theming(&self) -> (Look, Shade) {
        let (look, shade) = self.theming_picked();
        (look.unwrap_or_default(), shade)
    }

    /// As [`ListPrefs::theming`]; no look when none was ever picked.
    pub fn theming_picked(&self) -> (Option<Look>, Shade) {
        (self.look.clone(), shade(self.mode, self.dark_mode))
    }

    fn set_theming(&mut self, look: Option<Look>, shade: Shade) {
        self.look_picked = look.is_some();
        self.look = look;
        self.mode = Some(shade);
        self.dark_mode = shade == Shade::Dark;
    }
}

/// Saves the look, if one was picked, and shows it in every window (Preferences › Theming's Save theme; live: no reload).
pub fn save(look: Option<Look>, shade: Shade, cx: &mut App) -> Result<(), String> {
    let mut prefs = ListPrefs::load();
    prefs.set_theming(look, shade);
    prefs.save();
    show_saved(cx)
}

/// Shows the saved look in every window. Err: what is wrong with the user's own theme, for which the new look stands in.
pub fn show_saved(cx: &mut App) -> Result<(), String> {
    let shown = start(cx);
    repaint(cx);
    shown
}

/// The saved look, before there is a window to redraw.
pub fn start(cx: &mut App) -> Result<(), String> {
    let (look, shade) = ListPrefs::load().theming();
    if matches!(look, Look::Own(_)) {
        crate::theme::know_fonts(cx);
    }
    let shown = crate::theme::show_saved(&look, shade.is_dark(system_dark(cx)));
    follow_file(look, cx);
    shown
}

/// Shows what an agent has saved, unless it shows already.
pub fn reload(cx: &mut App) {
    let (look, shade) = ListPrefs::load().theming();
    let same_mode = matches!(look, Look::Own(_)) || noshape_scene::palette::is_dark() == shade.is_dark(system_dark(cx));
    if asked_by_env().is_some() || (crate::theme::shown() == look && same_mode) {
        return;
    }
    if let Err(fault) = show_saved(cx) {
        say_fault(&String::from(look), &fault, cx);
    }
}

/// Dark mode on or off in every window without saving it (the account menu's View in dark mode beta: live says "You
/// may persist this setting", in Preferences).
pub fn show_dark(dark: bool, cx: &mut App) {
    crate::theme::set_dark(dark);
    repaint(cx);
}

fn repaint(cx: &mut App) {
    // The viewports rebuild their scenes in the new colors.
    crate::graphics_prefs::set(crate::graphics_prefs::get(cx), false, cx);
    crate::preferences_hooks::apply_kit_theme(cx);
    cx.refresh_windows();
}

fn system_dark(cx: &App) -> bool {
    matches!(cx.window_appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

/// "Same as system" follows the computer while `window` is open. Every window of the app that can be the only one
/// asks for it.
pub fn follow_system(window: &mut Window, _: &mut App) -> Subscription {
    window.observe_window_appearance(|_, cx| {
        // Several windows hear of the same change, and one of them may be drawing.
        cx.defer(|cx| {
            if ListPrefs::load().theming().1 == Shade::System {
                reload(cx);
            }
        });
    })
}

// ----------------------------------------------------------------- the user's own theme

/// How soon a saved theme file shows.
const LOOK_AGAIN: Duration = Duration::from_millis(250);

/// The watch over the file of the theme that shows.
struct Following {
    _task: Option<Task<()>>,
}
impl Global for Following {}

/// The files a theme may be made of, with their times and sizes.
fn stamps() -> Vec<(PathBuf, Option<SystemTime>, u64)> {
    let files = std::fs::read_dir(themes_folder()).into_iter().flatten().flatten();
    let mut all: Vec<_> = files.filter_map(|f| f.metadata().ok().map(|m| (f.path(), m.modified().ok(), m.len()))).collect();
    all.sort();
    all
}

/// While a theme of the user's own is the saved look, a change to its file shows at once. A mistake in it is said, and
/// the last look without one stays.
fn follow_file(look: Look, cx: &mut App) {
    let file = match look {
        Look::Own(file) if asked_by_env().is_none() => file,
        _ => return cx.set_global(Following { _task: None }),
    };
    let task = cx.spawn(async move |cx| {
        let (mut seen, mut last) = (None, None);
        loop {
            let now = Some(cx.background_spawn(async { stamps() }).await);
            if now != seen {
                let read = file.clone();
                match cx.background_spawn(async move { crate::theme::read_own(&read) }).await {
                    Ok(theme) => {
                        seen = now.clone();
                        cx.update(|cx| show_changed(theme, cx));
                    }
                    // A file still being written is no mistake yet.
                    Err(fault) if now == last => {
                        seen = now.clone();
                        cx.update(|cx| say_fault(&file, &fault, cx));
                    }
                    Err(_) => {}
                }
            }
            last = now;
            cx.background_executor().timer(LOOK_AGAIN).await;
        }
    });
    cx.set_global(Following { _task: Some(task) });
}

fn show_changed(theme: noshape_theme::Theme, cx: &mut App) {
    let before = noshape_theme::current();
    if *before == theme {
        return;
    }
    crate::theme::show_own(theme);
    if !noshape_theme::is_shipped(before) {
        crate::assets::forget_icons(before, cx);
    }
    repaint(cx);
}

pub fn say_fault(file: &str, fault: &str, cx: &mut App) {
    crate::notifications::push(cx, format!("{} {file}", tr("There is a mistake in the theme")), fault, true);
}

// ----------------------------------------------------------------- the page

/// A theme of the user's own as the page lists it.
struct Listed {
    file: String,
    name: String,
    /// Whether it is dark, or its first mistake.
    dark: Result<bool, String>,
}

pub struct ThemingPrefsView {
    /// The look only once one is picked: a click on the one that shows by itself is a pick too.
    saved: (Option<Look>, Shade),
    edited: (Option<Look>, Shade),
    own: Vec<Listed>,
    _reading: Task<()>,
}

impl ThemingPrefsView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let saved = ListPrefs::load().theming_picked();
        // The list follows the folder, and the choice what an agent or another window saves.
        let _reading = cx.spawn(async move |this, cx| {
            let mut seen = None;
            loop {
                let before = seen.clone();
                let (now, own, saved) = cx
                    .background_spawn(async move {
                        let now = Some(stamps());
                        let own = (now != before).then(|| own_looks().into_iter().map(listed).collect::<Vec<_>>());
                        (now, own, ListPrefs::load().theming_picked())
                    })
                    .await;
                seen = now;
                let shown = this.update(cx, |this, cx| {
                    if this.saved != saved {
                        (this.saved, this.edited) = (saved.clone(), saved);
                        cx.notify();
                    }
                    if let Some(own) = own {
                        this.own = own;
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    return;
                }
                cx.background_executor().timer(LOOK_AGAIN * 2).await;
            }
        });
        Self { edited: saved.clone(), saved, own: Vec::new(), _reading }
    }

    /// A choice's line and what it means under it.
    fn option(&self, choice: Choice, on_click: impl Fn(&mut Self) + 'static, cx: &mut Context<Self>) -> Div {
        let Choice { id, section, label, note, on, enabled, extra } = choice;
        crate::ui_script::set_section(section);
        v_flex()
            .form_row()
            .when(!enabled, |d| d.opacity(noshape_ui::greyed(0.65)))
            .child(
                h_flex()
                    .id(id)
                    .row_control()
                    .debug_selector(|| format!("radio:{label}"))
                    .map(|d| {
                        let name = crate::ui_script::note_control(&label, "radio", serde_json::json!(on));
                        crate::ui_script::mark(d, || format!("checkbox:{name}"))
                    })
                    .h(noshape_ui::text_line(21.))
                    .gap(noshape_ui::room(8.))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_primary())
                    .map(if enabled { noshape_ui::page_check } else { noshape_ui::page_check_off })
                    .child(noshape_ui::page_radio(on, || radio(on)))
                    .child(label)
                    .children(extra)
                    .when(enabled, |d| {
                        d.cursor_pointer().on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            on_click(this);
                            cx.notify();
                        }))
                    }),
            )
            .child(
                div()
                    .pl(noshape_ui::under_check(22., 14., 8.))
                    .pt(noshape_ui::room(2.))
                    .text_size(noshape_ui::text_step(12.))
                    .text_color(crate::prefs_general::note_grey())
                    .map(noshape_ui::page_note)
                    .map(|d| match note {
                        Ok(note) => d.child(note),
                        Err(fault) => d.text_color(noshape_ui::paint(noshape_theme::current().danger.text)).child(fault),
                    }),
            )
    }
}

struct Choice {
    id: ElementId,
    section: &'static str,
    label: SharedString,
    /// Err: why it can't be chosen.
    note: Result<SharedString, SharedString>,
    on: bool,
    enabled: bool,
    extra: Option<AnyElement>,
}

fn listed(own: noshape_theme::Own) -> Listed {
    let dark = own.theme.map(|t| t.mode == noshape_theme::Mode::Dark).map_err(|e| e.problems.first().map(ToString::to_string).unwrap_or_default());
    Listed { file: own.id, name: own.name, dark }
}

/// Shows the themes folder, with files to start from in one that is still empty.
fn open_folder(cx: &mut App) {
    cx.spawn(async move |cx| {
        let made = cx
            .background_spawn(async {
                let folder = themes_folder();
                std::fs::create_dir_all(&folder)?;
                if std::fs::read_dir(&folder)?.next().is_none() {
                    for (name, text) in noshape_theme::EXAMPLES {
                        std::fs::write(folder.join(name), text)?;
                    }
                }
                std::io::Result::Ok(folder)
            })
            .await;
        cx.update(|cx| match made {
            Ok(folder) => cx.open_with_system(&folder),
            Err(e) => toast_error(crate::i18n::tr(&format!("The themes folder can't be opened: {}", reason(&e.to_string()))), cx),
        });
    })
    .detach();
}

/// Onshape's (Bootstrap) radio, live prefs/00 and dk-904: 14 px; off a 1 px
/// `#ababab` ring (`#878787` in dark).
fn radio(on: bool) -> Div {
    let d = div().size(noshape_ui::length::glyph_md()).flex_none().rounded(noshape_ui::round()).flex().items_center().justify_center();
    if on {
        // Bootstrap's checked radio, both themes: a #0d6efd disc, white dot.
        d.bg(noshape_ui::role::modal_tick()).child(div().size(noshape_ui::dot(6.)).rounded(noshape_ui::round()).bg(noshape_ui::role::text_on_accent()))
    } else {
        d.border_1().border_color(noshape_ui::role::prefs_radio_line())
    }
}

impl Render for ThemingPrefsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let changed = self.edited != self.saved;
        let (look, shade) = (self.edited.0.clone().unwrap_or_default(), self.edited.1);
        // A theme of the user's own is light or dark itself.
        let own_dark = match &look {
            Look::Own(file) => self.own.iter().find(|t| t.file == *file).and_then(|t| t.dark.clone().ok()),
            _ => None,
        };
        let is_own = matches!(look, Look::Own(_));
        // Live dk-900: a blue "beta" pill and a (?) after "Dark mode". (Only Classic's is unfinished.)
        let beta = h_flex()
            .debug_selector(|| "pref-dark-beta".into())
            .gap(noshape_ui::room(6.))
            .child(div().px(noshape_ui::room(5.)).h(noshape_ui::text_line(16.)).flex().items_center().rounded(noshape_ui::round()).bg(noshape_ui::role::action_fill()).text_size(noshape_ui::text_step(10.)).font_weight(noshape_ui::bold()).text_color(noshape_ui::role::text_on_accent()).map(noshape_ui::page_badge).child("beta"))
            .child(help("pref-dark-help", "Dark mode isn't finished yet. A drawing's sheet stays light.", cx))
            .into_any_element();

        let looks = [
            ("pref-look-classic", Look::Classic, "Classic", "The look Noshape began with."),
            ("pref-look-new", Look::New, "New", "Quieter colours and rounder shapes, with panels that float over the model."),
        ];
        let mut choices: Vec<Div> = looks
            .into_iter()
            .map(|(id, of, label, note)| {
                let choice = Choice { id: id.into(), section: "Look", label: tr(label), note: Ok(tr(note)), on: look == of, enabled: true, extra: None };
                self.option(choice, move |this| this.edited.0 = Some(of.clone()), cx)
            })
            .collect();
        for (ix, theme) in self.own.iter().enumerate() {
            let of = Look::Own(theme.file.clone());
            let choice = Choice {
                id: ("pref-look-own", ix).into(),
                section: "Look",
                label: theme.name.clone().into(),
                note: theme.dark.clone().map(|_| theme.file.clone().into()).map_err(Into::into),
                on: look == of,
                enabled: theme.dark.is_ok() || look == of,
                extra: None,
            };
            choices.push(self.option(choice, move |this| this.edited.0 = Some(of.clone()), cx));
        }
        let shades = [
            ("pref-light", "Theming", Shade::Light, "Light mode", "Dark text on a light background."),
            ("pref-dark", "Theming", Shade::Dark, "Dark mode", "Light text on a dark background."),
            ("pref-system", "Look", Shade::System, "Same as system", "Light or dark, as your computer is set."),
        ];
        let mut beta = (look == Look::Classic).then_some(beta);
        let modes: Vec<Div> = shades
            .into_iter()
            .map(|(id, section, of, label, note)| {
                let on = if is_own { of != Shade::System && own_dark == Some(of == Shade::Dark) } else { shade == of };
                let extra = (of == Shade::Dark).then(|| beta.take()).flatten();
                let choice = Choice { id: id.into(), section, label: tr(label), note: Ok(tr(note)), on, enabled: !is_own, extra };
                self.option(choice, move |this| this.edited.1 = of, cx)
            })
            .collect();
        crate::ui_script::set_section("Theming");
        let part = |title: &str| div().text_size(noshape_ui::text_step(14.)).font_weight(noshape_ui::medium()).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_name).child(tr(title));
        let folder = h_flex().child(
            div()
                .id("pref-themes-folder")
                .debug_selector(|| "pref-themes-folder".into())
                .text_size(noshape_ui::text_step(13.33))
                .text_color(noshape_ui::role::text_link())
                .map(noshape_ui::page_link)
                .map(noshape_ui::bare_text)
                .map(noshape_ui::link_words)
                .cursor_pointer()
                .child(tr("Open the folder for your own themes"))
                .on_click(|_, _, cx| open_folder(cx)),
        );
        let env = asked_by_env().map(|_| div().text_size(noshape_ui::text_step(12.)).text_color(noshape_ui::role::text_primary()).map(noshape_ui::page_note).child(tr("Noshape was started with NOSHAPE_THEME, which decides the look until the next start without it.")));
        section(
            "Theming",
            None,
            v_flex()
                .pt(noshape_ui::room(2.))
                .gap(noshape_ui::room(16.))
                .child(part("Look"))
                .children(choices)
                .child(folder)
                .child(part("Light or dark"))
                .children(modes)
                .children(env)
                .child(h_flex().child(PreferencesView::save_button("pref-theme-save", tr("Save theme"), changed).on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if this.edited == this.saved {
                        return;
                    }
                    this.saved = this.edited.clone();
                    let (look, shade) = this.edited.clone();
                    match save(look.clone(), shade, cx) {
                        Ok(()) => toast(crate::i18n::tr("Theme updated."), cx),
                        Err(fault) => say_fault(&String::from(look.unwrap_or_default()), &fault, cx),
                    }
                })))),
        )
    }
}

#[cfg(test)]
#[path = "theming_tests.rs"]
mod tests;
