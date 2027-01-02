# Noshape's design system (lead, 2026-12-23; the user's request)

**Behaves like Onshape, looks like Noshape.** Clicks, menus, shortcuts, focus, wording, dialog order, snapping and reach
stay exactly as they are. Shapes, colours, type, icons, spacing, shadows and the 3D view's look are ours: modern, calm,
soft floating surfaces, flat icons for flat things and two-tone ones for solids, light and dark. Everything about the look is data in a theme, never typed into a screen.

The user's two mockups (`/root/lead-scratch/design/mockup-light.png`, `mockup-dark.png`; 1600 x 1000 points at 2x) set the
direction, not the pixels. The user says they are rough: the view cube is bad and some icons are odd. What a mockup leaves
out (view cube arrows, the dialogs' help and preview controls, version history, …) stays in the app.

## Layers

| Crate | Holds | May use |
|---|---|---|
| `crates/theme` (`noshape-theme`) | tokens as plain data: types, the theme files, parsing, inheritance, checks. No GPUI | nothing of ours |
| `crates/ui` (`noshape-ui`) | the component library and the icons, on `gpui-kit` | theme |
| `crates/gallery` (`noshape-gallery`) | a window with every component in every state, every icon, the 3D colours | theme, ui |
| `scene`, `render` | read the 3D tokens from `noshape-theme` | theme |
| `app-core`, the studios | screens put together from `noshape-ui` | theme, ui |

Screens never use `gpui-component` directly: `noshape-ui` wraps it (text input, scrolling, popups) and feeds its theme from ours.

## Tokens

Theme files are TOML (`crates/theme/themes/*.toml`). A theme may extend another and then gives only what differs. An
unknown key, a missing reference or a bad value is an error that names the key and line. Three levels:

1. **Palette:** ramps (`grey.50` … `grey.900`, `blue`, `green`, `amber`, `red`, `purple`). Only roles refer to them.
2. **Roles:** what screens and components use, named for their purpose, never for a colour:
   - surfaces (`app`, `panel`, `raised`, `control`, `backdrop`), states (`hover`, `pressed`, `selected`, `related`),
     text (`primary`, `secondary`, `faint`, `on-accent`, `link`), icons (`primary`, `secondary`), `border`, `focus`,
     and `accent`, `success`, `warning`, `danger`, `info`, each with fill, text and outline;
   - **opacity** (`disabled`, `muted`, `ghost`, `backdrop`), **type** (families, sizes, weights, line heights),
     **space**, **radius**, **size** (control, row and toolbar heights, icon sizes, border widths), **shadow**, **motion**;
   - **view3d**: background, parts, edges, planes, sketch lines by state (under-defined, defined, in conflict, construction),
     dimensions, constraints, manipulators, axes, view cube, light and shadow strength, line widths, and hover / selected /
     hovered-while-selected for faces, edges, points, planes and regions.
3. **Component tokens:** only where a component differs from its roles, or for its shape: `panel.style` docked or floating,
   `boolean.style` checkbox or switch, `field.label` inline or stacked. What only one screen draws has a key in that screen's section
   (`modal`, `typing`, `preview`, `part-studio`, `view3d.…`) with Classic's exact value and, in the new look, a reference to a role or step.

Pick radii, snap distances, hover delays and drag thresholds are behaviour. They are not tokens and no theme changes them.
A colour the user picked (an appearance, a note's colour, the Graphics preferences) is data, not look: it stays as it is in every theme. Only
the Graphics preferences' defaults (`graphics_prefs::DEFAULTS`) are drawn in the theme's own sketch colours.

A token read costs no allocation and needs no `cx`. A theme change repaints everything at once, icons and the 3D view
included. In development builds, saving a theme file updates the running app. Parts that stay light in dark mode (a
drawing's sheet) use a scoped light theme. Users can add theme files of their own in the config folder.

**Contrast**, checked by a test for every shipped theme: text at least 4.5:1 on its surface, icons and control outlines that
carry meaning 3:1. Disabled items and an icon's pale secondary tone are exempt: the primary shape alone must say what the icon is. State is never shown by colour alone.

**States look different**, checked by a test for Light, Dark, Sand and Midnight (`crates/theme/src/apart.rs`): at rest,
hovered, selected, open, running, failing, hidden and greyed, each pair a user may have to tell apart, drawn on what it
stands on. The limits come from what an eye can see, never from the colours we happen to have. The distance is OKLab times
100. CSS Color 4 puts the smallest difference an eye sees, with both colours side by side, at 2 on that scale.
- Any two states of one thing: 3, half as much again, as they are seen apart or one after the other. That holds for what is
  selected and what is selected under the pointer, and for fills, lines and things in the 3D view alike.
- Selected and hovered: 4, twice the smallest, to be clear at a glance. The selected fill is made stronger for it, the
  hover stays light. A hidden edge has the same 4 from every colour a part can get by itself, and from a visible edge;
  it also has 1.2:1 on the part, or a distance of 12 (grey on the blue part).
- Two texts: 6, three times the smallest, as their strokes are thin.
- Contrast is WCAG's, as above: text 4.5:1, lines in the 3D view 3:1 on the background.

A colour that only just fails is changed, not the limit. A new state gets its pair in that test.

**3D highlights stay warm** (amber): under-defined sketch lines are blue, so a blue selection would be lost among them.

**Sketch ink follows what lies behind it**, not the theme: dark inks on a light part, light inks on a dark one, also in the
other theme; never light text with a dark outline on a light part (DECISIONS SKETCH-INK-BY-WHAT-LIES-BEHIND).

## Components

Button (primary, secondary, ghost, danger), icon button, split and group tool buttons, toolbar, text / number / quantity
field, selection field with chips, dropdown, segmented tabs, checkbox, switch, radio, slider, list and tree row, section
header, menu, context menu, popover, tooltip, dialog (feature and modal), floating panel, rail, tab bar, table, badge,
alert, toast, progress, scrollbar, splitter, empty state, colour swatch, shortcut chip.

Each has its states (idle, hover, pressed, focused, selected, disabled, error, busy where it applies), takes its look only
from tokens, keeps its Onshape behaviour, and is in the gallery and its picture test, light and dark.

**No dead space between neighbours** (user, 12-23). Items directly side by side or one below the other with no divider between them
(list and tree rows, menu items, tabs, toolbar and rail buttons, segmented choices, table rows, chips) leave no functional gap: the
space between their hover shapes is only visual. Each item's hit area reaches to the middle of the gap, and the first and last reach
the group's own edge; the hover, pressed and selected shape is drawn inset inside it. So a pointer moving along the group always has
exactly one item under it, and hover, click, right click, drag, drop and tooltip all use that same area. The components do this
themselves: a container never puts a plain `gap` or margin between such items. A divider or a real group break may be dead.

Dead on purpose are only these spaces: between two groups of tools (the new look draws a line there, Classic leaves the space empty); between a
heading, a header or a row of tabs and what stands under it; between two rows of a table with a line between them, also for the buttons in those
rows; between a list and the field or button it hangs from, and its scrollbar; between a card and the bars around it; around what the model itself places (the boxes of
dimensions, the signs of constraints, a polygon's arrows, the symbols on a sheet); and between the marks that fold code. The test that opens every
dialog, tool and menu of a studio looks for any other dead space, in both looks.

The same holds for the rows of a form (user, 01-02): switches, checkboxes, dropdowns and value, text and pick fields one below the other, in every
dialog and panel (the Configurations panel, feature dialogs, Preferences). Two neighbours share the space between them, each to its middle, also
where the kinds differ (a switch above a field). A click there does what a click on that row's control does (flips the switch, opens the dropdown,
puts the cursor in the field), and its hover and pointer shape show there too. Nothing moves and nothing is drawn larger: only the areas grow.
A row is everything that belongs to its control: the name beside or above it, and a sentence that explains this one control. Headings, dividers and
sentences about a whole group belong to no row and stay dead. A greyed control keeps its area and does nothing there; its neighbours don't take it over.

**Hover shapes never touch** (user, 12-24). The same neighbours always show a gap of 2 px between their hover, pressed and selected shapes
(token `item-gap`): a hovered row right above a selected one shows the panel between them. It is only drawn: each shape is inset by half of
it, the item's height and hit area stay whole, so there is still no dead space. Applies to rows, menu and dropdown items, tabs, toolbar, rail
and strip buttons, segmented choices, chips and cards; not to table rows and other items a divider separates.

**The list button** (user, 12-29). In the New look the rail's first button hides or shows the list beside it (features, instances, sheets); nothing
stands on the view's left edge. Its icon is one plain outline (a frame and its dividing line, no fill), the same whether the list is shown or hidden
(user, 12-30), and it is never drawn as selected. Tabs without a list don't have it. Classic keeps the split button on the view's edge.

**Text and shapes** (user, 12-28). A card's room (8 in a dialog, a side panel and the Measure panel; 4 in a menu or a list card) is for what has a
shape: fields, buttons, tabs, notes with a fill, and the lit part of a row. Bare text and icons stand one `text-inset` (8) further in, so a title, a field's name and the
text in a field or a lit row all start at one line. The shared parts do this (`form_label`, `modal_name`, `page_note`, `toggle`, `fold_row`, `measure_row`); a
screen never types it. Where a page already gives text and fills one start, it stays so.
- **A row whose text can be clicked** (a switch, a check box with its words, a group's header) is an item: as wide as its card allows, 32 high, corner 8,
  its text 8 inside and its switch 6 from the right end. It lights up over that whole shape, and the whole shape takes the click. A disabled one stays dark.
  In a panel with such rows every other name starts on the same line, 8 in, and a field beside its name ends where the lit rows, the
  buttons and the lines do, never at the switch (lead, 12-29).
  A name too long for its row takes a second line, and the row is then 40 high; it is never cut off.
  A deliberate difference from Onshape (lead, 12-28), where only the box and its words take the click: our switch stands at the row's right
  end, and no space between the words and the switch may be dead. What lights up and what takes the click are always the same area. Classic
  keeps Onshape's. The switch isn't in line with the fields and the × above it, and that is meant (lead, 12-29): it stands as far from the lit
  row's end as from its top.
  Every switch of a panel, dialog, box or page ends its row, never right after its name (user, 12-30); a page's row is
  as wide as its editors at most (`page_setting`). A list to pick several things from (the tools
  of a shortcut toolbar) keeps check boxes before its rows. A value of the same setting stands before
  it (`measure_switch`, `toggle_with_field`), an icon that says something about the setting after its name.
- **"?" and other buttons with only an icon** at a card's end are 32 px squares with a hover, their right edge in line with the fields (`help_mark`, `help_foot`). Every "?"
  opens our own user guide at its tool's section (`help_link` takes the section's name; a new tool gets a short
  section in our own words), and lights up like any button.
- No shape, control or text stands closer to its card's side than the card's room. The ruler tests check it on every screen they open (`Ruler::measure`).

**No divider next to a card** (user, 12-25). On the window's ground space alone separates: no line between cards, above a footer or under a
top bar, and never one that touches a card or runs along its edge. A divider lives inside one card, between two groups of its content, and
ends short of the card's edges on both sides, where the card's texts stand (`line_over`, `line_under`; `line_above`, `line_below` where Classic draws a line of its own colour). Beside the rail that is one inset,
12, for a panel's name, its fields and its texts (`panel_side`); only the fill of a row reaches past it. In the list
card beside the rail (Features, instances) everything as wide as the list shares the edge of the rows' fills on both sides, `shell.list-side`, 8: the
search field, the rows, the line between two lists and the rollback bar (the ruler tests check it). The card itself has no line around it, only its fill and shadow. Bars and footers of a page of cards have the ground's own colour, and every card
keeps the same distance to the window's edge on all sides that it reaches: `shell.side`, 12, in every window. A line stops short of any control that sits on
it (6 px on both sides), and runs through that control's middle; the control has a fill and an edge that show in light and dark.
**A table's lines end with the table** (user, 12-28), not with the panel: its title has no line (`table_name`), its first row draws the top one (`table_top`), and
nothing in a cell covers a line.

**Names beside fields** (user, 12-30 and 1-2). A name beside its field, dropdown, button or switch keeps at least `form.name-gap` (12) to it,
everywhere: a long name wraps or is cut before it eats into that room (`name_beside`, `label_row`, `table_setting`). A screen never types the
distance. The ruler tests measure it on every screen they open.
In a panel or a dialog of settings **the field or list beside a name is 45 % of the row** (`form.field-share`), so that all of them start in one line and
end in one. The name has the rest, ends in "…" where that is too little, and shows itself whole in a tooltip then (`setting_name` with a
`cut_name`, `setting_field`, `config_box_row`). Several things beside one name, as a field and its unit, share the 45 %. A switch ends its row and its
name has all the room before it. A field without a name beside it is as wide as the row. A dialog whose fields already line up keeps their width
(Standard content, the drawing dialogs). A value too long for its field ends in "…" too, until one types in the field.

**One size for the small parts.** An icon stands 6 px from its name to the eye (`icon_gap`), on toolbars, buttons and tabs alike; key chips
stand 4 px apart and 8 px after the text. Every dropdown is 32 px high like the buttons and fields beside it, with one arrow (`arrow_size`);
what folds a group or section has the same arrow, in the same size and stroke;
a split button's arrow is in the middle between the line and the button's edge (`split_arrow`, `split_box`). Every window, dialog and panel
closes with one cross (`close_mark`). An icon or a word that doesn't fit whole is left out, never cut.

**Rounding is a scale, and it stays small** (user, 12-25 and 12-26). Every corner comes from the theme's `[radius]`; a
component never brings a number of its own, and none is left to the UI library's defaults.
- **Items** take their size's step (next rule), and it stops at `md`: 4 at 20 px, 6 at 28, 8 from 32 up. A higher one keeps 8: a row with two
  lines or a picture, a folder's tile. Rounding never grows with the height without end. `full` is for round things.
- **A toolbar's buttons** (user, 12-28) are 6, though 32 high (`tool.radius`): many stand in one line, and 8 made each a pill. The room around them
  is 6 (`tool.room`), so the bar is 12 (`tool.bar-radius`). The same for every toolbar and for "Search tools…" on it.
- **Small marks** (user, 12-28): a drawn box of 20 px or less beside a name, as the two letters of a custom feature, is 3 (`radius.mark`,
  `mark_corner`), at every place it is shown. A button's or a menu's corner on it makes it look like a pill.
- **Concentric only where two rounded shapes stand close to each other at a corner**, 8 px of room or less: a menu or dropdown around its items,
  a segmented control around its tabs, a field around its chips, a toolbar around its buttons (6 + 6 = 12), a document's tile around its picture, a list's box
  around its "Add" button (8 + 4 = 12), the focus ring. There the outer radius is the inner one plus the room, a line between them included (a menu around `md` items: 8 + 4 = 12, a tile
  around its picture: 8 + 8 = 16), and the room is the same on all sides. Lying in something rounded, or having only text and an icon
  inside, is no reason for a bigger corner.
- **Dialogs and messages**, large and standing free, are `lg`, 12. A feature dialog and a side panel are 16: their rows and buttons stand 8 px from
  the corner.
- **The × that empties a field** (user, 12-28) is one component (`noshape_ui::field_x`). The whole square at the field's end, from line to line,
  takes the click; the pointer lights a square 2 px inside it, whose corners are the field's less what lies between (8 - 1 - 2 = 5).
- **No small icon button without room around it** (user, 12-28), anywhere. An icon that takes a click stands in a square as high as the row or
  field that holds it, at its end; the whole square takes the click, up to the row's edges, with no dead space beside it. The pointer
  lights a square 2 px inside the row's fill, its corners the fill's less those 2 px. A list row's button, such as its eye, is
  `noshape_ui::row_end` (or `crate::ui::row_eye`), a field's `noshape_ui::field_x`; one alone is an icon button of the five sizes. A bare
  icon with a click on it, or one lit by a square no larger than the icon, is a fault.
- **Nothing one clicks is drawn smaller than 20 × 20** (lead, 12-29): a split tool's or a field's arrow is 20 wide, a sign in a title stands in a
  20 px square, a checkbox in a list's row is ticked by the whole row. Only lines one drags may be thinner, and marks inside a row that is one
  click. The size test measures it on every screen; its few exceptions are named there.
- Joined parts (a split button's two halves) round only the outer corners, by the step of the whole.
- Tests hold it: such a wrapper's radius equals its item's plus the room, no item is rounder than `md`, and the guard refuses a typed-in radius.

**One focus ring** (user, 12-25). It is a wrapper too: 2 px of `border.focus` around the item, its rounding the item's plus the ring, drawn by one
component as a real outline. Never a shadow with a spread (its corners keep the item's rounding), never a border typed in by a screen.
It shows only when the keyboard moved the focus. After a click a button shows its pressed fill while its menu is open, and no ring.
A field one types in shows its focus on its own 1 px edge, which has the field's rounding.

**A menu stands 4 px from what opened it**, its edge in line with the button's edge; it never covers or touches the button.
With no room for all of it under or over the button it stands beside it, 4 px away. One that is too tall for the window scrolls.

**Where a dialog stands.** A feature dialog and what belongs to it (Insert variable, a file's flyout) stand in one place, beside the lists and under
the toolbar (`form.left`, `form.top`; `form_place_in_window` for one that hangs in the window). Whatever stands over the view ends with the lists,
the window's margin above the strip of tabs (`page_end`), and scrolls inside when it is too tall. A panel that opens over a bar or a strip of buttons covers all of it or stands clear
of it, never half (`cover`, `unless_covered`, `measure_hung`, `measure_low`). Behind a modal dialog the window is dimmed by `opacity.backdrop`.
A dialog that can stand over a page of its own colour (a Variable Studio's) has a modal's outline (`form_outline`): in dark its
shadow alone doesn't show there.

**Items come in five sizes** (user, 12-25). The same steps set the height, rounding, side room, text and icon size together, in the theme's
`[size]`. A component picks a step; it never has a height of its own, and there is no height between two steps.

| Step | Height | For |
|---|---|---|
| `xs` | 20 | key chips, badges, count marks |
| `sm` | 28 | table rows, chips in a field, small buttons inside a field or row |
| `md` | 32 | buttons, fields, dropdowns, menu and dropdown items, list and tree rows, tabs, tool and rail buttons |
| `lg` | 40 | rows with two lines or a picture, section and panel headers |
| `xl` | 48 | dialog headers, large tiles' foot |

- The same kind of item has the same step everywhere: a menu item is `md` in every menu, a list row is `md` in every list.
- A bar or box has no height of its own: it is its items plus the room around them (the toolbar: 32 + 2 x 6 = 44).
- Items side by side in one line share one step. Small marks (checkbox, radio, switch) have one size each, drawn in the middle of their row.
- Only content that wraps or is drawn to scale (notes, pictures, a drawing's own tables) has a free height.
- The guard counts typed-in heights as it does radii, and a gallery test measures every item: a height that is no step fails.

**One thing is drawn by one component** (user, 12-25). What appears in two places (the title bar with logo and name, a search field, a menu, a
panel's header, a row) is one component of `crates/ui`, never laid out again by a screen: the same sizes, room, text and place in every window.
The title bar: logo 22, 5 px, name; 40 px high (an `md` item and 4 px room above and below) in every window; the logo, the name, the
search field, the buttons and the Mac's window buttons all stand on its middle line, and it starts at the same x in every window.

**A shadow is never cut** (user, 12-25). It fades out fully on every side: nothing beside or below a card paints over it or clips it. The ground is
painted once, behind all cards; the strips and rooms between them have no fill, and a scrolling area leaves its cards' shadows room.

**Tooltips** (user, 12-25), one behaviour for all of them, in both looks. The first shows after the pointer has rested 400 ms on an item. While
one shows, and for 300 ms after it went, the next item's shows at once, in the same frame as the item's hover. Off the items it is gone at once.
No fade in, no fade out, never two, and never one of an item the pointer has already left. A longer help text unfolds later as in Onshape, at once.

**States switch at once** (user, 12-23). Hover, pressed, selected, focused and disabled looks change in the very next frame, on and off:
no fade, no colour or opacity transition, no sliding highlight, in the components and in the 3D view alike. The `[motion]` tokens are
only for things that must be seen moving (a toast, the camera, a spinner), never for a state, a tooltip or a menu.

A click target never gets smaller than it is today. Text fits in all of the app's languages.

## Icons

There are two kinds, and what an icon shows decides which one it is.

- **What is flat is drawn flat, in one tone** (user, 12-28: "sketch and other icons doing 2d stuff doesn't need to be 2 tone … they don't
  need to be 3d as well since they are literally 2d. For example for sketch just pen is enough"): sketch tools and constraints,
  curves made of lines alone, drawings, dimensions, sheets, pages, tables, text, signs, arrows and every plain action. Rules: "Flat icons".
- **What shows a body or its faces is a solid in two tones**: the features, sheet metal, mates, planes, hole diagrams, view cubes. Rules:
  "Solid icons". Their names are in `tools/icongen/solid.txt`; a test lets no other icon use the pale tone.

### Flat icons

- **One tone:** everything is primary. Only a state keeps its colour (an error's red mark, a check's green, the blue bar of a stack).
- **One line:** 2 units wide with round ends and joins, in every icon. Lines that belong together are parallel, and lines that meet share a point.
- **One corner:** a box is a line round 4 to 20 with corners of 2 on the middle of the line. A page, a table and a sheet have the same frame everywhere.
- **One dot:** a point one clicks is a filled dot of 2.25 radius, its middle on the line's middle.
- **One size:** the ink fills 3 to 21; round things may reach 2 to 22, a sign at a table's corner 22, a file type's letters 2 to 22.
- **1.5 of nothing** at least between two pieces that don't touch. A line cut open for a sign ends on a straight, never just round a corner.
- **A sign says the action:** plus, x, pen, arrow, eye or clock at the bottom right, the thing behind it cut open round it.
- Filled only where a shape is the thing itself (a drawing view, a triangle of a release, a bell) or a line would clot at 16 points.
- An icon says one thing in one sentence, and two tools with different meanings never have the same drawing; the same meaning has the same one.
- `tools/icongen/flat.py` draws them all from `flat_art.py`. Change the drawing there, never the file.

### Solid icons

- **The model is the fillet, chamfer and draft icon of the user's mockup** (user, 12-23): the block is one big, pale, solid
  shape that fills the icon, with soft corners; the changed part is one bold dark shape laid over it, with an even thin gap in the
  background's colour around it. Every feature icon (Part Studio, sheet metal, assembly) is built that way: big pale body, one bold
  dark piece, no thin outlines, no small bits. The tones are the mockup's too (secondary about #D1D1D1 in light, #5E5E61 in dark).
- **The dark piece of a feature icon is the operation** (user, 12-25): the material the tool takes away, adds or turns, as in fillet and
  chamfer; the pale body is what it works on, and nothing else is in the picture. Shell: the hollow inside, not the wall or the
  front face. Hole: the bore. Extrude: the material grown out of the profile. Before drawing, say it in one sentence.
- **One set, one hand:** every feature icon keeps fillet's and chamfer's block, corner radii, gap, view, size and weight. No odd
  mixture of roundings. A set goes to the user as a picture first and lands only after that.
- **A cut is sharp** (user, 12-25): where a gap divides a body, both sides keep sharp corners. Only a piece's own outer corners are
  round (by their angle, see below), and the gap is 1 unit all the way round.
- **A hole lies inside its face** (user, 12-25): the dark bore fills the round opening in the block's front face with an even gap and never
  runs over the block's top or side. Every edge of the depth we would see is drawn. Shell opens at the top, its depth up and to the left like every block; its back wall is a pale strip along the top.
- **Two tones, never a third** (user, 12-25; for solids only since 12-28): dark and pale. An axis or a mirror plane is a pale dashed line. Pieces that stand alone are
  round at every corner; a piece never looks cut off where nothing cuts it.
- **Edges line up:** the block's front face starts at 6.6, its depth is 3.6 (its cut corners lie on that line), so the kink of every cut, wall
  and slab stands at 6.6, right above the block's own edge.
- **A gap is 1 unit measured square to it** (user, 12-25), on a diagonal and along a wave too: cut with a band of constant width round one
  line, never with two shifted copies of it (a copy shifted by 1 leaves 0.7 on a diagonal). Measure it before showing a set.
- **A flat drawing of a 3D thing** (user, 12-26): shape, edge directions and kinks come from the real solid in the fillet icon's view; the outline round
  the dark piece is a flat stroke, 1 unit wide everywhere, never foreshortened. Edges that belong together are exactly parallel, a border round a dark piece
  is an even band on every side, slants included, and nested corners turn round one centre.
- **Balance of the block icons** (user, 12-26): the frame is 24 x 24, the drawing fills 3 to 21. The dark piece never fills the block: about half of it
  (the shell's walls are 2, its back wall 1: what lies at the back may be thinner). Every cut bends at the block's own kink. An arrow or line cut out of
  a dark piece is 1.5 wide, stands in the middle by eye and has 1.5 of room above and below. Sizes are neat numbers (1, 1.5, 2), never 1.6.
- **Rounding follows the corner's angle** (user, 12-25: one radius everywhere made a blob of the shell's narrow tip): every corner of a dark
  piece loses the same length of edge, 1.1 units, so its radius is 1.1 x tan(angle / 2), at least 0.42 and at most 1.6: 45 degrees 0.46, 90 degrees
  1.1, 135 degrees 1.6. A narrow corner stays nearly sharp, as the tips of the fillet icon do. Straight edge stays visible between two corners.
- **A gap's outer edge is concentric:** its radius is the dark one + 1. An inner bend has 1.1 on both edges. Where a gap runs out of the body or
  cuts right through it, both sides stay sharp.
- **Nothing looks missing** (user, 12-25): the pale body is a whole, believable thing (the rib's wall and floor, the revolve's ring), never a rest with torn ends.
- **Reviewed before the user sees it:** a picture of icons goes to the user only after the script and an independent reviewer, who didn't
  draw them, have passed it.
- **Linear pattern is one block cut in four** through the middle of its front face, the top left piece dark (user, 12-25).
- **Patterns: one dark, the rest pale,** shallow blocks with the fillet block's corners. The main thing of an icon stands on the left.
- **One view, the fillet icon's:** the block's front faces us, its depth runs up and to the left (2 to 2.5 units), so all sit beside Fillet,
  Chamfer and Draft, which stay as they are. Round bodies on a standing axis are seen slightly from above. Not the isometric
  hexagons of Shapr3D: other apps' icons are read for their idea, never for their shapes.
- Two tones with one meaning: **primary** is what the tool makes or changes, **secondary** is what was there before.
  Thin pale lines have the same tone as pale blocks (**secondary-line** is Classic's stronger one only).
- Its tones are fills, never shading. The secondary tone is pale and needs no 3:1; as a one-colour mask it keeps the
  same distance from the primary as on a panel.

### Both kinds

- Our own drawings on a 24-unit grid, shown at 16 to 24 points: simple silhouettes, readable at 16.
- Files hold roles (primary, secondary, secondary-line, accent, danger, warning, success, the three axes), never colours. A test enforces it.
- **Drawing one.** Main edges lie 3, 6, 9, 12, 15, 18 or 21 units in: whole pixels at 16 points. Bodies fill 3 to 21; circles
  and points may reach 2 to 22. Corners are 1.5 to 3 units round outside, 1 or less inside. Tones never touch: 1 unit of
  nothing between them. A cube is a part, a rhombus lying below it the sketch or plane it stands on.
- **Features** show the body in secondary and, in place on it, the face or shape they make in primary: a fillet is a block
  with one round corner. Deleting is an x beside the thing. Two tools that are neighbours must differ in silhouette at 16 points, not in a detail.
- New art goes to `icons/flat/<name>.svg` (`fill="var(--primary)"`) and shows only in the new look; what isn't drawn yet shows
  Classic's. Check it with `tools/icongen/sheet.py out.png [name …]`, at 1x too; `tools/icongen/toolbars.py folder` draws the real
  toolbars at 1x and 2x and names the neighbours that look most alike.
- Kept as they are: colour legends (`connectivity-analysis-*`, `dihedral-*`: they show the analysis' own colours), the logo and
  `tab-card-notch` (a cut in the page). Hatches and weld signs keep their geometry; only their colours are roles.
- File names stay as they are, so call sites don't change. Plain glyphs (chevron, search, close) may start from an MIT / ISC
  set, with its licence kept.
- Drawing symbols (hatches, welds, GD&T) follow their standards: their geometry stays, only their colours become roles.

## The 3D view

Soft light from the upper left, on neutral parts and the view cube alike, clean anti-aliased edges, a soft ground shadow, planes with rounded corners and a faint fill,
labels in the theme's font, and a new view cube (bevelled, evenly lit, readable labels, clear hover per face, edge and
corner) with today's hit zones, arrows and menu. What lights on the cube lies on its surface and follows its edges and
roundings, at any turn. Shadow and light have a switch in the graphics settings.
**Speed is a limit:** docs/PLAN.md 2.7's orbit target holds, at most 1 ms of GPU time more per frame on a Mac for the NIST
assembly, and what doesn't change between frames is cached.

Floating panels lie over a canvas that fills the window. The **free area** between them is today's graphics area: zoom to
fit, box selection, the view cube and the recordings' pixel positions refer to it.
The picture runs on past it, behind the cards: up under the toolbar, out to the window's sides, and down to the strip of
tabs (`app-core/src/picture_area.rs`). What shows between the cards takes the pointer too. The strip is the window's plain
ground over the whole width, with no line and no fill of its own, so tab names are never read against a model.

## Words

Labels, short tooltips, menu items and error messages are Onshape's, word for word. **Explanations are ours:** a tool's
description, a dialog's or a preference's explanation, help. Never copy or lightly rephrase a paragraph of Onshape's.

- One to three short plain sentences, at most 150 characters for a tool. The first says what the tool makes.
- Say what to select only where it isn't obvious; no lists of every option, no brackets, no jargon.
- Facts and names of options stay right: check them against the feature.
- The tools' descriptions are in `crates/app-core/src/tool_text.rs`, their translations in
  `crates/app/assets/i18n/own-<code>.tsv`. A test fails when a language misses one.

## Writing a screen

Take the component first; `crates/ui/src` has one file per kind (`button`, `field`, `form`, `menu`, `modal`, `page`, `pane`, `row`, `empty`, …).
Where a screen still lays something out itself, its numbers and colours come through these, never typed in. Each `own` is Classic's value: Classic
gets it back unchanged, the new look gets the theme's.

| For | Take |
|---|---|
| an item's height | `xs(own)` … `xl(own)`; `item_height(own)` picks the nearest step; it comes after the element's own `.h(…)` |
| a line of text, a width made for text | `text_line(own)`, `text_width(own)` |
| space between and inside | `spaced(own)`; at a side panel's or a feature dialog's side `panel_side(own)`, `side_room(own)` |
| a corner | `corner(own)`; `round()` for round things |
| an icon's or mark's size | `glyph_step(own)`, `dot(own)`, `length::glyph_…()` |
| a colour | `role::…()`, one function for each colour key of the theme |
| a line | `line_over`, `line_under`, `line_above`, `line_below`, `split_line`; `hairline()` for its width |
| a shadow | comes with the card or dialog; `shade(&…)` for one with a key of its own |
| a dialog | `modal_top`, `modal_foot`; a feature dialog `form_held` |
| the 3D view | `theme::view()`, the `[view3d]` tables |

A new key goes into both looks: Classic's exact value in `classic-light.toml` (and `classic-dark.toml` where that differs), a reference in `light.toml`,
a `///` line that says in plain words what it is for. `UPDATE_DOCS=1 cargo test -p noshape-theme` writes it into docs/THEMES.md.

## Getting there without two apps

- **One code path, two looks.** Today's look becomes the themes `classic-light` and `classic-dark`, the new one `light` and
  `dark`. Releases show Classic until the switch-over; `NOSHAPE_THEME=light|dark` shows the new one (`classic`: Classic). A migrated screen may
  differ from Classic by the nearest token, but nothing may look broken.
- **Old typed-in colours:** a screen that still types a colour gets the new one through the theme files' `[bridge-hex]` table, which says what each old colour becomes. Every other colour is a role (`noshape_ui::role`).
- **Guard:** a test counts typed-in colours, sizes, radii, shadows and opacities per crate outside `theme` and `ui`. The count
  may only fall (`crates/app/tests/style_guard.txt`; `LOWER_STYLE_GUARD=1` writes a lower one). A migrated crate is at zero and stays there.
  Not counted, each by name in the test: colours the user picks from, distances that are behaviour, and pictures computed from colours.
- **Behaviour check:** the ui-parity recordings compare state, not looks. A migrated screen passes the same ones in both themes.

## Order

1. Theme crate, Classic as theme files, the bridge, the guard; core components; the gallery; 24 icons as the pattern; the view cube.
2. The Part Studio screen as in the mockups (top bar, toolbar, rail, feature list, feature dialog, tabs, right strip), all its icons, the 3D look.
3. Sketching and every feature dialog; menus, tooltips and shared dialogs.
4. Assemblies, drawings, Variable and Feature Studios, history, releases, start page, Preferences; the remaining icons.
5. Switch-over: the new look for everyone. Classic, the bridge and the hex table are deleted.

The lead reviews at the end of each step, from whole-window pictures in light and dark. Steps land in small pieces on main.

## Who

- **design:** `theme`, `ui`, `gallery`, the guard, `app-core`'s widgets, then the screens.
- **look:** icons, the 3D view's look, the view cube.
- **psui, skasm:** behaviour as before; they build new UI from `noshape-ui` as soon as the component exists.
- **qa:** the recordings in the new theme, and speed.
- Work whose only aim is to match Onshape's *look* stops now. Which state shows (what is highlighted, when a tooltip or
  a note appears) is still behaviour.
