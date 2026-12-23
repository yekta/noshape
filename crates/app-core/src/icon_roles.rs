//! The two-tone icons of the new look (`icons/flat/*.svg`, docs/DESIGN.md "Icons"): their files name roles
//! (`var(--primary)`), which get a theme's colours here. Classic keeps its own art.

use std::sync::LazyLock;

/// A role and its colour (`0xrrggbbaa`) in the light and the dark theme.
type Role = (&'static str, u32, u32);

/// Moves to the theme files with `noshape-theme`.
const ICON_ROLES: [Role; 9] = [
    ("primary", 0x1d1e22ff, 0xececeeff),
    ("secondary", 0x8f929aff, 0x72747cff),
    ("accent", 0x2f6fdeff, 0x7ba9f7ff),
    ("danger", 0xcc3340ff, 0xf07079ff),
    ("warning", 0xb87400ff, 0xf0b440ff),
    ("success", 0x23874aff, 0x5cc585ff),
    ("axis-x", 0xcc3340ff, 0xf07079ff),
    ("axis-y", 0x23874aff, 0x5cc585ff),
    ("axis-z", 0x2f6fdeff, 0x7ba9f7ff),
];

/// The share of an ink's strength that a secondary shape gets when the whole icon is one colour.
const SECONDARY_ALPHA: u32 = 0x73;

/// Whether the app shows the new look (`NOSHAPE_THEME=light|dark`).
pub fn new_look() -> bool {
    static NEW: LazyLock<bool> = LazyLock::new(|| matches!(std::env::var("NOSHAPE_THEME").as_deref(), Ok("light" | "dark")));
    *NEW
}

/// `svg` in the light or dark theme's colours.
pub fn themed(svg: &[u8], dark: bool) -> Vec<u8> {
    resolve(svg, |(_, light, dark_colour)| if dark { *dark_colour } else { *light })
}

/// `svg` in one ink (`0xrrggbb`), its secondary shapes fainter; also right as a mask.
pub fn inked(svg: &[u8], ink: u32) -> Vec<u8> {
    resolve(svg, |(role, ..)| (ink << 8) | if *role == "secondary" { SECONDARY_ALPHA } else { 0xff })
}

fn resolve(svg: &[u8], colour: impl Fn(&Role) -> u32) -> Vec<u8> {
    ICON_ROLES.iter().fold(String::from_utf8_lossy(svg).into_owned(), |svg, role| svg.replace(&format!("var(--{})", role.0), &format!("#{:08x}", colour(role)))).into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_become_the_themes_colours() {
        let svg = br#"<path fill="var(--primary)"/><path fill="none" stroke="var(--secondary)"/>"#;
        assert_eq!(themed(svg, false), br##"<path fill="#1d1e22ff"/><path fill="none" stroke="#8f929aff"/>"##);
        assert_eq!(themed(svg, true), br##"<path fill="#ececeeff"/><path fill="none" stroke="#72747cff"/>"##);
        assert_eq!(inked(svg, 0x1f4287), br##"<path fill="#1f4287ff"/><path fill="none" stroke="#1f428773"/>"##);
    }

    /// The secondary tone reads on the surface its icons stand on (3:1), and the primary leads it (at least twice as strong).
    #[test]
    fn secondary_reads_and_primary_leads() {
        let luminance = |c: u32| {
            let [r, g, b, _] = c.to_be_bytes().map(|v| {
                let v = f64::from(v) / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let contrast = |a: u32, b: u32| {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        let tones = |role: &str| ICON_ROLES.iter().find(|r| r.0 == role).map(|r| [r.1, r.2]).unwrap();
        for (k, surface) in [0xffffffff, 0x232326ff].into_iter().enumerate() {
            let (first, second) = (contrast(tones("primary")[k], surface), contrast(tones("secondary")[k], surface));
            assert!(second >= 3.0 && first >= 2.0 * second, "{first} and {second} on {surface:08x}");
        }
    }
}
