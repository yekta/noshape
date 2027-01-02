use super::*;

/// A theme file on top of Classic light.
fn on_classic(text: &str) -> Result<Theme, ThemeError> {
    parse("mine", &format!("extends = \"classic-light\"\n{text}"), &shipped_source)
}

fn problem(text: &str) -> String {
    on_classic(text).expect_err("the theme has a mistake").to_string()
}

#[test]
fn shipped_themes_are_whole() {
    for (name, _) in SHIPPED {
        let theme = shipped(name).unwrap();
        assert_eq!(theme.mode == Mode::Dark, name.ends_with("dark"), "{name}");
        assert!(theme.bridge_hex.0.windows(2).all(|w| w[0].0 < w[1].0), "{name}: gpui searches the table by its first colour");
    }
    assert!(shipped("no such theme").is_none());
}

#[test]
fn a_theme_gives_only_what_differs() {
    let mine = on_classic("[radius]\ncontrol = 9").unwrap();
    let classic = shipped("classic-light").unwrap();
    assert_eq!((mine.radius.control, mine.radius.panel), (9.0, classic.radius.panel));
    assert_eq!(mine.view3d, classic.view3d);
}

#[test]
fn references_see_what_the_theme_changed() {
    // Classic light's icon.axis-x is view3d.axis.x, and its driving dimensions are view3d.sketch.defined.
    let mine = on_classic("palette.red = \"#f00\"\npalette.blue.500 = \"#00f\"\n[view3d]\naxis.x = \"red\"\nsketch.defined = \"blue.500 / 50%\"").unwrap();
    assert_eq!(mine.icon.axis_x, Color::rgb(0xff0000));
    assert_eq!(mine.view3d.dimension.driving, Color::rgb(0x0000ff).with_alpha(0.5));
}

#[test]
fn colors_and_opacities() {
    let c = on_classic("[state]\nhover = \"#11223380\"\npressed = \"#123 / 0.35\"\nselected = \"text.primary / opacity.muted\"\n[space]\nmd = \"radius.control\"").unwrap();
    assert_eq!(c.state.hover, Color { r: 0x11, g: 0x22, b: 0x33, a: 128.0 / 255.0 });
    assert_eq!(c.state.pressed, Color::rgb(0x112233).with_alpha(0.35));
    assert_eq!(c.state.selected, c.text.primary.with_alpha(c.opacity.muted));
    assert_eq!(c.space.md, c.radius.control);
}

#[test]
fn mistakes_name_the_file_line_and_key() {
    for (text, expected) in [
        ("[text]\nprimry = \"#fff\"", "mine:3: text.primry: no such token (did you mean \"text.primary\"?)"),
        ("[text]\nprimary = \"grey.100\"", "mine:3: text.primary: there is no \"grey.100\" to refer to"),
        ("[text]\nprimary = \"#12345\"", "mine:3: text.primary: \"#12345\" isn't a colour: write #rgb, #rrggbb or #rrggbbaa"),
        ("[border]\nsubtle = 0x123456", "mine:3: border.subtle: expected a colour, found a hexadecimal number (write colours as \"#rrggbb\")"),
        ("[text]\nprimary = \"#fff / 140%\"", "mine:3: text.primary: the opacity \"140%\" isn't between 0 and 1 (or 0% and 100%)"),
        ("[text]\nlink = \"text.link\"", "mine:3: text.link: refers to itself"),
        ("[radius]\npanel = \"big\"", "mine:3: radius.panel: there is no \"big\" to refer to"),
        ("[radius]\npanel = -1", "mine:3: radius.panel: -1 is negative"),
        ("[panel]\nstyle = \"flying\"", "mine:3: panel.style: expected \"docked\" or \"floating\", found \"flying\""),
        ("[shadow]\npanel = [{ blurr = 3, color = \"#000\" }]", "mine:3: shadow.panel: a shadow has no \"blurr\" (it has x, y, blur, spread and color)"),
        ("[text]\nprimary = \"space.md\"", "mine:3: text.primary: refers to \"space.md\": expected a colour, found 12"),
        ("[palette]\nred = \"rot\"", "mine:3: palette.red: there is no \"rot\" to refer to"),
        ("[bridge-hex]\n\"#1651b0\" = \"#fff / 50%\"", "mine:3: bridge-hex.#1651b0: must be opaque: the old colour's own opacity stays"),
    ] {
        assert_eq!(problem(text), expected);
    }
    assert!(problem("[text\n").starts_with("mine:2: "), "{}", problem("[text\n"));
}

#[test]
fn every_mistake_is_reported() {
    let e = on_classic("[border]\nsubtle = 1\nfocus = 2").unwrap_err();
    assert_eq!(e.problems.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["border.subtle", "border.focus"]);
}

#[test]
fn a_mistake_is_reported_once_however_many_keys_refer_to_it() {
    let e = on_classic("[palette]\nred = 1\n[text]\nprimary = \"red\"\nlink = \"text.primary\"\nlabel = \"text.link / 50%\"").unwrap_err();
    assert_eq!(e.problems.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["palette.red"]);
    let e = on_classic("[text]\nprimary = \"space.md\"\nlink = \"text.primary\"").unwrap_err();
    assert_eq!(e.problems.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(), ["text.primary"]);
}

#[test]
fn a_theme_that_extends_nothing_must_have_every_token() {
    let e = parse("mine", "name = \"Mine\"\nmode = \"light\"", &shipped_source).unwrap_err();
    assert!(e.to_string().contains("mine: surface.app: is missing"), "{e}");
}

#[test]
fn extending_a_missing_theme_or_in_a_circle() {
    let find = |name: &str| (name == "b").then(|| "extends = \"a\"".to_string());
    assert_eq!(parse("a", "extends = \"c\"", &find).unwrap_err().to_string(), "a:1: extends: there is no theme \"c\"");
    assert_eq!(parse("a", "extends = \"b\"", &find).unwrap_err().to_string(), "b:1: extends: \"a\" extends this theme in turn");
}

/// The new themes must have none. Classic keeps today's colours, so what is too faint there is listed and may not grow.
#[test]
fn themes_can_be_read() {
    let known: [(&str, &[&str]); 2] = [
        ("classic-light", &["text.secondary on state.selected", "text.secondary on state.selected-hover", "text.faint on state.hover", "text.faint on state.selected", "text.faint on state.selected-hover", "text.faint on surface.app", "text.faint on surface.panel", "text.faint on surface.raised", "text.faint on surface.control", "border.control on surface.panel", "action.text on action.hover", "success.text on success.soft", "warning.fill on surface.panel", "dimension.configured on view3d.background", "typing.comment on surface.panel", "typing.variable on surface.panel"]),
        ("classic-dark", &["text.secondary on state.hover", "text.faint on state.hover", "text.faint on state.selected", "text.faint on state.selected-hover", "text.faint on surface.app", "text.faint on surface.panel", "text.faint on surface.raised", "text.faint on surface.control", "action.text on action.hover", "danger.text on danger.soft", "typing.string on surface.panel", "typing.digits on surface.panel", "typing.variable on surface.panel"]),
    ];
    let mut bad = Vec::new();
    for (name, _) in SHIPPED {
        let allowed = known.iter().find(|(n, _)| *n == name).map_or(&[][..], |(_, pairs)| pairs);
        let new = shortfalls(shipped(name).unwrap()).into_iter().filter(|s| !allowed.contains(&s.pair.as_str()) && !(name.starts_with("classic") && s.pair.starts_with("view3d.")));
        bad.extend(new.map(|s| format!("{name}: {} is {:.2}:1, needs {}:1", s.pair, s.ratio, s.needed)));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A button that can't be used yet still says what it would do.
#[test]
fn greyed_labels_can_be_read() {
    for name in ["light", "dark"] {
        let t = shipped(name).unwrap();
        let (panel, look) = (t.surface.panel, &t.button);
        let danger = t.danger.fill.with_alpha(t.opacity.disabled);
        for (kind, fill, label) in [("main", look.off, look.off_text), ("secondary", look.secondary, look.secondary_off_text), ("cancel", look.cancel, look.cancel_off_text), ("danger", danger, look.danger_off_text)] {
            let fill = fill.over(panel);
            let ratio = label.over(fill).contrast(fill);
            assert!(ratio >= 4.0, "{name}: a greyed {kind} button's label is {ratio:.2}:1");
        }
        for (what, ground) in [("a panel", panel), ("a dialog", t.surface.raised), ("the window", t.surface.app)] {
            for (kind, text) in [("greyed", t.text.primary.with_alpha(t.opacity.label)), ("off", look.off_text)] {
                let ratio = text.over(ground).contrast(ground);
                assert!(ratio >= 4.0, "{name}: {kind} text on {what} is {ratio:.2}:1");
            }
        }
    }
}

/// `classic.txt` holds what v0.4.111 drew for every colour of a screen: role, light, dark (`#rrggbbaa`). A role that is
/// new, or drawn by another screen from now on, gets the colour that screen had in v0.4.111, on both sides: a typed-in
/// `rgb(..)` went through `[bridge-hex]` in dark, an `rgb_static(..)` did not.
/// Dark has its own for the texts that were black on dark grey or white on a light fill (`themes_can_be_read` holds them).
#[test]
fn classic_draws_v0_4_111s_colours() {
    let (light, dark) = (parse::colors("classic-light"), parse::colors("classic-dark"));
    let shown = |c: Option<&Color>| c.map_or("-".to_string(), |c| format!("#{:06x}{:02x}", c.hex(), (c.a * 255.0).round() as u8));
    let ours: std::collections::BTreeSet<String> = light.keys().chain(dark.keys()).map(|k| format!("{k} {} {}", shown(light.get(k)), shown(dark.get(k)))).collect();
    let theirs: std::collections::BTreeSet<String> = include_str!("classic.txt").lines().map(str::to_string).collect();
    let wrong: Vec<String> = ours.difference(&theirs).map(|l| format!("+ {l}")).chain(theirs.difference(&ours).map(|l| format!("- {l}"))).collect();
    assert!(wrong.is_empty(), "Classic no longer draws v0.4.111's colours (+ now, - v0.4.111):\n{}", wrong.join("\n"));
}

#[test]
fn a_scope_ends_with_its_closure() {
    let (light, dark) = (shipped("light").unwrap(), shipped("dark").unwrap());
    scoped(light, || {
        scoped(dark, || assert_eq!(current().name, "Dark"));
        assert_eq!(current().name, "Light");
    });
}

/// A drawing's shaded views show the parts as the theme colours them, on paper that is light in every theme.
#[test]
fn parts_have_the_same_colours_in_dark() {
    let part = |name| format!("{:?}", shipped(name).unwrap().view3d.part);
    assert_eq!(part("light"), part("dark"));
}

#[test]
fn a_number_can_be_a_sum() {
    let mine = on_classic("[menu]\ninset = 4\n[radius]\nmd = 8\npopup = \"radius.md + menu.inset\"\npanel = \"radius.popup + 3 + 0.5\"").unwrap();
    assert_eq!((mine.radius.popup, mine.radius.panel), (12.0, 15.5));
    assert_eq!(problem("[radius]\npanel = \"radius.md + big\""), "mine:3: radius.panel: there is no \"big\" to refer to");
    assert_eq!(problem("[radius]\npanel = \"radius.md + radius.panel\""), "mine:3: radius.panel: refers to itself");
}

/// What the pointer rests on changes on every surface: a fill as grey as the surface below it can't be seen.
#[test]
fn hovers_show_on_every_surface() {
    for name in ["light", "dark"] {
        let t = shipped(name).unwrap();
        let seen = |fill: Color, below: Color| {
            let on = fill.over(below);
            [(on.r, below.r), (on.g, below.g), (on.b, below.b)].iter().any(|(a, b)| a.abs_diff(*b) >= 6)
        };
        for (key, hover) in [("state.hover", t.state.hover), ("drawing.shape-hover", t.drawing.shape_hover), ("drawing.side-tab-hover", t.drawing.side_tab_hover)] {
            for (place, below) in [("panel", t.surface.panel), ("raised", t.surface.raised), ("control", t.surface.control)] {
                assert!(seen(hover, below), "{name}: {key} can't be seen on surface.{place}");
            }
        }
        assert!(seen(t.button.secondary_hover, t.button.secondary), "{name}: a filled button's hover can't be seen");
    }
}

/// A ring around one card only makes it stand 1 px nearer to its neighbours than they stand to each other.
#[test]
fn no_shadow_draws_a_ring() {
    for name in ["light", "dark"] {
        let source = shipped_source(name).unwrap();
        let rings: Vec<&str> = source.lines().filter(|line| line.contains("spread")).collect();
        assert!(rings.is_empty(), "{name}: {rings:?}");
    }
}

/// docs/DESIGN.md "Items come in five sizes": only the steps are typed in. What is left is no item: tracks, handles, limits.
#[test]
fn heights_and_corners_are_steps() {
    const OTHERS: [&str; 10] = ["picture.", "window.", "shell.more-height", "form.max-height", "form.foot.track-", "tool.line-height", "rollback.", "progress.", "view3d.", "size."];
    let mut typed = Vec::new();
    for name in ["light", "dark"] {
        let mut section = "";
        for line in shipped_source(name).unwrap().lines() {
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name;
                continue;
            }
            let Some((key, value)) = line.split_once(" = ") else { continue };
            let sized = ["height", "radius", "row", "corner"].iter().any(|end| key == *end || key.ends_with(&format!("-{end}")));
            let place = format!("{section}.{key}");
            if sized && value.parse::<f32>().is_ok() && !OTHERS.iter().any(|o| place.starts_with(o)) {
                typed.push(format!("{name}: {place} = {value}"));
            }
        }
    }
    assert!(typed.is_empty(), "name a step (\"size.md.height\") or a sum (\"radius.md + menu.inset\"):\n{}", typed.join("\n"));
}

/// docs/DESIGN.md "Rounding is a scale": a wrapper is its item and the room around it.
#[test]
fn wrappers_are_their_items_and_the_room() {
    for name in ["light", "dark"] {
        let t = shipped(name).unwrap();
        let steps = [&t.size.xs, &t.size.sm, &t.size.md, &t.size.lg, &t.size.xl];
        assert_eq!(steps.map(|s| (s.height, s.radius)), [(20., 4.), (28., 6.), (32., 8.), (40., 8.), (48., 8.)], "{name}");
        let md = &t.size.md;
        assert_eq!((t.menu.row, t.menu.corner, t.radius.popup), (md.height, md.radius, md.radius + t.menu.inset), "{name}: menus");
        assert_eq!((t.list.row, t.list.row_radius, t.list.radius), (md.height, md.radius, md.radius + t.list.side + t.size.border), "{name}: dropdowns");
        assert_eq!((t.size.toolbar, t.tool.radius, t.tool.bar_radius), (md.height + 2. * t.tool.room, t.radius.sm, t.radius.sm + t.tool.room), "{name}: the toolbar");
        assert_eq!(t.radius.panel, md.radius + t.space.sm, "{name}: side panels");
        assert_eq!((t.size.rail, t.shell.rail_button), (md.height + 2. * t.space.sm, md.height), "{name}: the rail");
        assert_eq!((t.start.tile.folder_radius, t.start.tile.radius), (md.radius, md.radius + t.space.sm), "{name}: tiles without and with a picture");
        assert_eq!((t.modal.radius, t.notice.radius, t.form.radius), (t.radius.lg, t.radius.lg, t.radius.panel), "{name}: dialogs, messages, feature dialogs");
        assert_eq!((t.shell.tab.height, t.shell.tab.radius), (md.height, md.radius), "{name}: tabs");
        assert_eq!(t.dimension.radius, t.dimension.action_radius + (t.dimension.height - t.size.sm.height) / 2., "{name}: a dimension's field");
    }
}

/// On a part of the other brightness a sketch looks as in the other theme.
#[test]
fn the_other_ink_is_the_other_themes_own() {
    for (theme, other) in [("light", "dark"), ("dark", "light")] {
        let (ink, own) = (&shipped(theme).unwrap().view3d.other_ink, &shipped(other).unwrap().view3d);
        assert_eq!((&ink.sketch, &ink.dimension, &ink.tool), (&own.sketch, &own.dimension, &own.sketch_tool), "{theme}");
        assert_eq!((ink.hover, ink.selected, ink.chip, ink.rim), (own.highlight.hover, own.highlight.selected, own.highlight.chip, own.callout.rim), "{theme}");
    }
}

/// A drawn box of 20 px beside a name looks like a pill with a button's corner.
#[test]
fn small_marks_are_less_round_than_the_smallest_item() {
    for (name, _) in SHIPPED {
        let t = shipped(name).unwrap();
        assert!(t.radius.mark <= t.size.xs.radius && t.radius.mark <= 3., "{name}: {}", t.radius.mark);
    }
}

/// docs/THEMES.md, the page for whoever writes a theme, holds every key with what it does. UPDATE_DOCS=1 writes it.
#[test]
fn the_page_of_themes_lists_every_key() {
    let page = crate::page::page();
    let missing: Vec<_> = crate::listed().into_iter().filter(|l| l.says.is_empty() && !matches!(l.kind, crate::Kind::Follows | crate::Kind::Group)).map(|l| l.key).collect();
    assert!(missing.is_empty(), "these tokens need a `///` line that says what they do: {missing:#?}");
    let listed: std::collections::BTreeSet<_> = crate::listed().into_iter().map(|l| l.key).collect();
    let unlisted: Vec<_> = crate::parse::written("light").into_keys().filter(|k| !k.starts_with("palette.") && !k.starts_with("bridge") && !listed.contains(k)).collect();
    assert!(unlisted.is_empty(), "{unlisted:?}");
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/THEMES.md");
    if std::env::var_os("UPDATE_DOCS").is_some() {
        std::fs::write(file, &page).unwrap();
    }
    assert!(std::fs::read_to_string(file).unwrap_or_default().replace("\r\n", "\n") == page, "docs/THEMES.md is old: UPDATE_DOCS=1 cargo test -p noshape-theme");
}

mod own {
    use crate::{EXAMPLES, Mode, own, own_themes, shipped};
    use std::path::PathBuf;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[(&str, &str)]) -> Folder {
            let dir = std::env::temp_dir().join(format!("noshape-themes-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            for (file, text) in files {
                std::fs::write(dir.join(file), text).unwrap();
            }
            Folder(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// What is wrong with a theme that holds `text`.
    fn faults(name: &str, text: &str) -> String {
        let folder = Folder::new(name, &[("mine.toml", text)]);
        own(&folder.0, "mine.toml").unwrap().theme.err().map(|e| e.to_string()).unwrap_or_default()
    }

    #[test]
    fn a_theme_of_ones_own_changes_what_it_names_and_what_follows_from_it() {
        let folder = Folder::new("names", &[("sea.toml", "extends = \"dark\"\n[accent]\nfill = \"#2f7d6b\"\n"), ("deep.toml", "name = \"Deep\"\nextends = \"sea\"\n[radius]\nmd = 10\n"), EXAMPLES[0], ("notes.txt", "no theme")]);
        let all = own_themes(&folder.0);
        assert_eq!(all.iter().map(|t| (t.name.as_str(), t.id.as_str())).collect::<Vec<_>>(), [("Deep", "deep.toml"), ("My theme", "my-theme.toml"), ("sea", "sea.toml")]);
        let (deep, dark) = (all[0].theme.as_ref().unwrap(), shipped("dark").unwrap());
        assert_eq!((deep.mode, deep.accent.fill, deep.radius.md, deep.radius.sm), (Mode::Dark, crate::Color::parse("#2f7d6b").unwrap(), 10., dark.radius.sm));
        assert_eq!(deep.size.md.radius, 10., "a corner that refers to the changed one follows");
        assert_eq!(all[1].theme.as_ref().unwrap().mode, Mode::Light);
    }

    #[test]
    fn a_theme_that_changes_the_selected_fill_alone_keeps_it_under_the_pointer() {
        let read = |name: &str, text: &str| {
            let folder = Folder::new(name, &[("mine.toml", text)]);
            own(&folder.0, "mine.toml").unwrap().theme.unwrap().state
        };
        let alone = read("selected", "extends = \"dark\"\n[state]\nselected = \"#1f4d3a\"\n");
        assert_eq!(alone.selected_hover, alone.selected);
        let both = read("selected-hover", "extends = \"dark\"\n[state]\nselected = \"#1f4d3a\"\nselected-hover = \"#286349\"\n");
        assert_eq!(both.selected_hover, crate::Color::parse("#286349").unwrap());
        assert_eq!(read("neither", "extends = \"dark\"\n").selected_hover, shipped("dark").unwrap().state.selected_hover);
    }

    #[test]
    fn the_finished_themes_can_be_read() {
        let folder = Folder::new("finished", &EXAMPLES);
        let all = own_themes(&folder.0);
        assert_eq!(all.iter().map(|t| (t.name.as_str(), t.theme.as_ref().unwrap().mode)).collect::<Vec<_>>(), [("Midnight", Mode::Dark), ("My theme", Mode::Light), ("Sand", Mode::Light)]);
        for own in &all {
            let faint = crate::shortfalls(own.theme.as_ref().unwrap());
            assert!(faint.is_empty(), "{}: {faint:#?}", own.name);
        }
    }

    #[test]
    fn a_mistake_names_its_line_and_key_and_never_crashes() {
        assert_eq!(faults("value", "extends = \"light\"\n[text]\nprimary = \"blu\"\n"), "mine.toml:3: text.primary: there is no \"blu\" to refer to");
        assert_eq!(faults("key", "extends = \"light\"\n[text]\nprimry = \"#fff\"\n"), "mine.toml:3: text.primry: no such token (did you mean \"text.primary\"?)");
        assert_eq!(faults("size", "extends = \"light\"\n[font.size]\nbody = 0\n"), "mine.toml:3: font.size.body: 0 is out of range (6 to 64)");
        assert_eq!(faults("huge", "extends = \"light\"\n[radius]\nmd = 1e12\n"), "mine.toml:3: radius.md: 1000000000000 is out of range (0 to 2000)");
        assert!(faults("whole", "name = \"X\"\n").contains("extends = \"light\""), "it says how to begin");
        assert!(faults("classic", "extends = \"classic-light\"\n").contains("extends = \"light\""));
        assert!(faults("docked", "extends = \"light\"\n[panel]\nstyle = \"docked\"\n").contains("mine.toml:3: panel.style: must stay"));
        assert!(faults("circle", "extends = \"mine\"\n").contains("extends"));
        assert!(faults("broken", "extends = \"light\n").starts_with("mine.toml:1: "));
    }

    #[test]
    fn only_files_in_the_folder_are_read() {
        let folder = Folder::new("paths", &[("mine.toml", "extends = \"light\"\n")]);
        assert!(own(&folder.0, "mine.toml").is_some());
        for id in ["../mine.toml", "/etc/passwd", "mine", "none.toml", ""] {
            assert!(own(&folder.0, id).is_none(), "{id}");
        }
        std::fs::write(folder.0.join("bytes.toml"), [0xff, 0xfe, 0x00]).unwrap();
        assert!(own(&folder.0, "bytes.toml").unwrap().theme.unwrap_err().to_string().contains("plain text"));
    }
}
