<!-- Written from crates/theme by `UPDATE_DOCS=1 cargo test -p noshape-theme`: don't edit by hand. -->

# Themes of your own

A theme is a text file that says which colours, corners, sizes, fonts and shadows Noshape draws with. Two finished ones, *Sand* and
*Midnight*, stand below to start from.

## Make one

1. In Preferences > Theming click "Open the folder for your own themes". While the folder is empty, Noshape puts three files there:
   `my-theme.toml`, a short one to fill in, and the finished `sand.toml` and `midnight.toml`.
2. Copy one, or change it in place, with any text editor. The file's name must end in `.toml`; the list shows its `name`.
3. Choose it in the same page's list and press "Save theme". Every open window shows it at once.
4. Go on editing: each time you save the file, the open app changes with it.

The smallest theme is three lines:

```toml
extends = "dark"
[accent]
fill = "#e0a03a"
```

## What to change first

- **One colour**: `accent.fill` is the colour of what is on or chosen; `accent.soft`, `accent.outline` and `accent.text` are its light
  ground, its line and its text. `state.selected`, `border.focus`, `text.link` and `icon.accent` have the same blue from the palette:
  name them too, as Sand does.
- **The whole mood**: the greys of the palette. Panels, lines, texts and icons all refer to them, so eleven lines change every screen.
- **Corners**: the five steps `radius.xs` to `radius.xl`. A menu around rounded items gets their corner and the room around them.
  No item is rounder than `radius.md`, however high it is.
- **Text**: `font.ui`, `font.mono` and the steps of `font.size`.
- **How roomy it is**: `size.md` is every button, field, menu item and row, `size.sm` the small ones; `space` is the room between them.
- **The 3D view**: `view3d.background`, `view3d.highlight` (hovered and selected), `view3d.sketch`, `view3d.plane`, `view3d.light`.
  A sketch colour someone picked in "Graphics preferences" wins over the theme's.
- **One screen only**: the sections further down, such as `menu`, `form` (the dialogs of features), `modal` (the other dialogs),
  `shell` (toolbar, tabs, side bars), `start` (the Documents page), `typing` (text fields, the code editor,
  scroll bars) or `dimension`. Name these last: they refer to the keys above and follow them.

## How values are written

- `extends = "light"` or `extends = "dark"` says which look it changes. Name only what you change; the rest stays, and follows: what
  refers to a colour you changed changes with it. A theme may also extend another file in the folder, by its name without `.toml`.
- **Colours** are `"#rrggbb"`, or another key's name (`"accent.fill"`, `"grey.200"` of the palette), with an opacity after a slash:
  `"accent.fill / 40%"`.
- **Numbers** are points (at 200 % two pixels each), or a sum of keys and numbers: `"radius.md + 4"`. They can't be negative; text is 6 to 64,
  a weight 100 to 900, an opacity 0 to 1.
- **Shadows** are lists of layers: `[{ y = 1, blur = 2, color = "black / 8%" }]`, each with `x`, `y`, `blur`, `spread` and `color`. `[]` is none.
- **Fonts** are lists of families, `["Inter"]`: the first one that is installed counts.
- A key is written with its section in front, `accent.fill = "#2f7d6b"` at the top of the file, or under a line `[accent]` without it.
- Pick distances, hover delays and where a drag starts are behaviour, not look: no theme changes them.

## When something is wrong

- A mistake never closes the app: the last good look stays, and the page and the bell say which file, line and key, as in
  `my-theme.toml:7: text.primary: there is no "blu" to refer to`.
- A key that doesn't exist is a mistake as well, with the nearest one there is as a guess.
- Text should stand out from its ground at least 4.5 to 1, icons and lines that say something 3 to 1. Sand and Midnight keep to that;
  Noshape doesn't stop a theme that doesn't.
- `NOSHAPE_THEME`, when it is set, wins over the choice in Preferences.
- Agents choose a theme with the op `ui_preferences` and `{"look": "sand.toml"}`; its reply lists the themes and what is wrong with them.

## A file to start from

`my-theme.toml`:

```toml
# A theme of your own: name only what you change, everything else stays as in the theme it extends.
# Save this file and the open app shows it at once. A mistake is reported with its line and key, and the last good look stays.
# Every key and what it does: docs/THEMES.md.
name = "My theme"
extends = "light"     # or "dark"

# Colours are "#rrggbb", or another key's name, with an opacity if you like: "accent.fill / 40%".
[accent]
fill = "#2f7d6b"

# Corners, in points. What wraps a shape follows by itself.
[radius]
sm = 6
md = 8
lg = 12

# The first font that is installed counts.
#[font]
#ui = ["Inter"]
```

## Sand, a finished light theme

`sand.toml`:

```toml
# Sand: a light theme with warm greys and a teal accent. Finished: use it as it is, or change it.
# It names three things: the greys everything is made of, the accent, and where the accent marks what is chosen.
name = "Sand"
extends = "light"

# The greys of Light under their own names, warmer. Panels, lines, texts and icons refer to them and follow.
[palette]
white = "#fffdf9"
grey.50 = "#faf7f1"
grey.100 = "#f4f0e8"
grey.150 = "#ece6db"
grey.200 = "#e2dbcd"
grey.300 = "#d2c9b8"
grey.500 = "#857d6f"
grey.600 = "#575043"
grey.700 = "#48423a"
grey.800 = "#3d3830"
grey.900 = "#2b2721"
# New names, for the accent below.
teal.50 = "#e3f0ed"
teal.100 = "#c8e6df"
teal.150 = "#b8ded6"
teal.200 = "#acd3cb"
teal.500 = "#1f7d72"
teal.600 = "#196a60"
teal.800 = "#124c45"

[accent]
fill = "teal.500"
soft = "teal.50"
outline = "teal.200"
text = "teal.800"

# What is chosen, what a hovered row belongs to, the frame around a focused field, links.
[state]
selected = "teal.100"
selected-hover = "teal.150"
related = "#d9f0eb"

[border]
focus = "teal.500"

[text]
selected = "teal.800"
link = "teal.600"

[icon]
accent = "teal.500"

# In the 3D view, a dialog's arrows that have nothing to drag: a little darker, to be seen on the warm ground.
[view3d.handle.quiet]
outline = "grey.500"

# The name of a hidden row that fails, which has to be read on a selected one too.
[assembly]
failed-hidden = "#86443f"
```

## Midnight, a finished dark theme

`midnight.toml`:

```toml
# Midnight: a dark theme in deep blue with a violet accent, small corners and flat panels. Finished: use it as it is, or change it.
name = "Midnight"
extends = "dark"

# The greys of Dark under their own names, bluer: 900 is behind everything, 850 the panels, 800 menus and fields, 700 the lines.
[palette]
grey.50 = "#f6f8fc"
grey.100 = "#e6eaf3"
grey.150 = "#d7ddea"
grey.200 = "#bfc7d9"
grey.300 = "#b4bdd1"
grey.400 = "#a3aec7"
grey.500 = "#6f7b98"
grey.600 = "#46516b"
grey.700 = "#303a52"
grey.800 = "#222b40"
grey.850 = "#192033"
grey.900 = "#0f1524"
# New names, for the accent below.
violet.200 = "#cfc3fb"
violet.400 = "#a18bf5"
violet.700 = "#54468f"
violet.800 = "#3c3475"
violet.850 = "#322b5f"
violet.900 = "#2c2750"

[accent]
fill = "violet.400"
soft = "violet.900"
outline = "violet.700"
text = "violet.200"

[state]
selected = "violet.850"
selected-hover = "violet.800"
related = "violet.400 / 16%"

[border]
focus = "violet.400"

[text]
selected = "violet.200"
link = "violet.200"

[icon]
accent = "violet.400"

# The steps of rounding. A menu's own corner is its row's corner and the room around it, so it follows.
[radius]
xs = 2
sm = 3
md = 4
lg = 6
xl = 8
mark = 2

# One thin shadow under what floats; the line around it does the rest.
[shadow]
control = [{ y = 1, blur = 1, color = "black / 35%" }]
panel = []
popup = [{ y = 4, blur = 12, color = "black / 45%" }]
dialog = [{ y = 8, blur = 32, color = "black / 55%" }]

# The name of a hidden row that fails, which has to be read on a selected one too.
[assembly]
failed-hidden = "#d9a09c"
```

## Palette

The colours the other keys refer to. Change one here and everything drawn with it follows; you can add names of your own.

| Key | Light | Dark |
|---|---|---|
| `palette.amber.200` | `#f0d49a` | `#f0ce8a` |
| `palette.amber.400` |  | `#e0a03a` |
| `palette.amber.50` | `#fdf3df` |  |
| `palette.amber.600` | `#b26a00` |  |
| `palette.amber.700` |  | `#7a571f` |
| `palette.amber.800` | `#7d4a00` |  |
| `palette.amber.900` |  | `#3a2d17` |
| `palette.black` | `#000000` |  |
| `palette.blue.100` | `#d4e2fa` |  |
| `palette.blue.150` | `#c4d8fd` |  |
| `palette.blue.200` | `#c0d0ec` | `#aac4f3` |
| `palette.blue.400` |  | `#6c97e6` |
| `palette.blue.50` | `#e9eef7` |  |
| `palette.blue.500` | `#4474c9` |  |
| `palette.blue.600` | `#2f5cad` |  |
| `palette.blue.700` |  | `#3c5a92` |
| `palette.blue.800` | `#1d3f75` | `#213a69` |
| `palette.blue.850` |  | `#1e3256` |
| `palette.blue.900` |  | `#25314a` |
| `palette.green.200` | `#b3dcc0` | `#9bd9b1` |
| `palette.green.400` |  | `#4fb477` |
| `palette.green.50` | `#e6f4ea` |  |
| `palette.green.600` | `#23824a` |  |
| `palette.green.700` |  | `#2f6b47` |
| `palette.green.800` | `#17613a` |  |
| `palette.green.900` |  | `#1c3627` |
| `palette.grey.100` | `#f3f3f4` | `#ededef` |
| `palette.grey.150` | `#ececee` | `#e0e0e3` |
| `palette.grey.200` | `#e3e3e6` | `#c9c9ce` |
| `palette.grey.300` | `#d3d3d8` | `#b4b4ba` |
| `palette.grey.400` |  | `#a4a4ac` |
| `palette.grey.50` | `#f8f8f9` | `#fafafa` |
| `palette.grey.500` | `#86868d` | `#7e7e86` |
| `palette.grey.600` | `#5c5c62` | `#4d4d54` |
| `palette.grey.700` | `#4c4c52` | `#38383d` |
| `palette.grey.800` | `#3e3e43` | `#2c2c30` |
| `palette.grey.850` |  | `#232326` |
| `palette.grey.900` | `#29292d` | `#161618` |
| `palette.purple.600` | `#7a4bc2` | `#b392ec` |
| `palette.red.200` | `#f0bebb` | `#f5b3af` |
| `palette.red.400` |  | `#ea6a64` |
| `palette.red.50` | `#fcebea` |  |
| `palette.red.600` | `#cf3f3a` |  |
| `palette.red.700` |  | `#8a3b38` |
| `palette.red.800` | `#a12622` |  |
| `palette.red.900` |  | `#422221` |
| `palette.white` | `#ffffff` |  |

## Every key

Dark is empty where it is as in Light.

### The theme

| Key | What it does | Light | Dark |
|---|---|---|---|
| `name` | Shown where themes are chosen. | `Light` | `Dark` |
| `mode` | Whether it is a light or a dark theme: what stays light in a dark one, and which drawn art fits. One of `"light"`, `"dark"`. | `light` | `dark` |

### surface

| Key | What it does | Light | Dark |
|---|---|---|---|
| `surface.app` | The window behind everything. | `grey.100` | `grey.900` |
| `surface.panel` | Panels, toolbars, feature dialogs. | `white` | `grey.850` |
| `surface.raised` | Menus, popovers, modal dialogs. | `white` | `grey.800` |
| `surface.control` | Fields, dropdowns, the track of segmented tabs. | `grey.100` | `grey.800` |
| `surface.band` | The head of a table or of a group of rows. | `surface.control` |  |
| `surface.well` | A box set into a panel: a picture's ground, a list's empty part. | `surface.control` |  |
| `surface.quiet` | A page's ground beside its cards, a field that can only be read. | `surface.control` |  |
| `surface.tooltip` | The fill of tooltips. | `surface.raised` |  |
| `surface.backdrop` | Over the window behind a modal dialog. | `black / opacity.backdrop` |  |
| `surface.switched` | A button that is switched on. | `accent.soft` |  |
| `surface.picking` | A field that takes what is picked next. | `accent.soft` |  |
| `surface.strip` | The strip with a table's row and column names. | `surface.control` |  |
| `surface.bar` | The bar at the top of a drawing's panel. | `surface.control` |  |
| `surface.group` | The head of a group in a long list. | `surface.control` |  |
| `surface.choice` | A row under the pointer in the lists of the Release and Export forms. | `surface.control` |  |
| `surface.tool-on` | A tool that is switched on in a drawing's panel. | `surface.control` |  |
| `surface.callout` | The box with a hint at the top of a drawing's panel. | `accent.soft` |  |
| `surface.chip` | The name tag of what was picked in a drawing's form. | `accent.soft` |  |
| `surface.info` | A box that explains something. | `accent.soft` |  |
| `surface.next` | The line of a drawing's panel that says what to pick next. | `accent.soft` |  |
| `surface.stripe` | Every second row of a long table, and the ground of a list of pages. | `surface.panel` |  |
| `surface.drop` | The fill of a mark that shows where a dragged row goes. | `accent.soft` |  |
| `surface.picked` | A small toggle that is on. | `border.subtle` |  |
| `surface.veil` | Over what can't be used for the moment. | `surface.panel / 75%` |  |
| `surface.search` | The search field in the middle of the title bar. | `surface.control` |  |
| `surface.shade` | Laid over the window behind the sheet of shortcuts. | `black / 20%` |  |
| `surface.table-head` | The head of a table that is edited cell by cell. | `surface.control` |  |
| `surface.table-head-on` | The head above the cell being edited. | `grey.200` |  |
| `surface.cell` | A cell of such a table. | `surface.panel` |  |
| `surface.query` | The list in a tool's panel that takes the next pick. | `accent.soft` |  |
| `surface.title-bar` | The title bar of a window beside the main one. | `surface.control` |  |
| `surface.tab` | A document tab that isn't open. | `surface.control` |  |
| `surface.tab-bar` | Behind the document tabs. | `surface.app` |  |

### state

Fills laid on a surface.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `state.hover` | While the pointer is on it. | `black / 5%` | `white / 6%` |
| `state.pressed` | While pressed. | `black / 9%` | `white / 11%` |
| `state.selected` | While selected. | `blue.100` | `blue.850` |
| `state.selected-hover` | A selected one under the pointer. | `blue.150` | `blue.800` |
| `state.related` | Belongs to the selected item: the sketch of a selected extrude. | `#e3ecfc` | `#4a86ff / 14%` |
| `state.sunken` | The shade inside a button that is pressed in. | `white / 0%` |  |

### text

| Key | What it does | Light | Dark |
|---|---|---|---|
| `text.primary` | Everything that is read first. | `grey.900` | `grey.100` |
| `text.secondary` | Notes, units, labels beside a value. | `grey.700` | `grey.300` |
| `text.faint` | Placeholders, counts, rolled-back features. | `grey.600` | `grey.400` |
| `text.label` | The name of a setting, a dialog's explanations. | `text.secondary` |  |
| `text.hint` | A field's hint, a small mark beside a text. | `text.faint` |  |
| `text.quiet` | Units, dates and other words that stand back. | `text.faint` |  |
| `text.on-accent` | On `accent.fill` and the other solid tones. | `white` | `grey.900` |
| `text.selected` | On `state.selected`. | `blue.800` | `blue.200` |
| `text.link` | What opens something when clicked. | `blue.600` | `blue.200` |
| `text.action` | Text that does something: "Learn more", a name that opens a list. | `accent.text` |  |
| `text.invalid` | What is wrong with a value, beside its field. | `danger.text` |  |
| `text.mark` | A dropdown's arrow, a slider's track, a short line between two fields. | `text.faint` |  |
| `text.strong` | Text at full strength: what was typed, and the arrow beside it. | `text.primary` |  |
| `text.refused` | The cross on a value that is refused. | `danger.text` |  |
| `text.missing` | What an export still needs, and the outline of its field. | `danger.text` |  |
| `text.caption` | The line under a preview, and the signs of the drawing's panels. | `text.secondary` |  |
| `text.sign` | The small signs between a drawing panel's rows. | `text.faint` |  |
| `text.info` | The text in a box that explains something. | `accent.text` |  |
| `text.rounding` | The small signs for a value's precision and tolerance. | `accent.fill` |  |
| `text.heading` | The name of a drawing panel's table and what it holds. | `text.secondary` |  |
| `text.unit` | A unit or a remark beside a value. | `text.faint` |  |
| `text.sample` | A sample of the text a sketch will hold. | `text.secondary` |  |
| `text.rolled-back` | The name of a feature below the rollback bar. | `text.faint` |  |
| `text.emphasis` | The open tab's name and other words that stand out. | `accent.fill` |  |

### icon

What an icon file's roles are drawn in.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `icon.primary` | What the tool makes or changes. | `grey.900` | `grey.100` |
| `icon.secondary` | What was there before. | `#d1d1d1` | `#5e5e61` |
| `icon.secondary-line` | The same for thin lines: the same tone in the new look, a stronger one in Classic. | `icon.secondary` |  |
| `icon.quiet` | One quiet glyph or bar on its own: an empty page's art, a workflow's links, a scrollbar under the pointer. | `#a6a6ab` | `#808086` |
| `icon.accent` | A part that stands out. | `blue.500` | `blue.400` |
| `icon.success` | A tick or another good sign. | `success.fill` |  |
| `icon.warning` | A warning sign. | `warning.fill` |  |
| `icon.danger` | A fault, or something that deletes. | `danger.fill` |  |
| `icon.axis-x` | The X axis. | `view3d.axis.x` |  |
| `icon.axis-y` | The Y axis. | `view3d.axis.y` |  |
| `icon.axis-z` | The Z axis. | `view3d.axis.z` |  |
| `icon.help` | The "?" at the foot of a dialog or panel; the new look has one grey for all of them. | `form.foot.help` |  |
| `icon.help-strong` | The same where Classic has a darker one. | `form.foot.help` |  |
| `icon.help-soft` | Where Classic has a lighter one. | `form.foot.help` |  |
| `icon.help-faint` | Where Classic has its lightest. | `form.foot.help` |  |
| `icon.faint` | A small arrow or cross that stands back: a folded group's, a field's clear button. | `text.faint` |  |
| `icon.art` | The drawing on an empty page. | `surface.control` |  |

### border

| Key | What it does | Light | Dark |
|---|---|---|---|
| `border.subtle` | Dividers and panel outlines. | `grey.150` | `grey.700` |
| `border.control` | A control's outline, where it says that something is a control. | `grey.500` |  |
| `border.field` | Around a field or a table. | `border.subtle` |  |
| `border.divider` | Between the parts of a dialog. | `border.subtle` |  |
| `border.frame` | Around a box that holds a list. | `border.subtle` |  |
| `border.focus` | With the keyboard's focus. | `blue.500` | `blue.400` |
| `border.rule` | The line under a dialog's head and above its buttons. | `border.subtle` |  |
| `border.pane` | The line beside a dialog's list of folders, and a small label's fill. | `border.subtle` |  |
| `border.strong` | Around a box that has to stand out from its panel. | `text.faint` |  |
| `border.related` | Round what belongs to the thing under the pointer. | `accent.outline` |  |
| `border.editing` | Round what is being edited in place, and beside warnings that stay. | `warning.fill` |  |
| `border.switched` | Around a drawing panel's button that is switched on. | `text.faint` |  |
| `border.picked` | Around a list of what has been picked in the view. | `border.control` |  |
| `border.search` | Around a search field that is joined to its list. | `border.control` |  |
| `border.info` | Around a box that explains something. | `accent.outline` |  |
| `border.warning` | Around a box that warns, and what is out of date. | `warning.outline` |  |
| `border.pane-active` | Around the active part of a drawing's panel, and its title. | `accent.fill` |  |
| `border.tick` | Around and in a tick box that is on. | `accent.fill` |  |
| `border.swatch` | Around a colour that can be picked, and a box with a list of settings. | `border.control` |  |
| `border.row` | Between the rows of a table in a drawing's panel. | `border.subtle` |  |
| `border.tick-off` | Around a tick box that is off. | `border.control` |  |
| `border.ruler` | Around the drawing editor's rulers. | `text.secondary` |  |
| `border.sample` | Around the sample of a text. | `border.control` |  |

### action

The main button, and whatever is switched on.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `action.fill` | Background. | `grey.900` | `grey.100` |
| `action.hover` | While the pointer is on it. | `grey.800` | `grey.200` |
| `action.pressed` | While pressed. | `grey.700` | `grey.300` |
| `action.text` | Text. | `white` | `grey.900` |
| `action.hover-dark` | The card about an update: its main button under the pointer. | `action.hover` |  |
| `action.disabled` | The same button while it can't be used. | `accent.outline` |  |
| `action.disabled-text` | Its text then. | `surface.panel` |  |

### accent

| Key | What it does | Light | Dark |
|---|---|---|---|
| `accent.fill` | A solid badge or button; text on it is `text.on-accent`. | `blue.500` | `blue.400` |
| `accent.soft` | An alert's or chip's background. | `blue.50` | `blue.900` |
| `accent.outline` | Outline. | `blue.200` | `blue.700` |
| `accent.text` | On `soft` and on panels. | `blue.800` | `blue.200` |

### success

| Key | What it does | Light | Dark |
|---|---|---|---|
| `success.fill` | A solid badge or button; text on it is `text.on-accent`. | `green.600` | `green.400` |
| `success.soft` | An alert's or chip's background. | `green.50` | `green.900` |
| `success.outline` | Outline. | `green.200` | `green.700` |
| `success.text` | On `soft` and on panels. | `green.800` | `green.200` |

### warning

| Key | What it does | Light | Dark |
|---|---|---|---|
| `warning.fill` | A solid badge or button; text on it is `text.on-accent`. | `amber.600` | `amber.400` |
| `warning.soft` | An alert's or chip's background. | `amber.50` | `amber.900` |
| `warning.outline` | Outline. | `amber.200` | `amber.700` |
| `warning.text` | On `soft` and on panels. | `amber.800` | `amber.200` |

### danger

| Key | What it does | Light | Dark |
|---|---|---|---|
| `danger.fill` | A solid badge or button; text on it is `text.on-accent`. | `red.600` | `red.400` |
| `danger.soft` | An alert's or chip's background. | `red.50` | `red.900` |
| `danger.outline` | Outline. | `red.200` | `red.700` |
| `danger.text` | On `soft` and on panels. | `red.800` | `red.200` |

### info

| Key | What it does | Light | Dark |
|---|---|---|---|
| `info.fill` | A solid badge or button; text on it is `text.on-accent`. | `accent.fill` |  |
| `info.soft` | An alert's or chip's background. | `accent.soft` |  |
| `info.outline` | Outline. | `accent.outline` |  |
| `info.text` | On `soft` and on panels. | `accent.text` |  |

### opacity

| Key | What it does | Light | Dark |
|---|---|---|---|
| `opacity.disabled` | An icon or a control that can't be used. | `0.4` |  |
| `opacity.label` | Text, or a control with a label, that can't be used: it can still be read. | `0.64` |  |
| `opacity.muted` | Something hidden or suppressed that is still listed. | `0.6` |  |
| `opacity.ghost` | An item being dragged. | `0.5` |  |
| `opacity.soft` | A chip's fill, made from the colour it stands for. | `0.22` | `0.28` |
| `opacity.backdrop` | What lies over the window behind a modal dialog. | `0.32` | `0.55` |

### font

| Key | What it does | Light | Dark |
|---|---|---|---|
| `font.ui` | Families in order: the first that has the character. | `DM Sans` |  |
| `font.mono` | The same for measured values and code. | `Inconsolata` |  |

### font.size

In points.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `font.size.caption` | Notes, badges, a shortcut's keys. | `11` |  |
| `font.size.label` | Labels and small buttons. | `12` |  |
| `font.size.body` | All other text. | `13` |  |
| `font.size.title` | A dialog's or panel's title. | `14` |  |
| `font.size.heading` | A page's heading. | `18` |  |
| `font.size.library` | What the widget library counts its own steps from. | `14` |  |

### font.weight

| Key | What it does | Light | Dark |
|---|---|---|---|
| `font.weight.regular` | All other text. | `400` |  |
| `font.weight.medium` | Labels, buttons, titles. | `500` |  |
| `font.weight.bold` | Headings. | `600` |  |

### font.line

Line heights, as a multiple of the font size.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `font.line.tight` | One line in a control. | `1.2` |  |
| `font.line.normal` | Text of several lines. | `1.4` |  |

### space

| Key | What it does | Light | Dark |
|---|---|---|---|
| `space.xxs` | Between the shapes of neighbours. | `2` |  |
| `space.xs` | Between an icon and its name in small places; around the rows of a menu. | `4` |  |
| `space.sm` | Between the parts of one control, and between settings. | `8` |  |
| `space.md` | At the sides of a panel's rows. | `12` |  |
| `space.lg` | At the sides of a dialog. | `16` |  |
| `space.xl` | Between the sections of a page. | `24` |  |

### radius

The rounding's steps; what wraps an item adds its room (`radius.md + menu.inset`).

| Key | What it does | Light | Dark |
|---|---|---|---|
| `radius.xs` | Items of the size `size.xs`. | `4` |  |
| `radius.sm` | Items of the size `size.sm`. | `6` |  |
| `radius.md` | Items of the size `size.md`. | `8` |  |
| `radius.lg` | Messages. Items stay at `radius.md`, however high they are. | `12` |  |
| `radius.xl` | Tiles with a rounded picture in them. | `16` |  |
| `radius.full` | Round things. | `999` |  |
| `radius.library` | What the widget library rounds by itself. | `radius.control` |  |
| `radius.library-lg` | Its larger corners. | `radius.popup` |  |
| `radius.mark` | Small marks beside a name, 20 px and less: a custom feature's initials. | `3` |  |
| `radius.small` | Checkboxes, chips, badges. | `radius.sm` |  |
| `radius.control` | Buttons, fields, rows. | `radius.md` |  |
| `radius.least` | The least a control's corner measures where the screen names its own. | `radius.md` |  |
| `radius.popup` | Menus, popovers, tooltips. | `radius.md + menu.inset` |  |
| `radius.panel` | Floating panels and dialogs. | `radius.md + space.sm` |  |

### size.xs

Key chips, badges, count marks. One size of an item: height, rounding, side room, text and icon go together.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `size.xs.height` | Height. | `20` |  |
| `size.xs.radius` | Corner radius. | `radius.xs` |  |
| `size.xs.side` | Room at the sides. | `6` |  |
| `size.xs.text` | Text size. | `font.size.caption` |  |
| `size.xs.icon` | Icon size. | `12` |  |

### size.sm

Table rows, chips in a field, small buttons inside a field or row. One size of an item: height, rounding, side room, text and icon go together.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `size.sm.height` | Height. | `28` |  |
| `size.sm.radius` | Corner radius. | `radius.sm` |  |
| `size.sm.side` | Room at the sides. | `8` |  |
| `size.sm.text` | Text size. | `font.size.label` |  |
| `size.sm.icon` | Icon size. | `14` |  |

### size.md

Buttons, fields, dropdowns, menu items, list and tree rows, tabs, tool and rail buttons. One size of an item: height, rounding, side room, text and icon go together.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `size.md.height` | Height. | `32` |  |
| `size.md.radius` | Corner radius. | `radius.md` |  |
| `size.md.side` | Room at the sides. | `10` |  |
| `size.md.text` | Text size. | `font.size.body` |  |
| `size.md.icon` | Icon size. | `18` |  |

### size.lg

Rows with two lines or a picture, section and panel headers. One size of an item: height, rounding, side room, text and icon go together.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `size.lg.height` | Height. | `40` |  |
| `size.lg.radius` | Corner radius. | `radius.md` |  |
| `size.lg.side` | Room at the sides. | `12` |  |
| `size.lg.text` | Text size. | `font.size.body` |  |
| `size.lg.icon` | Icon size. | `18` |  |

### size.xl

Dialog headers, large tiles' foot. One size of an item: height, rounding, side room, text and icon go together.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `size.xl.height` | Height. | `48` |  |
| `size.xl.radius` | Corner radius. | `radius.md` |  |
| `size.xl.side` | Room at the sides. | `16` |  |
| `size.xl.text` | Text size. | `font.size.title` |  |
| `size.xl.icon` | Icon size. | `18` |  |

### size

| Key | What it does | Light | Dark |
|---|---|---|---|
| `size.control` | A button's or field's height. | `size.md.height` |  |
| `size.control-small` | The same for small ones. | `size.sm.height` |  |
| `size.row` | Row height. | `size.md.height` |  |
| `size.toolbar` | The toolbar's height. | `size.md.height + tool.room + tool.room` |  |
| `size.rail` | The width of the strips of buttons at the window's sides. | `size.md.height + space.sm + space.sm` |  |
| `size.icon-small` | An icon in a field or row. | `size.sm.icon` |  |
| `size.icon` | Icon size. | `size.md.icon` |  |
| `size.icon-tool` | A tool's icon in the toolbar. | `24` |  |
| `size.border` | Outline width. | `1` |  |
| `size.border-strong` | The thick line under the tab in use, and where something dragged goes. | `2` |  |
| `size.focus-ring` | Focus: ring width. | `2` |  |
| `size.item-gap` | Between the hover, pressed and selected shapes of neighbours; only drawn, their hit areas meet. | `2` |  |
| `size.border-chosen` | Under the tab in use of a dialog that is a page of its own. | `size.border-strong` |  |
| `size.border-crossed` | The line through a colour that is off. | `size.border-strong` |  |

### width

How wide things are that many places share, in points.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `width.slot-sm` | The column of a list's tick, arrow or cross. | `20` |  |
| `width.slot-md` | The same column where the sign is a small button. | `24` |  |
| `width.slot-lg` | The same column where the sign stands with room on both sides. | `28` |  |
| `width.field-xs` | A field for a number of two or three digits. | `60` |  |
| `width.field-sm` | A field for a number with its unit. | `80` |  |
| `width.field-md` | A field for a longer number, and a short dropdown. | `100` |  |
| `width.field-lg` | A field for a word, and a dropdown. | `120` |  |
| `width.field-xl` | A field for a few words. | `150` |  |
| `width.field-wide` | A field that stands by itself in a small dialog: a name. | `220` |  |
| `width.setting` | A dropdown at the end of a setting's line. | `130` |  |
| `width.label-sm` | The names at the left of a dialog's settings: short ones. | `90` |  |
| `width.label-md` | Such names in one or two words. | `100` |  |
| `width.label-lg` | Such names in several words. | `120` |  |
| `width.column` | A column of a table the user fills in. | `140` |  |
| `width.pane` | A list that opens beside a dialog, a dialog's left side, a small dialog. | `300` |  |
| `width.slot-xs` | The column of a small arrow alone. | `12` |  |
| `width.popup` | A menu of long names, a small panel over the view. | `250` |  |
| `width.panel` | A panel that hangs from a button: notifications, the advanced search. | `360` |  |
| `width.form` | The left part of a release's page: its fields. | `380` |  |
| `width.panel-wide` | A panel of tables: mass properties, the sheets to choose from. | `440` |  |
| `width.finder` | The boxes that find a tool or a part. | `600` |  |
| `width.finder-list` | A finder's left column. | `198` |  |
| `width.page` | How wide a page of settings grows at most. | `1000` |  |
| `width.caret-sm` | The arrow's part of a split button in a table's cell. | `20` |  |
| `width.caret-md` | The same beside a button of a panel. | `24` |  |
| `width.caret-lg` | The same beside a page's button. | `28` |  |

### window

How big windows open, in points.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `window.page-width` | Preferences, company settings, shortcuts: how wide the window opens. | `1280` |  |
| `window.page-height` | How high it opens. | `900` |  |
| `window.document-width` | A document's window: how wide it opens. | `1440` |  |
| `window.document-height` | How high it opens. | `900` |  |
| `window.least-width` | No smaller than this, however it is dragged. | `900` |  |
| `window.least-height` | No lower than this. | `560` |  |

### picture

Pictures of parts, tabs and documents, in points.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `picture.width` | A picture in a list, how wide. | `70` |  |
| `picture.height` | A picture in a list, how high. | `40` |  |
| `picture.large-width` | The picture of one part or tab in a dialog, how wide. | `240` |  |
| `picture.large-height` | The picture of one part or tab in a dialog, how high. | `136` |  |
| `picture.tab-width` | The picture of a tab in the card Ctrl+Tab opens, how wide. | `178` |  |
| `picture.tab-height` | The picture of a tab in that card, how high. | `104` |  |
| `picture.part` | A part in a list of its configurations, a square. | `80` |  |
| `picture.mark` | The ring that marks a colour in the mixer's square. | `accent.fill` |  |
| `picture.band` | The frame that marks a hue in its strip. | `accent.outline` |  |

### glyph

The sides of small drawings that stand outside a button or a row, in points.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `glyph.dot` | A dot: something is new, out of date, chosen. | `6` |  |
| `glyph.dot-lg` | The larger dot: an end of a line, a round choice. | `8` |  |
| `glyph.xs` | A list's small arrow, the smallest that can be told. | `10` |  |
| `glyph.sm` | Beside small text. | `12` |  |
| `glyph.md` | Beside text. | `14` |  |
| `glyph.lg` | A round badge, a cross that closes. | `16` |  |
| `glyph.xl` | An icon by itself: help, calculate, more. | `20` |  |
| `glyph.anchor-dot` | The dot in a table's sign that shows its fixed corner. | `4` |  |
| `glyph.drop-end` | The ring at the end of the line where a dragged row lands. | `glyph.dot-lg` |  |

### shadow

| Key | What it does | Light | Dark |
|---|---|---|---|
| `shadow.control` | A raised part of a control: a switch's thumb, the chosen tab. | `{ blur = 2, color = black / 10%, y = 1 }` | `{ blur = 2, color = black / 30%, y = 1 }` |
| `shadow.panel` | Floating panels, the toolbar, feature dialogs. | `{ blur = 2, color = black / 4%, y = 1 }, { blur = 16, color = black / 5%, y = 4 }` | `{ blur = 2, color = black / 20%, y = 1 }, { blur = 16, color = black / 20%, y = 4 }` |
| `shadow.popup` | Menus, popovers. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `shadow.dialog` | Modal dialogs. | `{ blur = 6, color = black / 8%, y = 2 }, { blur = 48, color = black / 18%, y = 16 }` | `{ blur = 6, color = black / 35%, y = 2 }, { blur = 48, color = black / 50%, y = 16 }` |

### motion

In milliseconds. Nothing in the app moves with these yet: states switch at once, and hover delays are behaviour.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `motion.fast` | A panel or menu that moves. | `90` |  |
| `motion.normal` | A page or a longer way. | `150` |  |
| `motion.slow` | The longest. | `240` |  |

### panel

| Key | What it does | Light | Dark |
|---|---|---|---|
| `panel.style` | Panels against the window's edges, or floating over the canvas. One of `"docked"`, `"floating"`. | `floating` |  |

### boolean

| Key | What it does | Light | Dark |
|---|---|---|---|
| `boolean.style` | What a yes or no setting is drawn as. One of `"checkbox"`, `"switch"`. | `switch` |  |
| `boolean.radius` | Of a checkbox and its label. | `radius.small` |  |
| `boolean.text` | Text size. | `font.size.body` |  |
| `boolean.ink` | Text and icons. | `text.secondary` |  |
| `boolean.ink-hover` | Text and icons, while the pointer is on it. | `text.primary` |  |
| `boolean.line` | A checkbox's outline while it is off. | `border.control` |  |
| `boolean.ring` | Ring. | `border.focus` |  |

### field

| Key | What it does | Light | Dark |
|---|---|---|---|
| `field.style` | A field is a line under its value, or a filled box. One of `"underlined"`, `"filled"`. | `filled` |  |
| `field.label` | A field's label beside it, or above it. One of `"inline"`, `"stacked"`. | `stacked` |  |
| `field.picking` | A field of picks taking the next one. | `surface.panel` |  |
| `field.wrong-cell` | Behind a table's cell whose value fails. | `danger.soft` |  |
| `field.line` | Under a field of the history's filter. | `border.subtle` |  |
| `field.part` | Behind the part of a date one types in. | `border.focus` |  |
| `field.wrong-part` | Behind a date that doesn't exist. | `danger.soft` |  |

### typing

Fields one types in, the code editor and scroll bars, as the widget library draws them.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `typing.error` | The wave under code that fails. | `danger.fill` |  |
| `typing.warning` | Under code that warns. | `warning.fill` |  |
| `typing.note` | Under code with a hint. | `accent.fill` |  |
| `typing.picked` | Behind the text selected in a field. | `accent.fill` |  |
| `typing.picked-text` | That text. | `text.on-accent` |  |
| `typing.gutter` | Behind the line numbers. | `surface.panel` |  |
| `typing.number` | A line number. | `text.secondary` |  |
| `typing.number-here` | The number of the line one types in. | `text.primary` |  |
| `typing.line` | Over the line one types in. | `state.hover` |  |
| `typing.line-number` | Over its number. | `border.subtle` |  |
| `typing.thumb` | The handle of a scroll bar. | `icon.secondary` |  |
| `typing.thumb-hover` | The same under the pointer. | `icon.quiet` |  |
| `typing.comment` | A comment in FeatureScript. | `grey.600` | `grey.400` |
| `typing.operator` | Its operators and brackets. | `grey.700` | `grey.300` |
| `typing.string` | Its texts in quotes. | `green.600` | `green.200` |
| `typing.digits` | Its numbers. | `amber.800` | `amber.200` |
| `typing.keyword` | Its own words. | `purple.600` |  |
| `typing.variable` | Its variables. | `blue.600` | `blue.200` |
| `typing.bracket` | The frame round a bracket and the one that closes it. | `border.control` |  |
| `typing.blank` | A place to fill in a snippet. | `accent.soft` |  |
| `typing.blank-line` | The frame round it. | `accent.outline` |  |
| `typing.marked` | Selected code. | `accent.soft` |  |
| `typing.found` | What the search found. | `warning.soft` |  |
| `typing.tip-line` | The frame of a line's messages. | `border.subtle` |  |
| `typing.old-time` | A line's time while the code has changed since. | `border.subtle` |  |
| `typing.notice-on` | The chosen notice under the code. | `accent.soft` |  |
| `typing.time` | A line's time on its heat, whose colours are one in every theme. | `#333333` |  |
| `typing.time-note` | What stands under the whole time there. | `#666666` |  |

### preview

An imported file's tab: text, tables, pictures and PDFs.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `preview.paper` | Behind an imported file's picture, text and table. | `white` |  |
| `preview.ink` | The words of a text or table there. | `text.primary` |  |
| `preview.name` | A name or text of a JSON file. | `success.text` |  |
| `preview.value` | A number, true, false or null there. | `accent.text` |  |
| `preview.ground` | Around the pages of a PDF. | `surface.app` |  |
| `preview.bar` | The bar over them. | `surface.panel` |  |
| `preview.field` | The box of the page's number in it. | `surface.control` |  |
| `preview.line` | The line between two groups of its buttons. | `border.subtle` |  |
| `preview.hover` | A button of the bar under the pointer. | `state.hover` |  |
| `preview.picked` | Around the small picture of the page in view. | `accent.fill` |  |
| `preview.text` | The bar's words and signs. | `text.primary` |  |
| `preview.side` | The line beside the small pictures. | `border.subtle` |  |
| `preview.page` | How wide such a picture is. | `112` |  |

### segment

The track and the raised part of segmented tabs.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `segment.track` | Track. | `surface.app` |  |
| `segment.thumb` | Raised part. | `surface.panel` | `grey.700` |

### shell

The document window around the 3D view.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `shell.navbar` | The room each part takes, a floating one's margins included. | `40` |  |
| `shell.toolbar` | The toolbar's height. | `size.toolbar + shell.gap` |  |
| `shell.rail` | The left strip's width. | `shell.side + size.rail` |  |
| `shell.list` | The width of the feature list. | `248` |  |
| `shell.tabs` | The height of the row of tabs. | `size.md.height + shell.side + shell.side` |  |
| `shell.side` | From a window's edge to what floats in it, in every window. | `12` |  |
| `shell.gap` | Between floating parts. | `8` |  |
| `shell.navbar-fill` | Navbar: background. | `surface.app` |  |
| `shell.rail-fill` | Rail: background. | `surface.panel` |  |
| `shell.rail-on` | Rail: while switched on or shown. | `state.pressed` |  |
| `shell.rail-ink` | Rail: text and icons. | `icon.primary` |  |
| `shell.rail-button` | A button's size in the strips. | `size.md.height` |  |
| `shell.strip-other` | The right strip's buttons beside the one whose panel is open, and their outline. | `surface.panel` |  |
| `shell.strip-line` | Strip: outline or dividing line. | `border.subtle` |  |
| `shell.brand` | The app's name and the document's in the bar at the top. | `16` |  |
| `shell.brand-ink` | Brand: text and icons. | `text.primary` |  |
| `shell.brand-mark` | Brand: sign size. | `22` |  |
| `shell.brand-gap` | Brand: room between its parts. | `5` |  |
| `shell.name` | The text size of the document's name. | `15` |  |
| `shell.name-weight` | Name: font weight. | `font.weight.medium` |  |
| `shell.notice` | Where a notice stands, from the window's top. | `102` |  |
| `shell.list-toggle-line` | The button that hides or shows the list. | `border.subtle` |  |
| `shell.list-toggle-hover` | List toggle: while the pointer is on it. | `state.hover` |  |
| `shell.more-height` | How far up a list that goes on below fades into its panel. | `12` |  |
| `shell.tabs-fill` | Tabs: background. | `surface.app / 0%` |  |
| `shell.wordmark` | The app's name beside its mark. | `text.primary` |  |
| `shell.version-left` | From the edge of the page of shortcuts to the version in its foot. | `space.lg` |  |
| `shell.version-line` | The line over that version. | `border.subtle` |  |
| `shell.camera-open` | The button under the view cube while its menu is open. | `state.pressed` |  |
| `shell.list-side` | From the edges of the list card beside the rail to its rows, search field, dividers and rollback bar. | `space.sm` |  |

### shell.tab

The document's tabs under the 3D view.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `shell.tab.height` | Height. | `size.md.height` |  |
| `shell.tab.top` | Room above. | `shell.side` |  |
| `shell.tab.radius` | Corner radius. | `size.md.radius` |  |
| `shell.tab.gap` | Room between its parts. | `4` |  |
| `shell.tab.fill` | Background. | `white / 0%` |  |
| `shell.tab.on` | While switched on or shown. | `surface.panel` | `#252528` |
| `shell.tab.text` | Text. | `text.secondary` |  |
| `shell.tab.on-text` | While switched on or shown, text. | `text.primary` |  |
| `shell.tab.on-line` | While switched on or shown, outline or dividing line. | `white / 0%` |  |
| `shell.tab.shadow` | Shadow. | `[]` |  |
| `shell.tab.on-shadow` | On: shadow. | `{ blur = 2, color = black / 4%, y = 1 }, { blur = 16, color = black / 5%, y = 4 }` | `{ blur = 2, color = black / 20%, y = 1 }, { blur = 16, color = black / 20%, y = 4 }` |
| `shell.tab.add` | The + after the last tab. | `text.secondary` |  |
| `shell.tab.add-off` | The + where no tab can be added. | `text.faint` |  |
| `shell.tab.cell-hover` | Behind a tab and the bar's buttons under the pointer. | `state.hover` | `white / 3%` |
| `shell.tab.compare-off` | A tab that has nothing to compare. | `white / 0%` |  |
| `shell.tab.drop` | A folder a dragged tab would go into. | `accent.outline` |  |
| `shell.tab.crumb-shadow` | Under the names of the folders one is in. | `[]` |  |

### shell.switcher

The card that Ctrl+Tab opens over the view: the tabs last used, with a picture each.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `shell.switcher.fill` | Background. | `surface.raised` |  |
| `shell.switcher.line` | Outline or dividing line. | `border.subtle` |  |
| `shell.switcher.picked` | Behind the picture of the tab it would open. | `state.selected` |  |
| `shell.switcher.backdrop` | Over the rest of the window. | `white / 0%` |  |
| `shell.switcher.shadow` | Shadow. | `{ blur = 2, color = black / 4%, y = 1 }, { blur = 16, color = black / 5%, y = 4 }` |  |

### search

The search box over a list and the room around it.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `search.height` | Height. | `size.md.height` |  |
| `search.top` | Room above. | `0` |  |
| `search.bottom` | Room below. | `6` |  |
| `search.left` | Room at the left. | `4` |  |
| `search.right` | Room at the right. | `4` |  |
| `search.gap` | Room between its parts. | `4` |  |
| `search.beside` | The room between the box and a button beside it. | `4` |  |
| `search.beside-width` | The box's own width beside a button; 0: all there is. | `0` |  |
| `search.toggle-line` | The outline of a pressed button beside it, and its top edge. | `border.subtle` |  |
| `search.toggle-edge` | Toggle: edge. | `border.subtle` |  |

### list

The list a dropdown opens; `on` is the row the keyboard or pointer is at, `side` the room beside the rows.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `list.row` | Row height. | `size.md.height` |  |
| `list.side` | Room at the sides. | `3` |  |
| `list.top` | Room above. | `2` |  |
| `list.bottom` | Room below. | `2` |  |
| `list.inset` | Room between its edge and what is in it. | `8` |  |
| `list.row-radius` | Row: corner radius. | `size.md.radius` |  |
| `list.radius` | Corner radius. | `radius.popup` |  |
| `list.fill` | Background. | `surface.raised` |  |
| `list.shadow` | Shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `list.text` | Text. | `text.primary` |  |
| `list.on` | While switched on or shown. | `state.pressed` |  |
| `list.on-text` | While switched on or shown, text. | `text.primary` |  |

### form

The feature dialogs.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `form.left` | Where it opens in the graphics area. | `8` |  |
| `form.top` | Room above. | `0` |  |
| `form.width` | Width. | `288` |  |
| `form.max-height` | Max: height. | `880` |  |
| `form.fill` | Background. | `surface.panel` |  |
| `form.error` | The outline of a value or a group that is wrong. | `danger.fill` |  |
| `form.radius` | Corner radius. | `radius.panel` |  |
| `form.shadow` | Shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `form.tabs` | A row of tabs in a dialog: a line under the one shown, or segments on a track. One of `"underlined"`, `"segmented"`. | `segmented` |  |
| `form.pad` | Room at the sides of the settings, between them, and under the last. | `space.sm` |  |
| `form.gap` | Room between its parts. | `8` |  |
| `form.bottom` | Room below. | `4` |  |
| `form.text-inset` | How much further in than a button or a field bare text stands: titles, names, notes, a switch's label. | `space.sm` |  |
| `form.bleed` | How far a row reaches into `pad`. | `0` |  |
| `form.selection-gap` | Room above a selection field, and under the last one before another setting. | `0` |  |
| `form.name-gap` | The least room between a name and the field, dropdown, button or switch beside it. | `space.md` |  |
| `form.field-share` | The share of a row that the field or list beside a name takes. | `0.45` |  |
| `form.aside` | Kept free at the right of a setting that has no button there. | `0` |  |
| `form.toggle-end` | Right of a checkbox or switch. | `0` |  |
| `form.level` | The names of a table's levels. | `text.secondary` |  |

### form.header

| Key | What it does | Light | Dark |
|---|---|---|---|
| `form.header.height` | Height. | `size.xl.height` |  |
| `form.header.left` | Room at the left. | `form.pad + form.text-inset` |  |
| `form.header.right` | Room at the right. | `form.pad` |  |
| `form.header.gap` | Room between its parts. | `6` |  |
| `form.header.fill` | Background. | `white / 0%` |  |
| `form.header.line` | Outline or dividing line. | `white / 0%` |  |
| `form.header.size` | Size. | `font.size.title` |  |
| `form.header.weight` | Font weight. | `font.weight.bold` |  |

### form.action

✓ and ✕.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `form.action.marks` | What ✓ and ✕ are drawn with: their own coloured icons, or plain marks in the button's text colour. One of `"icons"`, `"plain"`. | `plain` |  |
| `form.action.size` | Size. | `size.control` |  |
| `form.action.radius` | Corner radius. | `radius.control` |  |
| `form.action.accept` | ✓ at rest. | `action.fill` |  |
| `form.action.accept-hover` | Accept: while the pointer is on it. | `action.hover` |  |
| `form.action.accept-pressed` | Accept: while pressed. | `action.pressed` |  |
| `form.action.accept-lit` | The green ✓ beside a value in the view, hovered. | `success.fill` |  |
| `form.action.accept-mark` | Accept: sign in it. | `action.text` |  |
| `form.action.accept-off` | Accept: while it can't be used. | `action.fill` |  |
| `form.action.off-opacity` | Of the whole button while OK can't be pressed. | `opacity.disabled` |  |
| `form.action.cancel` | ✕ at rest. | `surface.control` |  |
| `form.action.cancel-hover` | Cancel: while the pointer is on it. | `grey.200` | `grey.700` |
| `form.action.cancel-pressed` | Cancel: while pressed. | `grey.300` | `grey.600` |
| `form.action.cancel-mark` | Cancel: sign in it. | `text.primary` |  |

### form.side

The small buttons beside a field: flip, mate connector, create selection. `line` is drawn under a hovered one.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `form.side.size` | Size. | `size.control` |  |
| `form.side.radius` | Corner radius. | `radius.control` |  |
| `form.side.on` | While switched on or shown. | `state.pressed` |  |
| `form.side.hover` | While the pointer is on it. | `state.hover` |  |
| `form.side.line` | Outline or dividing line. | `white / 0%` |  |

### form.foot

The preview slider and the help button.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `form.foot.height` | Height. | `form.foot.button.height + space.sm + space.sm` |  |
| `form.foot.left` | Room at the left. | `form.pad` |  |
| `form.foot.right` | Room at the right. | `form.pad` |  |
| `form.foot.gap` | Room between its parts. | `space.sm` |  |
| `form.foot.track` | Track. | `grey.200` | `grey.600` |
| `form.foot.track-off` | Track, while it can't be used. | `border.subtle` |  |
| `form.foot.knob` | Knob. | `surface.panel` | `grey.100` |
| `form.foot.knob-off` | Knob, while it can't be used. | `surface.panel` | `grey.600` |
| `form.foot.rim` | Rim. | `border.subtle` |  |
| `form.foot.track-on` | Track, while switched on or shown. | `grey.700` | `grey.300` |
| `form.foot.track-height` | Track: height. | `4` |  |
| `form.foot.track-radius` | Track: corner radius. | `2` |  |
| `form.foot.knob-size` | Knob: size. | `14` |  |
| `form.foot.knob-shadow` | Knob: shadow. | `{ blur = 3, color = black / 22%, y = 1 }` |  |
| `form.foot.knob-shadow-off` | While the slider is still. | `[]` |  |
| `form.foot.help` | The help button's sign. | `text.faint` |  |

### form.foot.button

The small button beside a dialog's slider.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `form.foot.button.width` | Width. | `56` |  |
| `form.foot.button.height` | Height. | `size.md.height` |  |
| `form.foot.button.radius` | Corner radius. | `size.md.radius` |  |
| `form.foot.button.fill` | Background. | `surface.control` |  |
| `form.foot.button.on` | While switched on or shown. | `grey.200` | `grey.600` |
| `form.foot.button.line` | Outline or dividing line. | `white / 0%` |  |
| `form.foot.button.text` | Text. | `text.primary` |  |
| `form.foot.button.weight` | Font weight. | `font.weight.medium` |  |

### button

A dialog's or page's buttons with a label.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `button.weight` | Font weight. | `font.weight.medium` |  |
| `button.height` | Height. | `size.md.height` |  |
| `button.padding` | Room around it. | `14` |  |
| `button.secondary` | A button beside the main one. | `surface.control` |  |
| `button.secondary-hover` | Secondary: while the pointer is on it. | `state.pressed` |  |
| `button.outline` | Outline. | `black / 0%` |  |
| `button.cancel` | The button that closes a modal dialog without doing anything. | `surface.control` |  |
| `button.cancel-hover` | Cancel: while the pointer is on it. | `state.pressed` |  |
| `button.cancel-text` | Cancel: text. | `text.primary` |  |
| `button.off` | Disabled: the main button's fill and the kinds' texts. | `action.fill / 8%` |  |
| `button.off-text` | While it can't be used, text. | `text.faint` |  |
| `button.secondary-off-text` | Secondary: while it can't be used, text. | `text.faint` |  |
| `button.cancel-off-text` | Cancel: while it can't be used, text. | `text.faint` |  |
| `button.danger-off-text` | Danger: while it can't be used, text. | `text.primary / 70%` |  |
| `button.danger-hover` | Laid over `danger.fill`. | `black / 10%` |  |
| `button.danger-pressed` | Danger: while pressed. | `black / 22%` |  |
| `button.rest` | A main button with nothing to do. | `button.off` |  |
| `button.rest-hover` | The same under the pointer. | `button.off` |  |
| `button.rest-arrow` | Its arrow part under the pointer. | `button.off` |  |

### tool

The toolbar's buttons.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `tool.weight` | Font weight. | `font.weight.medium` |  |
| `tool.radius` | Corners of a toolbar's button. | `radius.sm` |  |
| `tool.room` | From a toolbar's edge to its buttons. | `6` |  |
| `tool.bar-radius` | Corners of a toolbar. | `tool.radius + tool.room` |  |
| `tool.on` | Fill of a running tool. | `state.pressed` |  |
| `tool.on-hover` | While switched on or shown, while the pointer is on it. | `black / 13%` | `white / 16%` |
| `tool.sketch-on-hover` | The same for a sketch tool with an arrow. | `tool.on-hover` |  |
| `tool.arrow` | Of a split tool's arrow while the pointer is on either half. | `state.pressed` |  |
| `tool.pressed` | A running tool's button looks pushed in, or is only filled. One of `"sunken"`, `"flat"`. | `flat` |  |
| `tool.page-radius` | Corners of an icon button outside the toolbar. | `radius.control` |  |
| `tool.label-gap` | Of a tool with its name: between icon and name as seen, and at the sides. | `6` |  |
| `tool.icon-room` | What an icon that isn't a toolbar's own leaves free at its side. | `2` |  |
| `tool.label-left` | Label: room at the left. | `space.sm` |  |
| `tool.label-right` | Label: room at the right. | `space.sm` |  |
| `tool.line-width` | The line between groups of tools, and the room on each side of it. | `1` |  |
| `tool.line-height` | Line: height. | `18` |  |
| `tool.line-margin` | Line: room around it. | `8` |  |

### row

Lines of lists and trees.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `row.hover` | While the pointer is on it. | `state.hover` |  |
| `row.radius` | Corner radius. | `size.md.radius` |  |
| `row.side` | From a hand-made list's edge to its lines' fills. | `4` |  |
| `row.related-line` | Under a row that belongs with the selected one. | `black / 0%` |  |
| `row.edited-weight` | The row whose dialog is open. | `font.weight.medium` |  |
| `row.drop` | A row that takes what is dragged over it. | `state.selected` |  |
| `row.refused` | The edge of a row that can't take it. | `danger.fill` |  |
| `row.number` | Behind a part number beside a name. | `surface.control` |  |
| `row.plane` | The row of a feature's plane. | `surface.control` |  |

### rollback

The bar in the feature list that rolls the part back: under the pointer, and with the keyboard.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `rollback.height` | Height. | `2` |  |
| `rollback.radius` | Corner radius. | `1` |  |
| `rollback.grip-width` | Grip: width. | `24` |  |
| `rollback.grip-height` | Grip: height. | `6` |  |
| `rollback.hover` | While the pointer is on it. | `accent.fill` |  |
| `rollback.focus` | With the keyboard's focus. | `accent.fill` |  |
| `rollback.line` | The rollback bar at rest. | `grey.500` |  |

### notice

A message over the 3D view or a page.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `notice.radius` | Corner radius. | `radius.lg` |  |
| `notice.shadow` | Shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `notice.prompt-radius` | Prompt: corner radius. | `radius.lg` |  |
| `notice.prompt-shadow` | Prompt: shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |

### notice.info

| Key | What it does | Light | Dark |
|---|---|---|---|
| `notice.info.fill` | Background. | `surface.raised` |  |
| `notice.info.line` | Outline or dividing line. | `white / 0%` |  |
| `notice.info.text` | Text. | `text.primary` |  |
| `notice.info.close` | Its ✕. | `text.faint` |  |

### notice.success

| Key | What it does | Light | Dark |
|---|---|---|---|
| `notice.success.fill` | Background. | `surface.raised` |  |
| `notice.success.line` | Outline or dividing line. | `white / 0%` |  |
| `notice.success.text` | Text. | `text.primary` |  |
| `notice.success.close` | Its ✕. | `text.faint` |  |

### notice.warning

| Key | What it does | Light | Dark |
|---|---|---|---|
| `notice.warning.fill` | Background. | `surface.raised` |  |
| `notice.warning.line` | Outline or dividing line. | `white / 0%` |  |
| `notice.warning.text` | Text. | `text.primary` |  |
| `notice.warning.close` | Its ✕. | `text.faint` |  |

### notice.danger

| Key | What it does | Light | Dark |
|---|---|---|---|
| `notice.danger.fill` | Background. | `surface.raised` |  |
| `notice.danger.line` | Outline or dividing line. | `white / 0%` |  |
| `notice.danger.text` | Text. | `text.primary` |  |
| `notice.danger.close` | Its ✕. | `text.faint` |  |

### notice.prompt

What a tool waits for.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `notice.prompt.fill` | Background. | `surface.raised` |  |
| `notice.prompt.line` | Outline or dividing line. | `white / 0%` |  |
| `notice.prompt.text` | Text. | `text.primary` |  |
| `notice.prompt.close` | Its ✕. | `text.faint` |  |

### dimension

The box a sketch dimension is typed into.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `dimension.width` | Width. | `236` |  |
| `dimension.left` | From the dimension's value to the box's left edge. | `118` |  |
| `dimension.bare-width` | The field alone, as a new shape shows it. | `166` |  |
| `dimension.bare-height` | Bare: height. | `size.sm.height` |  |
| `dimension.bare-left` | Bare: room at the left. | `78` |  |
| `dimension.grip` | The width of the part one drags it by. | `12` |  |
| `dimension.height` | Height. | `size.sm.height + space.xs + space.xs` |  |
| `dimension.field-height` | Field: height. | `size.sm.height` |  |
| `dimension.drawing-height` | The box of a shape being drawn. | `size.sm.height` |  |
| `dimension.handle-height` | The box beside a handle of the 3D view. | `size.sm.height` |  |
| `dimension.gap` | Room between its parts. | `4` |  |
| `dimension.radius` | Corner radius. | `size.sm.radius + space.xs` |  |
| `dimension.fill` | Background. | `surface.raised` |  |
| `dimension.line` | Outline or dividing line. | `white / 0%` |  |
| `dimension.shadow` | Shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `dimension.focus` | The field's edge with the keyboard and without. | `border.focus` |  |
| `dimension.rest` | At rest. | `white / 0%` |  |
| `dimension.drawing` | Around the field of a shape being drawn. | `border.focus` |  |
| `dimension.configured` | Round a dimension that has configurations. | `#a87d00` | `#ffc20e` |
| `dimension.tool` | The button for tolerance and precision. | `28` |  |
| `dimension.tool-opacity` | Tool: opacity. | `0.8` |  |
| `dimension.tool-hover` | Tool: while the pointer is on it. | `state.hover` |  |
| `dimension.action` | ✓ and ✕. | `28` |  |
| `dimension.action-radius` | Action: corner radius. | `size.sm.radius` |  |
| `dimension.cancel-line` | Cancel: outline or dividing line. | `white / 0%` |  |

### modal

A dialog in the middle of the window.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `modal.radius` | Corner radius. | `radius.lg` |  |
| `modal.line` | Outline or dividing line. | `border.subtle` |  |
| `modal.form-line` | The outline of one that draws its own title row (a release candidate). | `border.subtle` |  |
| `modal.rule` | Under its header and over its buttons. | `white / 0%` |  |
| `modal.header` | The title row's height. | `size.xl.height` |  |
| `modal.left` | Room at the left. | `modal.pad + form.text-inset` |  |
| `modal.right` | Room at the right. | `8` |  |
| `modal.title` | The title's text size. | `font.size.title` |  |
| `modal.weight` | Font weight. | `font.weight.bold` |  |
| `modal.ink` | Text and icons. | `text.primary` |  |
| `modal.page-weight` | The title on the Documents page. | `font.weight.bold` |  |
| `modal.page-ink` | Page: text and icons. | `text.primary` |  |
| `modal.close` | The size of its ✕ button. | `size.md.height` |  |
| `modal.close-radius` | Close: corner radius. | `size.md.radius` |  |
| `modal.close-mark` | Close: sign in it. | `text.secondary` |  |
| `modal.close-mark-hover` | Close: sign in it, while the pointer is on it. | `text.primary` |  |
| `modal.close-hover` | Close: while the pointer is on it. | `state.hover` |  |
| `modal.pad` | Beside, over and under the body. | `16` |  |
| `modal.top` | Room above. | `4` |  |
| `modal.bottom` | Room below. | `12` |  |
| `modal.gap` | Room between its parts. | `8` |  |
| `modal.text` | Text size. | `font.size.body` |  |
| `modal.name-weight` | Name: font weight. | `font.weight.medium` |  |
| `modal.foot-gap` | Foot: room between its parts. | `8` |  |
| `modal.foot-x` | Foot: room at the sides. | `16` |  |
| `modal.foot-y` | Foot: room above and below. | `16` |  |
| `modal.note-radius` | Note: corner radius. | `radius.control` |  |
| `modal.picks-radius` | The box that lists what is picked. | `radius.control` |  |
| `modal.picks-fill` | Picks: background. | `surface.control` |  |
| `modal.picks-line` | Picks: outline or dividing line. | `surface.control` |  |
| `modal.picks-active` | Picks: while in use. | `border.focus` |  |
| `modal.picks-text` | Picks: text. | `text.primary` |  |
| `modal.check-radius` | A checkbox with no name beside it. | `radius.xs` |  |
| `modal.check-fill` | Check: background. | `surface.panel` |  |
| `modal.check-line` | Check: outline or dividing line. | `border.control` |  |
| `modal.check-on` | Check: while switched on or shown. | `action.fill` |  |
| `modal.from-top` | From the window's top edge to a wide one with a table. | `80` |  |
| `modal.check-off` | A tick that is off and only shown. | `border.control` |  |
| `modal.wrong-fill` | Behind the message about an ID that is there twice. | `danger.soft` |  |
| `modal.wrong-line` | Around it. | `danger.outline` |  |
| `modal.wrong-text` | Its words. | `danger.text` |  |
| `modal.page-accept` | The tick's box in the head of a page's dialog. | `success.fill` |  |
| `modal.page-cancel` | The cross beside it. | `danger.text` |  |
| `modal.title-quiet` | The title of the shortcuts. | `text.primary` |  |
| `modal.link` | The link beside it. | `accent.text` |  |
| `modal.edited` | The corner of a property that was changed. | `warning.fill` |  |
| `modal.flyout-left` | From the window's left edge to the list of files to pick from. | `shell.rail + shell.list + form.left` |  |
| `modal.flyout-top` | From its top edge. | `shell.navbar + shell.toolbar + form.top` |  |
| `modal.stripe` | Over every other row of the properties of a document. | `black / 2%` |  |
| `modal.tick` | A tick of the import dialog. | `modal.check-on` |  |
| `modal.branch` | Behind a branch's name in a title. | `warning.soft` |  |
| `modal.branch-text` | A branch's name there. | `text.primary` |  |
| `modal.taken-line` | Around the message about a name that is taken. | `danger.outline` |  |
| `modal.cast` | The shadow of the toolbar's editor and of its groups. | `black / 12%` |  |
| `modal.about-text` | The words of the About dialog. | `text.primary` |  |
| `modal.about-name` | The app's name there. | `text.primary` |  |
| `modal.about-link` | A link there. | `accent.text` |  |
| `modal.about-top` | From the window's top edge to it. | `26` |  |
| `modal.top-short` | To a dialog of a few rows. | `26` |  |

### measure

The Measure panel and Mass and section properties.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `measure.width` | The Measure panel, and its place from the graphics area's bottom right corner. | `252` |  |
| `measure.right` | Room at the right. | `12` |  |
| `measure.bottom` | Room below. | `0` |  |
| `measure.side` | Room at the sides of every row; with 0 each kind of row has its own. | `form.pad` |  |
| `measure.row` | A row's height, and a value's, a pick's or a list's in it; with 0 each kind of row has its own. | `size.md.height` |  |
| `measure.cell` | The height of a value, a pick or a list in a row; 0: each kind has its own. | `size.sm.height` |  |
| `measure.name` | The text size of a value's name. | `12` |  |
| `measure.name-ink` | Name: text and icons. | `text.secondary` |  |
| `measure.text` | A result with its unit in one text. | `13` |  |
| `measure.line` | Outline or dividing line. | `border.subtle` |  |
| `measure.edit` | Under a result while it is typed over. | `border.focus` |  |
| `measure.number-face` | A measured number stands out by its typeface, or reads as the text around it. One of `"mono"`, `"ui"`. | `ui` |  |
| `measure.number` | The text size of a number. | `13` |  |
| `measure.number-weight` | Number: font weight. | `500` |  |
| `measure.number-line` | Number: outline or dividing line. | `white / 0%` |  |
| `measure.picked` | A number clicked to be copied, and its row. | `accent.fill` |  |
| `measure.picked-ink` | While picked, text and icons. | `text.on-accent` |  |
| `measure.picked-row` | While picked, row. | `state.selected` |  |
| `measure.axis` | The width of X, Y and Z before their values. | `12` |  |
| `measure.axis-ink` | Axis: text and icons. | `text.secondary` |  |
| `measure.x` | The X value's letter. | `view3d.axis.x` |  |
| `measure.y` | The Y value's letter. | `view3d.axis.y` |  |
| `measure.z` | The Z value's letter. | `view3d.axis.z` |  |
| `measure.foot` | The background of the row at the foot. | `white / 0%` |  |

### measure.picks

The field of what is measured: its name, then a row for each pick.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `measure.picks.radius` | Corner radius. | `radius.control` |  |
| `measure.picks.line` | Outline or dividing line. | `surface.control` |  |
| `measure.picks.active` | While in use. | `border.focus` |  |
| `measure.picks.rest` | At rest. | `surface.control` |  |
| `measure.picks.fill` | Background. | `field.picking` |  |
| `measure.picks.ink` | Text and icons. | `text.primary` |  |
| `measure.picks.name-empty` | The text size of its name while nothing is picked. | `12` |  |
| `measure.picks.name` | The text size of its name above the picks. | `11` |  |
| `measure.picks.text` | Text size. | `13` |  |
| `measure.picks.stripe` | Every other pick's background. | `white / 0%` |  |

### measure.select

| Key | What it does | Light | Dark |
|---|---|---|---|
| `measure.select.radius` | Corner radius. | `radius.control` |  |
| `measure.select.fill` | Background. | `surface.control` |  |
| `measure.select.line` | Outline or dividing line. | `surface.control` |  |
| `measure.select.text` | Text size. | `13` |  |
| `measure.select.ink` | Text and icons. | `text.primary` |  |
| `measure.select.arrow` | Arrow. | `text.secondary` |  |

### analysis

The analysis tools' panels, and what they write in the view.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `analysis.accept` | The panels' ✓. | `success.fill` |  |
| `analysis.cancel-opacity` | How strong Dihedral analysis' ✕ is. | `1` |  |
| `analysis.image-line` | Round the image that is reflected, unless another is being chosen. | `border.control` |  |
| `analysis.ink` | The largest and the smallest angle of Dihedral analysis. | `text.primary` |  |
| `analysis.min` | Round the smallest deviation. | `#2858dc` |  |
| `analysis.max` | Round the largest deviation. | `#dc3228` |  |
| `analysis.radius` | Round the smallest radius. | `#d228c8` |  |
| `analysis.details` | Behind the details of the curve or face under the pointer. | `surface.raised` |  |
| `analysis.v` | The V direction's name in them. | `border.focus` |  |

### appearance

The appearance editor: colours to choose from, a slider, small fields.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `appearance.ground` | What the colours lie on. | `surface.panel` |  |
| `appearance.frame` | Around a colour, and under one that is see-through. | `white / 0%` |  |
| `appearance.swatch-radius` | Swatch: corner radius. | `radius.xs` |  |
| `appearance.taken` | Around the colour in use. | `accent.fill` |  |
| `appearance.tab-line` | Tab: outline or dividing line. | `white / 0%` |  |
| `appearance.label` | The names of its fields. | `text.secondary` |  |
| `appearance.ink` | Text and icons. | `text.primary` |  |
| `appearance.text` | Text size. | `12` |  |
| `appearance.line` | Outline or dividing line. | `surface.control` |  |
| `appearance.edit` | The line of a field being typed in. | `border.focus` |  |
| `appearance.track` | Track. | `border.control` |  |
| `appearance.knob` | Knob. | `white` |  |
| `appearance.knob-line` | Knob, outline or dividing line. | `border.control` |  |
| `appearance.add` | The + that keeps a colour. | `text.secondary` |  |
| `appearance.pick` | The ring where the mixer's colour is. | `text.primary` |  |
| `appearance.cross` | The ✕ that takes a kept colour away. | `text.secondary` |  |

### section

The Section view dialog, and the box that asks for a plane beside it.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `section.side` | Room at the sides. | `form.pad` |  |
| `section.tab-line` | Tab: outline or dividing line. | `white / 0%` |  |
| `section.radius` | Corner radius. | `radius.control` |  |
| `section.line` | Outline or dividing line. | `surface.control` |  |
| `section.active` | While in use. | `border.focus` |  |
| `section.fill` | Background. | `surface.control` |  |
| `section.fill-active` | Background, while in use. | `accent.soft` |  |
| `section.select-out` | How far the list stands out to the left of its row. | `0` |  |
| `section.select-width` | Select: width. | `170` |  |

### section.plane

| Key | What it does | Light | Dark |
|---|---|---|---|
| `section.plane.fill` | Background. | `surface.raised` |  |
| `section.plane.frame` | Its outline. | `border.subtle` |  |
| `section.plane.radius` | Corner radius. | `radius.popup` |  |
| `section.plane.dot` | The mark of the plane it asks for. | `border.control` |  |
| `section.plane.line` | Outline or dividing line. | `border.control` |  |
| `section.plane.ink` | Text and icons. | `text.secondary` |  |
| `section.plane.accept` | Its ✓. | `accent.fill` |  |

### drawing-dialog

The drawing's floating dialogs.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `drawing-dialog.shadow` | Shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `drawing-dialog.line` | Outline or dividing line. | `white / 0%` |  |
| `drawing-dialog.accept` | Its ✓. | `action.fill` |  |
| `drawing-dialog.apply` | Its button that applies and stays open. | `action.fill` |  |
| `drawing-dialog.accept-off` | Accept: while it can't be used. | `action.fill` |  |
| `drawing-dialog.text` | Text size. | `13` |  |

### drawing-dialog.picks

The field of what is picked, in a drawing's dialog. `rule` stands under the setting after it.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `drawing-dialog.picks.radius` | Corner radius. | `radius.control` |  |
| `drawing-dialog.picks.line` | Outline or dividing line. | `measure.picks.active` |  |
| `drawing-dialog.picks.fill` | Background. | `measure.picks.fill` |  |
| `drawing-dialog.picks.name` | The text size of its name. | `12` |  |
| `drawing-dialog.picks.rule` | The line under the setting after it. | `white / 0%` |  |

### keys

A shortcut's keys, in menus and tooltips.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `keys.style` | A shortcut's keys: outlined and touching, or filled and apart. One of `"outlined"`, `"filled"`. | `filled` |  |
| `keys.height` | Height. | `size.xs.height` |  |
| `keys.line` | The line of text they stand on the foot of. | `size.xs.height` |  |
| `keys.min-width` | Min: width. | `size.xs.height` |  |

### menu

Right-click menus and the menus of buttons; `inset` is the room around the rows, `corner` a row's radius.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `menu.row` | Row height. | `size.md.height` |  |
| `menu.text` | Text size. | `13` |  |
| `menu.inset` | Room between its edge and what is in it. | `4` |  |
| `menu.corner` | Corner radius. | `size.md.radius` |  |
| `menu.hover` | While the pointer is on it. | `state.hover` |  |
| `menu.checked` | The row in use, in menus that mark it with a fill. | `state.selected` |  |
| `menu.separator` | The line between groups of commands. | `border.subtle` |  |
| `menu.dropdown-text` | A button's menu: the text's colour and the least width. | `text.primary` |  |
| `menu.dropdown-width` | Dropdown: width. | `208` |  |
| `menu.select-text` | A field's list. | `text.primary` |  |
| `menu.note` | Said beside a name. | `text.secondary` |  |
| `menu.badge` | "beta" beside a command. | `accent.fill` |  |
| `menu.arrow` | Arrow. | `text.secondary` |  |
| `menu.key-line` | A shortcut's key. | `border.control` |  |
| `menu.edge` | Around a right-click menu in Classic; the new look has `border.subtle` round every menu. | `border.subtle` |  |
| `menu.list-edge` | Around a button's menu in Classic. | `border.subtle` |  |
| `menu.native-edge` | Around the lists of the preferences and the dialogs outside the document. | `border.subtle` |  |
| `menu.ring-outside` | Outside the ring round the field whose list is open, in Classic in the dark. | `accent.outline` |  |

### menu.select

The lists of fields: the row under the pointer or keyboard, else the one in use.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `menu.select.fill` | Background. | `state.pressed` |  |
| `menu.select.text` | Text. | `text.primary` |  |

### menu.native

The lists of the preferences and the dialogs outside the document.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `menu.native.fill` | Background. | `state.pressed` |  |
| `menu.native.text` | Text. | `text.primary` |  |

### select

A field that opens a list, in the preferences and the dialogs outside the feature dialog.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `select.height` | Height. | `size.control` |  |
| `select.radius` | Corner radius. | `radius.control` |  |
| `select.left` | Room at the left. | `11` |  |
| `select.right` | Room at the right. | `8` |  |
| `select.text` | Text size. | `13` |  |
| `select.fill` | Background. | `surface.control` |  |
| `select.hover` | While the pointer is on it. | `state.hover` |  |
| `select.line` | Outline or dividing line. | `surface.control` |  |
| `select.arrow` | Arrow. | `text.secondary` |  |
| `select.focus` | With the keyboard's focus. | `border.focus` |  |
| `select.focus-ring` | Around the focused field, outside its line. | `white / 0%` |  |
| `select.found` | The list of what a search in a dialog finds: how tall at most. | `330` |  |

### select.flat

One without a box, on a line.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `select.flat.height` | Height. | `size.control` |  |
| `select.flat.side` | Room at the sides. | `8` |  |
| `select.flat.radius` | Corner radius. | `radius.control` |  |
| `select.flat.fill` | Background. | `surface.control` |  |
| `select.flat.line` | Outline or dividing line. | `surface.control` |  |
| `select.flat.text` | Text. | `text.primary` |  |

### start

The Documents page.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.page` | The page that lists the documents. | `surface.panel` |  |
| `start.page-line` | Page: outline or dividing line. | `surface.panel / 0%` |  |
| `start.page-radius` | Page: corner radius. | `radius.panel` |  |
| `start.bar` | The ground around the page. | `surface.app` |  |
| `start.bar-line` | Bar: outline or dividing line. | `surface.app` |  |
| `start.side` | The panel of details beside the page. | `surface.app` |  |
| `start.side-line` | Side: outline or dividing line. | `surface.app` |  |
| `start.caption` | The text size of small notes. | `13` |  |
| `start.title` | The text size of the page's title. | `16` |  |
| `start.title-weight` | Title: font weight. | `font.weight.bold` |  |
| `start.quiet` | Kept quiet. | `text.secondary` |  |
| `start.split` | The line between the page and the panels beside it. | `border.subtle` |  |
| `start.split-line` | Split: line width. | `1` |  |
| `start.side-width` | How wide the list of places at the left is. | `220` |  |
| `start.menus` | The room at the right of the search field, for the menus. | `388` |  |
| `start.crumbs` | The band with the path of the open folder. | `52` |  |
| `start.rail` | The strip of panel buttons at the right: how wide. | `40` |  |
| `start.rail-top` | The room over its first button. | `36` |  |
| `start.drop` | A folder that a dragged document would go into. | `accent.soft` |  |
| `start.choice` | The row of a folder that is being named. | `accent.soft` |  |
| `start.label` | The chip of a label in its field. | `surface.control` |  |
| `start.state` | The chip with a version's state. | `surface.control` |  |
| `start.ghost-left` | How far left of the pointer a dragged document's pill begins. | `10` |  |
| `start.ghost-top` | How far above it. | `8` |  |
| `start.places` | The list of folders in the Move dialog: how high. | `242` |  |
| `start.typing` | The least room for typing beside the chips of labels. | `120` |  |
| `start.nothing` | How wide the words are when a search finds nothing. | `560` |  |
| `start.notes-right` | The notifications' distance to the window's right edge. | `40` |  |

### start.nav

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.nav.height` | Height. | `size.md.height` |  |
| `start.nav.label-height` | Label: height. | `size.md.height` |  |
| `start.nav.side` | Room at the sides. | `shell.side` |  |
| `start.nav.inset` | Room between its edge and what is in it. | `12` |  |
| `start.nav.gap` | Room between its parts. | `8` |  |
| `start.nav.radius` | Corner radius. | `radius.control` |  |
| `start.nav.text` | Text size. | `13` |  |
| `start.nav.label-text` | Label: text size. | `13` |  |
| `start.nav.on-weight` | On: font weight. | `font.weight.medium` |  |
| `start.nav.mark` | Sign size. | `0` |  |
| `start.nav.on` | While switched on or shown. | `state.pressed` |  |
| `start.nav.on-text` | While switched on or shown, text. | `text.primary` |  |
| `start.nav.hover` | While the pointer is on it. | `state.hover` |  |

### start.create

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.create.width` | Width. | `195` |  |
| `start.create.height` | Height. | `size.md.height` |  |
| `start.create.radius` | Corner radius. | `radius.control` |  |
| `start.create.fill` | Background. | `action.fill` |  |
| `start.create.hover` | While the pointer is on it. | `action.hover` |  |
| `start.create.text` | Text. | `action.text` |  |
| `start.create.ring` | Ring. | `border.focus` |  |

### start.search

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.search.width` | Width. | `420` |  |
| `start.search.height` | Height. | `size.md.height` |  |
| `start.search.radius` | Corner radius. | `radius.control` |  |
| `start.search.fill` | Background. | `surface.panel` |  |
| `start.search.line` | Outline or dividing line. | `border.subtle` |  |
| `start.search.focus` | With the keyboard's focus. | `border.focus` |  |
| `start.search.focus-line` | Focus: line width. | `1` |  |
| `start.search.hover` | While the pointer is on it. | `state.hover` |  |
| `start.search.field` | A field of the advanced search: how wide. | `238` |  |
| `start.search.names` | The names before the fields. | `100` |  |

### start.table

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.table.text` | Text size. | `13` |  |
| `start.table.line` | Outline or dividing line. | `border.subtle` |  |
| `start.table.hover` | While the pointer is on it. | `state.hover` |  |
| `start.table.on` | While switched on or shown. | `state.selected` |  |
| `start.table.head-text` | Head: text size. | `12` |  |
| `start.table.head-weight` | Head: font weight. | `font.weight.medium` |  |
| `start.table.head-ink` | Head: text and icons. | `text.secondary` |  |
| `start.table.head-line` | Head: outline or dividing line. | `border.subtle` |  |
| `start.table.head-hover` | Head: while the pointer is on it. | `state.hover` |  |
| `start.table.divider` | The line one drags to make a column wider. | `border.subtle` |  |
| `start.table.divider-width` | Divider: width. | `1` |  |
| `start.table.sort` | The arrow of the column it is sorted by. | `text.primary` |  |
| `start.table.sort-other` | The arrow's other direction. | `border.control` |  |
| `start.table.sort-idle` | The arrow of a column under the pointer that isn't sorted by. | `text.faint` |  |
| `start.table.name` | A folder's name: how wide. | `350` |  |
| `start.table.column` | Every other column. | `200` |  |
| `start.table.branch-pull` | How far left of its column a workspace's name begins. | `7` |  |
| `start.table.columns-menu` | The list of columns to show: how wide. | `194` |  |
| `start.table.columns-search` | Its search field. | `142` |  |

### start.tile

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.tile.radius` | A document's tile; its picture's corners run beside it. | `radius.xl` |  |
| `start.tile.folder-radius` | A folder's tile, with no picture in it. | `radius.md` |  |
| `start.tile.folder` | A folder's picture. | `surface.control` |  |
| `start.tile.fill` | Background. | `surface.panel` |  |
| `start.tile.line` | Outline or dividing line. | `border.subtle` |  |
| `start.tile.picture` | The ground behind a document's picture. | `surface.control` |  |
| `start.tile.shadow` | Shadow. | `{ blur = 4, color = black / 10%, y = 1 }` |  |
| `start.tile.width` | How wide a tile is. | `267` |  |
| `start.tile.folder-row` | How high a folder's is. | `size.xl.height` |  |
| `start.tile.recent` | How high a recent document's is. | `68` |  |
| `start.tile.recent-band` | The one row of them. | `80` |  |
| `start.tile.thumb-width` | A recent document's picture: how wide. | `82` |  |
| `start.tile.thumb-high` | How high. | `52` |  |
| `start.tile.peek-width` | The bigger picture shown over a document's small one: how wide. | `302` |  |
| `start.tile.peek-high` | How high. | `183` |  |
| `start.tile.peek-tip` | Its tip. | `8` |  |
| `start.tile.peek-room` | The least room between it and the window's edge. | `8` |  |

### start.switch

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.switch.radius` | Corner radius. | `radius.small` |  |
| `start.switch.on` | While switched on or shown. | `state.pressed` |  |
| `start.switch.hover` | While the pointer is on it. | `state.hover` |  |
| `start.switch.line` | Outline or dividing line. | `border.subtle` |  |

### start.panel

The panel beside the page: details, properties, versions, notes.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `start.panel.name` | The text size of the document's name. | `15` |  |
| `start.panel.name-weight` | Name: font weight. | `font.weight.bold` |  |
| `start.panel.heading` | The text size of a section's heading. | `12` |  |
| `start.panel.heading-line` | Heading: line width. | `18` |  |
| `start.panel.heading-weight` | Heading: font weight. | `font.weight.medium` |  |
| `start.panel.heading-ink` | Heading: text and icons. | `text.secondary` |  |
| `start.panel.value` | The text size of a value. | `13` |  |
| `start.panel.value-weight` | Value: font weight. | `font.weight.regular` |  |
| `start.panel.line` | Outline or dividing line. | `white / 0%` |  |
| `start.panel.title-line` | Title: outline or dividing line. | `white / 0%` |  |
| `start.panel.title-height` | Title: height. | `size.lg.height` |  |
| `start.panel.title-side` | Title: room at the sides. | `14` |  |
| `start.panel.gap` | Room between its parts. | `6` |  |
| `start.panel.box-line` | Box: outline or dividing line. | `border.subtle` |  |
| `start.panel.width` | How wide the panel is. | `340` |  |
| `start.panel.form` | The fields of Properties: how wide. | `325` |  |
| `start.panel.actions` | The band under them with Apply. | `64` |  |
| `start.panel.picture-width` | The document's picture: how wide. | `285` |  |
| `start.panel.picture-high` | How high. | `170` |  |
| `start.panel.notes-art` | The drawing of the empty notes. | `140` |  |
| `start.panel.art-width` | The drawing shown while nothing is chosen: how wide. | `200` |  |
| `start.panel.art-high` | How high. | `95` |  |
| `start.panel.graph` | The versions' lines and dots beside their names. | `100` |  |
| `start.panel.what` | What was done, in the history: how wide. | `150` |  |
| `start.panel.account` | The longest the account's name gets in the bar. | `150` |  |

### empty

A page or panel with nothing on it yet: a picture and a line of text under it.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `empty.art` | An empty page shows the app's mark, or the sign of the place it is. One of `"mark"`, `"place"`. | `place` |  |
| `empty.art-size` | Art: size. | `64` |  |
| `empty.panel-art` | The picture of a panel, for each place alike. | `112` |  |
| `empty.art-ink` | Art: text and icons. | `icon.quiet` |  |
| `empty.gap` | Room between its parts. | `16` |  |
| `empty.text` | Text size. | `font.size.body` |  |
| `empty.line` | Line width. | `1.5` |  |
| `empty.ink` | Text and icons. | `text.secondary` |  |
| `empty.width` | The widest its text gets before it wraps. | `420` |  |
| `empty.notes` | The picture of a document without notes. | `surface.control` |  |

### version-graph

The lines and dots beside the versions in the history.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `version-graph.line` | The open workspace's line. | `4` |  |
| `version-graph.line-other` | The other workspaces' lines, and those between two workspaces. | `2` |  |
| `version-graph.version` | A version's dot: its radius. | `5` |  |
| `version-graph.change` | A change's dot: its radius. | `3` |  |
| `version-graph.start` | The dot of Start, and of the point a branch came from: its radius. | `4` |  |
| `version-graph.workspace` | The ring of a workspace's newest state: its outer radius. | `7` |  |
| `version-graph.hole` | The hole in that ring: its radius. | `4` |  |
| `version-graph.bar` | The bar under Start: how thick it is. | `2` |  |
| `version-graph.lane-1` | The first workspace's line and dots. | `accent.fill` |  |
| `version-graph.lane-2` | The second's; after the sixth they start again. | `warning.fill` |  |
| `version-graph.lane-3` | The third's. | `#3ad4a7` |  |
| `version-graph.lane-4` | The fourth's. | `#b689be` |  |
| `version-graph.lane-5` | The fifth's. | `border.focus` |  |
| `version-graph.lane-6` | The sixth's. | `#b88a00` |  |
| `version-graph.release` | The triangle of a release: half its width. | `6` |  |
| `version-graph.stem` | The line down from Start. | `8` |  |
| `version-graph.foot` | The bar under it: half its width. | `6` |  |
| `version-graph.row-on` | The chosen row. | `state.selected` |  |
| `version-graph.row-hover` | The row under the pointer. | `state.hover` |  |
| `version-graph.pending` | The badge of a release that waits to be approved. | `accent.fill` |  |
| `version-graph.released` | Of one that is out. | `success.fill` |  |
| `version-graph.item-hover` | An item of a version's properties under the pointer. | `state.hover` |  |

### compare

Two versions side by side: the bar over them, the list of what differs and compared code.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `compare.name` | The two names in Classic's bar. | `accent.text` |  |
| `compare.changed` | The mark of a feature that differs. | `warning.text` |  |
| `compare.added` | Of one that only the target has. | `success.fill` |  |
| `compare.dot-line` | The edge of the dot on a tab without differences. | `border.control` |  |
| `compare.base-row` | The base's row in lists, and a chosen feature's. | `accent.outline` |  |
| `compare.target-row` | The target's row. | `danger.soft` |  |
| `compare.units` | The units under a side's name. | `text.secondary` |  |
| `compare.value` | A value's text. | `text.primary` |  |
| `compare.thumb` | The scroll bars of compared code. | `icon.quiet` |  |
| `compare.code-gutter` | Behind the line numbers of compared code. | `surface.control` |  |
| `compare.code-gap` | The hatching where the other side has lines. | `border.subtle` |  |
| `compare.gone` | A line that is taken out. | `danger.soft` |  |
| `compare.gone-bar` | The bar before it. | `danger.fill` |  |
| `compare.gone-mark` | The part of it that differs. | `danger.fill / 22%` |  |
| `compare.new` | A line that is put in. | `success.soft` |  |
| `compare.new-bar` | The bar before it. | `success.fill` |  |
| `compare.new-mark` | The part of it that differs. | `success.fill / 22%` |  |
| `compare.strategy` | The sign on a merge strategy's card: its width, and half its height. | `24` |  |
| `compare.kept` | The tick at a change the merge keeps. | `success.fill` |  |
| `compare.lost` | The mark at a tab that goes with the merge. | `warning.text` |  |
| `compare.why` | The sign that says why a tab can't be merged. | `accent.fill` |  |
| `compare.notice-line` | The frame of a merge's notice. | `warning.outline` |  |

### prefs

The preferences and the dialogs they open.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `prefs.account` | The user's name in the header: how wide at most. | `180` |  |
| `prefs.band` | The band over a page with its name. | `60` |  |
| `prefs.legend` | The card that explains the marks of the keys. | `210` |  |
| `prefs.chips` | The column of the keys before the shortcuts' names. | `179` |  |
| `prefs.keys-field` | The field a new shortcut is pressed in. | `196` |  |
| `prefs.warning` | A warning in the Edit shortcut popup: how tall at least. | `54` |  |
| `prefs.popup-line` | The Edit shortcut popup's outline. | `modal.line` |  |
| `prefs.tools` | The list of the shortcut toolbar's tools: how wide. | `327` |  |
| `prefs.tools-tall` | And how tall. | `205` |  |
| `prefs.editor` | The fields under a list. | `460` |  |
| `prefs.info` | The popup with the keys that can't be used. | `272` |  |
| `prefs.info-left` | From its sign to the popup. | `28` |  |
| `prefs.info-up` | How far the popup begins above its sign. | `94` |  |
| `prefs.info-cell` | A key in it. | `118` |  |
| `prefs.language` | The list of languages. | `170` |  |
| `prefs.off-line` | The outline of a list that can't be opened. | `border.control` |  |
| `prefs.invalid` | What is wrong with a name, under its field. | `text.invalid` |  |
| `prefs.note` | A note under a setting. | `text.secondary` |  |
| `prefs.rule-line` | The outline of an export rule's field. | `border.control` |  |
| `prefs.complete` | The list of placeholders that fit: how tall at most. | `220` |  |
| `prefs.complete-on` | The chosen placeholder in it. | `state.selected` |  |
| `prefs.placeholder` | A placeholder in an export rule. | `text.action` |  |
| `prefs.action` | The column of a table's buttons. | `90` |  |
| `prefs.head-line` | The line under the head of the table of material libraries. | `border.subtle` |  |
| `prefs.library-cell` | A column of the Add libraries dialog. | `181` |  |
| `prefs.library-body` | The dialog's lists: how tall. | `271` |  |
| `prefs.library-nav` | The list on its left. | `195` |  |
| `prefs.library-rows` | Its table: how tall at most. | `187` |  |
| `prefs.library-foot` | Its band with the buttons. | `58` |  |
| `prefs.library-on` | The chosen library. | `state.selected` |  |
| `prefs.radio-line` | The ring of a choice that is off. | `border.control` |  |

### color-scale

The scale over the part that says what an analysis' colours mean.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `color-scale.map` | How wide its colours are. | `600` |  |
| `color-scale.tick` | The marks dragged to move an end of the scale. | `3` |  |
| `color-scale.tick-ink` | Tick: text and icons. | `text.primary` |  |
| `color-scale.outside` | The colour of what lies beyond an end. | `8` |  |
| `color-scale.top` | How far below the view's top it stands. | `8` |  |
| `color-scale.bound` | The value at an end, which a click changes. | `text.link` |  |
| `color-scale.hover` | While the pointer is on it. | `surface.panel` |  |

### slide

The sliders of Isolate and Make transparent in Classic; elsewhere the line and the knob are the form's.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `slide.tall` | The room it answers the pointer in. | `15` |  |
| `slide.width` | Width. | `183` |  |
| `slide.band` | The track that shows what the slider does, from clear to solid. | `7` |  |
| `slide.line` | Line width. | `2` |  |
| `slide.knob` | Knob size. | `11` |  |
| `slide.rim` | Around the knob. | `border.control` |  |
| `slide.clear` | Where the track starts to show what is clear. | `accent.fill` |  |

### print

The panel over the view that sets up a print.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `print.width` | The Print setup panel. | `220` |  |
| `print.tall` | And how tall. | `132` |  |

### release

The release settings, the numbering schemes and the workflow.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `release.watermark` | A watermark's name and its field in the settings. | `230` |  |
| `release.note` | A note under a setting: how wide at most. | `700` |  |
| `release.scheme` | The form of a new revision scheme. | `530` |  |
| `release.scheme-preview` | Its list of revisions: how tall. | `46` |  |
| `release.scheme-list` | The list of revision schemes. | `525` |  |
| `release.suffix` | The field of the suffix. | `167` |  |
| `release.name-label` | The part of a display name before its field. | `130` |  |
| `release.name-field` | The field of a display name's part. | `300` |  |
| `release.property` | A field of a custom property. | `320` |  |
| `release.columns` | The columns of a revision table's template: how tall at least. | `338` |  |
| `release.chart` | The drawing that explains a numbering scheme. | `600` |  |
| `release.chart-prefix` | The word over its prefix. | `75` |  |
| `release.chart-min` | The word over its least length. | `66` |  |
| `release.chart-next` | The word over its next number. | `46` |  |
| `release.version-cell` | The column of the version graph beside the versions to pick from. | `70` |  |
| `release.version-line` | The line in it. | `1.5` |  |
| `release.version-line-left` | From the column's edge to the line. | `34.5` |  |
| `release.version-line-end` | From a row's edge to the line's end at the first and the last version. | `18` |  |
| `release.found` | The picture beside a document that was found. | `74` |  |
| `release.nav-mark` | The bar beside the chosen page of the company's settings. | `3` |  |
| `release.nav-line` | The line beside the pages and around a property's form. | `border.subtle` |  |
| `release.option-on` | The option under the pointer in a numbering scheme's lists. | `accent.fill` |  |
| `release.row-hover` | A custom property under the pointer. | `state.hover` |  |
| `release.close` | Under the cross that closes the workflow. | `surface.panel / 30%` |  |
| `release.config-name` | The names of a Part Studio's configuration inputs in Add items. | `110` |  |
| `release.config-field` | Their fields. | `140` |  |
| `release.arrow` | The arrow that opens a Part Studio in Add items, and the one of an item with drawings. | `16` |  |
| `release.studio-picture` | The room of an item's picture in Add items. | `70` |  |
| `release.picker` | The list to pick from in Add items. | `500` |  |
| `release.picker-tall` | How tall Add items' two lists are. | `510` |  |
| `release.comments-tall` | How tall a candidate's comments are. | `380` |  |
| `release.row-side` | Beside an item of the candidate. | `20` |  |
| `release.row-child` | Beside the drawing of an item. | `40` |  |
| `release.picture` | An item's picture. | `54` |  |
| `release.revision` | An item's Revision field. | `117` |  |
| `release.reject-menu` | The menu beside Reject. | `110` |  |
| `release.picked` | An item picked in Add items. | `state.selected` |  |
| `release.chosen` | The chosen draft. | `state.selected` |  |
| `release.person` | The chip of an approver or observer. | `accent.soft` |  |
| `release.menu-hover` | A row of the footer's menus under the pointer. | `state.hover` |  |
| `release.menu-text` | The text of the footer's menus. | `text.primary` |  |
| `release.new-mark` | The corner of an item or field that is new in the candidate. | `warning.fill` |  |
| `release.link` | The link in an item's band. | `accent.text` |  |
| `release.help` | The ? beside the required fields. | `accent.fill` |  |
| `release.danger-line` | The edge of an item's band that stops the release. | `danger.outline` |  |
| `release.reject-line` | The line between Reject and its arrow. | `danger.outline` |  |
| `release.submit-off` | Submit while it can't be clicked. | `button.off` |  |
| `release.reject-off` | Reject while it can't be clicked. | `danger.soft` |  |

### progress

What shows that something is loading or how far it is.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `progress.page` | A window whose document still opens. | `surface.app` |  |
| `progress.veil` | Over what is there already. | `surface.app / 80%` |  |
| `progress.ring` | Ring. | `state.pressed` |  |
| `progress.arc` | The part of the ring that turns. | `accent.fill` |  |
| `progress.radius` | The ring's radius, as a share of its box. | `0.42` |  |
| `progress.stroke` | The ring's width, as a share of its radius. | `0.2` |  |
| `progress.ends` | The turning part's ends. One of `"flat"`, `"round"`. | `round` |  |
| `progress.large` | The box of a page's ring, of a list row's and of the one over the 3D view. | `40` |  |
| `progress.small` | The box of a list row's ring. | `16` |  |
| `progress.view` | The box of the ring over the 3D view. | `26` |  |
| `progress.gap` | From the page's ring to its text. | `14` |  |
| `progress.lift` | How far that text moves up into the ring's box. | `0` |  |
| `progress.text` | Text size. | `font.size.body` |  |
| `progress.ink` | Text and icons. | `text.secondary` |  |
| `progress.pill` | Under the ring over the 3D view. | `surface.raised` |  |
| `progress.pill-room` | Around the ring over the 3D view. | `6` |  |
| `progress.pill-radius` | Pill: corner radius. | `24` |  |
| `progress.pill-shadow` | Pill: shadow. | `{ blur = 3, color = black / 8%, y = 1 }, { blur = 24, color = black / 12%, y = 8 }` | `{ blur = 3, color = black / 35%, y = 1 }, { blur = 24, color = black / 40%, y = 8 }` |
| `progress.bar-width` | Bar: width. | `96` |  |
| `progress.bar-height` | Bar: height. | `4` |  |
| `progress.bar-track` | Bar: track. | `state.pressed` |  |
| `progress.bar-fill` | Bar: background. | `accent.fill` |  |
| `progress.done` | The steps of a running job. | `success.text` |  |
| `progress.waiting` | A step still to come. | `text.faint` |  |
| `progress.failed` | A step that went wrong. | `danger.text` |  |

### tooltip

| Key | What it does | Light | Dark |
|---|---|---|---|
| `tooltip.height` | The name's band, which is all of a short tooltip. | `size.sm.height` |  |
| `tooltip.padding` | Room around it. | `8` |  |
| `tooltip.radius` | Corner radius. | `size.sm.radius` |  |
| `tooltip.side` | Around a dialog control's text, which has no body. | `space.sm` |  |
| `tooltip.top` | Room above. | `space.xs` |  |
| `tooltip.bottom` | Room below. | `space.xs` |  |
| `tooltip.width` | The widest a tooltip gets before its text wraps. | `320` |  |
| `tooltip.owner` | The widest item whose tooltip stands under its middle; a wider one's stands by the pointer (0: all do). | `200` |  |
| `tooltip.shadow` | Shadow. | `{ blur = 2, color = black / 12%, y = 1 }, { blur = 12, color = black / 14%, y = 4 }` | `{ blur = 2, color = black / 40%, y = 1 }, { blur = 12, color = black / 40%, y = 4 }` |

### view3d

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.background` | Behind the parts. | `surface.app` |  |
| `view3d.sheet-surround` | The gray around a drawing's sheet. | `surface.app` |  |
| `view3d.origin` | The origin and point bodies. | `grey.800` | `grey.200` |
| `view3d.unshaded-face` | Every face in the hidden-line view. | `#f3f3f4` | `#161618` |

### view3d.highlight

Faces, edges and outlines under the pointer or picked.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.highlight.hover` | Lines, edges and points. | `#c47000` | `#ffc685` |
| `view3d.highlight.selected` | While selected. | `#a84a00` | `#ffa90a` |
| `view3d.highlight.chip` | The entity of a dialog's hovered chip. | `#7c8500` | `#f2ff80` |
| `view3d.highlight.hover-fill` | The same on faces, parts and regions. | `#ffc685` |  |
| `view3d.highlight.selected-fill` | While selected, background. | `#ffa90a` |  |
| `view3d.highlight.chip-fill` | Chip: background. | `#f2ff80` |  |
| `view3d.highlight.ghost` | A hidden part whose row is selected. | `view3d.mate.selected` |  |
| `view3d.highlight.mark` | How it lies over a line or a point. A lit line or point: its own colour showing through the middle, or covered, with a smooth edge. One of `"see-through"`, `"solid"`. | `solid` |  |
| `view3d.highlight.body` | Over a selected part, and over a selected surface. | `view3d.highlight.selected-fill / 50%` |  |
| `view3d.highlight.surface` | Over a selected surface. | `view3d.highlight.selected-fill / 50%` |  |
| `view3d.highlight.edge-middle` | The ring at the middle of the edge under the pointer. | `#000000` |  |
| `view3d.highlight.mate-pick` | A corner picked for a mate's dialog. | `view3d.highlight.selected` |  |
| `view3d.highlight.previewed-edge` | The edges of a part whose row is under the pointer. | `view3d.highlight.hover` |  |
| `view3d.highlight.previewed-hidden` | The same, behind other parts. | `view3d.highlight.hover` |  |
| `view3d.highlight.hidden` | The edges of a lit part behind other parts. | `view3d.highlight.hover` |  |
| `view3d.highlight.ghost-edge` | The edges of a part's ghost. | `view3d.highlight.selected` |  |
| `view3d.highlight.part-of-selected` | The outline of a part while one of its faces, edges or corners is selected. | `#b8621a` | `#ffa04a` |
| `view3d.highlight.part-of-connector` | The outline of the part a lit mate connector is on. | `#a87c2c` | `#f2c36c` |

### view3d.edge

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.edge.shaded` | A part's edges in the shaded modes. | `#3a3c40` | `#2a2b2e` |
| `view3d.edge.unshaded` | In the hidden-line and wireframe modes. | `grey.900` | `grey.200` |
| `view3d.edge.hidden` | The edges behind a part, shaded and unshaded. | `#7d8189` | `#72767e` |
| `view3d.edge.hidden-unshaded` | The same in the hidden-line modes. | `#cdcdd2` | `#46474c` |
| `view3d.edge.boundary` | "Highlight boundary edges": a surface's open edges. | `red.600` | `red.400` |
| `view3d.edge.removed` | Around a part that a feature removes. | `#ffc04c` |  |
| `view3d.edge.ink` | An unlit part edge's opacity. | `0.72` |  |
| `view3d.edge.part-base` | A part's edges: this colour plus a share of the part's own (in linear light). | `#1d1d1d` | `#272727` |
| `view3d.edge.part-share` | How much of the part's own colour its edges take. | `0.06` | `0.08` |
| `view3d.edge.dark-part-base` | The same on a very dark part. | `#1d1d1d` | `#555555` |
| `view3d.edge.dark-part-share` | How much of the part's own colour they take there. | `0.06` | `2` |
| `view3d.edge.mesh` | The triangles of a mesh. | `view3d.edge.shaded` |  |

### view3d.point.hover

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.point.hover.disc` | Its fill. | `view3d.highlight.hover` | `#f8c488` |
| `view3d.point.hover.ring` | Ring. | `#8a4e00` | `#c49a6a` |
| `view3d.point.hover.center` | The point in its middle. | `#d98f2e` | `#ffd8ac` |

### view3d.point.selected

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.point.selected.disc` | Its fill. | `view3d.highlight.selected` | `#fac012` |
| `view3d.point.selected.ring` | Ring. | `#762f00` | `#c4960b` |
| `view3d.point.selected.center` | The point in its middle. | `#c2661f` | `#ffd65b` |

### view3d.point.hover-on-selected

Hovered, on a selected edge.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.point.hover-on-selected.disc` | Its fill. | `view3d.highlight.hover` | `#f8c488` |
| `view3d.point.hover-on-selected.ring` | Ring. | `#8a4e00` | `#c49a6a` |
| `view3d.point.hover-on-selected.center` | The point in its middle. | `view3d.highlight.selected` | `#ffb32e` |

### view3d.plane

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.plane.fill` | Background. | `#7d8aa3 / 6.5%` | `#a9b6cc / 6%` |
| `view3d.plane.outline` | Outline. | `#5b6b86 / 50%` | `#a9b6cc / 42%` |
| `view3d.plane.text` | Text. | `#5f6d88` | `#8b95a5` |
| `view3d.plane.rim` | Round the name, so that a part's edge doesn't run through it; width in px, 0: none. | `surface.app` |  |
| `view3d.plane.rim-width` | Rim: width. | `1.5` | `1` |
| `view3d.plane.selected` | Laid over the fill of a selected plane. | `#ffc862 / 77%` |  |
| `view3d.plane.selected-text` | The selected plane's name, on that fill. | `#4a3200` |  |
| `view3d.plane.picked` | The same for a plane picked in an open dialog's field. | `#fad082 / 40%` |  |
| `view3d.plane.name-inset` | The room between a plane's edges and its name, px. | `8` |  |
| `view3d.plane.corner` | The corners' radius, a share of the shorter side; 0: square corners. | `0.015` |  |
| `view3d.plane.width` | The border's width in px. | `1.25` |  |
| `view3d.plane.handle` | What resizes a selected plane, at its corners: at rest, under the pointer, and the rim round it. | `accent.fill` |  |
| `view3d.plane.handle-hover` | Handle: while the pointer is on it. | `accent.text` |  |
| `view3d.plane.handle-rim` | Handle: rim. | `#ffffff` |  |
| `view3d.plane.handle-size` | Its width in px without the rim; 0: an open ring. | `8` |  |

### view3d.region

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.region.fill` | Closed regions of the sketch being edited. | `#9aa5af / 26.5%` |  |
| `view3d.region.selected` | A selected region of the sketch being edited. | `#f9bd3f / 60%` |  |
| `view3d.region.picked` | A region picked outside sketch mode. | `#ffbe40 / 64%` |  |

### view3d.select-box

The box dragged over the view: its line's colour, and how strong the line and the pixel beside it are.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.select-box.window` | Dragged to the right: takes what lies wholly inside. | `accent.fill` | `#7ea4f0` |
| `view3d.select-box.crossing` | Dragged to the left: takes what it touches. | `#b9780a` | `#ffc04c` |
| `view3d.select-box.zoom` | Zoom to window. | `#5486e4` | `#a9c4f7` |
| `view3d.select-box.line` | Line width. | `1` |  |
| `view3d.select-box.soft` | How strong the pixel beside the line is. | `0.35` |  |

### view3d.sketch

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch.defined` | Lines that can't move any more. | `grey.900` | `grey.100` |
| `view3d.sketch.under-defined` | Lines that can still move. | `#2563d9` | `#7eaaf5` |
| `view3d.sketch.frame` | The open sketch's frame, and its name on that. | `#5486e4` | `#5a7fc4` |
| `view3d.sketch.name` | The open sketch's name, on its frame. | `#2f5cad` | `#8fb2f2` |
| `view3d.sketch.conflict` | Lines whose constraints contradict each other. | `red.600` | `red.400` |
| `view3d.sketch.inactive` | Sketches that aren't being edited, and wire bodies. | `#8a8a8a` | `grey.500` |
| `view3d.sketch.handle` | A spline's handles. | `grey.500` |  |
| `view3d.sketch.trim` | The middle of the piece Trim would take. | `#8a4e00` | `#d7bb94` |
| `view3d.sketch.mirror` | The line picked in the Mirror tool. | `view3d.highlight.chip` | `#f2ff80` |

### view3d.dimension

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.dimension.driving` | One that sets a size. | `view3d.sketch.defined` |  |
| `view3d.dimension.driven` | One that only shows a size. | `grey.600` | `grey.400` |
| `view3d.dimension.hover` | The lines of the one under the pointer, and of a picked one. | `#9c7611` | `#fcda7f` |
| `view3d.dimension.selected` | While selected. | `#6f5610` | `#dba517` |
| `view3d.dimension.callout` | A hole's callout. | `view3d.sketch.defined` |  |
| `view3d.dimension.shown` | One of a sketch that is only shown. | `view3d.dimension.driving` |  |
| `view3d.dimension.shown-hover` | The lines of a dimension of a shown sketch, under the pointer. | `view3d.dimension.hover` |  |
| `view3d.dimension.shown-box` | The box behind its value then. | `#aa9c85` |  |

### view3d.tool

The preview of a body that a Remove or Intersect cuts with.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tool.fill` | Background. | `grey.800` | `grey.200` |
| `view3d.tool.failed` | The same when the feature failed. | `red.600` | `red.400` |

### view3d.handle.idle

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.idle.outline` | Outline. | `#70757f` |  |
| `view3d.handle.idle.middle` | Between its outlines. | `#ffffff` |  |

### view3d.handle.quiet

The same where it stands back: the explode triad, a rotation's idle ring.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.quiet.outline` | Outline. | `#878c95` |  |
| `view3d.handle.quiet.middle` | Between its outlines. | `#d5d8dd` |  |

### view3d.handle.hovered

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.hovered.outline` | Outline. | `#2a5fc4` |  |
| `view3d.handle.hovered.middle` | Between its outlines. | `#a9c4f7` |  |

### view3d.handle.dragged

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.dragged.outline` | Outline. | `#2a5fc4` |  |
| `view3d.handle.dragged.middle` | Between its outlines. | `#2a5fc4` |  |

### view3d.handle.triad

The move triad with its rings and squares.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.triad.outline` | Outline. | `view3d.handle.quiet.outline` |  |
| `view3d.handle.triad.middle` | Between its outlines. | `view3d.handle.quiet.middle` |  |

### view3d.handle.triad-hovered

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.triad-hovered.outline` | Outline. | `view3d.handle.hovered.outline` |  |
| `view3d.handle.triad-hovered.middle` | Between its outlines. | `view3d.handle.hovered.middle` |  |

### view3d.handle.transform

Transform's, with arrows and rings alone.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.transform.outline` | Outline. | `view3d.handle.idle.outline` |  |
| `view3d.handle.transform.middle` | Between its outlines. | `view3d.handle.idle.middle` |  |

### view3d.handle.transform-hovered

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.transform-hovered.outline` | Outline. | `view3d.handle.hovered.outline` |  |
| `view3d.handle.transform-hovered.middle` | Between its outlines. | `view3d.handle.hovered.middle` |  |

### view3d.handle.turn

A rotation's ring, and the lines from its axis.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.turn.outline` | Outline. | `view3d.handle.quiet.outline` |  |
| `view3d.handle.turn.middle` | Between its outlines. | `view3d.handle.quiet.middle` |  |

### view3d.handle.tangent

The two-headed one along an edge (a flange's length).

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.tangent.outline` | Outline. | `view3d.handle.idle.outline` |  |
| `view3d.handle.tangent.middle` | Between its outlines. | `view3d.handle.idle.middle` |  |

### view3d.handle.tangent-hovered

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.tangent-hovered.outline` | Outline. | `view3d.handle.hovered.outline` |  |
| `view3d.handle.tangent-hovered.middle` | Between its outlines. | `view3d.handle.hovered.middle` |  |

### view3d.handle.tangent-dragged

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.tangent-dragged.outline` | Outline. | `view3d.handle.dragged.outline` |  |
| `view3d.handle.tangent-dragged.middle` | Between its outlines. | `view3d.handle.dragged.middle` |  |

### view3d.handle.section

Those that move and turn a section.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.section.outline` | Outline. | `view3d.handle.idle.outline` |  |
| `view3d.handle.section.middle` | Between its outlines. | `view3d.handle.idle.middle` |  |

### view3d.handle.section-hovered

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.section-hovered.outline` | Outline. | `view3d.handle.hovered.outline` |  |
| `view3d.handle.section-hovered.middle` | Between its outlines. | `view3d.handle.hovered.middle` |  |

### view3d.handle.section-dragged

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.section-dragged.outline` | Outline. | `view3d.handle.dragged.outline` |  |
| `view3d.handle.section-dragged.middle` | Between its outlines. | `view3d.handle.dragged.middle` |  |

### view3d.handle.pull

The arrow of the direction a draft is pulled in.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.handle.pull.outline` | Outline. | `view3d.handle.idle.outline` |  |
| `view3d.handle.pull.middle` | Between its outlines. | `view3d.handle.idle.middle` |  |

### view3d.mate

A mate's sign: its coloured part, that of an inactive mate, and the square behind a hovered or selected one. `paper` and `ink` are its white parts and its strokes, and a connector's disc.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.mate.fill` | Background. | `#a9c4f7` |  |
| `view3d.mate.inactive` | The coloured part of a mate that is off. | `#c9c9ce` |  |
| `view3d.mate.paper` | Its white parts. | `#ffffff` |  |
| `view3d.mate.ink` | Text and icons. | `view3d.edge.shaded` |  |
| `view3d.mate.hover` | While the pointer is on it. | `#ffebd3` |  |
| `view3d.mate.selected` | While selected. | `#ffd591` |  |
| `view3d.mate.hover-on-selected` | While the pointer is on it, while switched on or shown, while selected. | `#ffc562` |  |
| `view3d.mate.point-paper` | The inside of the points a mate connector can stand on. | `view3d.mate.paper` |  |
| `view3d.mate.origin` | The dot of a selected origin. | `view3d.point.selected.disc` |  |
| `view3d.mate.origin-ring` | Its ring. | `view3d.point.selected.ring` |  |
| `view3d.mate.origin-picked` | The dot of an origin picked for a mate's dialog. | `view3d.point.selected.disc` |  |
| `view3d.mate.origin-picked-ring` | Its ring. | `view3d.point.selected.ring` |  |

### view3d.compare

What only one of two compared versions has.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.compare.base` | Only the older one has it. | `#90cff1` |  |
| `view3d.compare.target` | Only the newer one has it. | `#dd5228` |  |

### view3d.sheet

What is hovered, picked or drawn on a drawing's sheet, which is white paper in every theme.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sheet.hover` | While the pointer is on it. | `#c47000` |  |
| `view3d.sheet.selected` | While selected. | `#a84a00` |  |
| `view3d.sheet.related` | What belongs to the hovered or selected thing: a section's cut line, a view's origin, a table's grips. | `#628fe2` |  |
| `view3d.sheet.center` | The middle of a circle being moved. | `#2f5cad` |  |
| `view3d.sheet.group` | The other members of a group of annotations, and the glow round them. | `#f7d774` |  |
| `view3d.sheet.group-halo` | The glow round them. | `#fdf3d0` |  |
| `view3d.sheet.rim` | The rim of a selected annotation's diamonds. | `#4d4d54` |  |
| `view3d.sheet.grip-edge` | The edge of a selected note's grips. | `#f6d3a4` |  |
| `view3d.sheet.drawn` | A tool's own lines while it is used. | `#4474c9` |  |
| `view3d.sheet.mark` | The points and jogs of a tool's outline. | `view3d.sheet.selected` |  |
| `view3d.sheet.snap` | The point under the pointer, and for the tools that only take points, with a rim. | `#d07f1a` |  |
| `view3d.sheet.point` | The same for tools that only take points. | `#ee6a10` |  |
| `view3d.sheet.point-rim` | Point: rim. | `#ffe9d9` |  |
| `view3d.sheet.anchor` | Where a note's leader takes hold: a point, or somewhere on a line. | `view3d.sheet.point` |  |
| `view3d.sheet.on-line` | While switched on or shown, outline or dividing line. | `view3d.sheet.point` |  |
| `view3d.sheet.guide` | The line that the pointer keeps to, and the cross on it. | `#cc6cc6` |  |
| `view3d.sheet.guide-cross` | The cross on it. | `#cf3f3a` |  |
| `view3d.sheet.ghost` | A view being placed: its lines, a detail's, and its frame. | `#9f9fa3` |  |
| `view3d.sheet.ghost-detail` | A detail view's lines. | `#a6a6ab` |  |
| `view3d.sheet.ghost-frame` | Its frame. | `#a6a6ab` |  |
| `view3d.sheet.cells-dragged` | The cells of a table: while dragging over them, and selected. | `#f6d3a4` |  |
| `view3d.sheet.cells` | A table's selected cells. | `#2f5cad` |  |
| `view3d.sheet.error` | What can't be done here, and an annotation that has lost its reference. | `#cf3f3a` |  |
| `view3d.sheet.dangling` | An annotation that has lost its reference. | `#dd5228` |  |
| `view3d.sheet.sign` | Behind the sign of a constraint in a drawing's sketch. | `#ffffff / 80%` |  |
| `view3d.sheet.sign-hover` | The sign under the pointer. | `view3d.sheet.hover / 25%` |  |
| `view3d.sheet.sign-selected` | The picked one. | `view3d.sheet.selected / 35%` |  |
| `view3d.sheet.sign-error` | One that can't hold. | `view3d.sheet.error / 30%` |  |

### view3d.error

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.error.line` | Outline or dividing line. | `red.600` | `red.400` |
| `view3d.error.ghost` | A failed feature's instances that aren't in the result. | `red.600 / 50%` | `red.400 / 50%` |
| `view3d.error.part` | Its part of the result, laid over the shading. | `red.600 / 25%` | `red.400 / 25%` |
| `view3d.error.overlap` | What two parts share. | `view3d.error.line` |  |

### view3d.debug

What FeatureScript's debug() shows.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.debug.line` | Outline or dividing line. | `#ff2bc1` |  |
| `view3d.debug.point` | A point it shows. | `#e224e3` |  |

### view3d.axis

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.axis.x` | The X axis. | `#d0413b` | `#ea6a64` |
| `view3d.axis.y` | The Y axis. | `#2c8f4e` | `#5cbf80` |
| `view3d.axis.z` | The Z axis. | `#2f66d0` | `#6c97e6` |
| `view3d.axis.x-letter` | The X beside the view cube. | `danger.text` |  |
| `view3d.axis.y-letter` | The Y beside the view cube. | `success.fill` |  |
| `view3d.axis.z-letter` | The Z beside the view cube. | `view3d.sketch.under-defined` |  |

### view3d.cube

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.cube.face` | Its six faces. | `white` | `#4a4a50` |
| `view3d.cube.frame` | Edges, corners and arrows. | `grey.300` | `grey.900` |
| `view3d.cube.highlight` | What the pointer is on. | `#ffc685` |  |
| `view3d.cube.label` | The faces' names. | `grey.700` | `grey.100` |

### view3d.cube.solid

The new look's bevelled cube; its axes are `view3d.axis`.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.cube.solid.body` | Under the parts' light (`view3d.light`). | `#edeff4` | `#4c4f55` |
| `view3d.cube.solid.shade` | How much of that light's shade the faces take (0: none, all the body's colour). | `0.54` | `0.75` |
| `view3d.cube.solid.rim` | How much more light the bevels catch. | `0.35` | `0.06` |
| `view3d.cube.solid.outline` | Outline. | `#0000003d` | `#00000080` |
| `view3d.cube.solid.label` | The faces' names. | `#17181b` | `#f7f7f9` |
| `view3d.cube.solid.hover` | Laid over the face, edge or corner under the pointer: see-through, so the body's shading stays. | `#2563eb / 50%` | `#5b8def / 50%` |
| `view3d.cube.solid.hover-strong` | A hovered arrow. | `#5b8def` | `#7ba4f7` |
| `view3d.cube.solid.arrow` | Arrow. | `#a0a5ae` | `#82858f` |

### view3d.part

The default parts' colours, in the order parts get them.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.part.first` | The first part. | `#d8dadd` |  |
| `view3d.part.second` | The second part. | `#9da0a5` |  |
| `view3d.part.third` | The third part. | `#3f6fd1` |  |
| `view3d.part.fourth` | The fourth part. | `#e6e6e4` |  |
| `view3d.part.fifth` | The fifth part. | `#8cc3ee` |  |
| `view3d.part.sixth` | The sixth part. | `#f0812f` |  |
| `view3d.part.seventh` | The seventh part. | `#64676c` |  |
| `view3d.part.eighth` | The eighth part. | `#f2b632` |  |
| `view3d.part.neutral` | The parts while their overlap is shown. | `view3d.part.first` |  |

### view3d.light

The light on parts, in shares of a part's own colour.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.light.soft` | How much of this light shows; 0: one plain light. | `1` |  |
| `view3d.light.sky` | From above. | `0.6` | `0.5` |
| `view3d.light.ground` | Thrown back from below. | `0.58` | `0.35` |
| `view3d.light.key` | The main light. | `0.45` | `0.48` |
| `view3d.light.wrap` | How far the key light reaches round a part. | `0.2` | `0.12` |
| `view3d.light.fill` | The light that softens the shadows. | `0.12` |  |
| `view3d.light.rim` | Rim width. | `0.1` | `0.16` |
| `view3d.light.gloss` | How much of the preferences' specular light shines, so that a pale part doesn't burn out to white. | `0.3` |  |
| `view3d.light.shadow` | The parts' shadow on the ground. | `0.26` | `0.45` |
| `view3d.light.contact` | How much darker it is where a part touches the ground. | `0.42` | `0.6` |
| `view3d.light.pool` | How much lighter the ground is round the parts, so that their shadow shows on a dark one. | `0` | `0.07` |

### view3d.section

A cut face: its outline's share of the part's colour and ink, its hatch and the section plane's tint over it.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.section.edge` | Edge width. | `0.22` |  |
| `view3d.section.ink` | How dark the outline is. | `0.85` |  |
| `view3d.section.hatch` | How strong the hatch is. | `0.55` |  |
| `view3d.section.tint` | How strong the plane's colour over it is. | `0.3` |  |

### view3d.callout

A label on a part or beside it (a hole's callout), and the rim that keeps it readable on both.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.callout.text` | Text. | `#26282c` | `#f1f1f3` |
| `view3d.callout.rim` | Rim. | `surface.app` |  |

### view3d.sketch-tool

What a sketch's tools draw: values and dimension lines, the geometry being drawn, a trimmed path, a readout's box.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-tool.ink` | Text and icons. | `#26282c` | `#f1f1f3` |
| `view3d.sketch-tool.arrow` | Arrow. | `#3a3c40` | `#d5d7dc` |
| `view3d.sketch-tool.preview` | The geometry being drawn. | `#1f7fb8` | `#62b6e2` |
| `view3d.sketch-tool.path` | The path being trimmed. | `#5b6068` | `#a9adb5` |
| `view3d.sketch-tool.inference` | The dashes and squares that show what a point lines up with. | `#b9780a` | `#ffc94a` |
| `view3d.sketch-tool.related` | What belongs to the constraint or value under the pointer. | `#5486e4` | `#7ea4f0` |
| `view3d.sketch-tool.box-fill` | Box: background. | `#ffffff` | `#2a2a2e` |
| `view3d.sketch-tool.box-edge` | Box: edge. | `#c9ccd2` | `#4a4a50` |
| `view3d.sketch-tool.box-text` | Box: text. | `#5b6068` | `#c3c6cc` |

### view3d.other-ink.sketch

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.other-ink.sketch.defined` | Lines that can't move any more. | `#ededef` | `#29292d` |
| `view3d.other-ink.sketch.under-defined` | Lines that can still move. | `#7eaaf5` | `#2563d9` |
| `view3d.other-ink.sketch.frame` | The open sketch's frame, and its name on that. | `#5a7fc4` | `#5486e4` |
| `view3d.other-ink.sketch.name` | The open sketch's name, on its frame. | `#8fb2f2` | `#2f5cad` |
| `view3d.other-ink.sketch.conflict` | Lines whose constraints contradict each other. | `#ea6a64` | `#cf3f3a` |
| `view3d.other-ink.sketch.inactive` | Sketches that aren't being edited, and wire bodies. | `#7e7e86` | `#8a8a8a` |
| `view3d.other-ink.sketch.handle` | A spline's handles. | `#7e7e86` | `#86868d` |
| `view3d.other-ink.sketch.trim` | The middle of the piece Trim would take. | `#d7bb94` | `#8a4e00` |
| `view3d.other-ink.sketch.mirror` | The line picked in the Mirror tool. | `#f2ff80` | `#7c8500` |

### view3d.other-ink.dimension

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.other-ink.dimension.driving` | One that sets a size. | `#ededef` | `#29292d` |
| `view3d.other-ink.dimension.driven` | One that only shows a size. | `#a4a4ac` | `#5c5c62` |
| `view3d.other-ink.dimension.hover` | The lines of the one under the pointer, and of a picked one. | `#fcda7f` | `#9c7611` |
| `view3d.other-ink.dimension.selected` | While selected. | `#dba517` | `#6f5610` |
| `view3d.other-ink.dimension.callout` | A hole's callout. | `#ededef` | `#29292d` |
| `view3d.other-ink.dimension.shown` | One of a sketch that is only shown. | `view3d.other-ink.dimension.driving` |  |
| `view3d.other-ink.dimension.shown-hover` | The lines of a dimension of a shown sketch, under the pointer. | `view3d.other-ink.dimension.hover` |  |
| `view3d.other-ink.dimension.shown-box` | The box behind its value then. | `view3d.dimension.shown-box` |  |

### view3d.other-ink.tool

What a sketch's tools draw: values and dimension lines, the geometry being drawn, a trimmed path, a readout's box.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.other-ink.tool.ink` | Text and icons. | `#f1f1f3` | `#26282c` |
| `view3d.other-ink.tool.arrow` | Arrow. | `#d5d7dc` | `#3a3c40` |
| `view3d.other-ink.tool.preview` | The geometry being drawn. | `#62b6e2` | `#1f7fb8` |
| `view3d.other-ink.tool.path` | The path being trimmed. | `#a9adb5` | `#5b6068` |
| `view3d.other-ink.tool.inference` | The dashes and squares that show what a point lines up with. | `#ffc94a` | `#b9780a` |
| `view3d.other-ink.tool.related` | What belongs to the constraint or value under the pointer. | `#7ea4f0` | `#5486e4` |
| `view3d.other-ink.tool.box-fill` | Box: background. | `#2a2a2e` | `#ffffff` |
| `view3d.other-ink.tool.box-edge` | Box: edge. | `#4a4a50` | `#c9ccd2` |
| `view3d.other-ink.tool.box-text` | Box: text. | `#c3c6cc` | `#5b6068` |

### view3d.other-ink

A sketch's colours where the part behind it is light in a dark theme, or dark in a light one: they follow what lies behind them, not the theme.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.other-ink.hover` | What is under the pointer or picked. | `#ffc685` | `#c47000` |
| `view3d.other-ink.selected` | While selected. | `#ffa90a` | `#a84a00` |
| `view3d.other-ink.chip` | The entity of a dialog's hovered chip. | `#f2ff80` | `#7c8500` |
| `view3d.other-ink.rim` | The thin edge round its lines, points and values. | `#161618` | `#f3f3f4` |

### view3d.sketch-label

The values and small signs a sketch shows in the view.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-label.leader` | The line from a constraint's tile to what it belongs to. | `view3d.sketch.handle` |  |
| `view3d.sketch-label.variable` | The ƒx before a value that is a variable. | `view3d.dimension.driven` |  |
| `view3d.sketch-label.expression` | The ƒ before one that is an expression. | `view3d.dimension.driven` |  |
| `view3d.sketch-label.rest` | Under a pattern's value at rest. | `view3d.callout.rim` |  |
| `view3d.sketch-label.used-hover` | A used curve's mark. | `view3d.highlight.hover` |  |
| `view3d.sketch-label.used-selected` | Used: while selected. | `view3d.highlight.selected` |  |
| `view3d.sketch-label.snap` | The sign of the constraint a click would make, by the pointer. | `view3d.tile.idle.fill` |  |
| `view3d.sketch-label.snap-ink` | Snap: text and icons. | `view3d.tile.idle.ink` |  |
| `view3d.sketch-label.badge` | The same for a point on a curve. | `view3d.tile.idle.fill` |  |
| `view3d.sketch-label.badge-line` | The bar on both sides of its square. | `view3d.tile.idle.ink` |  |
| `view3d.sketch-label.badge-edge` | Its square. | `view3d.tile.idle.ink` |  |
| `view3d.sketch-label.badge-core` | In the middle of its square. | `view3d.tile.idle.fill` |  |
| `view3d.sketch-label.slider-edge` | Around the grip of a conic's slider. | `border.control` |  |

### view3d.sketch-label.readout

A polygon's diameter. `edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-label.readout.fill` | Background. | `view3d.sketch-tool.box-fill` |  |
| `view3d.sketch-label.readout.ink` | Text and icons. | `view3d.sketch-tool.box-text` |  |
| `view3d.sketch-label.readout.edge` | Edge. | `view3d.sketch-tool.box-edge` |  |

### view3d.sketch-label.hover

A dimension's value, and a pattern's. `edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-label.hover.fill` | Background. | `view3d.tile.hover.fill` |  |
| `view3d.sketch-label.hover.ink` | Text and icons. | `view3d.tile.hover.ink` |  |
| `view3d.sketch-label.hover.edge` | Edge. | `view3d.tile.hover.edge` |  |

### view3d.sketch-label.selected

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-label.selected.fill` | Background. | `view3d.tile.selected.fill` |  |
| `view3d.sketch-label.selected.ink` | Text and icons. | `view3d.tile.selected.ink` |  |
| `view3d.sketch-label.selected.edge` | Edge. | `view3d.tile.selected.edge` |  |

### view3d.sketch-label.conflict

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-label.conflict.fill` | Background. | `view3d.tile.conflict.idle.fill` |  |
| `view3d.sketch-label.conflict.ink` | Text and icons. | `view3d.tile.conflict.idle.ink` |  |
| `view3d.sketch-label.conflict.edge` | Edge. | `view3d.tile.conflict.idle.edge` |  |

### view3d.sketch-label.offset

Offset's distance under the pointer. `edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-label.offset.fill` | Background. | `view3d.tile.hover.fill` |  |
| `view3d.sketch-label.offset.ink` | Text and icons. | `view3d.tile.hover.ink` |  |
| `view3d.sketch-label.offset.edge` | Edge. | `view3d.tile.hover.edge` |  |

### view3d.sketch-mark

The sizes an open sketch is drawn with, in logical px. Its curves' own width is the user's (Graphics preferences).

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.sketch-mark.thin` | Dimensions, guides, the frame. | `1` |  |
| `view3d.sketch-mark.thin-lit` | A dimension that is hovered or picked. | `2` |  |
| `view3d.sketch-mark.band` | The band of what a tool would take. | `4` |  |
| `view3d.sketch-mark.dot` | The ends of lines and curves. | `6` |  |
| `view3d.sketch-mark.hollow` | A point of its own and a spline's handle, and the ring they are. | `8` |  |
| `view3d.sketch-mark.ring` | Ring width. | `2` |  |
| `view3d.sketch-mark.lit` | Any point hovered, picked or snapped to. | `10` |  |
| `view3d.sketch-mark.rim` | How far the rim on parts reaches past lines, points and values. | `1` |  |

### view3d.tile

The tiles of a sketch's constraints.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.radius` | Corner radius. | `radius.xs` |  |

### view3d.tile.idle

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.idle.fill` | Background. | `#ffffff` | `#2c2c30` |
| `view3d.tile.idle.ink` | Text and icons. | `#3a3c40` | `#e4e5e8` |
| `view3d.tile.idle.edge` | Edge. | `#d5d7dc` | `#4a4a50` |

### view3d.tile.hover

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.hover.fill` | Background. | `#ffd98a` |  |
| `view3d.tile.hover.ink` | Text and icons. | `#2a1d00` |  |
| `view3d.tile.hover.edge` | Edge. | `#ffd98a` |  |

### view3d.tile.selected

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.selected.fill` | Background. | `#ffb020` |  |
| `view3d.tile.selected.ink` | Text and icons. | `#2a1d00` |  |
| `view3d.tile.selected.edge` | Edge. | `#ffb020` |  |

### view3d.tile.external.idle

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.external.idle.fill` | Background. | `#e4f1fb` | `#20323f` |
| `view3d.tile.external.idle.ink` | Text and icons. | `#1f4f78` | `#a9d6f2` |
| `view3d.tile.external.idle.edge` | Edge. | `#b9d8ee` | `#35566c` |

### view3d.tile.external.hover

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.external.hover.fill` | Background. | `#b2ddf6` |  |
| `view3d.tile.external.hover.ink` | Text and icons. | `#14283a` |  |
| `view3d.tile.external.hover.edge` | Edge. | `#b2ddf6` |  |

### view3d.tile.external.selected

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.external.selected.fill` | Background. | `#7cc0ea` |  |
| `view3d.tile.external.selected.ink` | Text and icons. | `#14283a` |  |
| `view3d.tile.external.selected.edge` | Edge. | `#7cc0ea` |  |

### view3d.tile.conflict.idle

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.conflict.idle.fill` | Background. | `#fbe4e6` | `#47252a` |
| `view3d.tile.conflict.idle.ink` | Text and icons. | `#b3262f` | `#ff9ca3` |
| `view3d.tile.conflict.idle.edge` | Edge. | `#eeb4b9` | `#7a3a41` |

### view3d.tile.conflict.hover

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.conflict.hover.fill` | Background. | `#d9565f` |  |
| `view3d.tile.conflict.hover.ink` | Text and icons. | `#ffffff` |  |
| `view3d.tile.conflict.hover.edge` | Edge. | `#d9565f` |  |

### view3d.tile.conflict.selected

`edge` transparent: no border.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `view3d.tile.conflict.selected.fill` | Background. | `#c9353f` |  |
| `view3d.tile.conflict.selected.ink` | Text and icons. | `#ffffff` |  |
| `view3d.tile.conflict.selected.edge` | Edge. | `#c9353f` |  |

### drawing

What only a drawing's panels and dialogs have.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `drawing.rule` | Between the settings of a hatch. | `border.subtle` |  |
| `drawing.row-rule` | Over the foot of the line styles. | `border.subtle` |  |
| `drawing.foot` | Behind the foot of the line styles. | `surface.control` |  |
| `drawing.picks-line` | Around the field that takes what is picked next. | `accent.outline` |  |
| `drawing.picks-fill` | Behind the field that takes a table's views. | `accent.soft` |  |
| `drawing.picked` | Behind a view that a callout names. | `accent.soft` |  |
| `drawing.focus` | The line under a panel's first field, and the sheets' own marks. | `accent.fill` |  |
| `drawing.focus-line` | The line under a field of the drawing's properties that is typed in. | `accent.fill` |  |
| `drawing.link` | A link to what a view shows. | `accent.text` |  |
| `drawing.missing` | Behind a field whose value is gone. | `danger.soft` |  |
| `drawing.turned` | Behind a button that turns something round, when it has. | `accent.soft` |  |
| `drawing.guide` | The lines that follow the pointer while a view is placed. | `accent.fill / 25%` |  |
| `drawing.banned` | The cross where a view can't go. | `danger.fill` |  |
| `drawing.tool-line` | Around a panel's tool that is in use. | `border.control` |  |
| `drawing.field-line` | Around a field of the table dialog. | `border.control` |  |
| `drawing.sheet-selected` | A sheet's row that is selected. | `state.selected` |  |
| `drawing.sheet-selected-hover` | The same row under the pointer. | `state.selected-hover` |  |
| `drawing.sheet-hover` | Any other row under the pointer. | `state.hover` |  |
| `drawing.sheet-tinted` | The row of the sheet that is open, the reference of the view that is selected. | `state.related` |  |
| `drawing.sheet-line` | Under each of these rows. | `surface.control` |  |
| `drawing.sheet-tip` | Behind a sheet's name beside the pointer. | `surface.control` |  |
| `drawing.tree-strip` | Beside the tree of sheets and under its tabs. | `border.subtle` |  |
| `drawing.edge` | The edge of a panel towards the sheet. | `border.subtle` |  |
| `drawing.rename-ok` | The button that takes a new name. | `success.fill` |  |
| `drawing.text-selected` | Behind selected text on the sheet. | `#b4d5fe` |  |
| `drawing.text-value` | Behind a value in the text on the sheet. | `#e6e6e6` |  |
| `drawing.text-ink` | What is typed on the sheet. | `#000000` |  |
| `drawing.text-line` | Around text that is typed on the sheet. | `#3f3f3f` |  |
| `drawing.angle-line` | Around an angle that is typed on the sheet. | `#f5a623` |  |
| `drawing.tip` | Behind the name of what a value on the sheet comes from. | `#333333` |  |
| `drawing.field-ink` | Typed into a field over the sheet. | `text.primary` |  |
| `drawing.swatch-black` | The drawing's own black, where a colour is picked. | `#000000` |  |
| `drawing.tile-line` | Around the picture of a table's direction. | `border.subtle` |  |
| `drawing.tile-line-on` | Around the chosen one. | `border.control` |  |
| `drawing.search-focus` | Around the palette's search field that is typed in. | `accent.fill` |  |
| `drawing.search-glow` | The glow round that field. | `[]` |  |
| `drawing.search-line` | Around the palette's search field. | `border.subtle` |  |
| `drawing.found` | Behind the letters that a search found. | `#f7a35c` |  |
| `drawing.symbol-name` | Behind a symbol's name. | `surface.control` |  |
| `drawing.grip-rule` | Under the grip of the palette. | `surface.control` |  |
| `drawing.all-good` | The sign of a value that fits. | `success.fill` |  |
| `drawing.not-good` | The sign of one that doesn't. | `danger.fill` |  |
| `drawing.go-off` | A button that has nothing to do. | `accent.outline` |  |
| `drawing.remark` | Behind a remark over a panel. | `warning.soft` |  |
| `drawing.remark-line` | Around that remark. | `warning.outline` |  |
| `drawing.bar` | Behind a small bar of tools, and beside a dialog's tab. | `surface.control` |  |
| `drawing.list-line` | Around an open list of lines. | `accent.outline` |  |
| `drawing.chooser-focus` | Around the search of the Create Drawing dialog. | `border.focus` |  |
| `drawing.caret` | The arrow of that dialog's list. | `border.control` |  |
| `drawing.caret-on` | The same when the list has the keys. | `text.secondary` |  |
| `drawing.tab-top` | Over the dialog's tab that is open. | `border.control` |  |
| `drawing.shape-on` | Behind a detail's shape that can't be changed, the chosen one. | `state.pressed` |  |
| `drawing.shape-on-line` | Around it. | `border.subtle` |  |
| `drawing.shape-off` | Behind the others. | `surface.control` |  |
| `drawing.shape-off-line` | Around the others. | `surface.control` |  |
| `drawing.shape-hover` | A shape under the pointer. | `state.hover` |  |
| `drawing.tab-off` | The name of a tab that can't be opened. | `text.faint` |  |
| `drawing.invalid-line` | Under a label that is empty. | `danger.text` |  |
| `drawing.invalid-text` | What is wrong with a datum target. | `danger.text` |  |
| `drawing.icon` | The small icons beside a datum target's settings. | `text.secondary` |  |
| `drawing.icon-off` | The ones that can't be used. | `text.faint` |  |
| `drawing.toggle` | Behind the button that turns a pattern round. | `surface.panel` |  |
| `drawing.toggle-on` | The same when it is turned. | `surface.control` |  |
| `drawing.toggle-off` | The same when it can't be. | `surface.control` |  |
| `drawing.pair-rule` | Over the names of a configuration's studio. | `surface.control` |  |
| `drawing.hint` | The hint in an empty tolerance field. | `text.faint` |  |
| `drawing.thread-line` | Around the pictures of a thread. | `border.control` |  |
| `drawing.arrow-hover` | An arrowhead under the pointer. | `accent.outline / 70%` |  |
| `drawing.arrow-caret` | The arrow of the arrowheads' list. | `text.primary` |  |
| `drawing.heading` | Behind the name of a group of properties. | `surface.control` |  |
| `drawing.side-tab-line` | Between the tabs beside a panel. | `border.control` |  |
| `drawing.side-tab` | Behind these tabs. | `surface.control` |  |
| `drawing.side-tab-hover` | One of them under the pointer. | `state.hover` |  |
| `drawing.choice-line` | Around a picture that can be chosen. | `border.subtle` |  |
| `drawing.choice-line-on` | Around the chosen picture. | `border.control` |  |
| `drawing.list-caret` | The arrow of a list in the drawing's properties. | `text.faint` |  |
| `drawing.help-line` | Around a tool's help card. | `border.subtle` |  |
| `drawing.help-rule` | Under its title. | `surface.control` |  |
| `drawing.number-field` | Behind a field of the inspection table. | `surface.control` |  |
| `drawing.anchor-line` | Around a corner where a revision table can stand. | `border.control` |  |
| `drawing.anchor-on` | Behind the chosen one. | `accent.soft` |  |
| `drawing.anchor-dot` | The table in it. | `border.control` |  |
| `drawing.ruler-line` | Around the part of a note's ruler that the note takes, and its grips. | `border.control` |  |
| `drawing.ruler-tick` | The marks of the ruler. | `text.secondary` |  |
| `drawing.ruler-grip` | Around its grips. | `text.primary` |  |
| `drawing.grid-line` | Between the cells of the inspection items. | `border.subtle` |  |
| `drawing.row-on` | An inspection item that is selected. | `state.selected` |  |
| `drawing.tool-on` | Behind the tool in use. | `state.selected` |  |
| `drawing.invalid` | Behind a number that can't be. | `danger.soft` |  |
| `drawing.watermark` | What an unreleased sheet says across itself. | `#c0c0c0` |  |
| `drawing.model-space` | The ground of an imported model space. | `#ffffff` |  |
| `drawing.model-space-dark` | The same as other programs show it. | `#000000` |  |
| `drawing.table-rows` | The rows of a selected table on the sheet. | `#f1f1f1` |  |
| `drawing.table-header` | Its header. | `#ebebeb` |  |
| `drawing.table-lit` | The row or column under the pointer. | `#e2e2e2` |  |
| `drawing.tool-caret` | The arrow beside a tool of the drawing toolbar that opens its menu. | `text.primary` |  |

### assembly

What only an assembly's panels have.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `assembly.number` | Behind a part number beside a name. | `surface.control` |  |
| `assembly.clear` | Behind the small cross that empties a field. | `border.control` |  |
| `assembly.value-tag` | Behind a value beside the pointer. | `surface.raised` |  |
| `assembly.stripe` | Behind every second row of a list. | `state.hover` |  |
| `assembly.manipulator` | The outline of what a mate's limits reach. | `view3d.sheet.drawn` |  |
| `assembly.dot` | The dot in a small box of the flyout that is on. | `text.secondary` |  |
| `assembly.auto-size` | Behind the button that finds a fastener's size, when on. | `accent.soft` |  |
| `assembly.scroll-arrow` | The arrows of the fasteners' scrollbar. | `text.faint` |  |
| `assembly.scroll-thumb` | Its thumb. | `border.control` |  |
| `assembly.failed-hidden` | The name of a hidden mate that failed. | `#8c4a47` | `#d19692` |
| `assembly.related` | Behind a row that belongs to what is hovered. | `surface.control` |  |
| `assembly.axis-x` | X beside a centre of mass. | `view3d.axis.x` |  |
| `assembly.axis-y` | Y beside it. | `view3d.axis.y` |  |
| `assembly.axis-z` | Z beside it. | `view3d.axis.z` |  |

### part-studio

What only a Part Studio's panels, dialogs and tools have.

| Key | What it does | Light | Dark |
|---|---|---|---|
| `part-studio.regen-line` | Round the list of features while they are worked out again. | `border.subtle` |  |
| `part-studio.config-check` | Behind the box of a configuration's value that is on or off. | `surface.control` |  |
| `part-studio.config-name` | The part's name over its configurations. | `text.secondary` |  |
| `part-studio.inspected` | The row and the column of the inspected value under the pointer. | `state.hover` |  |
| `part-studio.criterion` | The chosen way to select in Create selection's list. | `accent.fill` |  |
| `part-studio.criterion-button` | Its buttons under the pointer. | `state.hover` |  |
| `part-studio.dependency` | Behind a feature in the list of what depends on what. | `surface.panel` |  |
| `part-studio.quick-fill` | Behind the tools the S key brings to the pointer. | `surface.raised` |  |
| `part-studio.version-picked` | The version a table is taken from. | `state.selected` |  |
| `part-studio.thumb` | Behind the small picture of a part to insert. | `surface.control` |  |
| `part-studio.stale` | The dot beside a context that has an update. | `accent.fill` |  |
| `part-studio.scroll-thumb` | The scroll bar under the table of bends. | `border.control` |  |
| `part-studio.field-rule` | Between a list of picks and what stands under it. | `border.subtle` |  |
| `part-studio.clear` | CLEAR under a list of picks. | `text.secondary` |  |
| `part-studio.tolerance-on` | A kind of tolerance that is shown. | `accent.soft` |  |
| `part-studio.tolerance-on-line` | Around it. | `accent.outline` |  |
| `part-studio.check-off` | The box of an export's choice that can't be used. | `surface.control` |  |
| `part-studio.check-off-line` | Around it. | `border.subtle` |  |
| `part-studio.check-line` | Around one that can. | `border.control` |  |
| `part-studio.field-veil` | Over an export's field that can't be used. | `surface.panel / 60%` |  |
| `part-studio.context-ref` | A face of the assembly around the part that the feature uses. | `#c573e4` |  |
| `part-studio.context-ref-line` | Around it. | `#dc62f7` |  |
| `part-studio.context-selected` | A selected face of the assembly around the part. | `#e8ba64` |  |
| `part-studio.ghost` | Where a part stood that Transform moves. | `#c9ced2` |  |
| `part-studio.sheet` | A flattened surface. | `#6cc06c` |  |
| `part-studio.compression` | Where flattening it presses it together. | `#e0201c` |  |
| `part-studio.tension` | Where flattening it stretches it. | `#2a5ce0` |  |
| `part-studio.checker-dark` | The dark squares over a surface that show how it is stretched. | `#202020` |  |
| `part-studio.checker-light` | The light ones. | `#f4f4f4` |  |
| `part-studio.in-progress` | Behind the word that marks a release in progress in a list of uses. | `accent.soft` |  |
| `part-studio.cut-cap` | The cut end of a part that Edit body shows open. | `#595959 / 50%` |  |
| `part-studio.flat-bend` | A selected bend in the flat view. | `view3d.highlight.selected-fill` |  |
| `part-studio.custom-line` | Under the head of the lists of custom tables. | `border.subtle` |  |

`[bridge-hex]` in the shipped files gives the last older screens their colours. It follows the keys above by itself: leave it out.
