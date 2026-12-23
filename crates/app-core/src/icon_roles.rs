//! The two-tone icons of the new look (`icons/flat/*.svg`, docs/DESIGN.md "Icons"): their files name roles
//! (`var(--primary)`), which get a theme's colours here. Classic keeps its own art.

/// A role and its colour (`0xrrggbbaa`) in the light and the dark theme.
type Role = (&'static str, u32, u32);

/// Moves to the theme files with `noshape-theme`.
const ICON_ROLES: [Role; 10] = [
    ("primary", 0x333333ff, 0xe6e6e8ff),
    ("secondary", 0xd1d1d1ff, 0x5e5e61ff),
    ("secondary-line", 0xa6a6abff, 0x808086ff),
    ("accent", 0x2f6fdeff, 0x7ba9f7ff),
    ("danger", 0xcc3340ff, 0xf07079ff),
    ("warning", 0xb87400ff, 0xf0b440ff),
    ("success", 0x23874aff, 0x5cc585ff),
    ("axis-x", 0xcc3340ff, 0xf07079ff),
    ("axis-y", 0x23874aff, 0x5cc585ff),
    ("axis-z", 0x2f6fdeff, 0x7ba9f7ff),
];

/// The share of an ink's strength that a pale shape gets when the whole icon is one colour: blocks, and thin lines,
/// which the same share would lose at 16 to 24 points.
pub(crate) const PALE_ALPHAS: [(&str, u8); 2] = [("secondary", 0x42), ("secondary-line", 0x73)];

pub use noshape_scene::view_look::new_look;

/// `svg` in the light or dark theme's colours.
pub fn themed(svg: &[u8], dark: bool) -> Vec<u8> {
    resolve(svg, |(_, light, dark_colour)| if dark { *dark_colour } else { *light })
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
        assert_eq!(themed(svg, false), br##"<path fill="#333333ff"/><path fill="none" stroke="#d1d1d1ff"/>"##);
        assert_eq!(themed(svg, true), br##"<path fill="#e6e6e8ff"/><path fill="none" stroke="#5e5e61ff"/>"##);
        assert_eq!(inked(svg, 0x1f4287), br##"<path fill="#1f4287ff"/><path fill="none" stroke="#1f428742"/>"##);
        assert_eq!(inked(br#"<path stroke="var(--secondary-line)"/>"#, 0x1f4287), br##"<path stroke="#1f428773"/>"##);
    }

    /// The primary alone says what an icon is; the secondary stays pale, but is still seen on the surface; a thin
    /// line in it is stronger than a block, and still behind the primary.
    #[test]
    fn primary_leads_a_pale_secondary() {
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
            let [first, block, line] = ["primary", "secondary", "secondary-line"].map(|role| contrast(tones(role)[k], surface));
            assert!(first >= 7.0 && (1.4..3.0).contains(&block) && line >= 1.4 * block && first >= 2.5 * line, "{first}, {block} and {line} on {surface:08x}");
        }
    }
}
