//! The theme in effect, for GPUI: the values are the theme files' (`noshape-theme`, docs/DESIGN.md).

use std::sync::LazyLock;
use std::sync::atomic::{AtomicPtr, Ordering};

use gpui_kit::Rgba;
use noshape_theme::{Color, Theme};

/// The roles of screens that aren't migrated yet (a theme file's `[bridge]`).
pub type Palette = noshape_theme::Bridge<Rgba>;

/// The 3D view's colours (shared with the headless scene builder).
pub use noshape_scene::palette::{linear, pick, view};

pub const fn rgb_const(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 16) & 0xff) as f32 / 255.0,
        g: ((hex >> 8) & 0xff) as f32 / 255.0,
        b: (hex & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}

pub fn rgba(c: Color) -> Rgba {
    Rgba { a: c.a, ..rgb_const(c.hex()) }
}

/// A theme as the UI reads it. One is made per theme change and kept: `p()` hands out `'static` references.
struct Installed {
    palette: Palette,
    /// What stays light in dark mode.
    light: Palette,
    hex: Vec<(u32, u32)>,
}

impl Installed {
    fn new(theme: &Theme, light: &Theme) -> Installed {
        Installed { palette: theme.bridge.map(rgba), light: light.bridge.map(rgba), hex: theme.bridge_hex.0.clone() }
    }
}

fn shipped(name: &str) -> &'static Theme {
    noshape_theme::shipped(name).expect("the theme ships with the app")
}

static LIGHT: LazyLock<Installed> = LazyLock::new(|| Installed::new(shipped("light"), shipped("light")));
static DARK: LazyLock<Installed> = LazyLock::new(|| Installed::new(shipped("dark"), shipped("light")));
static CLASSIC_LIGHT: LazyLock<Installed> = LazyLock::new(|| Installed::new(shipped("classic-light"), shipped("classic-light")));
static CLASSIC_DARK: LazyLock<Installed> = LazyLock::new(|| Installed::new(shipped("classic-dark"), shipped("classic-light")));

static INSTALLED: AtomicPtr<Installed> = AtomicPtr::new(std::ptr::null_mut());

fn installed() -> &'static Installed {
    // SAFETY: only `install` stores a pointer, and it takes a `&'static Installed`.
    unsafe { INSTALLED.load(Ordering::Acquire).as_ref() }.unwrap_or_else(|| &CLASSIC_LIGHT)
}

fn install(theme: &'static Theme, light: &'static Theme, look: &'static Installed) {
    noshape_theme::set_current(theme);
    noshape_theme::set_light_part(light);
    INSTALLED.store(std::ptr::from_ref(look).cast_mut(), Ordering::Release);
    gpui_kit::set_hex_theme((!look.hex.is_empty()).then_some(&look.hex[..]), theme.mode == noshape_theme::Mode::Dark);
}

/// Hover, pressed, selected, focused and disabled show at once: the component library's own springs and fades between
/// two states (a checkbox's tick, a switch's thumb, a tab's mark, a field's border) take no time.
pub fn states_at_once(cx: &mut gpui_kit::App) {
    let motion = &mut gpui_kit::component::Theme::global_mut(cx).motion;
    motion.duration_fast = std::time::Duration::ZERO;
    for spring in [&mut motion.spring_control, &mut motion.spring_move] {
        *spring = gpui_kit::base::Spring::new(std::time::Duration::ZERO);
    }
}

/// The light palette, whatever the theme: what stays light in dark mode
/// (the drawing editor and its dialogs, as live's drawing iframe).
pub fn light() -> &'static Palette {
    &installed().light
}

/// The palette in effect: dark while Preferences › Theming › Dark mode is on,
/// except inside `gpui_kit::with_light_colors` (parts that stay light, as a
/// drawing's canvas does in Onshape).
pub fn p() -> &'static Palette {
    let look = installed();
    if gpui_kit::hex_theme_active() { &look.palette } else { &look.light }
}

/// Theming › Dark mode: the dark theme, with literal hex colours mapped through its `[bridge-hex]`
/// (the patched gpui's `rgb()` / `rgba()` hook).
pub fn set_dark(on: bool) {
    match (new_look().is_some(), on) {
        (true, true) => install(shipped("dark"), shipped("light"), &DARK),
        (true, false) => install(shipped("light"), shipped("light"), &LIGHT),
        (false, true) => install(shipped("classic-dark"), shipped("classic-light"), &CLASSIC_DARK),
        (false, false) => install(shipped("classic-light"), shipped("classic-light"), &CLASSIC_LIGHT),
    }
}

/// `NOSHAPE_THEME=light|dark` shows Noshape's own look before the switch-over (docs/DESIGN.md): whether it asks for dark.
fn new_look() -> Option<bool> {
    static ASKED: LazyLock<Option<bool>> = LazyLock::new(|| match std::env::var("NOSHAPE_THEME").ok()?.as_str() {
        "light" => Some(false),
        "dark" => Some(true),
        _ => None,
    });
    *ASKED
}

/// The theme at startup: `NOSHAPE_THEME`, else the saved preference.
pub fn start(dark_mode: bool) {
    set_dark(new_look().unwrap_or(dark_mode));
}

/// The interface's font.
pub fn ui_font() -> &'static str {
    &noshape_theme::current().font.ui[0]
}

/// The font of measured values and code.
pub fn mono_font() -> &'static str {
    &noshape_theme::current().font.mono[0]
}

/// The grey disc of the dialogs' "?" help dot: the light grey measured at each
/// place, and live dark's #aeaeae (dk-978, dk-987) in dark. The "?" on it is
/// the dialog background (a knockout in Onshape).
pub fn help_dot(light: u32) -> Rgba {
    if gpui_kit::hex_theme_active() { rgb_const(0xaeaeae) } else { rgb_const(light) }
}

/// A colour live gives per theme where the light one has no fitting
/// `[bridge-hex]` mapping (it maps elsewhere to another dark colour).
pub fn themed(light: u32, dark: u32) -> Rgba {
    rgb_const(if gpui_kit::hex_theme_active() { dark } else { light })
}

pub fn with_alpha(c: Rgba, a: f32) -> Rgba {
    Rgba { a, ..c }
}

/// Linear RGBA from sRGB hex (renderer colors).
pub use noshape_scene::palette::lin;

/// sRGB bytes with full alpha (per-primitive renderer colors).
pub use noshape_scene::palette::rgb8;

#[cfg(test)]
mod dark_tests {
    #[test]
    fn the_dark_hex_table_keeps_shadows_and_accept() {
        let hex = &super::CLASSIC_DARK.hex;
        // Black (shadows) and the ✓ green stay as they are.
        assert!(!hex.iter().any(|(from, _)| *from == 0x000000 || *from == 0x009400));
        assert!(hex.contains(&(0xffffff, 0x333333)) && hex.contains(&(0x333333, 0xffffff)));
    }
}

#[cfg(test)]
mod white_guard {
    /// Fills follow the theme: a bare `white()` background stays white in
    /// dark mode (use a palette role, `theme::light()` for what stays light,
    /// or `rgb_static` for a colour that is white in both themes).
    #[test]
    fn no_bare_white_backgrounds() {
        // Built from pieces so this test's own source doesn't match.
        let pats = [["bg(gpui_kit::", "white())"].concat(), [".bg(", "white())"].concat()];
        let mut bad = Vec::new();
        // Every app crate's sources (crates/app-core, crates/app, the studio UIs crates/*-ui).
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut stack: Vec<_> = std::fs::read_dir(&crates).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("app") || e.file_name().to_string_lossy().ends_with("-ui")).map(|e| e.path().join("src")).filter(|p| p.is_dir()).collect();
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&p).unwrap();
                    for (i, line) in text.lines().enumerate() {
                        if pats.iter().any(|p| line.contains(p.as_str())) {
                            bad.push(format!("{}:{}", p.display(), i + 1));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "bare white() backgrounds:\n{}", bad.join("\n"));
    }
}

#[cfg(test)]
mod state_tests {
    use gpui_kit::base::spring;
    use gpui_kit::component::Theme;
    use gpui_kit::*;
    use std::{cell::Cell, rc::Rc};

    /// Draws what a checkbox's tick does: a spring towards its state.
    struct Tick {
        on: bool,
        shown: Rc<Cell<f32>>,
    }

    impl Render for Tick {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let policy = cx.global::<Theme>().motion.spring_control;
            self.shown.set(spring("tick", if self.on { 1. } else { 0. }, policy, window, cx));
            div()
        }
    }

    #[gpui::test]
    fn a_state_shows_in_the_next_frame(cx: &mut TestAppContext) {
        for at_once in [false, true] {
            cx.update(gpui_kit::init);
            if at_once {
                cx.update(super::states_at_once);
            }
            let shown = Rc::new(Cell::new(-1.));
            let (tick, cx) = cx.add_window_view(|_, _| Tick { on: false, shown: shown.clone() });
            tick.update(cx, |tick, cx| {
                tick.on = true;
                cx.notify();
            });
            cx.run_until_parked();
            assert_eq!(shown.get() == 1., at_once, "{}", shown.get());
        }
    }
}
