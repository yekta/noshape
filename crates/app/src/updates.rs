//! In-app updates (crates/update; docs/handoff/cliapp.md "In-app updates"): the release feed is checked at launch and
//! every 5 minutes (the newest tag by the release page's redirect, outside GitHub's API limit; the API only for a new
//! release's notes, with its ETag: an unchanged answer costs nothing against the limit), this install's update is
//! downloaded and verified in the background, and a card floating at the bottom centre of every window (above the
//! content, clear of the navbar and the tab bar; app-core `os_menu::set_floating`) says so: "Update available: v…"
//! with the download's progress, then "Updated — restart to finish" with Restart (the open documents reopen in the
//! new version) and What's new (the release notes); its ✕ hides it until the next launch. Onshape has no updater: the
//! card is ours, in the app's message bubble style. Preferences › Updates turns it off. A click here always answers
//! at once (AGENTS.md).

use crate::os_ui as os;
use crate::window_place::OpenDocument;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use noshape_update::{FeedCache, Fetched, Kind, Release, Staged};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// How often the feed is asked (at launch, then this often).
const INTERVAL: Duration = Duration::from_secs(5 * 60);

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Idle,
    Downloading,
    /// Downloaded, verified and unpacked: a restart applies it.
    Ready,
    /// This install can't apply it itself (a .deb without pkexec, a release without its signature): a link to
    /// download it.
    Manual,
    Failed(String),
}

struct Updates {
    phase: Phase,
    release: Option<Release>,
    staged: Option<Staged>,
    /// Bytes downloaded, of the total.
    progress: Arc<(AtomicU64, AtomicU64)>,
    /// Versions that failed this session (not tried again until the app restarts).
    failed: Vec<String>,
    /// The card's ✕: hidden until the next launch.
    dismissed: bool,
}

impl Global for Updates {}

/// What this build updates from and to.
struct Setup {
    /// The version compared with the feed's.
    current: String,
    feed: String,
    /// A dry-run build's update test: any other version is "newer".
    test: bool,
    kind: Kind,
}

/// A release build checks GitHub's latest release. A dev or dry-run build ("0.0.0-…") checks nothing, unless the
/// release workflow's update test points it at a test release (NOSHAPE_UPDATE_FEED, NOSHAPE_UPDATE_SELF_VERSION,
/// NOSHAPE_UPDATE_TEST_IDENTITY); a release never takes those.
fn setup() -> Option<Setup> {
    if std::env::var_os("NOSHAPE_NO_UPDATES").is_some() {
        return None;
    }
    let built = crate::VERSION;
    let release = noshape_update::is_release(built);
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let (feed, current) = if release { (noshape_update::LATEST.to_string(), built.to_string()) } else { (var("NOSHAPE_UPDATE_FEED")?, var("NOSHAPE_UPDATE_SELF_VERSION").unwrap_or_else(|| built.to_string())) };
    Some(Setup { current, feed, test: !release, kind: noshape_update::current_kind() })
}

/// The release workflow's update test reads what happened here (NOSHAPE_UPDATE_LOG).
pub fn note(line: &str) {
    log::info!("updates: {line}");
    if let Some(path) = std::env::var_os("NOSHAPE_UPDATE_LOG") {
        use std::io::Write as _;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "app {}: {line}", std::process::id());
        }
    }
}

fn dir() -> std::path::PathBuf {
    noshape_app_core::paths::config_dir().join("updates")
}

fn feed_cache() -> FeedCache {
    std::fs::read(dir().join("feed.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save_feed_cache(c: &FeedCache) {
    let _ = std::fs::create_dir_all(dir());
    if let Ok(t) = serde_json::to_vec(c) {
        let _ = std::fs::write(dir().join("feed.json"), t);
    }
}

pub fn init(cx: &mut App) {
    note(&format!("started {} {:?}", crate::VERSION, std::env::args().skip(1).collect::<Vec<_>>()));
    cx.set_global(Updates { phase: Phase::Idle, release: None, staged: None, progress: Arc::new((AtomicU64::new(0), AtomicU64::new(0))), failed: Vec::new(), dismissed: false });
    let Some(setup) = setup() else { return };
    let setup = Arc::new(setup);
    cx.spawn(async move |cx| {
        let ex = cx.background_executor().clone();
        ex.timer(Duration::from_secs(3)).await;
        let (current, later) = (setup.current.clone(), ex.clone());
        if !ex.spawn(async move { remove_old_downloads(&current) }).await {
            let current = setup.current.clone();
            let again = async move {
                loop {
                    later.timer(Duration::from_secs(20)).await;
                    if remove_old_downloads(&current) {
                        break;
                    }
                }
            };
            ex.spawn(again).detach();
        }
        loop {
            let wait = check(setup.clone(), cx).await;
            ex.timer(wait).await;
        }
    })
    .detach();
}

/// False when it has to wait: an update is in use or being installed.
fn remove_old_downloads(current: &str) -> bool {
    let removed = noshape_update::remove_old(&dir(), current);
    if let Some(n @ 1..) = removed {
        note(&format!("removed {n} old downloads"));
    }
    removed.is_some()
}

/// Ask the feed; start downloading a newer release. How long until the next check.
async fn check(setup: Arc<Setup>, cx: &mut AsyncApp) -> Duration {
    let off = crate::preferences_window::ListPrefs::load().updates_off;
    let busy = cx.update(|cx| matches!(cx.global::<Updates>().phase, Phase::Downloading | Phase::Ready));
    if off || busy {
        return INTERVAL;
    }
    let url = setup.feed.clone();
    let ex = cx.background_executor().clone();
    let asked = ex.spawn(async move {
        let mut cache = feed_cache();
        let r = noshape_update::fetch(&url, &mut cache);
        save_feed_cache(&cache);
        r
    });
    let release = match asked.with_timeout(Duration::from_secs(90), &ex).await {
        Err(_) => {
            note("check: no answer");
            return INTERVAL;
        }
        Ok(Err(e)) => {
            note(&format!("check: {e}"));
            return INTERVAL;
        }
        Ok(Ok(Fetched::RateLimited(wait))) => {
            note(&format!("check: rate limited for {} s", wait.as_secs()));
            return wait;
        }
        Ok(Ok(Fetched::Release(r))) => r,
    };
    let known = cx.update(|cx| cx.global::<Updates>().failed.contains(&release.version().to_string()));
    let newer = if setup.test { release.version() != setup.current } else { noshape_update::is_newer(&setup.current, &release) };
    if !newer || known {
        return INTERVAL;
    }
    note(&format!("found {}", release.version()));
    download(setup, release, cx);
    INTERVAL
}

fn download(setup: Arc<Setup>, release: Release, cx: &mut AsyncApp) {
    // Signed by release.yml for its tag (see noshape_update::signer), else only a link to the release.
    let signer = noshape_update::signer(crate::VERSION, &release).ok().filter(|_| release.asset(noshape_update::SUMS_BUNDLE).is_some());
    let manual = !setup.kind.can_apply() || signer.is_none();
    let progress = cx.update(|cx| {
        let u = cx.global_mut::<Updates>();
        u.release = Some(release.clone());
        u.phase = if manual { Phase::Manual } else { Phase::Downloading };
        u.progress.0.store(0, Ordering::Relaxed);
        u.progress.1.store(0, Ordering::Relaxed);
        cx.refresh_windows();
        cx.global::<Updates>().progress.clone()
    });
    if manual {
        note(&format!("manual: {:?}", setup.kind));
        return;
    }
    let p = progress.clone();
    let work = cx.background_executor().spawn(async move {
        noshape_update::prepare(&release, &setup.kind, &dir(), &signer.unwrap_or_default(), &move |done, total| {
            p.0.store(done, Ordering::Relaxed);
            p.1.store(total, Ordering::Relaxed);
        })
    });
    cx.spawn(async move |cx| {
        // The card's percentage, a few times a second while it downloads.
        let ticker = cx.spawn(async move |cx| loop {
            cx.background_executor().timer(Duration::from_millis(250)).await;
            cx.update(|cx| cx.refresh_windows());
        });
        let r = work.await;
        drop(ticker);
        cx.update(|cx| {
            let u = cx.global_mut::<Updates>();
            let v = u.release.as_ref().map(|r| r.version().to_string()).unwrap_or_default();
            match r {
                Ok(staged) => {
                    note(&format!("verified {v}"));
                    u.staged = Some(staged);
                    u.phase = Phase::Ready;
                }
                Err(e) => {
                    note(&format!("refused {v}: {e}"));
                    u.failed.push(v);
                    u.phase = Phase::Failed(e);
                }
            }
            cx.refresh_windows();
            // The update test restarts on its own (a dry-run build only).
            if cx.global::<Updates>().phase == Phase::Ready && std::env::var_os("NOSHAPE_UPDATE_AUTORESTART").is_some() && !noshape_update::is_release(crate::VERSION) {
                restart(cx);
            }
        });
    })
    .detach();
}

/// Restart into the new version: the open documents (saved with every edit) are listed for it to reopen, the
/// helper waits for this process to end, swaps the install and starts it.
fn restart(cx: &mut App) {
    // After the click's own window update: that window is asked for its place too.
    cx.defer(|cx| crate::quit::when_stored(cx, restart_now));
}

fn restart_now(cx: &mut App) {
    let Some(staged) = cx.global::<Updates>().staged.clone() else { return };
    let docs = crate::window_place::open_documents(cx);
    let list = dir().join("reopen.json");
    let written = std::fs::create_dir_all(dir()).and_then(|_| std::fs::write(&list, crate::window_place::write_documents(&docs)));
    let r = written.map_err(|e| format!("{}: {e}", list.display())).and_then(|_| noshape_update::apply(&staged, &list, std::process::id()));
    match r {
        Ok(()) => {
            note(&format!("restarting into {} with {} document(s)", staged.version, docs.len()));
            cx.quit();
        }
        Err(e) => {
            note(&format!("restart failed: {e}"));
            cx.global_mut::<Updates>().phase = Phase::Failed(e);
            cx.refresh_windows();
        }
    }
}

/// The documents a restart for an update left open (`--reopen <list>`).
pub fn reopen_list(path: &std::path::Path) -> Vec<OpenDocument> {
    let docs = std::fs::read(path).map(|b| crate::window_place::read_documents(&b)).unwrap_or_default();
    let _ = std::fs::remove_file(path);
    docs.into_iter().filter(|d| d.path.exists()).collect()
}

/// A release's notes with every heading at the size of the text: the dialog's own title is the largest.
fn small_headings(notes: &str) -> String {
    notes.lines().map(|l| if l.starts_with('#') { format!("#### {}", l.trim_start_matches('#').trim()) } else { l.to_string() }).collect::<Vec<_>>().join("\n")
}

fn whats_new(window: &mut Window, cx: &mut App) {
    let Some(release) = cx.global::<Updates>().release.clone() else { return };
    window.open_dialog(cx, move |dialog, _, cx| {
        let notes = if release.notes.trim().is_empty() { "No notes for this release.".to_string() } else { release.notes.clone() };
        let page = release.page.clone();
        os::modal(dialog, format!("What's new in Noshape {}", release.version()), 640.)
            .child(
                div()
                    .id("whats-new")
                    .debug_selector(|| "whats-new".into())
                    .max_h(noshape_ui::text_line(420.))
                    .overflow_y_scroll()
                    .px(noshape_ui::modal_side(11.))
                    .pt(noshape_ui::spaced(4.))
                    .pb(noshape_ui::spaced(12.))
                    .text_size(noshape_ui::text_step(14.))
                    .text_color(noshape_ui::role::text_primary())
                    .child(v_flex().map(noshape_ui::bare_text).child(crate::doc_panels::markdown(&small_headings(&notes)).p_0())),
            )
            .footer(
                os::modal_footer()
                    .when(!page.is_empty(), |d| d.child(div().id("whats-new-page").debug_selector(|| "whats-new-page".into()).map(noshape_ui::bare_text).text_size(noshape_ui::text_step(13.)).text_color(noshape_ui::role::accent_fill()).map(noshape_ui::link_words).cursor_pointer().child("Release page").on_click(move |_, _, cx| cx.open_url(&page))))
                    .child(div().flex_1())
                    .child(os::modal_cancel(os::cancel_button("whats-new-close", "Close", cx))),
            )
    });
}

/// How far the card floats above the window's bottom edge: clear of a document window's tab bar.
fn card_bottom() -> f32 {
    if noshape_ui::floating() { noshape_ui::page_end() } else { 40. }
}

/// A small button inside the card.
fn card_button(id: &'static str, label: &'static str, primary: bool) -> Stateful<Div> {
    if noshape_ui::floating() {
        let t = noshape_ui::t();
        let d = noshape_app_core::ui_script::mark(div().id(id), move || format!("button:{label}")).flex_none().cursor_pointer().child(label);
        let d = if primary { noshape_ui::page_primary(d, true, None) } else { noshape_ui::page_row_button(d).bg(noshape_ui::paint(t.state.hover)) };
        return d.h(noshape_ui::sm(0.)).px(px(t.space.md)).flex().items_center().text_size(px(t.font.size.label));
    }
    let d = div().id(id).flex_none().h(noshape_ui::sm(22.)).px(noshape_ui::spaced(9.)).flex().items_center().rounded(px(noshape_ui::t().radius.control)).text_size(noshape_ui::text_step(13.)).cursor_pointer().child(label);
    if primary {
        d.bg(noshape_ui::role::accent_fill()).text_color(noshape_ui::role::text_on_accent()).map(|d| noshape_ui::page_primary(d, true, Some(noshape_ui::role::action_hover_dark().into())))
    } else {
        d.text_color(noshape_ui::role::accent_fill()).hover(|d| d.underline())
    }
}

/// The card's content and look for the update's phase (None: nothing to say).
fn card_content(u: &Updates) -> Option<(os::BubbleKind, AnyElement)> {
    let v = u.release.as_ref()?.version().to_string();
    let row = || h_flex().joined().gap(noshape_ui::between(10.)).items_center();
    Some(match &u.phase {
        Phase::Idle => return None,
        Phase::Downloading => {
            let (done, total) = (u.progress.0.load(Ordering::Relaxed), u.progress.1.load(Ordering::Relaxed));
            let frac = if total > 0 { (done as f32 / total as f32).clamp(0., 1.) } else { 0. };
            let bar = noshape_ui::progress_bar(frac);
            (os::BubbleKind::Info, row().child(div().min_w_0().truncate().child(format!("Update available: v{v} — downloading {}%", (frac * 100.).round() as u32))).child(bar).into_any_element())
        }
        Phase::Ready => (
            os::BubbleKind::Info,
            row()
                .child(div().min_w_0().truncate().child("Updated — restart to finish"))
                .child(card_button("update-restart", "Restart", true).on_click(|_, _, cx| restart(cx)))
                .child(card_button("update-whats-new", "What's new", false).on_click(|_, window, cx| whats_new(window, cx)))
                .into_any_element(),
        ),
        Phase::Manual => {
            let page = u.release.as_ref().map(|r| r.page.clone()).unwrap_or_default();
            (
                os::BubbleKind::Info,
                row()
                    .child(div().min_w_0().truncate().child(format!("Noshape v{v} is available")))
                    .child(card_button("update-download", "Download", true).on_click(move |_, _, cx| cx.open_url(&page)))
                    .child(card_button("update-whats-new", "What's new", false).on_click(|_, window, cx| whats_new(window, cx)))
                    .into_any_element(),
            )
        }
        Phase::Failed(e) => {
            let e = e.clone();
            (os::BubbleKind::Error, div().id("update-failed").min_w_0().truncate().child(format!("Update v{v} wasn't installed. Restart Noshape to try again.")).tooltip(crate::ui::tooltip(e)).into_any_element())
        }
    })
}

/// The card floating at the bottom centre of `window`, when there's something to say and it wasn't closed.
pub fn card(window: &Window, cx: &App) -> Option<AnyElement> {
    let u = cx.try_global::<Updates>()?;
    if u.dismissed {
        return None;
    }
    let (kind, content) = card_content(u)?;
    let max_w = (window.viewport_size().width - noshape_ui::spaced(20.)).max(noshape_ui::length::field_lg());
    let bubble = os::message_bubble("update-card", kind, content, |_, _, cx| {
        cx.global_mut::<Updates>().dismissed = true;
        cx.refresh_windows();
    }, cx)
    .max_w(max_w)
    .when(!noshape_ui::floating(), |d| d.shadow(noshape_ui::popup_shadow(3., 5., 0.2)));
    Some(div().absolute().left_0().right_0().bottom(px(card_bottom())).flex().justify_center().child(deferred(bubble).with_priority(50)).into_any_element())
}

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;
