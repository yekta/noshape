//! The theme in effect, for GPUI: the values are the theme files' (`noshape-theme`, docs/DESIGN.md).

use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use gpui_kit::Rgba;
use noshape_scene::look_choice::{asked_by_env, own_look};
use noshape_theme::{Color, Mode, PanelStyle, Theme};

/// The roles of screens that aren't migrated yet (a theme file's `[bridge]`).
pub type Palette = noshape_theme::Bridge<Rgba>;

/// The 3D view's colours (shared with the headless scene builder).
pub use noshape_scene::look_choice::{Look, Shade};
pub use noshape_scene::palette::{linear, pick, view, SheetMarks};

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
    noshape_scene::view_look::set_new_look(theme.panel.style == PanelStyle::Floating);
    INSTALLED.store(std::ptr::from_ref(look).cast_mut(), Ordering::Release);
    gpui_kit::set_hex_theme((!look.hex.is_empty()).then_some(&look.hex[..]), theme.mode == Mode::Dark);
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

/// The look in effect; None before the first [`show`].
static SHOWN: Mutex<Option<Look>> = Mutex::new(None);

pub fn shown() -> Look {
    let shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    shown.unwrap_or(if asked_by_env().is_some() { Look::New } else { Look::Classic })
}

/// Shows `look`, light or dark (a theme of the user's own is one or the other itself), with literal hex colours mapped
/// through the theme's `[bridge-hex]` (the patched gpui's `rgb()` / `rgba()` hook).
/// Err: why the user's own theme can't be shown, with the key at fault; what is on the screen stays.
pub fn show(look: &Look, dark: bool) -> Result<(), String> {
    match (look, dark) {
        (Look::New, true) => install(shipped("dark"), shipped("light"), &DARK),
        (Look::New, false) => install(shipped("light"), shipped("light"), &LIGHT),
        (Look::Classic, true) => install(shipped("classic-dark"), shipped("classic-light"), &CLASSIC_DARK),
        (Look::Classic, false) => install(shipped("classic-light"), shipped("classic-light"), &CLASSIC_LIGHT),
        (Look::Own(file), _) => show_own(read_own(file)?),
    }
    *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some(look.clone());
    Ok(())
}

/// The user's own theme in `file` of the themes folder.
pub fn read_own(file: &str) -> Result<Theme, String> {
    let own = own_look(file).ok_or_else(|| format!("{file} isn't in the themes folder any more"))?;
    let mut theme = own.theme.map_err(|e| e.to_string())?;
    for families in [&mut theme.font.ui, &mut theme.font.mono] {
        installed_first(families, FONTS.get().map_or(&[], Vec::as_slice));
    }
    Ok(theme)
}

static FONTS: OnceLock<Vec<String>> = OnceLock::new();

/// The fonts of this computer and the app's own, asked for only once a theme of the user's own is to show.
pub fn know_fonts(cx: &gpui_kit::App) {
    FONTS.get_or_init(|| cx.text_system().all_font_names());
}

/// The first family that is installed comes first; with none of them installed the list stays.
fn installed_first(families: &mut [String], fonts: &[String]) {
    if let Some(at) = families.iter().position(|f| fonts.iter().any(|known| known.eq_ignore_ascii_case(f))) {
        families[..=at].rotate_right(1);
    }
}

/// Shows a theme of the user's own. Every change of it is kept for good: `p()` and `current()` hand out `'static`
/// references.
pub fn show_own(theme: Theme) {
    if *noshape_theme::current() == theme {
        return;
    }
    let theme: &'static Theme = Box::leak(Box::new(theme));
    let light = if theme.mode == Mode::Dark { shipped("light") } else { theme };
    install(theme, light, Box::leak(Box::new(Installed::new(theme, light))));
}

/// Dark mode on or off in the look in effect. A theme of the user's own has only its own mode: the other one is the
/// new look's.
pub fn set_dark(on: bool) {
    let look = shown();
    let own_mode = |file: &str| read_own(file).is_ok_and(|t| (t.mode == Mode::Dark) == on);
    match &look {
        Look::Own(file) if !own_mode(file) => {
            let (theme, installed) = if on { ("dark", &DARK) } else { ("light", &LIGHT) };
            install(shipped(theme), shipped("light"), installed);
        }
        _ => {
            // Only a file changed at this very moment can fail here; what is on the screen then stays.
            let _ = show(&look, on);
        }
    }
}

/// The look at startup and after Preferences › Theming changes: `NOSHAPE_THEME=light|dark`, else the saved one.
/// Err: what is wrong with the user's own theme, for which the new look then stands in.
pub fn show_saved(look: &Look, dark: bool) -> Result<(), String> {
    if let Some(dark) = asked_by_env() {
        return show(&Look::New, dark);
    }
    show(look, dark).inspect_err(|_| {
        let _ = show(&Look::New, dark);
    })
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
mod font_tests {
    #[test]
    fn the_first_installed_font_counts() {
        let first = |fonts: &[&str]| {
            let mut asked = ["Nowhere", "Inter", "Arial"].map(String::from);
            super::installed_first(&mut asked, &fonts.iter().map(ToString::to_string).collect::<Vec<_>>());
            asked[0].clone()
        };
        assert_eq!([first(&["Arial", "inter"]), first(&["Arial"]), first(&[])], ["Inter", "Arial", "Nowhere"]);
    }
}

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
