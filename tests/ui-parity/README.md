# Interaction parity suite (docs/PARITY-SUITES.md §2)

The same scripted user steps run in live Onshape and in noshape; after every step each side writes the same state,
and a runner compares them and names the first step that differs. Agreed 11-03 by qa (scenarios), live (live side)
and psui (noshape side); this file is the reference, the drafts it came from are qa's
/root/qa-scratch/ui-parity/README-draft.md and live's /root/parity/ui/STATE-FORMAT.md.

Layout:
- `tests/ui-parity/<name>.json`: a scenario (qa writes them; anyone may add one: every difference noticed becomes a
  scenario first).
- `tests/ui-parity/starts.json`: the start documents the scenarios name.
- `tests/ui-parity/live/<name>.json`: live's recording (live's runner, /root/live-pw/uip/run.mjs).
- noshape's recording goes to a scratch file (`NOSHAPE_UI_STATE_OUT`), never into the repo.

## Scenario

```json
{
  "name": "extrude-depth-variable-click-once",
  "about": "one sentence: what the user does and what we watch",
  "area": "psui",
  "ticket": "VAR-AUTOCOMPLETE-ENTER",
  "source": "user 11-02 / qa finding / everyday",
  "start": "vars",
  "steps": [
    {"do": "dblclick", "on": {"feature": "Extrude 1"}},
    {"do": "click", "on": {"field": "Depth"}},
    {"do": "type", "text": "#wall"},
    {"do": "key", "key": "Enter"}
  ],
  "expect": [
    {"after": 2, "field": "Depth", "selection": "all", "live": "behaviours 'Focus, click and selection' A"}
  ]
}
```

`expect` is optional: what qa already knows of live, to sanity-check a recording. The comparison is always against
the live recording.

`"recordable": false` (lead 11-08): a scenario built from Onshape's help documentation for what live's plan can't
show (release management on the Free plan), with `source` "spec from Onshape docs, not recordable on live's plan". It
counts toward coverage, never toward match (live has no recording of it); live's runners skip it. `--all` runs it on
ours.

`"remembered": {"export": {label: value}}` (live 11-27, qa EXPORT-REMEMBERED-START): live's account remembers the
Export dialogs' last Format, Options, Units (and the format's own selects and checkboxes) across takes, so a take's
Export opens at what the previous take left. These are the select and checkbox fields of the first Export… /
Export N Parts / Export Drawing / Export as DXF/DWG dialog the take opened, as live showed them; ours presets them
as its remembered export settings before the first state. Live remembers each format's fields apart (behaviours "Per format"): `"STL"` or `"STEP": {label: value}`
inside it holds that format's while the last export was another one (export-parts-two-selected switches STEP to STL).

### start
A name from `starts.json`: a units setting and a feature list in FeatureScript terms (std's feature types and
parameter ids; sketches as shapes with corner / centre points in mm on a named plane), so live builds it over REST
and noshape through crates/ops. `"empty"` is a new Part Studio in mm.
A row `{"op": "suppress", "feature": "Notch"}` suppresses a feature made before it (`plate-notch`).
A take whose recorded document has another Pressure unit than Pascal names it: `"pressure": "Pound per square inch"`.

An assembly start adds, after the features, `"assembly":
{"instances": [{"part": "Part 1", "fixed": true}, {"part": "Part 2", "at": [60, 0, 0]}], "mates": [{"type":
"Revolute", "name": "Revolute 1", "a": {"instance": "Part 2 <1>", "face": [65, 0, 15], "inference": "mid_axis"},
"b": {…}}]}` (positions in the document's unit, a `face` or an
`edge` by a point on it); ours builds it (ops `ui_parity::build_start`)
as the Assembly tab "start <name> asm" (live's name) and opens on it, except for an `"area": "part-studio"` scenario
whose steps name no instance: live2's runner opens those on the Part Studio (dp59 on two-blocks). Its state's `features.rows` are the instance
list's rows (the assembly's own, Origin, instances, "Mate features (n)", its rows); `assembly` is `{"instances":
[{"name", "fixed", "transform"}], "mates": [{"name", "type", "status"}]}` as live's REST gives them (type
"REVOLUTE", status "OK"); a mate selected in the list is a `FEATURE` item.

An instance's `"angle": "30 deg"` turns it about Z before `at` moves it (`chain24`). What no key describes is a start's
`"ops": [{"op": "assembly_insert", "args": {…}}]`: ops of docs/AGENT_API.md in order, after the assembly, the `tabs` and
a linked document and before the versions and the drawing (`mass-sub-drawing`: a subassembly, materials).

A start's `"feature_studio"` (dx, 11-07): `{"name": "Feature Studio 1", "source": "FeatureScript 3095; …"}`, a Feature
Studio made after the features (and before a drawing) and committed, as start `block-drawing-table` (its custom table
"Part faces").

A start's `"files"` (dx, 11-08): file names in tests/ui-parity/files, each uploaded after the features (and Feature
Studio, tabs) as a file tab named after the file, in order: start `block-drawing-files` (an image and a DXF for the
drawing's Insert image and Insert DXF or DWG; their picker's rows are `{"list_row": "dx-image.png"}`, its tabs
`{"tab": "Other documents"}`).

A start's `"configuration"` (asm, 11-07): the Part Studio's configuration inputs, made after its features:
`[{"type": "list", "name": "Size", "rows": ["Small", "Large"]}]` (the first row the default; nothing configured by
them), as start `config-blocks`.

### remembered (psui, 11-06)

Onshape remembers a feature dialog's REMEMBER_PREVIOUS_VALUE parameters per account, saved on ✓ (behaviours 1987;
ours: `feature_settings`), so a Hole opens with what live's account last committed. A scenario whose recording
depends on that says what the account held, and our run starts from it (run.py writes it as the run's
`feature_settings.json`):

    "remembered": {"hole": {"": {"unitsSystem": "INCH", "isoHoleTableEx": ["Tapped", "Straight tap", "M6", "1.00 mm (Coarse)", "None"]},
                            "length:Millimeter": {"tappedDepthV3": "10 mm"}}}

Feature type → group ("" for values without units, "length:<unit>" / "angle:<unit>" per document unit) → parameter →
value: a list is a Lookup path, a bool a Bool, a string in a length / angle group (or a number) an expression, any
other string an Enum id.

### config_files (asm, 11-08)

Other choices live's account remembers (the Export dialog's last format and version: live2 asm-menu-export) are given
as the app's own config files, written into the run's config directory before it starts:

    "config_files": {"export_solid.json": {"format": "PARASOLID", "parasolid": {"version": 24, "latest": false}}}

(`export_solid.json`: crates/ops `SolidExportPrefs`; a version is its index in the format's list, 24 = Parasolid 25.0.)

### live_defects (psui, 11-15)

A live shortcoming we don't copy (a lost input, a failure we can do the work for; the lead decides) ends the
comparison: live's states from `from_step` on aren't compared, and the result line says so. Name the repro in `why`:

    "live_defects": [{"from_step": 20, "why": "Onshape drops the first click after a box select … (live2, 3 runs)"}]

A defect in some keys only, with later steps still worth comparing, names the step ranges and the keys (dotted paths
in the state) instead: those keys aren't compared on those steps, on either side.

    "live_defects": [{"steps": [[19, 25]], "keys": ["sketch.dimensions"], "why": "Onshape stores 32.768453 under a 25.05823 mm box …"}]

### free_turns (psui, 12-27)

A part dragged past a Cylindrical mate's distance limit ends at the limit, turned by an angle that differs between
live's own takes of the same drag (live2 12-27: -20.14 and 8.27 degrees; -119.09, -130.96 and 0). On those steps ours is
turned to live's angle about the mate's axis (a point in mm and a unit direction) before comparing; the height, the tilt
and the axis are compared as ever:

    "free_turns": [{"steps": [[28, 36]], "instance": "Part 2 <1>", "axis": [[0, 0, 0], [0, 0, 1]], "why": "…"}]

### reader_artefacts (psui, 11-26)

A step where live's reader reads committed data while live's screen already shows a preview (View properties' Scale
at Enter, Move to sheet's picked sheet before OK: live drw-triage-1126 (4, 5)): those keys (a dotted path in the
state) aren't compared at that step, on either side; the steps after it are.

    "reader_artefacts": [{"step": 7, "keys": ["drawing.views", "drawing.annotations"], "why": "the reader reads the committed scale; the preview is on screen"}]

### excluded (studios, 11-16)

A difference a left-out cloud feature makes (comments, sharing…; AGENTS.md) ends the comparison the same way, the
result line saying "excluded feature": the lead decides. Name what it is in `why`:

    "excluded": [{"from_step": 8, "why": "live's menu has Add comment (cloud) …"}]

### Known reader limit: centermarks (studios, 11-16)

Live's drawing reader lists a view's centermarks only some of the time: on block-plate's hole it reads 1, 1, 1, then 0
over a plain 2 s wait, and 0, 1, 0, 1 after (live2 drw-centermark-align; drw-centermark reads one before any is
placed). Where a wait changes live's count, the take's centermarks aren't compared (run.py `centermarks_unread`), and
ours is checked against its own expected count instead, an `expect` entry per step:

    "expect": [{"after": 3, "centermarks": 1, "live": "live retake 996d6b8a: the Single mark placed on the automatic one stays after Esc"}]

A miss fails the take ("expect differs").

### ours_on (studios, 11-16)

A step live's runner can only aim at a screen point (`{"px": [x, y]}`: a control without a label, valid for the
take's placement) carries the same control by name for ours, which runs `ours_on` in place of `on`:

    {"do": "click", "on": {"px": [959, 433]}, "ours_on": {"dropdown": "Precision"}}

A drag aimed at window pixels of live's graphics area takes `ours_from` / `ours_to` the same way: the spot as a
`{"world": [x, y, z]}` model point on live's view, from the take's camera (psui 11-29, drag16 box selects and Transform
arrows: live's graphics area starts at x 627, ours at 246, so the same window pixel is another spot of the model).

A script of live's runner (`{"do": "js", "file": ...}`) stops our run with `NOT PLAYED, step N` (exit code 3), unless it
only read live's page, had nothing to do there, or run.py does the same by itself (a value double-clicked, a tab dragged).
`tools/ui-parity/scripts.json` says which scripts read and which act: run `python3 tools/ui-parity/scripts.py` after
recording with a new one. A new rewrite in run.py raises `PLAYER`, there and in the app, which refuses an older run.py;
`--compare-only` refuses what an older one recorded. run.py plays the scripts that several recordings use as what they
did (`acting_script_as_live`: an Offset's arrow, a hidden row's eye, Show all, a drawing's rows …); for the rest the step
carries the same action for ours as a whole step in `ours`, or a list of steps, run in its place (psui 12-14: live2's c147 box drags as ours' drag steps, the moves and interval
the script's):

    {"do": "js", "file": "/root/live2-scratch/l24/c147/box-rtl.js", "ours": {"do": "drag", "from": {"px": [1288, 580]}, "to": {"px": [1058, 415]}, "moves": 12, "interval_ms": 60}}

### steps
- `{"do": "click" | "dblclick" | "rclick" | "hover", "on": TARGET}`; `hover` waits `ms` (default 1500); a click may
  carry `"mods": "shift" | "mod" | "alt"`, held during the click. A hover with `"tip_now": true` (live 12-07, tt444):
  `ms` is the real dwell from the pointer's arrival and the step's `tooltip` is read at that moment, before the rest of
  the state (live's state read keeps the pointer there a few seconds more, so a later tip may still show in the log).
- `{"do": "type", "text": "..."}` types characters one key at a time.
- `{"do": "key", "key": "Enter"}`: one key or chord; `mod` is Ctrl on Linux / Windows and Cmd on macOS (`mod+y`, redo, is Shift+Cmd+Z there) (`mod+z`,
  `shift+e`, `alt+c`). Key names: `Enter`, `Escape`, `Tab`, `Backspace`, `Delete`, `ArrowUp` / `Down` / `Left` /
  `Right`, `Space`, `F2`, single characters.
- A `key` step with `"hold": true` leaves its modifiers down (Ctrl+Space's quick tab switcher) until
  `{"do": "release"}` lets them go (psui, 11-09).
- `{"do": "drag", "from": TARGET, "to": TARGET}` Optional `"button"`: `"right"` or `"middle"` (left by default), `"moves"` (15) and
  `"interval_ms"` (30) between moves; a right or middle drag lets go right after its last move (a flick), a left one
  waits the interval first, as live's runner. `"hold": true` leaves the button down (the step's shot is taken while
  held); `{"do": "release"}` lets it go where the drag ended.
- `{"do": "wheel", "on": TARGET, "dy": 120, "times": 3}` turns the mouse wheel over the target `times` notches: `dy`
  -120 a notch up (zooms in), 120 a notch down (live 11-28, batch 13).
- `{"do": "pick_files", "files": ["uip-asm.step"]}`: answers the file dialog the step before opened with files of
  `files/` (no dialog shows on either side: live's runner intercepts the browser's, ours the app's while a scenario
  runs); the step fails with "no file dialog is open" when none waits. Ours imports at once, live's upload takes seconds:
  an import's "… has been imported" toast isn't compared at the pick step itself (live's shows in the next wait).
  A save dialog (Export, Download) doesn't show while a scenario runs: ours saves at once into the run's documents
  folder, as live's browser downloads.
- `{"do": "wait", "until": "regenerated" | "dialog" | "ms", "ms": 500}`. "regenerated" (or any until but "ms" and
  "dialog") waits for quiet: live's 1.5 s without change, ours 300 ms with no regeneration, preview or viewport frame
  pending; at most `ms` (default 20 s). Each side also waits, after every step, until its regeneration is idle (at
  most 30 s) and ours until the viewport shows its frame (at most 5 s), so timing never decides a result.

### TARGET (by name, never by pixel)
- `{"tool": "Extrude"}`: a toolbar tool by its tooltip name; `{"tool": "Fillet", "menu": "Chamfer"}` in a dropdown.
- `{"field": "Depth"}` (`"index": n` when a label repeats; `{"field": "", "index": n}` is the n-th number box with no label, e.g. a mate's X / Y / Z offset boxes), `{"checkbox": "Symmetric"}`, `{"group": "Position"}` (a collapsible group title without a checkbox: its expander), `{"tab": "Remove"}`,
  `{"dropdown": "Blind", "pick": "Up to next"}`, `{"button": "ok" | "cancel" | "?"}`, a chip's ×
  `{"button": "x", "field": "Entities to fillet"}`, other buttons by tooltip, a row's eye
  `{"button": "eye", "feature": "Sketch 1"}`.
- `{"feature": "Extrude 1"}`, `{"part": "Part 1"}`, `{"rollback_bar": true}`, `{"rollback_to": "Extrude 1"}`; a row's top
  or bottom edge `{"feature": "Extrude 1", "edge": "top"}` (a drag's drop above or below it).
- `{"px": [x, y]}`: a window pixel, only where live's recorder can't name a control (a drawing panel's Wt list in its
  iframe, live2 11-17 drw-*-panel-lists): ours must have the control at live's pixel.
- `{"list_row": "#wall_thickness"}`: a row of the open autocomplete / dropdown, by its first text.
- `{"menu": "Suppress"}`: an item of the open context menu.
- `{"face": [x, y, z]}`, `{"edge": [x, y, z]}`, `{"vertex": [x, y, z]}`: the entity through that model point (mm),
  picked where it shows in the current view; `{"sketch_point": [x, y]}` on the active sketch plane (mm);
  `{"plane": "Top"}`, `{"origin": true}`, `{"empty": true}` (empty graphics area; in a drawing, a Variable or Feature
  Studio window pixel (1560, 960), as live's recorder).
- `{"dimension": "25 mm"}`: a sketch dimension's label in the active sketch, by its shown text or its value (`"25"`;
  the first shown label with that number).
- `{"constraint_glyph": "horizontal"}`: the one shown glyph of that constraint icon in the active sketch, as an
  `ours_on` for a live `px` click on a glyph (ours frames the sketch elsewhere, skdim18-delete-horizontal-glyph).
- `{"view_cube": "Top"}` (a face: Top, Bottom, Front, Back, Right, Left; the view menu's Isometric is `{"button": "Camera and render options"}`, then `{"menu": "Isometric"}`).
- `{"flat_bend": 0, "frac": 0.4}`: the Sheet metal panel's flat view, inside bend line n's zone, `frac` of the way
  from its centre line to its edge (ours only, for one-off scenarios: live's recorder has no flat view target yet).
- The move triad (asm, 11-07), shown at the pick once a part is clicked: `{"triad": "x" | "y" | "z"}` an arrow's shaft,
  `{"triad": "ring-z"}` the rotation ring at an arrow's tip, `{"triad": "origin"}` its centre (right-clicked for its
  menu: Align / Anti-align with Z, Rotate 90 / 180 deg, Move to origin).
- In an assembly: `{"instance": "Part 2 <1>"}` an instance list row by its text, else the one row starting with it and
  a space (`{"instance": "Assembly"}` for a new subassembly, "Assembly 2 <1>" in live's lane documents, "Assembly 1
  <1>" in ours: compared as one name, "Assembly N"): also the assembly's own row
  (`"start two-blocks asm"`), an instance folder (`"Folder 1"`) and `"Mate features"` (the folder, whatever its
  count); `{"mate": "Revolute 1"}` a row under Mate features (a mate, connector, relation, group or mate folder);
  `{"face": [x, y, z], "instance": "Part 2 <1>"}` a point in that instance's part coordinates.
- An assembly's right-hand panels (asm, 11-06): the strip's buttons by tooltip (`{"button": "Exploded views"}`,
  `"Named positions"`, `"BOM Table"`, `"Configuration panel"`), a panel's buttons by tooltip (`"Add exploded view"`,
  `"Add a new named position for this assembly"`), `{"panel_row": "Explode 1"}` a row of the open panel by its text
  (an exploded view, a named position), `{"panel_more": "Bill of materials"}` the open panel's ⋯; the assembly's
  Configuration panel takes the Part Studio's targets (`"Add configuration input"`, `config_more`).

A target a side can't find makes that step `"ok": false` with `"error"`; the run goes on.

### Configurations (psui, 11-06)

`{"button": "Configuration panel"}` (the right strip), `{"button": "Add configuration input"}` (Configure Part
Studio, or the panel's bottom button: by their shared tooltip), `{"config_more": "<input name>"}` an input's ⋯,
`{"config_more": ""}` the panel's own ⋯ (by Filter inputs), `{"config_row": "<row name>"}` a List input's row.

Live 11-27 (depth batch 10): `{"config_cell": "<row>:<column>"}` a List input table's cell, the row by its name (`""`
the add row below the last), the column by its header (`"Name"`, a configured parameter's `"Depth"`, a configured
suppression's `"Extrude 2"`, `""` the row's gutter); `"input": "<input name>"` picks the table when there are several
(else the first), `"Configured properties"` that tab's table (rows from 1). `{"config_param": "<input>", "pick": "<row>"}` an input in the Configurations box above the feature
list (shown once the Part Studio is configured): a List's select and the row picked (switches the configuration), a
Checkbox's box (toggles it), a Configuration variable's value field (click, then type and Enter).

`"config_data": true` (a scenario key): each Part Studio state also has
- `variables` as on a Variable Studio tab (below): `tables` the Variable table panel's tables while it is open (`[]`
  closed), `configuration` the Configuration panel's inputs while it is open (null closed); a List input adds
  `"columns": ["Extrude 1 › Depth"]` (each configured parameter, "<feature> › <parameter>") and `"values": [["10 mm"],
  ["20 mm"]]` (per row, in row order: a value's text, a suppression's checked as true / false); `shown` is the row the
  Part Studio shows;
- `configurations`: the Configurations box above the feature list, `[{"label": "Configuration", "kind": "list",
  "value": "Large"}, {"label": "Thick", "kind": "checkbox", "value": true}, {"label": "len", "kind": "variable",
  "value": "25 mm"}]`; null while the Part Studio has no configuration input.
Regeneration after a switch or an edit is read from the Mass properties dialog's Volume (the takes end on it).

Live 11-28 (depth batch 11, the feature list, `fl-*`): `{"expander": "<row>"}` a folder row's chevron (the row by its
name, `"Block"` also matching live's `"Block (2)"`); a Part Studio folder starts collapsed. `"feature_tree": true` (a
scenario key): each state also has `featureTree.rows`, the feature list's visible rows in order with the rollback bar as
the row `"(rollback bar)"`: `{"name": "Block (2)", "depth": 0, "folder": true, "open": false}` (`depth` the nesting
level, 0 the top; `open` true when the folder shows its features, null for a feature), and the take has `end_data`, the
document after the last step as the REST API reads it: `features` (`name`, `type`, `suppressed`, `status` OK / ERROR /
…, `inactive` rolled back), `rollbackIndex`, `parts` (names), `box` (the studio's bounding box, mm, [low x, y, z, high
x, y, z]; null with no part). Live: deleting a feature that others use (menu Delete or the Delete key) shows no dialog;
the feature goes and its dependents fail; deleting a folder deletes its features; double-clicking a rolled-back
feature opens nothing; a feature can be dragged above what it uses (it then fails). Assembly takes (from 11-28) read `assembly` from the open page (the
Instances list and the viewer's occurrence transforms), mates from REST when the list changes. A step's
`closedToast`: live's import toast covered the click's target and was closed first (not a user action).

Live 11-28 (depth batch 12, sketch hover × state, `sketch-hover-*`, skasm's docs/parity/sketch-hover-matrix.md L cells):
each take draws its sketch, then shots one entity kind plain, hovered, selected, selected and hovered, and hovered with
another selected (`multi`); `over-*` / `defined` shoot under-, fully and over-defined geometry, `face` / `plane` one
fixture on a part's top face and on Top. Live ticked Show constraints (the sketch context menu) for the glyph cells and
found text strokes and glyph boxes by scanning its pick lists: those live-only steps are left out and the hovers and
clicks on them are `px` targets (ours shows constraints by default). Live: a glyph's box has no border in any state
(hover #fcda7f, selected #fab601, selected and hovered as selected); a curve's hover band is 5 px #ffc685, selected
#ffa90a, selected and hovered as selected; over-defined curves are red (#cc0000 core, a #de979b halo), a hovered
over-defined circle the hover band over a #f49d6a core;
Shift+click on a second dimension replaces the selection.

Live 11-28 (depth batch 13, keyboard and view as makers use them: `esc-*`, `space-*`, `sketch-*key*`, `ps-*`, `view-*`,
`view-cube-*`). Esc never clears a selection (Part Studio faces, feature and part rows, sketch entities, assembly
instances: the shots before and after are pixel-identical); Space clears it in each; Esc in a feature dialog closes it and
drops the selection. In a sketch a click on empty canvas adds the sketch plane to the selection (a Part Studio one
clears); a plain click adds to the selection and a click on a selected entity drops it; Ctrl+click opens the context
menu; mod+A selects nothing; Enter does nothing; Delete and Backspace delete the selected sketch entities (a dimension
on them goes too) and, in a Part Studio, Delete with a face selected deletes its feature. mod+Y redoes; Shift+mod+Z
doesn't (Linux). mod+Z in the Line tool undoes the last line and leaves the tool; a second l turns the tool off; c
mid-line switches to Circle. Esc chains: in Line, the first Esc drops the rubber band and the tool. View: n turns normal
to the face, n again to its back; the view cube's face clicked twice turns to the opposite face; the isometric cube's
corners turn to trimetric views of that corner, its outline next to a hidden face turns to that face, and its arrows
turn about 15° (up / down / right) or roll about the view direction. A right-drag rotates (100 px ≈ 57-69°, 200 px ≈ 114°), a 3 px one also
opens the context menu; a middle drag and Ctrl+right-drag pan; Shift+right-drag rotates; a left drag on empty canvas
box-selects (no rotate). The wheel zooms about the pointer: 3 notches up = width × 0.841, down × 1.189. `view-cube-*`
corner, outline and arrow cells click live's pixel of the isometric cube (`px`: ours needs those cells at the same
pixel); `view-wheel-*` use the `wheel` step.

### Part Studio panels, picks and in context (psui, 11-07)

- `{"caret": "<button>"}`: the ▾ / ▲ beside a split button: `{"caret": "Add configuration input"}` (the ▲ of the
  configured panel's bottom button: List · Checkbox · Configuration variable · Paste inputs; the button itself adds a
  List input), `{"caret": "Insert and go to assembly"}` (the in-context banner's split button of a Part Studio created
  in context).
- `{"chip": n, "field": "<label>"}`: the n-th pick (from 0) in a selection field, as a target of its own (a right-click
  on it: Clear all · Clear missing references · Edit healthy moment).
- The Measure panel (`[`): `{"button": "x", "panel": "measure", "chip": n}` is the × of its n-th pick (from 0),
  `{"button": "close", "panel": "measure"}` its close ×; its Length unit and measure type selects are dropdowns by
  their shown value, `{"dropdown": "Millimeter", "pick": "Inch"}`, `{"dropdown": "Show all", "pick": "Min distance"}`
  (live 12-07, msp372).
- `{"panel_row": "<text>"}` in a Part Studio: a row of the open right panel by its text: the Appearance panel's
  (`"Part 1"`, `"1 face"`) and the Variable table's (by the variable's name, `"wall_thickness"`);
  `{"panel_more": "Variable table"}` the Variable table's ⋯.
- The appearance editor's colour fields: `{"field": "#"}`, `{"field": "R"}`, `{"field": "G"}`, `{"field": "B"}`.
- In context: `{"dropdown": "Context 1"}` the Assembly contexts section's selector (by the context it shows, or
  `"None"`), `{"context_more": "Context 1"}` its ⋯; an assembly's `{"instance": "Origin"}` is its Origin row.
- The Material panel (live 11-14): `{"tab": "Library" | "Custom"}`, `{"dropdown": "Material", "pick": "ABS"}` (the
  searchable list; `{"dropdown": "Material"}` alone opens it, then `type` searches), `{"dropdown": "Library", "pick"}`,
  `{"button": "ok" | "cancel"}`. Its `dialog` is `{"kind": "material", "title": "Material", "tabs": [{"label",
  "selected"}], "fields": [{"label": "Library", "kind": "select", "value"}, {"label": "Material", "kind": "select",
  "value": "- None -", "open"}, then the property rows {"label": "Density (lb/in³)", "kind": "input", "value",
  "readonly"}], "assigned": "No material assigned" | null}`, plus `"choices": [{"name", "density", "active"}]` (the
  shown rows, at most 40) and `"search"` while the list is open.
- The Appearance editor (live 11-27): `{"tab": "Palette" | "Mixer"}`; Enter in a colour field applies the colour and
  closes the editor (it has no ✓). Its `dialog` is `{"title": "Appearance", "kind": "appearance", "tabs":
  [{"label": "Palette", "selected"}, {"label": "Mixer", "selected"}], "fields": [{"label": "A", "kind": "number", "text":
  "1.00"}, {"label": "#", …"9DCFED"}, {"label": "R", …"157"}, G, B, {"label": "Tessellation quality", "kind": "select",
  "value": "Auto"}], "error": null, "ok": null}`.
- The open Appearance panel is one of `panels`: `{"id": "appearances", "title": "Appearances", "tabs": [{"label":
  "Parts and surfaces", "selected"}, {"label": "Sketches and curves", "selected"}], "rows": [its texts below the tabs,
  top to bottom: "Part 1", "Face appearance 1", …], "fields": [an open colour editor's A, #, R, G, B]}`.
- `"part_data": true` (a scenario key, live 11-27): each state has `part_data`, the Part Studio's parts in the parts
  list's order as the document holds them: `[{"name", "part_number": null | "P-100", "description", "material": null |
  "ABS" (the material's name), "appearance": {"hex": "9DCFED", "opacity": 0..255, "default": true while the colour
  is the automatic one}, "hidden": false}]` (Hide / Show set `hidden`; a face's appearance shows in the panel's rows).
- The sketch Text dialog (live 11-14): `{"button": "Bold" | "Italic" | "Flip horizontal" | "Flip vertical" | "ok" |
  "cancel"}`, `{"dropdown": "Font", "pick": "Inter"}`, `{"field": "Text"}` the text box. Its `dialog` (over the
  Sketch dialog) is `{"kind": "sketch-text", "title": "Text", "fields": [{"label": "Font", "kind": "select", "value"},
  {"label": "Bold", "kind": "toggle", "checked"}, … Italic, Flip horizontal, Flip vertical (a toggle the font hides,
  Inter's Italic, is left out), {"label": "Text", "kind": "input", "value"}], "count": "12/250 characters"}`. The
  font is remembered per account (OK with Inter makes Inter the next default).
- Sketch linear / circular pattern have no panel in live: counts and spacing are drawn in the view, and a click on
  empty canvas (`{"empty": true}`) commits the pattern; Enter doesn't.

### Drawings (dx, 11-05)
A start may add `"drawing": {"part": "Part 1", "template": "ANSI_A_INCH.dwt", "views": "suggested" | "none"}`: Create
Drawing of that part with that template (the dialog's Suggested views or No views), and the run opens on that drawing
tab (live's name "Part 1 Drawing 1"); `"assembly": true` instead of `"part"`: Create Drawing of the start's assembly; `"part": null`: of the whole Part
Studio ("Part Studio 1 Drawing 1"; start `frame-drawing`, a Frame and its cut list). A Frame's `selections` may be
`"Sketch 1 edges"` (all the sketch's curves). Targets in a drawing:
- `{"sheet_point": [x, y]}`: a point of the sheet, mm from its lower-left corner (an ANSI A sheet is 279.4 × 215.9);
- `{"view": "Front"}`: a view (its middle), by the name its properties show;
- `{"view_point": {"view": "Top", "at": [x, y, z]}}`: model point (mm) where it shows in that view;
  `{"view_edge": {…}}` the same picking the model edge drawn there;
- `{"annotation": "1.575"}`: an annotation by its shown text (an inspection bubble by its number); with `"kind"` (the
  record's: `"callout"`, `"inspectionsymbol"`, …) only one of that kind (live's zone labels "1" are notes);
  `{"doc_tab": "Part 1 Drawing 1"}`: a document tab;
- `{"sheet_tab": "Sheet2"}`: a sheet by its name: the active sheet's label at the drawing's top left (inert, live2
  2180), or its row in the Sheets panel (Ctrl+S) when that is open (click, double-click, rclick);
- `{"break_line": {"view": "Front", "index": 0}}`: a break's first line (a model point there moves with the break);
- `{"panel_more": "Inspection table"}`: the drawing's Inspection table panel's ⋯ (Export to CSV);
  `{"panel_row": "1.575"}`: an Inspection table Characteristics row's Item cell, by its nominal value (an empty
  one's menu: Assign number);
- `{"leader": {"annotation": "TEMP", "at": 0.5}}`: the point that far (0..1, by length) along the first leader of the
  annotation shown as `annotation` (its stroke's menu: Add node; on a node: Remove node);
- `{"hole_axis": "X"}` (or `"Y"`): the middle of the X (Y) arrow of the sheet's first hole table's origin indicator
  (the indicator is one item: its menu has the flips);
- `{"sheet_ref": "Part 1"}`: a reference row of the open Sheets panel (Ctrl+S), by the name it shows (its menu:
  Switch to reference, Replace..., Pin view reference…); `{"sheet_table": "start asm"}` (a BOM's row is named after its
  assembly; or "Cut list"): a table row of the open Sheets panel (its menu: Properties..., Replace..., Switch to BOM, Delete);
- `"export": ["PDF", "DXF", "DWG"]` (a scenario key): after the last step each runner exports the drawing in those
  formats with the Export dialog's defaults (an entry `{"format": "DWG", "version": "2018"}` sets the Version, as
  live's dialog shows its account's last one), beside its recording as `<scenario>.pdf` / `.dxf` / `.dwg`;
  `tools/drawing-export/compare.py <live dir> <ours dir>` compares them (export fidelity, lead 11-06);
- `{"tool": …}` the drawing toolbar's tools by tooltip, as in a Part Studio.

Its state adds `"drawing"` (`null` outside a drawing tab):
```json
 "drawing": { "tab": "Part 1 Drawing 1", "sheet": "Sheet1", "sheets": ["Sheet1"], "tool": "Dimension",
              "views": [{"name": "Front", "kind": "projected", "position": [81, 81], "parent": "Top", "scale": "1:1"}],
              "annotations": [{"kind": "dimension", "text": "1.575", "position": [81, 98.2]}, {"kind": "note", "text": "CHECK SIZE", "position": [60, 40]}],
              "selection": [{"kind": "VIEW", "owner": "Front"}] }
```
- `position` (live2 11-12, from the drawing's own data): sheet mm from the sheet's lower-left corner, 0.1 mm; a view's
  is the centre of its frame (the geometry and a 2 mm margin), a dimension's the centre of its text, another
  annotation's the centre of its box; `null` for lines, centerlines and centermarks. Equal within 2 mm, compared
  where both sides have one (older recordings have none).
- `tool`: the active drawing tool's tooltip name without its shortcut ("Diameter dimension", "2 point linear
  dimension"), `null` when none. `views`: sorted by name (a section "Section", a detail "Detail"); `kind` one of
  `base`, `projected`, `isometric`, `section`, `detail`, `auxiliary`, `broken-out`; `parent` the view it was projected
  or cut from; `scale` as the view's properties show it. `annotations`: the sheet's, sorted by kind then text, `kind`
  one of `dimension`, `note`, `centermark`, `centerline`, `callout`, `datum`, `gdt`, `table`; automatic centermarks
  are left out; a dimension's text is its value as live's recorder reads it (no Ø / R, a leading zero: "0.394" for
  "Ø.394"); a table's is `null` on live's side (it can't read cells), so the runner compares tables by kind there;
  a hole table isn't listed (live's exports have no entry for it, live 2134); an inspection item is an
  `inspectionsymbol` of its own, its text its number (live2's recorder since 2226). While a dialog tool's panel is open with nothing
  else active, `tool` is that tool's ("Weld symbol", "Hatch region", "Format painter", "Inspection item"), and with
  inspection items hidden "Hide inspection items" (the toolbar's pressed toggle).
  `selection`: `VIEW` / `EDGE` items with the view as `owner` (live's recorder can't read an annotation's selection,
  so neither side records one).
- A drawing's dialogs and panels are the top-level `dialog`, in live's recorder's forms (live 2063): a modal (Create
  Drawing, Export Drawing) is `{"kind": "modal", "title", "fields": [{"label", "kind": "input" | "select" |
  "checkbox", "value"}], "buttons"}`, its label the label row's text ("File name View export rules"); from live's
  recorder 2026-11-13.1 a field also carries `"placeholder"` (shown only while it is empty: "Multiple values"),
  `"disabled": true` and `"indeterminate": true` when they hold, and the modal `"disabledButtons"` (live 2962); a drawing panel
  (Insert view, Note, Section view) is `{"kind": "drawing-panel", "title", "text": [...]}`, every text it shows in
  reading order: before live's recorder 2026-11-17.3 a list's options too, at most 30; from it without the options
  (the fields hold the values), at most 120. Ours lists every text with the options' indices in `"options"`; the runner
  cuts it to the take's form (`panel_text_form`).
- `selection` is what is drawn in selection colours: `VIEW` for a framed view (selected or hovered), `EDGE` for a view
  whose edges are drawn picked (a dimension tool's picked circle, or a line once it is the second pick; the edge a
  datum is being placed on, or the last surface finish symbol was placed on; a closed broken-out profile; the
  projection's parent; an edge clicked in a view, which selects the edge, not its view). A view stays selected through
  its menu's Copy, Paste, Zoom to fit, Group, Remove from group, Hide auto centermarks and Show all. In a drawing the focus is `other` (live's drawing is an iframe; its context menus are in it
  too, so a drawing's `list` is null while one is open), `field` in a panel's text box.
- Compared in a drawing state: `drawing` and the keys above but `selection`, `undo` and `assembly` (live's recorder
  reads the main page's, which a drawing's iframe doesn't change: 0 and false throughout). The start's assembly is
  "start asm" in tab names and panel texts on both sides ("start pin-block asm Copy 2" / "start
  pin-block-asm-drawing asm").

### Documents, tabs and preferences (studios, 11-07)
The document's own chrome: the tab bar, the ☰ Document menu, the navbar, the Tab manager, the Ctrl+Space switcher, the
document's modals, and the tabs that are no Part Studio, Assembly or Drawing (Variable Studio, Feature Studio).

- **A whole document.** A start with a `"tabs"` key (even `[]`) is a new document, as the documents page's Create ›
  Document makes it (live: "Part Studio 1" and "Assembly 1", in that order; the start's features in Part Studio 1),
  then the listed tabs appended in order: `{"kind": "partstudio" | "assembly" | "variablestudio" | "featurestudio",
  "name": "Part Studio 2"}` (a Part Studio may have its own `features`, as in "### start"), a folder `{"kind": "folder",
  "name": "Folder 1", "tabs": [...]}` holding its tabs. Live's
  runner makes a fresh document for it (not a lane copy), so every tab of the bar is the start's. The run opens on
  Part Studio 1 (or on the tab a first `doc_tab` step clicks, as before).
- Targets:
  - `{"doc_tab": "Part Studio 2"}`: a tab of the bar by its name (click, dblclick: inline rename, rclick: its menu,
    drag: `"to": {"doc_tab": …}` drops it on the target's middle (a folder takes it), with `"edge": "left" |
    "right"` beside it);
  - `{"button": "Insert new tab"}` (the bar's +), `{"button": "Tab manager"}` (the cell left of +), `{"button":
    "Document menu"}` (☰), `{"navbar": "name"}` (the document's name), `{"navbar": "workspace"}` (the workspace /
    version label after it);
  - in the Tab manager: `{"panel_row": "Part Studio 1"}` a tab's or folder's row, its header's buttons by tooltip
    (`"Search tabs"`, `"Sort tabs"`, `"Filter tabs"`, `"List view"`, `"Detail view"`, `"Close tab manager"`: the ×);
  - a modal's (Properties, Delete tabs, Rename document, Copy workspace, Workspace units…) fields `{"field":
    "<label>"}`, its buttons by their text (`{"button": "OK"}`, `{"button": "Cancel"}`), its `×` `{"button": "close"}`;
    `{"button": "modal-ok"}` / `{"button": "modal-cancel"}` the footer's confirming / cancelling button whatever it
    says (New document's reads "Create public document" on live's free plan, "Create document" in ours).
- State: every state has `"document"` (`null` on the documents page):
  ```json
  "document": { "tabs": [{"name": "Part Studio 1", "kind": "partstudio", "active": true},
                         {"name": "Folder 1", "kind": "folder", "active": false}],
                "folder": null, "renaming": null, "panel": null, "switcher": null }
  ```
  `tabs`: the bar as shown, left to right (with a folder open, the folder's tabs), `kind` one of `partstudio`,
  `assembly`, `drawing`, `variablestudio`, `featurestudio`, `materiallibrary`, `file` (an imported or stored file),
  `folder`; `folder`: the open folder's name (the crumbs), `null` at the top; `renaming`: the tab or folder whose name
  is an inline field, by its name before the edit; `panel`: the open left panel by its header, `"Tabs"`, `"Versions and
  history"`, `"Workspace units"` (☰ › Workspace units…'s panel), `"Document notes"`, `null`; `switcher`: the Ctrl+Space
  switcher while Ctrl is held, `{"rows": [names, most recent first], "selected": n}`.
  The tab's inline rename field with the keyboard is `focus` `{"kind": "other", "text", "selection", "all"}`.
  A modal is `dialog` in the drawing modals' form (`{"kind": "modal", "title", "fields": [{"label", "kind": "input" |
  "select" | "checkbox", "value"}], "buttons"}`). On a Variable or Feature Studio tab the Part Studio keys
  (`features`, `parts`, `selection`, `sketch`, `drawing`) are `null` / empty; `focus`, `dialog`, `list` and `tooltip`
  are read as everywhere.
- More document targets (psui, 11-09, studios.md batch 7): the left rail's `{"button": "Document notes"}` /
  `"Performance"` and a rail panel's header buttons by tooltip (`"Refresh notes"`, `"Edit notes"`, `"Show preview"`,
  `"Close"`), Document notes' text links `{"button": "Notes › Apply"}` / `"Notes › Cancel"`; the navbar's
  `{"button": "FeatureScript notices"}` ({ }); the toolbar's `{"button": "Undo"}` / `"Redo"`; the keyboard shortcuts
  sheet's `{"field": "Search shortcuts"}`, `{"button": "Customize keyboard shortcuts"}`, `{"button": "Pop out keyboard
  shortcuts"}` (its ↗); the Tab manager's type filters `{"button": "Filter:Part Studio"}` (by tooltip), its
  `{"button": "Clear filters"}` (Clear), footer `{"button": "Toggle preview"}` and `{"button": "Tab manager help"}`
  (?), its search box `{"field": "Search tabs"}` (the header's `{"button": "Search tabs"}` shows / hides it); a history row `{"history_row": "V1"}` clicked opens that version. Start `doc-files`: block plus file tabs
  dx-image.png, uip-table.csv, uip-data.json, uip-notes.txt, uip-page.pdf (tests/ui-parity/files), uploaded in that
  order, opening on Part Studio 1.
  The tab bar's scroll arrows `{"button": "Scroll left"}` / `{"button": "Scroll right"}` (shown on overflow; start
  `doc-many-tabs`: 31 tabs); in a nested folder the crumbs `{"crumb": "…"}` (the hidden parents' dropdown, its rows
  by name) and `{"crumb": "Folder 3"}` (the open folder; start `doc-nested`: Folder 1 › Folder 2 › Folder 3).

### Variable Studio and Versions (studios, 11-07)
- A start's Variable Studio tab may hold variables: `{"kind": "variablestudio", "name": "Variable Studio 1",
  "variables": [{"name": "width", "value": "40 mm"}, {"name": "count", "kind": "NUMBER", "value": "4"}]}` (kind
  LENGTH by default; start `vs-vars`).
- `{"cp_header": "Appearance"}`: a configured part property's column header in the Configuration panel's Configured
  properties table (Appearance, Name, Part number, …: its title); in a Part Studio's Variable table panel, a column's
  header as `var_header` (live's recorder, vt469).
- `{"var_cell": "width:Value"}`: a variable's cell by its name and column (`Name`, `Variable type`, `Value`,
  `Description`); `{"var_cell": "Name"}` the italic Name cell of the add row; `{"var_cell": "count:Variable type",
  "pick": "Any"}` picks a type.
- Variable tables (psui, 11-08; a Variable Studio's and a Part Studio's or Assembly's Variable table panel):
  `{"var_header": "Value"}` a column's header cell (`Name`, `Variable type`, `Value`, `Description`; with `"edge":
  "right"` its resize handle, for a `drag`); `{"table_title": "Variable Studio 1"}` a table's title text (an inserted
  studio's too: a `drag` from it reorders, `"edge": "top"` on the drop target); `{"button": "Automatically referenced
  Variable Studio"}` that icon on an inserted table's title (by its tooltip); help links by their text: `{"button":
  "Learn more about variable tables"}` (the empty panel's), `{"button": "Learn more about Variable Studios"}` (Insert
  into all's ? popover). The Insert Variable Studio dialog: `{"button": "Insert Variable Studio help"}` (its ?),
  `{"button": "Create version…"}` and `{"button": "Version graph"}` (the document header's squares, by tooltip), a
  configured studio row's ▦ `{"button": "Configuration inputs:<studio>"}` and its ▾ `{"caret": "Configuration
  inputs:<studio>"}`. A Variable Studio's Configuration panel: `{"field": "Filter inputs"}`, a List input's italic add
  row `{"config_row": "Name"}`.
- On a Variable Studio tab the state has `"variables": {"tables": [{"title": "Variable Studio 1", "rows": [{"name",
  "type", "value", "description"}]}]}`: the inserted studios' tables first, then its own; `value` as the cell shows it
  (an expression's result while the cell isn't being edited).
- A Part Studio's or Assembly's Variable table footer (studios, 11-08): the split button `{"button": "Insert Variable
  Studio"}` (or `"Create Variable Studio"` while the document has none) and its ▴ `{"caret": "Insert Variable Studio"}`.
- A Variable Studio's Configuration panel (studios, 11-08) takes the Part Studio's targets: `{"button": "Configure
  Variable Studio"}` (the empty panel's button; it adds a List input) and `{"caret": "Configure Variable Studio"}` its
  ▾, `{"button": "Add configuration input"}` / `{"caret": "Add configuration input"}` once configured,
  `{"config_more": "<input name>"}`, `{"config_more": ""}` (by Filter inputs), `{"config_row": "Default"}`; the
  Checkbox / Variable input dialog is `dialog` (title "Checkbox input" / "Variable input", `tabs` Length…Text, fields
  Name, Default, Minimum, Maximum), its ✓ / ✕ `{"button": "ok"}` / `"cancel"`, a type `{"tab": "Angle"}`. State
  `variables.configuration`: `[{"name": "Configuration", "kind": "list", "default": "Default", "shown": "Default",
  "rows": ["Default"]}]` (kind list | checkbox | variable | text; `rows` a list's options; `[]` with the panel open and nothing configured, null with it closed, as live's).
- A start's `"versions": [{"name": "V1", "features": [...]}]`: version V1 made after what comes before it, then its
  `features` in Main (start `doc-versions`). While comparing, `document.compare` is `{"base": "Main", "target": "V1",
  "only_differences": true, "features": [{"name": "Extrude 2", "change": "added"}], "selected": null}` (`selected` stays
  null: a row clicked in the panel is the `selection`, `{"kind": "FEATURE", "owner": "<feature>"}`, as live records it) (`features` the
  compare panel's rows on a Part Studio, `change` modified | removed | added | moved | null, as live's recorder
  names the marks: ">" (only in the base) added, "<" (only in the target) removed, `indicator` the mark; `null`
  elsewhere; `features` and `parts` are empty and `document.workspace` null while comparing, the panel standing in
  for the list and the compare bar for the navbar's workspace); targets
  `{"button": "Reverse compare"}`, `{"checkbox": "Only show differences"}`, `{"panel_row": "<feature>"}`,
  `{"button": "Show sketch:<sketch>"}` (a sketch row's eye, shown on hover), `{"button": "Compare help"}` (the bar's ?);
  the merge dialog's footer ? `{"button": "Merge help"}`; Workspace protection's link
  `{"button": "Learn more about workspace protection"}` (help links open a browser tab: the state stays);
  `"branches": [{"name": "B1", "features": [...]}]`: workspace B1 branched
  from Main's head after the versions, its own `features` in it, the run back on Main (start `doc-branches`). A drawing
  with `"first": true` is made before the versions and workspaces; `"drawing_notes": [{"text", "position": [x, y]}]`
  (sheet mm) adds notes to it, in a workspace's entry on that workspace, at the start's top level on Main after the
  workspaces (start `merge-drawing`: the drawing edited on both sides; targets the merge row's ⓘ by its tooltip
  `{"button": "For this tab type, edits from separate branches cannot be merged."}`). Targets: `{"history_row": "V1"}` a Versions and history row by its name
  (the workspace "Main", a version, a history entry), `{"button": "Show changes:Main"}` a row's Show changes…, the
  panel header's buttons by tooltip (`"Create version…"`, `"Compare history entries"`, `"Close"`), the left rail's
  (`"Versions and history"`, `"Create version…"`).
- More Versions targets (psui, 11-09, studios.md Versions list): the version view-only bar's ? `{"button": "Versions
  help"}`; while comparing, the graphics' blend slider `{"button": "Compare blend"}` (a click sets it there); a change
  list's `{"button": "Show more changes…"}`; the Create version dialog's `{"checkbox": "Publish custom features and
  tables"}` and its drawings notice's refresh `{"button": "Update drawings."}`; a version's Properties tree: the
  version row's ▸ `{"button": "Expand"}`, a row `{"list_row": "Part Studio 1"}`; Repair: the panel's graphics
  `{"button": "Repair graphics"}` (rclick: its menu), the Part Studio strip's wrench `{"button": "Repair panel"}`; the
  merge dialog's per-tab strategy select `{"dropdown": "Part Studio 1", "pick": "Keep Main"}` (by the tab's name, the
  row's text); the assembly Insert dialog's header squares by tooltip (`{"button": "Create version…"}`). Starts:
  `doc-versions-tabs` (an empty Part Studio 2 before V1), `doc-versions-reorder` (box and pin before V1, nothing
  after), `doc-versions-many` (sixty empty sketches after V1), `fs-versioned` (fs-custom, then V1).
- A start's `"linked": {"name": "uip Source", "start": {…a start…}, "insert": {"assembly": "Assembly 1", "source":
  "Part Studio 1", "version": "V1"}}` (psui, 11-09): another document named `name`, built from its own start, whose
  `source` tab at version `version` is inserted into this document's `assembly` (a reference to another document's
  version; start `doc-linked`: uip Source has V1 and a newer V2). The Reference manager's targets: its tabs
  `{"button": "Update to latest"}` / `"Selective update"`, a document's checkbox `{"checkbox": "uip Source"}` and
  ⎇ `{"button": "Version graph:uip Source"}` (its rows by version name), `{"button": "Update all"}` / `"Update
  selected"`; the tab's badge `{"button": "Newer versions of linked documents available"}`.
- `"linked"`'s `"insert": {"source", "part", "version", "view": {"orientation": "front", "position": [x, y]}}` (studios,
  11-13): instead of an assembly, a view of it at that version goes on the start's drawing (made with `"views": "none"`):
  Insert view › Other documents › the document › its version › the part, placed with its centre at `position` (sheet
  mm). Start `drawing-linked`: the Sheets panel's only reference row (`{"sheet_ref": "Part 1"}`) is another
  document's version (Pin reference, Unpin reference, Update linked document...). Start `block-drawing-v1`: block-drawing
  then V1. In the drawing's Reference manager the runner's own document is `<document>` whatever each runner names it:
  `{"button": "Version graph:<document>"}`, `{"checkbox": "<document>"}`; another's by its name (`"uip Source"`).

### Feature Studio (studios, 11-07)
- Start `fs-studio`: a whole document with a new "Feature Studio 1" (its own new-studio text).
- Start `fs-vs` (psui, 11-08): `fs-studio` and "Variable Studio 1" with width 40 mm (a Variable Studio to monitor or profile from the Feature Studio).
- `{"editor": "code"}`: the code editor (a click there, then keys: `mod+End` puts the caret at the end); the toolbar's
  buttons by tooltip without their key (`"Commit Feature Studio"`, `"New feature"`, `"Format Feature Studio"`,
  `"Import"`, `"Module outline"`, `"Undo"`, `"Redo"`).
- State on a Feature Studio tab: `"featurestudio": {"caret": [line, column], "line": "<the caret's line>", "lines":
  n, "committed": true, "notices": n}` (from 0; `committed`: the text is what was last committed; `notices`: the
  studio's notices after the last commit); the autocomplete is `list` (`"kind": "autocomplete"`, its rows' names).
- Code targets (dx, 11-08): `{"code": "myFeature", "nth": 2}` the middle of that text's nth occurrence in the editor
  (default 1st); `{"ace_word": "import", "nth": 1}` the same for a whole word (live's recorder); `{"gutter": 3}` line 3's number cell (1-based; a text instead: the first line holding it);
  `{"fold": 8}` line 8's fold arrow (Ace's ▾; only lines whose last open bracket closes on a later line have one);
  `{"heat": "println"}` while profiling, the heat bar beside that line; `{"profile_badge": "total"}` the profile's
  total-time badge. `{"list_row": "Define feature"}` an autocomplete row by its caption. Profile times (in `tooltip`
  and `panels`) are compared as `<time>`.
- The FeatureScript notices panel: `{"notice": "uip too deep"}` a notice row by (part of) its message;
  `{"button": "Monitor:Part Studio 1"}` a Part Studio section's Monitor ▾.
- Start `fs-custom` (dx, 11-08): block's box, then Feature Studio 1 (committed) with the custom feature "uip Feature"
  (a Depth length; it printlns "uip depth …" and throws "uip too deep" past 30 mm) and the custom table "Part faces"
  (table "Faces": Part, Faces, an error cell Check "?" with "uip check", Info 0 with the info "uip info"), then V1.
  In Part Studio 1: `{"button": "Custom features in this workspace"}` (its rows are `menu`); the right strip's
  `{"button": "Custom tables"}` panel: `{"button": "Table selector"}` (badge + name ▾), `{"button": "Custom tables
  more"}` (the panel's ⋯), `{"button": "Table more:Faces"}` (a table section's ⋯), `{"table_cell": "Part 1:Check"}`
  a cell by its row's first cell and its column, `{"button": "Add custom tables"}`. The toolbar's ⊞ `{"tool": "Add
  custom features"}` panel: `{"tab": "Current document"}` / `"Other documents"`, its rows `{"list_row": "Owned by
  me"}` (a filter, a document, a feature), `{"button": "Close"}` (✕), `{"button": "Learn about FeatureScript"}` and
  its `{"button": "?"}`.

### Documents page and Preferences (studios, 11-07)
A start with `"page"` opens on a page instead of a document: `"documents"` (the documents page, on Owned by me) or
`"preferences"` (My account › Preferences). Its `"documents"` are made first: `{"name": "uip Bracket", "start":
"block"}` (a document built from that start; without one, a new document), `{"name": "uip Folder", "documents":
[...]}` a folder holding its own. Live's runner keeps them in its account under those names (made once); ours makes
them in the run's own documents folder (`NOSHAPE_DOCUMENTS_DIR`, run.py sets it). The steps go to the window in
front: a step that opens a document (a row's double-click, Create › Document…) carries on in it, with the document
states above.

- Targets on the documents page: `{"nav": "Owned by me"}` (the left column's places: "Recently opened", "Created by
  me", "Labels", "Trash"), `{"button": "Create"}`, `{"doc_row": "uip Bracket"}` a document's row or a folder's tile
  by its name, `{"field": "Search"}` the search box; menus and modals as everywhere. The table's `{"button":
  "Add"}` (+ Add) and its column chooser's `{"checkbox": "Type"}` (a column by its name; `"All columns"` the
  select-all box); `{"caret": "Search"}` the search box's ▾ (Advanced search), its fields by label `{"field":
  "Name"}` ("Type", "Description", "Part number", "State", "Revision", "Add criteria", "Results from", and "Results
  at" for the unlabelled Latest select under it), its buttons `"Reset"` / `"Search"`. The start leaves its documents
  in Recently opened (live's account opened them) and the page on Owned by me with Folders open. `documents.place` is
  the highlighted left-column entry (Owned by me inside its folders; null over search results).
- More documents-page targets (psui, 11-09): `{"recent_card": "uip Bracket"}` a Last opened by me card;
  `{"col_header": "Name"}` the list's column header (sorts); `{"crumb": "Owned by me"}` a breadcrumb crumb in a
  folder; the Folders row's `{"button": "Folders sort"}` (its ↓≡ menu), `{"button": "List"}` / `{"button": "Grid"}`;
  the selected row's inline icons `{"row_icon": "Labels"}` / `"Send to trash"` (by tooltip); the right strip's
  `{"button": "Details"}`, `"Properties"`, `"Versions and history"`, `"Document notes"` (by tooltip); the Properties
  panel's `{"field": "Properties › Description"}` (`Name`, `Library label`) and `{"button": "Properties › Undo"}`
  (`Redo`, `Apply`); the column chooser's `{"field": "Search…"}` and a column's grip `{"col_grip": "Owned by"}` (a
  `drag`'s ends, `"edge": "top"` on the drop); Advanced search's `{"button": "Advanced search help"}` (its ?).
  New document's location box: `{"button": "Home"}`, `{"button": "Back"}`, its ↓≡ `{"button": "Sort"}` (by tooltip;
  the menu's rows by text), a folder row `{"list_row": "uip Folder"}`;
  its Document labels box `{"field": "Search labels"}`.
- Targets on Preferences: a control by its section and label, `{"field": "Units › Length default unit", "pick":
  "Inch"}` (a select), `{"field": "Units › Length default unit › Display decimals"}` (the select after it),
  `{"checkbox": "Decimal format › Use comma as decimal separator"}`, a section's button `{"button": "Units › Save
  changes"}`.
- State: on the documents page `"document"` is `null` and
  ```json
  "documents": { "place": "Owned by me", "selected": "uip Bracket", "search": "", "panel": "Details",
                 "advanced": false, "columns": false }
  ```
  (`place`: the page's title, a folder's name inside it; `selected`: the selected row's or tile's name; `search`: the
  search box's text; `panel`: the right strip's open panel, `"Details"`, `"Versions and history"`, `"Properties"`,
  `"Document notes"`, `null`; `advanced`: the search's ▾ panel open; `columns`: the "+ Add" column chooser open).
  The account's other documents aren't recorded: only the names a scenario names. On Preferences:
  `"preferences": {"fields": [{"label": "Units › Length default unit", "kind": "select", "value": "Millimeter"},
  {"label": "Units › Save changes", "kind": "button", "value": false}]}`: every control of the sections in page
  order, a checkbox's `value` true / false, a button's whether it is enabled.

## Recording (both sides write this)

```json
{ "scenario": "extrude-depth-variable-click-once", "recorded": "2026-11-03T01:00:00Z",
  "app": { "name": "live" | "noshape", "version": "1.2xx | 0.4.23 (sha)", "platform": "linux" },
  "start": { ...state... },
  "steps": [ { "step": 1, "do": {"do": "dblclick", "on": {"feature": "Extrude 1"}}, "ok": true, "state": { ...state... } } ] }
```
`start` is the state before step 1. live adds `"live": {"document", "element"}`.

### state
Every key always present (`null` / `[]` when there is nothing). Texts exactly as shown, trimmed, single spaces.
```json
{
 "focus":   { "kind": "field|dialog-name|filter|search-tools|feature-row|graphics|other|none",
              "label": "Depth", "text": "10 mm", "selection": [0, 5], "all": true },
 "dialog":  { "title": "Extrude 1", "kind": "feature|sketch|other",
              "tabs": [{"label": "Solid", "selected": true}, {"label": "Surface", "selected": false}],
              "fields": [
                {"label": "Depth", "kind": "number", "text": "10 mm", "state": "ok|error|disabled", "focused": true},
                {"label": "End type", "kind": "enum", "text": "Blind"},
                {"label": "Symmetric", "kind": "boolean", "checked": false},
                {"label": "Entities to extrude", "kind": "query", "items": ["Face of Sketch 1"], "active": true}
              ],
              "error": null },
 "list":    { "kind": "autocomplete|dropdown|context-menu|menu", "rows": ["#wall_thickness", "New variable…"],
              "highlighted": 0, "disabled": [] },
 "selection": { "count": 1, "items": [{"kind": "FACE|EDGE|VERTEX|BODY|FEATURE|SKETCH_ENTITY|PLANE", "owner": "Part 1"}] },
 "features": { "rows": [{"name": "Sketch 1", "state": "ok|info|warning|error|suppressed|rolled-back", "selected": false, "editing": false}],
               "rollbackAfter": "Extrude 1" },
 "parts":   ["Part 1"],
 "message": null,
 "tooltip": null
}
```
- `focus.selection`: the field's selected range [start, end] in characters (start = end: the caret); `all`: the
  whole text is selected. `other`: an input outside the dialogs (a sketch dimension's value box), no label.
- `dialog.fields`: only the visible ones, in dialog order; `label` as shown (a query box's placeholder).
- `list.rows`: each row's first text (`"#wall_thickness"`, not its value); `highlighted`: index into `rows`.
- `selection.items`: in selection order.
- `features.rows`: below "Default geometry" (origin and planes left out), as shown; `rollbackAfter`: the row the bar
  sits under.

Two keys added 11-03 (skasm, for the sketch scenarios; the runner compares each once a live recording has it):
```json
 "undo":   { "undo": true, "redo": false },
 "sketch": { "tool": "Line",
             "entities": ["construction line", "line", "line", "point"],
             "constraints": ["COINCIDENT", "COINCIDENT", "HORIZONTAL"],
             "dimensions": [{"kind": "LINEAR", "value": 30}, {"kind": "DIAMETER", "value": 12}] }
```
- `message`: the page's alerts and message bubbles, by their whole text (a bold title and its body, list items, a
  link's text), several joined by " / " top to bottom (ours: every alert box and toast records its text where it is
  painted; a studio's own bubble first).
- `undo`: whether the toolbar's Undo and Redo are enabled (live: `[command-id=UNDO_A_CHANGE / REDO_A_CHANGE]` not
  disabled); in a sketch or dialog, its own history's.
- `sketch`: `null` unless a sketch is being edited. `tool`: the active sketch tool's tooltip name without its shortcut
  (`"Line"`, `"Corner rectangle"`, `"Dimension"`, `"Trim"`), `null` when none (select). `entities`: one entry per
  sketch entity as the sketch lists them (curve end and centre points aren't entities; a lone point is `"point"`):
  `line`, `circle`, `arc`, `ellipse`, `elliptical arc`, `spline`, `conic`, `point`, prefixed `construction ` when it
  is, sorted. `constraints`: one per relation, Onshape's type names (`COINCIDENT`, `HORIZONTAL`, `VERTICAL`,
  `PARALLEL`, `PERPENDICULAR`, `TANGENT`, `EQUAL`, `CONCENTRIC`, `MIDPOINT`, `SYMMETRIC` (REST `MIRROR`), `FIX`,
  `NORMAL`, `PIERCE`, …), sorted. `dimensions`: the driving ones as `{kind, value}`: `LINEAR` (a length or any
  distance, mm), `RADIUS` / `DIAMETER` (mm), `ANGLE` (degrees), values rounded to 6 decimals, sorted by kind then
  value.

Keys live's recorder added later (psui records them since 11-06; before, the runner skipped them, so they were never
compared):
- `dialog.ok`: the dialog's ✓, `"enabled"` / `"disabled"` (`null`: a dialog without one); `dialog.titleState`:
  `"ok"` / `"error"` (the red title).
- `dialogs`: every open dialog's state, the last one being `dialog`.
- `focus.dialog`: the title of the dialog the focused field is in (`null` outside dialogs); the Create variable popup
  is its own (`"Create variable"`).
- `partsHeading`: the parts list's heading as shown (`"Parts (2)"`).
- `list.detail`: each autocomplete row's whole text, its texts joined by single spaces (`"#width 30 mm"`,
  `"max( x , y )"`, `"New variable…"`).
- `sketch.dimensions[].expression`: the dimension's stored expression, `null` when its value was never typed; a typed
  plain number with the document unit (`"25 mm"`), a unitless expression wrapped (`"(2*15) mm"`). Before a plane is
  picked live's recorder can't read the sketch (`"error": "sketch model not reached"`, its lists `null`): not compared.
- Not compared: `focus.tag` and `features.rows[].cls` (live's DOM), `selection.items[].id` (live's entity ids).

## Coverage

`tools/ui-parity/coverage.py` (`--uncovered` lists what nothing exercises, `--markdown` prints the tables below)
counts the scenarios exercising each Part Studio toolbar tool, sketch tool, Part Studio and camera menu item
(crates/ops/src/coverage.rs) and General / Part Studio / 3D view / Sketch shortcut (the Keyboard shortcuts sheet). A
feature tool counts for a scenario that clicks it, presses its shortcut or double-clicks a feature of its type; a
shortcut that starts a tool counts for the tool too. Menu items labelled at run time ("Suppress Extrude 1") aren't in
the universe. Reported with the score (docs/parity/SCORE.md).

Those lists are ours, so they can't show what we lack. coverage.py also reports the Part Studio and the sketch against
live's universe (tools/ui-parity/universe/part-studio.json, sketch.json): every context-menu row, toolbar / view menu
row, dialog field, dialog tab and dropdown option live's recordings showed, harvested from tests/ui-parity/live by
`tools/ui-parity/universe_harvest.py --write` (re-run it after new live batches), counted by coverage_universe.py's
`via` chains, plus the toolbar, sketch tools and shortcuts above. A row counts when a scenario clicks it right after
its right-click; a field when a scenario sets it after opening its dialog, with no other tool started in between.
12-10: Part Studio 1080/1638 (65.9 %), sketch 116/156 (74.4 %).

11-27, 1126 Part Studio scenarios. Uncovered: Disable imported appearances (no start has an imported part) and Release
all configurations… (a configured part; live coverage-gaps-1126), Feedback/Report a bug (a cloud feature), Ctrl+click /
Shift+click Open in new tab / window (the browser's). A menu row live shows without the sheet's "…" counts for it.

| kind | covered | scenarios per item (median) |
|---|---|---|
| toolbar | 76/76 | 5 |
| sketch tool | 55/55 | 3 |
| menu | 129/131 | 2 |
| shortcut | 86/89 | 2 |

| most-used tool (lead 11-06) | scenarios |
|---|---|
| Extrude | 58 |
| Sketch | 153 |
| Fillet | 20 |
| Chamfer | 6 |
| Revolve | 5 |
| Shell | 5 |
| Hole | 9 |
| Linear pattern | 5 |
| Circular pattern | 4 |
| Curve pattern | 1 |
| Mirror | 5 |
| Boolean | 6 |
| Plane | 7 |
| Mate connector | 8 |
| sketch tools (all 55) | 142 scenarios, 55 tools covered |

### Drawings
`tools/ui-parity/coverage_drawing.py` counts the drw-* scenarios exercising each drawing tool and drawing menu item
(the "drawing:" rows of crates/ops/src/coverage.rs), Drawing shortcut and export format, by area. 11-06: 16 scenarios
covered 12/58 tools, 2/119 menu items, 0/14 shortcuts, 0/10 formats; batch 3 (20 scenarios, the most-used gaps:
centermarks and centerlines, hole callout, datum, GD&T, surface finish, callout, auxiliary view, the Dimension
dropdown's other kinds, ordinate dimension, revision table, table, export formats, a view's and a note's context
menus, the tools' keys), batch 4 (8 sheet scenarios: the sheet_tab target, the sheet menu, Insert sheet, the sheet keys)
and batch 5 (14: the remaining dimension, centerline, GD&T and table tools, a note's, a view's and a table's menu
items), batch 6 (16: the empty sheet's, a view's Show/hide, a note's order and the tables' properties menus) and
batch 7 (12: a dimension's, a view's and a general table's cells' menus) give (11-06 22:46; drw-revision-table dropped:
live's free plan has no Revision table tool):

85 drw-* scenarios

| kind | covered |
|---|---|
| tool | 42/58 |
| menu | 32/119 |
| shortcut | 10/14 |
| export | 4/10 |

| area | covered |
|---|---|
| GD&T | 5/10 |
| dimensions | 16/20 |
| export | 4/10 |
| insert views | 4/5 |
| notes | 12/16 |
| other | 23/94 |
| section / detail / broken-out | 3/17 |
| sheets | 13/13 |
| tables | 8/16 |

## Comparison

`tools/ui-parity/run.py` compares the keys both sides record. A size that comes from where a click landed (a drawn
line's or circle's length in the sketch value box, or its dimension before a value is typed) is equal when within
10 %: each side's pointer is at whole pixels, so the same `sketch_point` steps draw lengths a pixel or two apart (a
10 mm circle is 9.53 mm in live). An assembly instance's place (the `assembly` key's transform) is equal within
0.01 mm and 0.01 degrees. What a drag or a click in the view placed is equal within 0.5 mm and 0.002 per rotation
entry, for the same reason, until both sides agree at rest again; where the view's own zoom or aim differs by more than
a pixel, `.assembly.view` is the difference, not each part placed through it (lead 12-28). The instances are compared by
name (live's REST order isn't the list's). A measure readout in mm of sketch points placed by free `sketch_point` clicks is equal within one
screen pixel per click, projected onto the sketch plane (lead 11-15, 11-16): live's camera after Sketch on a plane sits
at a sub-pixel offset of its own, so the same pixel lands up to a pixel away in its model. The pixel is live's camera at
that step projected along the view onto the plane (`pixel_on_plane`; a plane seen at a slant stretches one screen axis,
and the larger axis counts: 0.55 mm on Top in the default isometric view at mmPerPixel 0.275), doubled for a measure
between two clicks (a length, a distance, a diameter: all the readouts so far). Without a default plane (a face) it is
mmPerPixel. A whole-mm value on either side (a snapped or typed one) stays exact (`click_placed_readouts`). The points of a sketch's geometry placed by those clicks are equal within two such pixels per coordinate, off whole mm on both sides (`click_placed_points`; qa SKETCH-CLICK-OFFSET-EMPTY-TOP: a dimension typed later scales the offset with the sketch). The replay clicks the pixel live's recorder clicked (lead 11-26, SKETCH-CLICK-ONE-PIXEL): in a take recorded from 11-26 14:05 on, the step's `at` (round(px); run.py passes NOSHAPE_UI_CLICKS_ROUND and NOSHAPE_UI_LIVE_AT), else floor(px) of the target's projection, as Chrome truncated the fractional pixel older takes gave it. Undo / Redo before a step that only waits is compared with live's at that wait: live's history answers after its server's round trip (context-create-version-update), ours at once. Live's root row reading "<name> Copy 1" (its runner opens a copy) is read as "<name>". Live's
menus lose the rows of cloud features noshape leaves out ("Add comment", "Create task…"); a menu that lost one is a row shorter, so it
may fit where live's had to move under the still pointer: its highlighted row isn't compared (face-rclick-menu).

A checkbox step live's runner made no mouse call for (`"via": "already ticked: no click"`, its pointer left where it was)
doesn't compare the tooltip: one read there is Chrome's hover under the resting pointer (df144-presel s13, lead 12-12).
A folder's Collapse or Expand hovered opens no submenu in live (FOLDER-SUBMENU); ours' OS menu opens it: a hover there
accepts ours' submenu rows for live's folder menu (folder-menu-collapse-*, lead 12-12).

Focus (lead 11-08): a `focus` with no text field ("none", or "other" on a button, a row, a menu, or "field" on a
feature dialog's button or link, or a checkbox: live's Chrome focuses a clicked button, ours' buttons take no focus)
equals another such; a text field's focus (an input, a
textarea, a select, or ours' "other" with `text`) is compared as recorded. A scenario whose later steps depend on the
clicked button holding the keyboard (Enter or Space re-activating it) is the exception: its recordings show it. After a click on a dialog's button (until the next click or key; waits and hovers move no focus) ours' active query field (a selection box, no text) reads as live's focused button (`button_focused`; qa EXTRUDE-OPEN-SKETCH-FOCUS). A feature the take created and picked in the list has no owner in live's reader; ours' owner isn't compared there (`created_feature_owner`).

The Feature Studio's code editor holding the keyboard is live's Ace textarea, whose text is a piece around the
caret: compared as `{"kind": "other"}` (the caret is `featurestudio.caret`).

The std version in a Feature Studio's text ("FeatureScript NNNN;", std imports' `version : "NNNN.0"`) is the
recording day's: compared as `<v>`, except in `fs-open`, where live reads run.py's `LIVE_FS_VERSION` (live's current
release, 3132 since 11-22) and ours' new Feature Studio must carry it (lead 11-22; a difference is studios').

A native `<select>` of a page (Preferences' units) opens the OS's popup, which live's recorder can't read: while live's
focus is such a select and its `list` null, ours' open dropdown isn't compared.

A row live showed for a while and no longer has (the + menu's "Create table", live 2336) is dropped from its lists
(`LIVE_TRANSIENT_ROWS`).

A tooltip live draws as a native `title` (a history row's "Open version V1") is the OS's, which live's recorder can't
read: ours' is compared as none while live's is (`NATIVE_TITLE_TOOLTIPS`).

The Tabs panel's Sort menu hangs inside the panel's header, so live's recorder reads its rows into
`document.panel` ("Tabs Tab order Name: A → Z …"): read as "Tabs" while that menu is the open list.

Child rows: a dialog's `fields` with `"child": true` (Insert Variable Studio's variables under their studio row,
`"child": false`) are compared as a set within each studio: live lists them in a different order on each run.

## noshape side

`NOSHAPE_UI_SCRIPT=<scenario.json> NOSHAPE_UI_STATE_OUT=<recording.json> noshape` (crates/app/src/ui_script.rs;
starts from `starts.json` beside the scenario or `NOSHAPE_UI_STARTS`) builds the start document in a
scratch file, opens it, runs the steps through the window's real input path (keys and clicks dispatched to the
window, targets found by name), writes the recording and exits. The runner compares a recording with
`live/<name>.json` step by step and names the first step and key that differ; with no argument it runs every
scenario that has a live recording and prints the score (matched / total).

The whole suite in parallel shards (one Xvfb display each, ~4 minutes for 310 scenarios on a 16-core host):
`tools/ui-parity/shards.sh <noshape binary> <out dir> [shards] [first display]` (qa's daily score).
Run: `tools/ui-parity/run.py --app $CARGO_TARGET_DIR/debug/noshape --display :102 [names…]` (`--all` records every
scenario, `--compare-only` compares recordings already made). Named controls record their bounds through
app-core `ui_script::mark` (`tool:`, `field:`, `feature:`, `part:`, `tab:`, `checkbox:`, `dropdown:`, `list_row:`,
`menu:`, `button:`); geometry targets go through `PartStudioView::ui_target_point`, the state through
`PartStudioView::ui_state`. Under Xvfb without a window manager the runner focuses the window with xdotool (an
inactive window gets no focus events, so fields would not select their text on focus).
`NOSHAPE_UI_SHOTS=<dir>` also saves the screen after each step as `<dir>/NN.png` (ImageMagick's `import`, X11), for
side-by-side looks against live's screenshots.

### Sketch takes without the app (skasm, 12-24)

`tools/ui-parity/play.py <test binary> <out> [-j N] [--graphics] [take ...]` plays sketch takes in test windows
(crates/part-studio-ui `take_player_tests.rs`): live's camera, pointer path and rests, on the replay's clock, and
compares the sketch by run.py's rules. The binary is the one `cargo test -p noshape-part-studio-ui --lib --no-run`
builds; no display and no slot. It stops at the first step it can't play (another dialog, a field, a feature) and says
which. Use it to check a change of the inferences over every sketch take, and to find what differs; a difference is
replayed in the app before it counts.
