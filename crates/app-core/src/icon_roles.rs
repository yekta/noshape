//! The two-tone icons of the new look (`icons/flat/*.svg`, docs/DESIGN.md "Icons"): their files name roles
//! (`var(--primary)`), which get a theme's colours here. Classic keeps its own art.

use noshape_theme::{Color, Icon};

/// A role of the icon files and its colour in a theme's `[icon]`.
type Role = (&'static str, fn(&Icon) -> Color);

const ICON_ROLES: [Role; 10] = [
    ("primary", |i| i.primary),
    ("secondary", |i| i.secondary),
    ("secondary-line", |i| i.secondary_line),
    ("accent", |i| i.accent),
    ("danger", |i| i.danger),
    ("warning", |i| i.warning),
    ("success", |i| i.success),
    ("axis-x", |i| i.axis_x),
    ("axis-y", |i| i.axis_y),
    ("axis-z", |i| i.axis_z),
];

/// The share of an ink's strength that a pale shape gets when the whole icon is one colour: blocks, and thin lines,
/// which the same share would lose at 16 to 24 points.
pub(crate) const PALE_ALPHAS: [(&str, u8); 2] = [("secondary", 0x42), ("secondary-line", 0x73)];

pub use noshape_scene::view_look::new_look;

/// `svg` in the light or dark theme's colours.
pub fn themed(svg: &[u8], dark: bool) -> Vec<u8> {
    let icon = tones(dark);
    resolve(svg, |(_, colour)| (colour(icon).hex() << 8) | 0xff)
}

fn tones(dark: bool) -> &'static Icon {
    &noshape_theme::shipped(if dark { "dark" } else { "light" }).unwrap_or_else(noshape_theme::current).icon
}

/// `svg` in one ink (`0xrrggbb`), its pale shapes fainter; also right as a mask.
pub fn inked(svg: &[u8], ink: u32) -> Vec<u8> {
    resolve(svg, |(role, ..)| (ink << 8) | PALE_ALPHAS.iter().find(|p| p.0 == *role).map_or(0xff, |p| u32::from(p.1)))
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
        assert_eq!(themed(svg, false), br##"<path fill="#29292dff"/><path fill="none" stroke="#d1d1d1ff"/>"##);
        assert_eq!(themed(svg, true), br##"<path fill="#ededefff"/><path fill="none" stroke="#5e5e61ff"/>"##);
        assert_eq!(inked(svg, 0x1f4287), br##"<path fill="#1f4287ff"/><path fill="none" stroke="#1f428742"/>"##);
        assert_eq!(inked(br#"<path stroke="var(--secondary-line)"/>"#, 0x1f4287), br##"<path stroke="#1f428773"/>"##);
    }

    /// The primary alone says what an icon is; the secondary stays pale, but is still seen on the surface; a thin
    /// line in it is stronger than a block, and still behind the primary.
    #[test]
    fn primary_leads_a_pale_secondary() {
        for (dark, surface) in [(false, 0xffffff), (true, 0x232326)] {
            let icon = tones(dark);
            let [first, block, line] = [icon.primary, icon.secondary, icon.secondary_line].map(|tone| tone.contrast(Color::rgb(surface)));
            assert!(first >= 7.0 && (1.4..3.0).contains(&block) && line >= 1.4 * block && first >= 2.5 * line, "{first}, {block} and {line} on {surface:06x}");
        }
    }
}
