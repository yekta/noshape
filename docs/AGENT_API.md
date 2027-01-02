# noshape agent API: CLI and MCP server

Everything a person does in noshape can be done by a script or an AI agent through `noshape` (the app binary) or `noshape-cli` (the same without the GUI), each
is both a command line tool and an MCP (Model Context Protocol) server. Both are generated from one operation
registry (`crates/ops`), and every operation calls the same model code as the app's UI: the same feature
parameters, regeneration, sketch tools and document history. An edit made through the API is one undoable
history entry, described exactly as the UI describes it (`Part Studio 1 :: Insert feature : Extrude 1`).

## Quick start

The app binary is the CLI and the MCP server: `noshape <command>` and `noshape mcp` run without opening a window.
Installing the app puts `noshape` on PATH (macOS: the first-launch prompt or Help › Install command line tool…;
Windows: the installer; Linux: `./install.sh` or the .deb) and connects it to the coding agents found, with the
user's OK (README "Installing"). `noshape-cli` is the same front end without the GUI, for servers (its own download,
`noshape-cli-<version>-<platform>`); to build it: `OCCT_ROOT=/path/to/occt cargo build --release -p noshape-cli`.
Everything below works the same with `noshape-cli` in place of `noshape`.

### Claude Code, Codex, Claude Desktop

```sh
noshape agents connect                         # every agent found: Claude Code, Codex CLI, Claude Desktop
noshape agents status                          # what is installed and connected
```

or by hand (any platform, `noshape` on PATH):

```sh
claude mcp add noshape -- noshape mcp          # --scope user: in every project
codex mcp add noshape -- noshape mcp
```

Without an install (the Windows zip or the Linux tarball unpacked anywhere), the full path:
`claude mcp add noshape -- ~/noshape-<version>-linux-x86_64/noshape mcp`,
`claude mcp add noshape -- C:\noshape-<version>-windows-x86_64\noshape.exe mcp`. On macOS the downloaded app is
ad-hoc signed, not notarized: clear the download flag once with `xattr -dr com.apple.quarantine /Applications/noshape.app`.

In a project's `.mcp.json`, Claude Desktop's `claude_desktop_config.json` or any MCP client's configuration:

```json
{ "mcpServers": { "noshape": { "command": "noshape", "args": ["mcp"] } } }
```

Then ask for a part: *"Use noshape to model a 60 x 40 x 6 mm plate with four Ø5 corner holes in
/tmp/plate.noshape, export STEP and show me an image."* The server sends the agent short instructions on
how to use the tools (`crates/cli/src/mcp_instructions.md`).

The server's tool list is abridged so it fits an agent's context (about 35k characters with the
instructions, instead of 340k): the ~45 common tools (`crates/cli/src/core_tools.rs`) with short descriptions
and their main fields. Nothing is lost: those tools accept every field, `ops_list` lists every tool by
group, `ops_describe` returns any tool's full description, examples and schema, and `ops_call` runs any tool.
`noshape mcp --all-tools` lists every tool in full (for clients that defer tool loading); the CLI's
`--help` is always complete.

### Command line

```sh
noshape document create --path /tmp/plate.noshape
noshape sketch create --doc /tmp/plate.noshape --plane plane:top
noshape sketch draw --doc /tmp/plate.noshape --sketch "Sketch 1" --tool corner_rectangle --points '[[-30,-20],[30,20]]'
noshape sketch get --doc /tmp/plate.noshape --sketch "Sketch 1"          # regions: [{"id": "region:…"}]
noshape feature add --doc /tmp/plate.noshape --type extrude --params '{"entities":["region:…"],"depth":"6 mm"}'
noshape export parts --doc /tmp/plate.noshape --format STEP --file /tmp/plate.step
noshape render image --doc /tmp/plate.noshape --view isometric --file /tmp/plate.png
```

- Every command prints JSON. Failures print `{"error", "message", "param"}` and exit with status 2.
- Field values are JSON when they parse (numbers, arrays, objects, booleans) and strings otherwise;
  `--json '{...}'` passes all arguments at once.
- `noshape call <tool> '<json>'` runs an operation by its MCP tool name.
- `noshape batch file.jsonl` runs `{"tool": ..., "args": {...}}` lines in one session.
- `noshape tools` prints the MCP tool list with schemas; `noshape <group> <verb> --help` documents one.

### Lessons from agent runs

Five tasks driven through the MCP server with only these docs and the replies (a bracket from a text spec,
editing an early dimension, a 3-part assembly with mates, a drawing exported to PDF, a STEP import edited and
re-exported) gave these rules:

- **Get ids in one call.** `query_entities` filters by `surface` / `curve`, `normal` (faces), `direction`
  (edges along it, e.g. `[0,0,1]` for vertical edges), `created_by` and `near`; `at: [[x,y,z], ...]` returns the
  entity at each point, in order (three fillet edges: one call). `assembly_entities` has the same filters in
  assembly coordinates. Parts can be named instead of `body:…` ids (`assembly_insert {"part": "Bracket"}`).
- **Sketching on a face:** its sketch axes follow the face and may be turned (a +Z face can have x = −Y): read
  the `frame` in the `sketch_create` reply, or give `sketch_draw` model points `[x, y, z]`, which are projected
  onto the sketch plane.
- **Feature parameters:** find a type with `feature_types {"search": "move face"}`; `feature_schema` says for
  each conditional parameter whether the dialog shows it with the defaults and which values of which parameter
  show or hide it. Hidden parameters are ignored without an error, so pass the switch too (hole: `endStyleV2`
  `THROUGH` for a through hole) and, when unsure, check `visible` in `feature_get`.
- **Check every edit:** `feature_status` / `regeneration.failed` on feature edits, `failed` on sketch edits
  (a dimension change that breaks a later feature shows there); then compare `query_parts` volume and bounding
  box with a hand estimate and look at `render_image`. Status `Ok` does not mean the geometry is what you meant.
- **Dimensions** to edit later: `sketch_dimension` returns its `dim:…` id; `sketch_get` lists them among the
  `constraints` with their expressions; `sketch_set_dimension` changes one and the model regenerates.
- **Mates:** the first connector's instance moves. An offset runs along the mate's Z axis, which follows the
  first connector (flipped as the dialog does, `flip_primary` in `assembly_list`): check the moved instance's
  `translation` and negate the offset if it went the wrong way. `assembly_interference` lists overlaps.
- **Drawings:** `drawing_get` gives each view's `orientation` (projected views too: `top`, `right`...), bounds
  and drawn edges in sheet millimeters; dimension clicks go on those coordinates. Export PNG to look at the sheet.
- **Custom (FeatureScript) features:** a failing one carries its FeatureScript `notices` (message, stack of
  `line:col` and `module (function)`) and `println` `output` in `feature_add` / `feature_edit` failures,
  `feature_get` and `feature_list`; `featurestudio_monitor` shows a Part Studio's whole Monitor.
- **Undo:** `history_undo` names the edit it undid (`description`). `feature_delete` takes a list `features`.
- Replies give numbers to 12 significant digits (no `3.3000000000000007`, no `-0`).

A second run (the Part Studio workflows end to end: sketch, extrude, fillet, holes, a feature pattern, shell,
edits with undo / redo, a configured part, an assembly with mates) added:

- **Select by query, not by copied ids.** Any selection in `feature_add` / `feature_edit` takes
  `{"query": {query_entities arguments}}`, alone or among ids in a list: the four vertical edges are
  `"entities": {"query": {"kind": "edges", "direction": [0, 0, 1]}}`. A query that finds nothing is an error.
- **Patterns:** give a pattern the features to repeat as its `entities` (`feature:…` ids from `feature_list`):
  that makes it a Feature pattern; faces make it a Face pattern.
- **Configurations:** `query_parts` and `query_mass_properties` take `configuration` by input and option
  names (`{"Size": "Large"}`); no need to activate and switch back.
- **Finding tools:** `ops_list` alone is short (names and groups); `ops_list {"group": "config"}` (or
  "configuration") and `ops_list {"search": "pattern assembly"}` give summaries and examples.
- **Feature schemas** describe the parameters the dialog shows with the defaults; `more_when_shown` names the
  others (`counterbore`: `cBoreDiameterV3`...), `all: true` describes them too.
- **Default tabs follow the window:** tools without `tab` use the tab the window shows when it is of their kind
  (after `tab_activate`; an import keeps the window's tab, as live's: pass its `first` as `tab`), else the first of
  the kind.
- **Imports:** a STEP assembly becomes an Assembly plus a "<name> parts" Part Studio; instances are named
  "<part> <n>", numbered per name. `query_entities` `near` ranks by the distance to the face or edge itself.
- **Unknown tool names** get "did you mean" suggestions from the same group (`variable_edit` -> `variable_set`).
- **Edit replies stay small:** `regeneration.features` lists only the features that need a look (not `Ok`,
  or with a message, notices, under-defined, suppressed); `features_ok` counts the rest; `feature_list` lists all.

## Concepts

- **Documents** are `.noshape` files holding every tab and the whole history. There is no Save: every edit
  is stored at once. Calls name a document with `doc` (a path), or use the current one (last created/opened).
- **Tabs** are named by name or id (`tab`, default: the first Part Studio).
- **Values** are expressions with units: `"25 mm"`, `"1 in"`, `"30 deg"`, `"#width / 2"`, `"2 * #t + 1 mm"`.
  A bare number takes the workspace unit (mm by default), as typing it into a dialog does. Reply lengths are
  in workspace units too (`units` in replies says which).
- **Selections are reference ids**, returned by the query and sketch tools, valid across calls and
  processes for as long as the UI's own selection would stay valid (they are persistent topological names):

  | id | entity |
  |---|---|
  | `origin`, `plane:top`, `plane:front`, `plane:right` | default geometry |
  | `sketch:F…`, `entity:F…:7`, `region:F…:0,14,…` | a sketch, a sketch entity, a sketch region |
  | `face:…`, `edge:…`, `vertex:…` | model topology (from `query_entities`): a short id, 12 hex digits |
  | `body:F….0` | a part (or the part's name, where only one part has it) |
  | `fplane:F…`, `mc:F….0`, `feature:F…` | Plane feature, mate connector, feature |

  An id another call or process handed out resolves against the document as it is now; one no entity has any
  more fails naming the parameter, with the nearest ids. Features and parts may also be named; a name two of them
  share is refused with the matches listed (`type:name` picks a feature by type: `extrude:Pad`).

- **Features** are given by type id and parameters exactly as their dialogs have them: `feature_types`
  lists the types (Extrude, Revolve, Sweep, Loft, Fillet, Chamfer, Hole, Shell, patterns, booleans, sheet
  metal, frames, surfaces, curves, custom FeatureScript features...), `feature_schema` gives a type's
  parameters (JSON schema with defaults, options and units). Parameters a dialog hides for the current
  values are ignored, as in the UI.
- **Regeneration**: every edit regenerates and the reply reports each feature's status. A feature that fails
  is still added (as in Onshape) and shows up in `feature_status` / `regeneration.failed` with the error
  message the feature list shows.
- **Sketches** are drawn with the sketch editor's tools on the clicks you give (`sketch_draw`), so they get
  the same inference snapping and automatic constraints as drawing by hand; constraints and dimensions use
  the constraint and dimension tools (`sketch_constrain`, `sketch_dimension`).

## Short example (MCP tool calls)

```text
document_create   {"path": "/tmp/plate.noshape"}
sketch_create     {"plane": "plane:top"}                                   -> sketch "F3a…"
sketch_draw       {"sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[-25,-15],[25,15]]}
sketch_draw       {"sketch": "Sketch 1", "tool": "circle", "points": [[0,0],[4,0]]}  -> created [{"id": "entity:F3a…:9", "type": "circle"}]
sketch_dimension  {"sketch": "Sketch 1", "kind": "diameter", "entities": ["entity:F3a…:9"], "value": "10 mm"}
sketch_get        {"sketch": "Sketch 1"}                                    -> regions [{"id": "region:…", "holes": 1}, ...]
feature_add       {"type": "extrude", "params": {"entities": ["region:…"], "depth": "10 mm"}}
query_entities    {"kind": "edges", "curve": "line"}                        -> edges with direction, length, ids
feature_add       {"type": "fillet", "params": {"entities": ["edge:…", ...], "radius": "3 mm"}}
query_parts       {}                                                        -> volume, bounding box, faces
export_parts      {"format": "STEP", "file": "/tmp/plate.step"}
render_image      {"view": "isometric", "file": "/tmp/plate.png"}           -> PNG (MCP image content)
```

This sequence is the end-to-end test `crates/ops/tests/e2e.rs`, which also builds a configured block
(`configurations`) and a pin mated into a block (`assembly_with_mates`).

## Operations

Every operation is listed with its fields in the [reference](#reference) at the end of this document, generated
from the registry (`noshape docs`; `noshape tools` gives the same as MCP JSON schemas). The groups:
document, tab, feature, sketch, variable, config, part, assembly, drawing, query, analysis, render, export,
import, history.

## Example session

<!-- EXAMPLE SESSION -->

## Guides

### Sketch edit tools

Each runs the sketch editor's tool on the clicks and values you give, as one "Edit : Sketch N":

```text
sketch_fillet     {"sketch": "Sketch 1", "entities": ["entity:F…:3", "entity:F…:5"], "radius": "4 mm"}   corner points; each gets its own R4
sketch_offset     {"sketch": "Sketch 1", "entities": ["entity:F…:9"], "distance": "2 mm", "toward": [60, 30]}
sketch_trim       {"sketch": "Sketch 1", "points": [[5, 0]]}                       the piece under the click goes
sketch_linear_pattern {"sketch": "Sketch 1", "entities": ["entity:F…:9"], "count": 3, "distance": "10 mm", "angle": "90 deg"}   -> pattern id (edit with `pattern`)
sketch_use        {"sketch": "Sketch 2", "references": ["face:…"]}                  the face's edges, linked to the model
sketch_dimension  {"sketch": "Sketch 3", "kind": "distance", "entities": ["entity:F…:2", "edge:…"], "value": "15 mm"}   model geometry is referenced directly
```

### Drawings

Drawings work in sheet millimeters from the sheet's lower-left corner. `drawing_get` lists each view's model
edges as drawn (lines with end points, circles and arcs with center and radius); clicks on them pick the edge,
clicks on a vertex or circle center pick the point, exactly as with the mouse (the drawing tools are the app's).

```text
drawing_create    {"source": "Part Studio 1", "template": "ISO A3", "suggested_views": true}   -> tab "Part 1 Drawing 1" with suggested views
drawing_get       {"drawing": "Part 1 Drawing 1"}                          -> views [{id, kind, scale, bounds, edges: [...]}]
drawing_dimension {"drawing": "Part 1 Drawing 1", "kind": "diameter", "picks": [[205.5, 160.0]], "place": [220, 175]}   -> text "Ø10"
drawing_dimension {"drawing": "Part 1 Drawing 1", "picks": [[180.0, 180.0]], "place": [180, 200]}                         -> text "80"
drawing_insert_view    {"drawing": "…", "source": "Part Studio 1", "orientation": "isometric", "position": [330, 230]}
drawing_projected_view {"drawing": "…", "parent": 3, "position": [330, 120]}
drawing_section_view   {"drawing": "…", "parent": 3, "point": [205.5, 160], "position": [300, 160]}           -> Section A-A (vertical line, the dialog's default)
drawing_detail_view    {"drawing": "…", "parent": 3, "center": [205.5, 160], "radius": 12, "position": [380, 60]}
drawing_centerline     {"drawing": "…", "kind": "edge_to_edge", "picks": [[190, 150], [190, 170]]}
drawing_view_table     {"drawing": "…", "kind": "bom", "view": 3, "position": [20, 280]}
```

### Analysis

`analysis_curvature` (minimum radius, inflections), `analysis_deviation` (between curve chains or surfaces),
`analysis_connection` (G0–G3 continuity at joints and shared edges), `analysis_dihedral` (angle along edges) and
`analysis_interference` (overlapping parts, with the volume) run the Analysis tools menu's computations.

### Workspace protection

`document_protect` turns on Onshape's workspace protection for a branch: edits to the model, tabs, settings,
undo/redo and restore fail with error code `protected`; versions, branches and merges still work.
`document_info` reports `protected`.

### Configurations

```text
config_add_input  {"kind": "list", "name": "Size"}                         -> input id
config_add_option {"input": "Size", "name": "Large"}
config_configure  {"feature": "Extrude 1", "param": "depth", "input": "Size"}
config_set_value  {"feature": "Extrude 1", "param": "depth", "configuration": "Large", "value": "30 mm"}
config_activate   {"values": {"Size": "Large"}}                            -> later queries, renders, exports use Large
```

The active configuration is view state, as in the app's Configurations box: it lasts for the session (the
MCP server, or one `batch`), and `feature_edit` edits the active configuration's configured values.

### Assemblies

```text
assembly_insert    {"source": "Part Studio 1", "part": "body:F….0"}        -> instance id
assembly_set_state {"instances": ["…"], "fixed": true}
assembly_entities  {"instance": "…", "kind": "faces", "surface": "cylinder"} -> face ids with axis, normal, area
assembly_mate      {"type": "revolute", "a": {"instance": "…", "entity": "face:…"}, "b": {"instance": "…", "entity": "face:…"}}
assembly_list      {}                                                        -> instances, mates, degrees of freedom
```

### Import

`import_files` runs the Import dialog: STEP, IGES, Parasolid, ACIS, JT, Rhino, native SolidWorks / Inventor /
NX / Solid Edge parts (and assembly zips), STL, OBJ, 3MF and glTF. Each file becomes a Part Studio with an Import
feature (`combine` puts them all in one); the files are kept as file tabs in "CAD Imports".

```text
import_files {"files": ["/tmp/bracket.step"]}      -> tabs [{"name": "bracket", "kind": "Part Studio"}, {"name": "bracket.step", "kind": "File"}], parts [...]
query_parts  {"tab": "bracket"}
```

### Variable Studios

The `variable_*` operations work on a Variable Studio when `tab` names one: `variable_create` adds the table's
last row and then types its cells (type, value, description), `variable_set` edits cells, `variable_move` and
`variable_delete` use the row menu. Each cell is one edit, as in the table.

```text
tab_create      {"kind": "variablestudio", "name": "Variables"}
variable_create {"tab": "Variables", "name": "width", "value": "40 mm", "description": "Plate width"}
variable_list   {"tab": "Variables"}      -> rows [{name: "#width", type: "Length", expression: "40 mm", value: "40 mm"}]
```

### Many sketch shapes at once

`sketch_draw` with `shapes` draws a list of shapes in one sketch edit; each shape is drawn exactly as its own
call would be (same inference and constraints), but the sketch is solved, regenerated and reported once:
hundreds of shapes take about as long as one call.

```text
sketch_draw {"sketch": "Sketch 1", "shapes": [{"tool": "circle", "points": [[0, 0], [3, 0]]}, {"tool": "circle", "points": [[10, 0], [13, 0]]}]}
```

## Live mode (the app is open)

When the noshape app has a document open, the CLI and the MCP server send their calls for that document to
the app: edits show in the window at once and land on the window's undo stack (Ctrl+Z undoes them), and
queries see the window's current state. Nothing to configure: open the same `.noshape` path
(`document_open` or `doc`) and the call goes to the app; with the app closed, the same calls edit the file.

The app serves each open document on a localhost TCP port and writes a discovery file
`<temp dir>/noshape-live/<hash>.json` (port, random token, pid); closing the document removes it. Only
`document_create` is refused for a document the app has open; `document_close` just stops sending calls to
the app.

## For developers

- Operations live in `crates/ops/src/ops/<group>.rs`; each is an `Op` (group, verb, summary, description,
  fields with JSON schemas, handler). Add one there and the CLI and MCP pick it up.
- Handlers call shared functions that the UI also calls (`noshape_ops::studio`, `docedit`, `analysis`,
  `export`, `session`, `noshape_scene::sketch_mode`). Never re-implement UI behaviour in an op: move it out of
  `crates/app` into one of these and call it from both.
- `crates/ops/src/coverage.rs` maps every UI command to its op; `crates/ops/tests/coverage.rs` fails when the
  UI gains a command with no entry, and the planned count may only go down.

## Reference

<!-- BEGIN GENERATED REFERENCE (noshape-cli docs) -->

The operations by group. Field types are JSON types; lengths and angles take expressions with units.

- **ops**: [`ops_list`](#ops_list), [`ops_describe`](#ops_describe), [`ops_call`](#ops_call)
- **document**: [`document_create`](#document_create), [`document_update_workspace`](#document_update_workspace), [`document_update_references`](#document_update_references), [`document_open`](#document_open), [`document_info`](#document_info), [`document_close`](#document_close), [`document_protect`](#document_protect), [`document_unprotect`](#document_unprotect), [`document_set_units`](#document_set_units), [`document_check`](#document_check)
- **tab**: [`tab_create`](#tab_create), [`tab_rename`](#tab_rename), [`tab_properties`](#tab_properties), [`tab_duplicate`](#tab_duplicate), [`tab_paste`](#tab_paste), [`tab_show_code`](#tab_show_code), [`tab_delete`](#tab_delete), [`tab_folder_create`](#tab_folder_create), [`tab_move`](#tab_move), [`tab_move_to_document`](#tab_move_to_document), [`tab_folder_unpack`](#tab_folder_unpack), [`tab_activate`](#tab_activate), [`tab_manager`](#tab_manager)
- **documents**: [`documents_list`](#documents_list), [`documents_create_folder`](#documents_create_folder), [`documents_rename`](#documents_rename), [`documents_move`](#documents_move), [`documents_copy`](#documents_copy), [`documents_details`](#documents_details), [`documents_trash`](#documents_trash), [`documents_restore`](#documents_restore), [`documents_delete`](#documents_delete), [`documents_empty_trash`](#documents_empty_trash), [`documents_label`](#documents_label), [`documents_forget_recent`](#documents_forget_recent), [`documents_set_library`](#documents_set_library), [`documents_forms_library`](#documents_forms_library), [`documents_frames_library`](#documents_frames_library), [`documents_images_library`](#documents_images_library), [`documents_import`](#documents_import)
- **feature**: [`feature_frame_profiles`](#feature_frame_profiles), [`feature_types`](#feature_types), [`feature_schema`](#feature_schema), [`feature_add`](#feature_add), [`feature_edit`](#feature_edit), [`feature_get`](#feature_get), [`feature_list`](#feature_list), [`feature_delete`](#feature_delete), [`feature_suppress`](#feature_suppress), [`feature_dynamic_suppression`](#feature_dynamic_suppression), [`feature_clear_missing`](#feature_clear_missing), [`feature_dependencies`](#feature_dependencies), [`feature_add_folder`](#feature_add_folder), [`feature_rename_folder`](#feature_rename_folder), [`feature_unpack_folder`](#feature_unpack_folder), [`feature_rollback`](#feature_rollback), [`feature_rename`](#feature_rename), [`feature_reorder`](#feature_reorder), [`feature_set_visibility`](#feature_set_visibility), [`feature_size_plane`](#feature_size_plane), [`feature_show_all`](#feature_show_all)
- **sketch**: [`sketch_create`](#sketch_create), [`sketch_draw`](#sketch_draw), [`sketch_constrain`](#sketch_constrain), [`sketch_dimension`](#sketch_dimension), [`sketch_set_dimension`](#sketch_set_dimension), [`sketch_dimension_options`](#sketch_dimension_options), [`sketch_delete`](#sketch_delete), [`sketch_set_construction`](#sketch_set_construction), [`sketch_get`](#sketch_get), [`sketch_paste`](#sketch_paste), [`sketch_export`](#sketch_export), [`sketch_copy_entities`](#sketch_copy_entities), [`sketch_trim`](#sketch_trim), [`sketch_extend`](#sketch_extend), [`sketch_split`](#sketch_split), [`sketch_spline_point`](#sketch_spline_point), [`sketch_fillet`](#sketch_fillet), [`sketch_chamfer`](#sketch_chamfer), [`sketch_offset`](#sketch_offset), [`sketch_mirror`](#sketch_mirror), [`sketch_linear_pattern`](#sketch_linear_pattern), [`sketch_circular_pattern`](#sketch_circular_pattern), [`sketch_transform`](#sketch_transform), [`sketch_use`](#sketch_use), [`sketch_intersection`](#sketch_intersection), [`sketch_text`](#sketch_text), [`sketch_insert_dxf`](#sketch_insert_dxf), [`sketch_insert_image`](#sketch_insert_image), [`sketch_edit_image`](#sketch_edit_image)
- **variable**: [`variable_list`](#variable_list), [`variable_create`](#variable_create), [`variable_set`](#variable_set), [`variable_delete`](#variable_delete), [`variable_move`](#variable_move), [`variable_insert_studio`](#variable_insert_studio), [`variable_remove_studio`](#variable_remove_studio), [`variable_move_studio`](#variable_move_studio), [`variable_create_studio`](#variable_create_studio), [`variable_studio_settings`](#variable_studio_settings), [`variable_tolerances`](#variable_tolerances)
- **config**: [`config_list`](#config_list), [`config_add_input`](#config_add_input), [`config_edit_input`](#config_edit_input), [`config_delete_input`](#config_delete_input), [`config_add_option`](#config_add_option), [`config_edit_option`](#config_edit_option), [`config_configure`](#config_configure), [`config_set_value`](#config_set_value), [`config_activate`](#config_activate), [`config_copy_inputs`](#config_copy_inputs), [`config_duplicate_input`](#config_duplicate_input), [`config_propagate`](#config_propagate), [`config_edit_ids`](#config_edit_ids), [`config_visibility`](#config_visibility), [`config_reorder_inputs`](#config_reorder_inputs)
- **assembly**: [`assembly_insert`](#assembly_insert), [`assembly_list`](#assembly_list), [`assembly_entities`](#assembly_entities), [`assembly_connectors`](#assembly_connectors), [`assembly_mate`](#assembly_mate), [`assembly_snap`](#assembly_snap), [`assembly_transform`](#assembly_transform), [`assembly_set_state`](#assembly_set_state), [`assembly_delete`](#assembly_delete), [`assembly_measure`](#assembly_measure), [`assembly_mass_properties`](#assembly_mass_properties), [`assembly_update_references`](#assembly_update_references), [`assembly_properties`](#assembly_properties), [`assembly_linked_part_properties`](#assembly_linked_part_properties), [`assembly_linked_assembly_properties`](#assembly_linked_assembly_properties), [`assembly_pin_reference`](#assembly_pin_reference), [`assembly_derived_mirror`](#assembly_derived_mirror), [`assembly_pattern`](#assembly_pattern), [`assembly_dissolve_pattern`](#assembly_dissolve_pattern), [`assembly_bom`](#assembly_bom), [`assembly_bom_settings`](#assembly_bom_settings), [`assembly_interference`](#assembly_interference), [`assembly_change_to_version`](#assembly_change_to_version), [`assembly_group`](#assembly_group), [`assembly_relation`](#assembly_relation), [`assembly_mate_connector`](#assembly_mate_connector), [`assembly_replace`](#assembly_replace), [`assembly_reorder`](#assembly_reorder), [`assembly_mate_value`](#assembly_mate_value), [`assembly_rename`](#assembly_rename), [`assembly_set_feature_state`](#assembly_set_feature_state), [`assembly_named_position`](#assembly_named_position), [`assembly_add_to_named_positions`](#assembly_add_to_named_positions), [`assembly_named_position_drivers`](#assembly_named_position_drivers), [`assembly_exploded_view`](#assembly_exploded_view), [`assembly_explode_step`](#assembly_explode_step), [`assembly_animate`](#assembly_animate), [`assembly_display_state`](#assembly_display_state), [`assembly_move_to_subassembly`](#assembly_move_to_subassembly), [`assembly_create_subassembly`](#assembly_create_subassembly), [`assembly_dissolve_subassembly`](#assembly_dissolve_subassembly), [`assembly_move_instance`](#assembly_move_instance), [`assembly_add_folder`](#assembly_add_folder), [`assembly_unpack_folder`](#assembly_unpack_folder), [`assembly_copy`](#assembly_copy), [`assembly_set_configuration`](#assembly_set_configuration), [`assembly_edit_part_studio`](#assembly_edit_part_studio), [`assembly_lock`](#assembly_lock), [`assembly_instance_properties`](#assembly_instance_properties), [`assembly_dynamic_suppression`](#assembly_dynamic_suppression), [`assembly_standard_content`](#assembly_standard_content), [`assembly_insert_standard`](#assembly_insert_standard), [`assembly_standard_properties`](#assembly_standard_properties), [`assembly_edit_standard`](#assembly_edit_standard), [`assembly_edit_in_context`](#assembly_edit_in_context), [`assembly_version_and_update`](#assembly_version_and_update), [`assembly_where_used`](#assembly_where_used), [`assembly_create_part_studio_in_context`](#assembly_create_part_studio_in_context), [`assembly_update_context`](#assembly_update_context), [`assembly_set_primary_instance`](#assembly_set_primary_instance), [`assembly_switch_to_tab`](#assembly_switch_to_tab), [`assembly_open_linked_document`](#assembly_open_linked_document)
- **context**: [`context_list`](#context_list), [`context_show`](#context_show), [`context_update`](#context_update), [`context_rename`](#context_rename), [`context_delete`](#context_delete), [`context_exit`](#context_exit), [`context_insert_in_assembly`](#context_insert_in_assembly), [`context_go_to_assembly`](#context_go_to_assembly)
- **drawing**: [`drawing_templates`](#drawing_templates), [`drawing_create`](#drawing_create), [`drawing_get`](#drawing_get), [`drawing_insert_view`](#drawing_insert_view), [`drawing_projected_view`](#drawing_projected_view), [`drawing_dimension`](#drawing_dimension), [`drawing_update`](#drawing_update), [`drawing_export`](#drawing_export), [`drawing_section_view`](#drawing_section_view), [`drawing_edit_section`](#drawing_edit_section), [`drawing_jogged_section_view`](#drawing_jogged_section_view), [`drawing_aligned_section_view`](#drawing_aligned_section_view), [`drawing_detail_view`](#drawing_detail_view), [`drawing_edit_detail`](#drawing_edit_detail), [`drawing_auxiliary_view`](#drawing_auxiliary_view), [`drawing_break_view`](#drawing_break_view), [`drawing_crop_view`](#drawing_crop_view), [`drawing_broken_out_section`](#drawing_broken_out_section), [`drawing_edit_hatch`](#drawing_edit_hatch), [`drawing_element_properties`](#drawing_element_properties), [`drawing_format_line`](#drawing_format_line), [`drawing_title_field`](#drawing_title_field), [`drawing_hatch_region`](#drawing_hatch_region), [`drawing_image`](#drawing_image), [`drawing_custom_table`](#drawing_custom_table), [`drawing_insert_image`](#drawing_insert_image), [`drawing_insert_cad`](#drawing_insert_cad), [`drawing_sketch`](#drawing_sketch), [`drawing_delete`](#drawing_delete), [`drawing_edit_dimension`](#drawing_edit_dimension), [`drawing_format_painter`](#drawing_format_painter), [`drawing_inspection`](#drawing_inspection), [`drawing_properties`](#drawing_properties), [`drawing_centerline`](#drawing_centerline), [`drawing_virtual_sharp`](#drawing_virtual_sharp), [`drawing_hole_callout`](#drawing_hole_callout), [`drawing_callout`](#drawing_callout), [`drawing_ordinate`](#drawing_ordinate), [`drawing_datum`](#drawing_datum), [`drawing_datum_target`](#drawing_datum_target), [`drawing_centermark`](#drawing_centermark), [`drawing_centermark_resize`](#drawing_centermark_resize), [`drawing_note`](#drawing_note), [`drawing_gdt`](#drawing_gdt), [`drawing_surface_finish`](#drawing_surface_finish), [`drawing_weld`](#drawing_weld), [`drawing_edge_condition`](#drawing_edge_condition), [`drawing_revision_table`](#drawing_revision_table), [`drawing_revision_callout`](#drawing_revision_callout), [`drawing_table`](#drawing_table), [`drawing_table_cell`](#drawing_table_cell), [`drawing_view_table`](#drawing_view_table), [`drawing_view_display`](#drawing_view_display), [`drawing_view_edit`](#drawing_view_edit), [`drawing_view_properties`](#drawing_view_properties), [`drawing_view_show_hide`](#drawing_view_show_hide), [`drawing_view_move`](#drawing_view_move), [`drawing_view_linestyle`](#drawing_view_linestyle), [`drawing_sheet`](#drawing_sheet), [`drawing_table_edit`](#drawing_table_edit), [`drawing_annotation_edit`](#drawing_annotation_edit), [`drawing_mbd`](#drawing_mbd), [`drawing_table_properties`](#drawing_table_properties), [`drawing_copy`](#drawing_copy), [`drawing_paste`](#drawing_paste), [`drawing_change_configuration`](#drawing_change_configuration), [`drawing_paste_table`](#drawing_paste_table), [`drawing_replace`](#drawing_replace), [`drawing_replicate`](#drawing_replicate), [`drawing_switch_to_reference`](#drawing_switch_to_reference), [`drawing_pin_reference`](#drawing_pin_reference), [`drawing_update_references`](#drawing_update_references), [`drawing_open_feature_studio`](#drawing_open_feature_studio), [`drawing_constrain`](#drawing_constrain), [`drawing_measure`](#drawing_measure), [`drawing_arrange`](#drawing_arrange), [`drawing_move`](#drawing_move), [`drawing_styles`](#drawing_styles), [`drawing_sketch_styles`](#drawing_sketch_styles), [`drawing_hatch_styles`](#drawing_hatch_styles), [`drawing_switch_sheet`](#drawing_switch_sheet), [`drawing_sheets_panel`](#drawing_sheets_panel)
- **ui**: [`ui_state`](#ui_state), [`ui_preferences`](#ui_preferences), [`ui_toolbar`](#ui_toolbar), [`ui_custom_colors`](#ui_custom_colors), [`ui_search_tools`](#ui_search_tools), [`ui_shortcuts`](#ui_shortcuts), [`ui_notifications`](#ui_notifications), [`ui_select`](#ui_select), [`ui_list`](#ui_list)
- **history**: [`history_view`](#history_view), [`history_compare`](#history_compare), [`history_repair_view`](#history_repair_view), [`history_undo`](#history_undo), [`history_redo`](#history_redo), [`history_list`](#history_list), [`history_create_version`](#history_create_version), [`history_version_properties`](#history_version_properties), [`history_publish`](#history_publish), [`history_create_branch`](#history_create_branch), [`history_switch_branch`](#history_switch_branch), [`history_delete_branch`](#history_delete_branch), [`history_restore_branch`](#history_restore_branch), [`history_merge`](#history_merge), [`history_restore`](#history_restore)
- **part**: [`part_where_used`](#part_where_used), [`part_rename`](#part_rename), [`part_set_properties`](#part_set_properties), [`part_configured_properties`](#part_configured_properties), [`part_annotation`](#part_annotation), [`part_default_tolerances`](#part_default_tolerances), [`part_set_material`](#part_set_material), [`part_set_appearance`](#part_set_appearance), [`part_remove_appearance`](#part_remove_appearance), [`part_appearance_row`](#part_appearance_row), [`part_appearances`](#part_appearances)
- **company**: [`company_custom_properties`](#company_custom_properties), [`company_release_settings`](#company_release_settings), [`company_numbering_schemes`](#company_numbering_schemes), [`company_revisions`](#company_revisions), [`company_reset_part_number_type`](#company_reset_part_number_type)
- **material**: [`material_list`](#material_list), [`material_library_update`](#material_library_update), [`material_library_export`](#material_library_export)
- **query**: [`query_parts`](#query_parts), [`query_entities`](#query_entities), [`query_datums`](#query_datums), [`query_measure`](#query_measure), [`query_mass_properties`](#query_mass_properties)
- **analysis**: [`analysis_curvature_map`](#analysis_curvature_map), [`analysis_thickness`](#analysis_thickness), [`analysis_curvature`](#analysis_curvature), [`analysis_deviation`](#analysis_deviation), [`analysis_connection`](#analysis_connection), [`analysis_dihedral`](#analysis_dihedral), [`analysis_interference`](#analysis_interference), [`analysis_draft`](#analysis_draft), [`analysis_flatten`](#analysis_flatten)
- **sheetmetal**: [`sheetmetal_table`](#sheetmetal_table), [`sheetmetal_edit_bend`](#sheetmetal_edit_bend), [`sheetmetal_move_bend`](#sheetmetal_move_bend), [`sheetmetal_convert_to_rip`](#sheetmetal_convert_to_rip), [`sheetmetal_edit_joint`](#sheetmetal_edit_joint), [`sheetmetal_export_flat`](#sheetmetal_export_flat)
- **release**: [`release_create`](#release_create), [`release_approve`](#release_approve), [`release_reject`](#release_reject), [`release_discard`](#release_discard), [`release_comment`](#release_comment), [`release_drafts`](#release_drafts), [`release_draft_delete`](#release_draft_delete), [`release_obsolete`](#release_obsolete), [`release_re_releasable`](#release_re_releasable), [`release_revision_history`](#release_revision_history)
- **render**: [`render_named_view`](#render_named_view), [`render_image`](#render_image), [`render_print`](#render_print), [`render_file_page`](#render_file_page)
- **view**: [`view_camera`](#view_camera), [`view_display`](#view_display)
- **export**: [`export_parts`](#export_parts)
- **import**: [`import_files`](#import_files), [`import_update`](#import_update)
- **featurestudio**: [`featurestudio_std`](#featurestudio_std), [`featurestudio_get`](#featurestudio_get), [`featurestudio_edit`](#featurestudio_edit), [`featurestudio_commit`](#featurestudio_commit), [`featurestudio_monitor`](#featurestudio_monitor), [`featurestudio_format`](#featurestudio_format), [`featurestudio_import`](#featurestudio_import), [`featurestudio_profile`](#featurestudio_profile)
- **agents**: [`agents_status`](#agents_status), [`agents_connect`](#agents_connect), [`agents_disconnect`](#agents_disconnect)
- **cli**: [`cli_status`](#cli_status), [`cli_install`](#cli_install)
- **app**: [`app_user_guide`](#app_user_guide), [`app_system_check`](#app_system_check), [`app_about`](#app_about)

### ops

#### ops_list

List every operation (tool) of the Noshape API.

Without filters: every tool's name and the groups with their sizes (short). With `group` (a group's name, its start or a word in it: "configuration" finds config) or `search` (words all found in a tool's name or summary): each tool's name, CLI command, summary and examples. Use `feature_types` and `feature_schema` for the Part Studio features and their parameters, ops_describe for a tool's full documentation.

Examples:

```json
{}
{"group": "sketch"}
```

| field | type | | description |
|---|---|---|---|
| `group` | string |  | Only this group (document, tab, feature, sketch, variable, config, part, material, query, analysis, render, export, import, featurestudio, history, assembly, context, drawing, view, ui...). |
| `search` | string |  | Only tools whose name or summary holds all these words ("pattern assembly"). |

#### ops_describe

Full documentation of tools: description, examples and input schema.

Everything the CLI's --help says about each tool: its whole description with examples, and its JSON input schema with every field. The MCP server's tool list carries only short descriptions and the main fields; this gives the rest (any tool, listed or not; run unlisted ones with ops_call).

Examples:

```json
{"tools": ["drawing_section_view"]}
```

| field | type | | description |
|---|---|---|---|
| `tools` | array of string | required | Tool names, e.g. ["drawing_section_view", "config_add_input"]. |

#### ops_call

Run any tool by name with its arguments (edits the document (one undoable history entry); deletes or overwrites).

For tools the MCP tool list doesn't show (see ops_list): runs `tool` with `args` exactly as calling it directly would, and returns its reply.

Examples:

```json
{"tool": "drawing_section_view", "args": {"drawing": "Part 1 Drawing 1", "parent": 1, "point": [205.5, 160], "position": [300, 160]}}
```

| field | type | | description |
|---|---|---|---|
| `tool` | string | required | Tool name, e.g. "drawing_section_view". |
| `args` | object |  | Its arguments (see ops_describe). |

### document

#### document_create

Create a new document file (edits the document (one undoable history entry)).

Creates a .noshape document (one SQLite file holding every tab and the whole edit history). Like a new Onshape document it has "Part Studio 1" and "Assembly 1". Becomes the current document. Every later edit is saved immediately as a microversion (there is no Save).

Examples:

```json
{"path": "/tmp/bracket.noshape", "length_unit": "mm"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string |  | Where to create it: a full path ("/home/ann/parts/bracket.noshape"), or a file name ("bracket", "bracket.noshape") for the documents folder the app lists (noshape's documents folder in the user's Documents). Default: a new "Untitled <n>.noshape" there. Must not exist. The reply's `path` is where it is. |
| `length_unit` | one of `mm`, `cm`, `m`, `in`, `ft`, `yd`, `um` |  | Workspace length unit (default mm): bare numbers in length fields use it. |
| `angle_unit` | one of `deg`, `rad` |  | Workspace angle unit (default deg). |
| `if_exists` | one of `error`, `open` |  | A file already at `path`: "error" (default) or "open" (opens it, the reply says `existed`). A document this session made and hasn't edited yet opens either way. |

#### document_update_workspace

Move the workspace to the latest feature library (FeatureScript standard library) version (☰ › Update workspace…).

Noshape ships one standard library, so a workspace is always at the latest: the reply says so in Onshape's words (`message`) with the version (`std_version`). References to other documents' versions are updated with document_update_references.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |

#### document_update_references

References to other documents' versions with a newer version (the Reference manager's Update to latest), and updating them (edits the document (one undoable history entry)).

Lists the Derived features and inserted Variable Studios that use an older version of another document than its newest one (`outdated`: what, its version, the newest). With `apply`, points them all at their newest version in one edit, as the Reference manager's Update all. `linked` lists every document referred to with its version and the ones it offers (Selective update); `documents` moves only those, each to its `version` or the newest.

Examples:

```json
{}
{"apply": true}
{"documents": [{"document": "Library", "version": "V1"}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `apply` | boolean |  | Update them all. |
| `documents` | array of object |  | Selective update: only these documents (by name), each to a version of its Version graph (default: the newest). |

#### document_open

Open a document file and make it current.

Opens an existing .noshape file. Later calls without `doc` use it. A feature whose regeneration stopped the last process that evaluated it (a kernel crash) is rolled back on open (the rollback bar above it, one history entry) and named in `recovered`, so the document opens; edit or delete it, then move the rollback bar back. Tabs that an older version moved here together, and that lost each other on the way, are linked again when the document they came from is in the same folder or in the library (one history entry, named in `recovered` too).

Examples:

```json
{"path": "/tmp/bracket.noshape"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | Path of the .noshape file. |

#### document_info

Describe a document: tabs, units, history state.

Lists the tabs in tab-bar order (id, name, kind), the workspace units, the branch, whether it is protected (workspace protection) or read-only, and whether undo/redo are available.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |

#### document_close

Close an open document.

Forgets the document in this session (its file stays). Edits are already saved.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |

#### document_protect

Turn on workspace protection for a branch (edits the document (one undoable history entry)).

Versions and history › workspace row › Workspace protection… › Enable workspace protection. A protected workspace takes no direct model edits (geometry, drawings, tabs, settings, undo/redo, restore): those fail with error `protected`. Make changes on another branch and merge them in; versions, branches and merges stay allowed.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `branch` | string |  | Branch name or id (default: the current one). |

#### document_unprotect

Turn off workspace protection for a branch (edits the document (one undoable history entry)).

Clears Enable workspace protection: the workspace takes edits again.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `branch` | string |  | Branch name or id (default: the current one). |

#### document_set_units

Change the workspace units (edits the document (one undoable history entry)).

Document › Workspace units: the units bare numbers take and values are shown in.

Examples:

```json
{"length_unit": "in", "length_precision": 3}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `length_unit` | one of `mm`, `cm`, `m`, `in`, `ft`, `yd`, `um` |  | Length unit. |
| `angle_unit` | one of `deg`, `rad` |  | Angle unit. |
| `length_precision` | integer |  | Decimals shown for lengths. |
| `angle_precision` | integer |  | Decimals shown for angles. |
| `other_units` | object |  | The dialog's other rows by name and unit: {"Pressure": "Pascal", "Density": "Kilogram per cubic meter"}. |

#### document_check

Check a whole document: every failed feature, mate and instance, and every feature with a missing selection.

Regenerates every Part Studio and solves every Assembly (drawings aren't checked). `ok` is true when nothing failed and no selection is missing. `tabs` lists the others, each with `failed` (feature or mate, name, message) and `warnings`: the features with the ⚠ of the app's feature list. A feature that lost one of several selections does its work on the rest, as in Onshape: its status is Warning, its message "1 missing selection", and `missing_ids` names the lost ids by parameter.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |

### tab

#### tab_create

Insert a new tab (Part Studio, Assembly, Drawing, Variable Studio, Feature Studio, Material Library) (edits the document (one undoable history entry)).

The tab bar's "+" menu. Gets the next default name ("Part Studio 2") unless `name` is given, and goes after `after` (default: the end).

Examples:

```json
{"kind": "partstudio", "name": "Housing"}
{"kind": "assembly"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `kind` | one of `partstudio`, `assembly`, `drawing`, `featurestudio`, `materiallibrary`, `variablestudio` | required | Tab kind. |
| `name` | string |  | Name (default: next default name). |
| `after` | string |  | Tab (name or id) to place the new tab after. |

#### tab_rename

Rename a tab (edits the document (one undoable history entry)).

Examples:

```json
{"tab": "Part Studio 1", "name": "Housing"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Tab name or id. |
| `name` | string | required | New name. |

#### tab_properties

A Part Studio's, Variable Studio's, Feature Studio's or file's Properties… (tab menu) (edits the document (one undoable history entry)).

Without fields, replies with the tab's properties. Name (the tab's: an undoable rename), description, part number, revision, vendor, project, product line, titles, Not revision managed, Exclude from all BOMs, Unit of measure and custom properties, kept with the document as release management reads them. Fields not given keep their value; an empty text clears it. Assemblies: assembly_properties; drawings: drawing_properties.

Examples:

```json
{"tab": "Sizes"}
{"tab": "Sizes", "description": "Shared sizes", "part_number": "VS-100", "revision": "A", "not_revision_managed": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Tab name or id. |
| `name` | string |  | Name. |
| `description` | string |  | Description. |
| `part_number` | string |  | Part number. |
| `revision` | string |  | Revision. |
| `vendor` | string |  | Vendor. |
| `project` | string |  | Project. |
| `product_line` | string |  | Product line. |
| `title1` | string |  | Title 1. |
| `title2` | string |  | Title 2. |
| `title3` | string |  | Title 3. |
| `not_revision_managed` | boolean |  | Not revision managed. |
| `exclude_from_bom` | boolean |  | Exclude from all BOMs. |
| `unit_of_measure` | one of `No value`, `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard`, `Gram`, `Kilogram`, `Ounce`, `Pound`, `Liter`, `Gallon`, `Each`, `Fluid ounce`, `Milliliter`, `Centiliter`, `Package` |  | Unit of measure. |
| `custom` | object |  | Custom properties: name → value ("" or null clears); company_custom_properties defines them. |

#### tab_duplicate

Duplicate a tab (edits the document (one undoable history entry)).

Tab › Duplicate: "<name> Copy 1" right after it.

Examples:

```json
{"tab": "Housing"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Tab name or id. |

#### tab_paste

Copy a tab into a document (Tab › Copy to clipboard, then + › Paste tab) (edits the document (one undoable history entry)).

In its own document: a copy that uses the same tabs ("Part Studio 1 Copy 1"). From another document (`from`): the tabs it uses come along; a name already taken gets " (1)".

Examples:

```json
{"tab": "Housing", "from": "/home/ann/noshape/Gearbox.noshape"}
{"tab": "Housing", "after": "Assembly 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Name or id of the tab to copy. |
| `from` | string |  | The document the tab is in (as `doc`; default: the one it is pasted into). |
| `after` | string |  | Tab to put it behind (name or id; default: at the end, in its own document behind the copied tab). |

#### tab_show_code

A Part Studio's FeatureScript representation (Tab › Show code).

The view-only code the Part Studio tab's Show code panel shows: the FeatureScript version and geometry.fs import, the "Default Units" annotation, main / build / buildPrivate = definePartStudio(…), and one `features.<id> = function(id) { … }` block per feature in list order: every parameter of std's precondition (enums as `Type.VALUE`, quantities as `{ 'value' : try(…), 'expression' : "…" }.value`), selections as packed persistent queries (`qCompressed`) in Onshape's form with our feature and sketch entity ids, a sketch's entities, constraints and initial guess.

Examples:

```json
{"tab": "Housing"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Part Studio tab name or id. |

#### tab_delete

Delete a tab (edits the document (one undoable history entry); deletes or overwrites).

As in Onshape, undo does not bring it back (history restore does). Fails if it is the last tab. Other tabs that use it (assembly instances, drawings, derived parts) are listed in the reply; they will show errors.

Examples:

```json
{"tab": "Part Studio 2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Tab name or id. |

#### tab_folder_create

Create a tab folder (edits the document (one undoable history entry)).

The tab bar's "+" › Create folder: "Folder 1" (next free number) unless `name` is given, inside `folder` (default: the root). Folders nest up to Onshape's depth limit.

Examples:

```json
{}
{"name": "Fixtures", "folder": "Folder 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string |  | Folder name (default: the next "Folder N"). |
| `folder` | string |  | Folder (name or id) to create it in (default: the root). |

#### tab_move

Move a tab or tab folder into a folder, out to its parent, or before another tab (edits the document (one undoable history entry)).

Dragging a tab onto a folder tab (or onto 🏠: the root), Tab › Move to parent folder (`to_parent`), or dragging it along the bar (`before`: it goes in front of that tab, in that tab's folder). Like Onshape, the tab order isn't undoable; moving between folders is. Refused for a folder into itself or past the depth limit.

Examples:

```json
{"tab": "Part Studio 1", "folder": "Folder 1"}
{"tab": "Part Studio 1", "to_parent": true}
{"tab": "Assembly 1", "before": "Part Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Tab or folder (name or id) to move. |
| `folder` | string |  | Target folder (name or id); omit (without `to_parent` / `before`) for the root. |
| `to_parent` | boolean |  | Move to parent folder: out of its folder into the one around it. |
| `before` | string |  | Tab or folder (name or id) to put it in front of. |

#### tab_move_to_document

Move tabs to a new or another document (Tab › Move to document…) (edits the document (one undoable history entry); deletes or overwrites).

The tabs (or tab folders, with what they hold), and the tabs they use unless `referenced` is false, go to a new document named `name` ("Untitled document" by default, its file next to this document's) or, with `document`, into that existing document, which gets a version named `version` with them; they are deleted here. What is left behind refers to them there; tabs moved without those they use refer back to this document, which gets a version for it. Not undoable, as Onshape's. The other document must not be open in another window. A document keeps at least one tab.

Examples:

```json
{"tabs": ["Variable Studio 1"], "name": "Shared variables"}
{"tabs": ["Part Studio 2"], "document": "/home/ann/noshape/bracket.noshape", "version": "With the lid"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tabs` | array of string | required | Tabs or folders (names or ids) to move. |
| `name` | string |  | The new document's name (default "Untitled document"). |
| `document` | string |  | An existing document's path to move them into instead (Other documents). |
| `version` | string |  | With `document`: the Target version name (default the next one, "V2"). |
| `referenced` | boolean |  | Move all referenced tabs: the tabs the moved ones use (a Part Studio's Variable Studio) go too. |

#### tab_folder_unpack

Unpack a tab folder (edits the document (one undoable history entry)).

Folder › Unpack: the folder goes; its tabs and folders move to its parent, at the end of the tab list (as Onshape).

Examples:

```json
{"folder": "Folder 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `folder` | string | required | Folder name or id. |

#### tab_activate

Show a tab (click it in the tab bar).

The tab the window shows (`ui_state` › active_tab); with the app open (live mode) its window switches to it.

Examples:

```json
{"tab": "Assembly 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Tab name or id. |

#### tab_manager

The Tab manager: the tabs matching a search and type filters, sorted.

The Tab manager (Alt+T) as it lists the tabs: `search` (in the names, case-insensitive), `kinds` (type filters: partstudio, assembly, drawing, variables, featurestudio, materiallibrary, file), `sort` (tab_order with folders, name_asc, name_desc, type). `open` (default true) opens it in the window (live mode) with that search; false closes it. `activate` shows one of the rows (Enter on it).

Examples:

```json
{"search": "bracket"}
{"kinds": ["drawing"], "sort": "name_asc"}
{"open": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `search` | string |  | Search text. |
| `kinds` | array of string |  | Type filters. |
| `sort` | one of `tab_order`, `name_asc`, `name_desc`, `type` |  | Sort order (default tab_order). |
| `open` | boolean |  | Open (true) or close the panel. |
| `activate` | string |  | Show this tab (name or id). |

### documents

#### documents_list

The documents page's list: a folder's documents and folders, Recently opened, a label's, or the Trash.

Without arguments the documents folder (Owned by me): its folders and documents (name, path, modified, modified_by, owner, labels). `folder` lists another folder; `place` "recent" the Recently opened list, "created" every document you created (Created by me), "trash" the Trash (its items' `id`s for documents_restore / documents_delete); `label` the documents with that label. `search` keeps the documents whose name holds the text, as the page's search box does in the place shown; `documents_sort` orders them as a click on the list's column header. `labels` lists every label.

Examples:

```json
{}
{"place": "trash"}
{"label": "Brackets"}
```

| field | type | | description |
|---|---|---|---|
| `folder` | string |  | A folder to list (a path; a bare name is in the documents folder). |
| `place` | one of `owned`, `recent`, `created`, `trash` |  | Owned by me (default), Recently opened, Created by me or the Trash. |
| `search` | string |  | The search box: only the documents whose name holds this text (any case). Without documents_sort they are listed as the page lists a search: names equal to the text first (the earlier made first), then the others newest first. |
| `documents_sort` | one of `modified`, `name`, `modified_by` |  | The documents' order, as a click on the list's column header: Modified (newest first), Name (A → Z) or Modified by (A → Z); Owned by doesn't sort, nor does any header in Recently opened. Without it Owned by me lists them by name, Recently opened most recent first. |
| `reverse` | boolean |  | The column header's second click: the documents_sort order reversed. |
| `label` | string |  | Only the documents with this label. |
| `sort` | one of `name`, `name_desc`, `modified` |  | The folders' order, as the Folders row's sort menu: Name: A → Z (default), Name: Z → A, Last modified (newest first). |

#### documents_create_folder

Create a folder (Create ▾ › Folder…) (edits the document (one undoable history entry)).

A folder named `name` (default "Untitled folder", then "Untitled folder (1)"…) in `folder` (default the documents folder). Refused when one of that name is there.

Examples:

```json
{"name": "Fixtures"}
```

| field | type | | description |
|---|---|---|---|
| `name` | string |  | Folder name. |
| `folder` | string |  | Where (default the documents folder). |

#### documents_rename

Rename a document or folder (its menu's Rename) (edits the document (one undoable history entry)).

A document: its file and its name (the recent list and its labels follow); a folder: in place. The document must not be open.

Examples:

```json
{"path": "/home/ann/noshape/Bracket.noshape", "name": "Bracket v2"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | The document's (or folder's) path; a bare name is in the documents folder. |
| `name` | string | required | The new name. |

#### documents_move

Move a document or folder into another folder (its menu's Move to…) (edits the document (one undoable history entry)).

Into `to` (a folder; a folder can't go into itself). The document must not be open; its recent entry and labels follow.

Examples:

```json
{"path": "/home/ann/noshape/Bracket.noshape", "to": "/home/ann/noshape/Fixtures"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | The document's (or folder's) path; a bare name is in the documents folder. |
| `to` | string | required | The folder to move it into. |

#### documents_copy

Copy a document's workspace to a new document (the row menu's Copy workspace…) (edits the document (one undoable history entry)).

A new document named `name` (default "<name> - Copy") in `to` (default the same folder) with the workspace's state.

Examples:

```json
{"path": "/home/ann/noshape/Bracket.noshape"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | The document's (or folder's) path; a bare name is in the documents folder. |
| `name` | string |  | The copy's name. |
| `to` | string |  | The folder for the copy. |

#### documents_details

A document's details (the Details panel), and its description (edits the document (one undoable history entry)).

Name, description, owner, created and modified (with by whom), its workspaces and versions, its tabs. `description` sets it.

Examples:

```json
{"path": "Bracket"}
{"path": "Bracket", "description": "Wall bracket, 3 mm steel"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | The document's (or folder's) path; a bare name is in the documents folder. |
| `description` | string |  | A new description. |

#### documents_trash

Send a document or folder to the trash (Send to trash) (edits the document (one undoable history entry); deletes or overwrites).

It goes to the Trash (deleted after 30 days, Onshape's message in `message`) and leaves Recently opened. Restore it with documents_restore. The document must not be open.

Examples:

```json
{"path": "/home/ann/noshape/Old plate.noshape"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | The document's (or folder's) path; a bare name is in the documents folder. |

#### documents_restore

Restore an item of the trash (Trash › Restore) (edits the document (one undoable history entry)).

Back where it was, by its trash `id` or name (documents_list place "trash").

Examples:

```json
{"item": "Old plate"}
```

| field | type | | description |
|---|---|---|---|
| `item` | string | required | The trash item's id or name. |

#### documents_delete

Delete an item of the trash forever (Trash › Delete) (edits the document (one undoable history entry); deletes or overwrites).

By its trash `id` or name; it can't be undone.

Examples:

```json
{"item": "Old plate"}
```

| field | type | | description |
|---|---|---|---|
| `item` | string | required | The trash item's id or name. |

#### documents_empty_trash

Empty the trash (Trash › Empty trash…) (edits the document (one undoable history entry); deletes or overwrites).

Every item of the trash is deleted forever.

Examples:

```json
{}
```

#### documents_label

Create a label, or put a label on a document or take it off (Labels…, Create ▾ › Label…) (edits the document (one undoable history entry)).

`create` makes a label (names are unique, case aside). With `path` the label goes on that document (`on` false takes it off).

Examples:

```json
{"label": "Brackets", "create": true, "path": "Bracket"}
{"label": "Brackets", "path": "Bracket", "on": false}
```

| field | type | | description |
|---|---|---|---|
| `label` | string | required | The label's name. |
| `create` | boolean |  | Create the label first. |
| `path` | string |  | A document to label. |
| `on` | boolean |  | On (default) or off the document. |

#### documents_forget_recent

Remove a document from Recently opened (its menu there) (edits the document (one undoable history entry)).

Only the list entry goes; the document stays.

Examples:

```json
{"path": "/home/ann/noshape/Bracket.noshape"}
```

| field | type | | description |
|---|---|---|---|
| `path` | string | required | The document's (or folder's) path; a bare name is in the documents folder. |

#### documents_set_library

Set a folder as one of your libraries (Documents › a folder's Set library ▸) (edits the document (one undoable history entry)).

The folder becomes the user's library of that kind: My frame profiles library, My sheet metal forms, My default tolerances, My images or My standard content (one folder each; setting another replaces it). `clear` unsets the kind (the set folder's Unset my library). Every library needs a document in the folder or its subfolders ("Folder "…" is empty."); My images a versioned image in each document; My sheet metal forms checks every Part Studio of every document at its latest version (a length configuration variable "thickness", a solid marked positive or negative by a Form Tag): one that fails stops the whole library, with live's "Failed to update the library" problems; My frame profiles library lists every Part Studio, unchecked. `update` builds the set one again from the documents' latest versions (‹Type› library ▸ Update my library); `up_to_date` says nothing changed since ("Your … library is already up to date."). The reply lists every library set (and the forms or frame profiles library built, as documents_forms_library / documents_frames_library list it).

Examples:

```json
{"library": "frame_profiles", "folder": "/home/ann/noshape/Profiles"}
{"library": "sheet_metal_forms", "update": true}
{"library": "images", "clear": true}
```

| field | type | | description |
|---|---|---|---|
| `library` | one of `frame_profiles`, `sheet_metal_forms`, `tolerances`, `images`, `standard_content` | required | Which library (its key; the menu's row also works). |
| `folder` | string |  | The folder's path (required unless `clear` or `update`). |
| `clear` | boolean |  | Unset that library. |
| `update` | boolean |  | Build the set library again from its documents' latest versions. |

#### documents_forms_library

List your sheet metal forms library (the Form's picker › Libraries › ‹you› sheet metal forms).

The forms of the folder set as My sheet metal forms, as it was built (documents_set_library): its name ("‹your name› sheet metal forms"), version, and each document (the folders above it, its version) with its forms. A form's `value` is the Form feature's formPartStudio: that Part Studio at the library's version. `forms_library` is null when none is set.

Examples:

```json
{}
```

#### documents_frames_library

List your frame profiles library (the Frame's Sketch profile › Libraries › ‹you› frame profiles).

The Part Studios of the folder set as My frame profiles library, as it was built (documents_set_library; none is checked: an untagged one is listed too): its name ("‹your name› frame profiles"), version, and each document (the folders above it, its version) with its Part Studios as `forms`. A profile's `value` is the Frame feature's profileSketch: the sketch a Frame Tag names in that Part Studio (else its first sketch), at the library's version. `frames_library` is null when none is set.

Examples:

```json
{}
```

#### documents_images_library

List your images library (a sketch's Insert image › Libraries › ‹you› images).

The images of the folder set as My images (documents_set_library), each document at its latest version: the library's name ("‹your name› images") and its Types, the folder's top-level documents and subfolders by name (a subfolder's images are those of every document under it), each with its images' file names. An image's `value` is that file at its document's version: sketch_insert_image's `image`. `images_library` is null when none is set.

Examples:

```json
{}
```

#### documents_import

Import CAD files as new documents (Create ▾ › Import files…: Import to a single document, Split into multiple documents, Combine to a single Part Studio) (edits the document (one undoable history entry)).

The documents page's Import to Onshape modal. `mode` "single" (default): one document for all the files, named after the first (with its extension), its Part Studios and Assemblies first, the files in "CAD Imports", V1 made at once. "split": each file its own document; a STEP, Parasolid or IGES assembly with subassemblies becomes a folder named after the file holding one document per subassembly (its Assembly, one Part Studio per part, CAD Imports, V1) and the top document named after the file (Assembly 1, its own parts' Part Studios), each assembly using its subassemblies' documents at their V1; a STEP of loose parts becomes one document there, its Assembly named after the file placing each part (an IGES file's top Assembly is named after the file too). "per_part": as split, every part and assembly its own document. `combine` is Combine to a single Part Studio. The reply lists the documents made (`open`: the one the page opens) and the files that failed, with why.

Examples:

```json
{"files": ["/path/to/gearbox.step"]}
{"files": ["/path/to/gearbox.step"], "mode": "split"}
{"files": ["/path/to/a.step", "/path/to/b.x_t"], "mode": "split", "folder": "Imports"}
```

| field | type | | description |
|---|---|---|---|
| `files` | array of string | required | Paths of the CAD files. |
| `folder` | string |  | Where (default the documents folder). |
| `mode` | one of `single`, `split`, `per_part` |  | Import to a single document (default), Split into multiple documents, or Split with "Create one document per part or assembly". |
| `combine` | boolean |  | Combine to a single Part Studio. |
| `appearances` | boolean |  | Import appearances. |
| `y_up` | boolean |  | Orient imported models with Y Axis Up. |
| `composite` | boolean |  | Create a composite part (Import to a single document only). |
| `join` | boolean |  | Join adjacent surfaces. |
| `iges_postprocessing` | boolean |  | IGES postprocessing (IGES files): their straight edges read as lines. |

### feature

#### feature_frame_profiles

Frame's profile library (Sketch profile › Libraries): standards, profiles and sizes.

Noshape frame profiles as the Frame dialog's Select sketch › Libraries tab lists them. Without arguments: the standards and their profiles; with `standard` and `profile`: that profile's sizes, its default, whether it has Rounded, and the `profileSketch` value for feature_add (`frame-library:<standard>/<profile>` then a tab and `Size=<size>`, `;Rounded=true`). A sketch of another Part Studio of the document (Select sketch › Current document) is `<tab id>#<sketch feature id>.4294967295`, that studio's configuration after a tab (`input=value` pairs joined by `;`).

Examples:

```json
{}
{"standard": "ISO", "profile": "Rectangular tube", "size": "30mm x 30mm x 2mm", "rounded": true}
```

| field | type | | description |
|---|---|---|---|
| `standard` | string |  | A standard (Type), e.g. ISO. |
| `profile` | string |  | A profile of it, e.g. Rectangular tube. |
| `size` | string |  | A size of it (default: the profile's default). |
| `rounded` | boolean |  | Rounded corners (profiles that have them). |

#### feature_types

List the Part Studio feature types.

Every feature of the Part Studio toolbar and tool search (Extrude, Revolve, Fillet, Hole, Sheet metal, Frames...), plus the document's custom FeatureScript features. Use the `type` id with `feature_add`.

Examples:

```json
{"search": "move face"}
{"category": "Detail"}
{"document": "/home/me/Documents/noshape/Gears.noshape", "version": "V2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `category` | string |  | Only this category: Sketch, Solid (Create), Detail, Pattern, Transform, Direct, Surface, Curve, Reference, SheetMetal, Frame, Variable, Import, Custom. |
| `search` | string |  | Only types whose name has every word of this (case-insensitive, word starts: "move face", "fill"), or whose id it is; when none, those whose description contains the words. |
| `document` | string |  | List the custom features of this document's `version` instead (Add custom features: the current document's path or another .noshape file); their `type` ids work in any document's `feature_add`. |
| `version` | string |  | The named version of `document` (custom features come only from a version). |

#### feature_schema

The parameters of a feature type (JSON schema, defaults, options, units).

The same parameters, defaults, options and visibility rules as the feature's dialog. Parameters shown only for some values of others are ignored while hidden; each says whether the dialog shows it with the defaults and which other parameter's values show or hide it (e.g. hole `holeDepthV3`: "shown with the defaults; hidden, and ignored, when endStyleV2 is UP_TO_NEXT or UP_TO_ENTITY or THROUGH"). `feature_get` lists a feature's currently `visible` parameters. By default only the parameters the dialog shows with the defaults are described; `more_when_shown` names the others (`all` describes every one).

Examples:

```json
{"type": "extrude"}
{"type": "hole"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `type` | string | required | Feature type id, e.g. "extrude". |
| `all` | boolean |  | Describe every parameter, also those the dialog shows only for other values. |

#### feature_add

Add a feature to a Part Studio (what accepting its dialog does) (edits the document (one undoable history entry)).

Creates the feature with the dialog's defaults, applies `params`, makes the dialog's own choices for the fields not given (Extrude / Revolve / Sweep / Loft: Add into the one part the new body touches, with that part as merge scope, else New; a Remove / Intersect Extrude gets the open dialog's direction (std extrudeEditLogic, as live's dialog: a profile on a part's face points into the part; one on a plane may point away from the part behind it, the result then "Selected tools and targets do not intersect."), so give `oppositeDirection` to choose the side yourself, its merge scope the parts it cuts; Thicken from the faces' parts; Hole: merge scope = the parts it reaches, flipped when more lie behind; a Standard (e.g. `isoHoleTableEx` ["Tapped", "Straight tap", "M6"]) picks its Units tab and fills the sizes not given, the path completed with each level's default; a tapped hole's linked depths), inserts it at the rollback bar (or `index`) and regenerates. A selection may be given as a query instead of ids: `{"query": {query_entities arguments}}` (e.g. `"entities": {"query": {"kind": "edges", "direction": [0, 0, 1]}}`), alone or among ids in a list: it is resolved to ids once, now, and the feature keeps those; for a selection that is found again at every regeneration add a Query variable feature (`queryVariable`) and select `qvar:<name>`. A pattern's `entities` that are all features (`feature:…`) or faces make it a Feature or Face pattern. As in Onshape, a feature that fails is still added and shown with its error: check `feature_status`, `failed` and `warnings` (e.g. features built without all of their selections: "1 missing selection") in the reply. Given parameters the dialog hides with the resulting values (e.g. extrude `hasOffset` with a Blind end) are ignored, as in the dialog, and listed in `ignored` with what would show them. Sketches are made with `sketch_create`.

Examples:

```json
{"type": "extrude", "params": {"entities": ["region:…"], "depth": "25 mm"}}
{"type": "fillet", "params": {"entities": ["edge:…", "edge:…"], "radius": "2 mm"}}
{"type": "extrude", "params": {"entities": ["region:…"], "operationType": "REMOVE", "endBound": "THROUGH_ALL"}}
{"type": "circularPattern", "params": {"entities": ["feature:…"], "axis": ["edge:…"], "instanceCount": 6}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `type` | string | required | Feature type id (see `feature_types`). |
| `click` | string |  | A button of the dialog to click after `params` (a Routing curve's processInputs (Process), resetTriad, confirmOrthoPath): the feature's editing logic runs with it (std's `clickedButton`), as the click does. |
| `params` | object |  | Parameter values by parameter id (see `feature_schema`): booleans; enum option ids ("BLIND"); numbers as expression strings with units ("25 mm", "0.5 in", "30 deg", "#width / 2", "2 * #t + 1 mm"; a bare number uses the workspace units); selections as arrays of reference ids from the query and sketch tools ("region:…", "face:…", "edge:…", "plane:top", "sketch:…", "body:…"; a part, plane, sketch or mate connector also by its name: "Part 1", "Top", "Plane 1", "Sketch 1"; `qvar:<name>` takes what the Query variable feature of that name finds, again at every regeneration), where a field takes mate connectors an item `{"mate_connector": {Mate connector parameters}}` makes one inside the feature (the field's "Select mate connectors" button; no Mate connector feature is added), and where a field takes a point an item `{"point": {cPoint parameters: pointType EDGE_POINT, entities [an edge], parameter 0…1}}` makes a construction point inside the feature (Onshape's in-feature "Edge point"); array parameters as arrays of objects of their item parameters. |
| `name` | string |  | Feature name (default: "Extrude 1", ...). |
| `index` | integer |  | Position in the feature list (default: at the rollback bar). |

#### feature_edit

Change a feature's parameters or name (what Edit and accepting its dialog does) (edits the document (one undoable history entry)).

Only the given parameters change. Configured parameters go to the active configuration's value (config_activate), as in the dialog. Given parameters the dialog then hides are ignored and listed in `ignored`, as in feature_add. The reply's `feature_status`, `failed` and `warnings` are feature_add's.

Examples:

```json
{"feature": "Extrude 1", "params": {"depth": "30 mm"}}
{"feature": "Fillet 1", "name": "Edge rounds"}
{"feature": "Routing curve 1", "click": "processInputs"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `feature` | string | required | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |
| `params` | object |  | Parameter values by parameter id (see `feature_schema`): booleans; enum option ids ("BLIND"); numbers as expression strings with units ("25 mm", "0.5 in", "30 deg", "#width / 2", "2 * #t + 1 mm"; a bare number uses the workspace units); selections as arrays of reference ids from the query and sketch tools ("region:…", "face:…", "edge:…", "plane:top", "sketch:…", "body:…"; a part, plane, sketch or mate connector also by its name: "Part 1", "Top", "Plane 1", "Sketch 1"; `qvar:<name>` takes what the Query variable feature of that name finds, again at every regeneration), where a field takes mate connectors an item `{"mate_connector": {Mate connector parameters}}` makes one inside the feature (the field's "Select mate connectors" button; no Mate connector feature is added), and where a field takes a point an item `{"point": {cPoint parameters: pointType EDGE_POINT, entities [an edge], parameter 0…1}}` makes a construction point inside the feature (Onshape's in-feature "Edge point"); array parameters as arrays of objects of their item parameters. |
| `name` | string |  | New name. |
| `click` | string |  | A button of the dialog to click after `params` (a Routing curve's processInputs (Process), resetTriad, confirmOrthoPath): the feature's editing logic runs with it (std's `clickedButton`), as the click does. |

#### feature_get

A feature's type, parameters and regeneration state.

Parameters in the same JSON forms `feature_add` takes; `visible` lists the ones its dialog currently shows. A custom (FeatureScript) feature also has the `notices` of its last run (message, severity, stack of `at` line:col and `in` module (function), as the FeatureScript notices panel's Monitor shows them) and its `println` `output`.

Examples:

```json
{"feature": "Extrude 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `feature` | string | required | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |
| `blame` | boolean |  | A failed Fillet or Chamfer: list in `red_selections` the selections that fail on their own, as its dialog shows them red (each is tried alone: up to 24 selections, 10 s). |

#### feature_list

The feature list: every feature with its status, the parts, failures.

Regenerates the Part Studio and reports each feature (id, name, type, status Ok/Info/Warning/Error/Suppressed/RolledBack, error message; custom features their FeatureScript `notices` and `output`; `regen_ms`, its time in the last regeneration that computed it, as the Regeneration times panel), the parts, the rollback bar and `regen_ms`, the features' total. `failed` lists the failed features; `warnings` those with the ⚠ of the app's feature list: a feature that lost one of several selections is still built, as in Onshape, and its status is Warning with the message "1 missing selection", `missing_selections` and `missing_ids` (the lost ids by parameter). document_check does this for the whole document.

Examples:

```json
{}
{"tab": "Housing"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |

#### feature_delete

Delete features (edits the document (one undoable history entry); deletes or overwrites).

Features that use them fail with "missing selection" errors, as in Onshape.

Examples:

```json
{"features": ["Fillet 1"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `features` | array of string | required | Feature ids or names. |

#### feature_suppress

Suppress or unsuppress features (edits the document (one undoable history entry)).

Unsuppress also removes a dynamic suppression expression (feature_dynamic_suppression), like the menu's Unsuppress on such a feature.

Examples:

```json
{"features": ["Chamfer 1"]}
{"features": ["Chamfer 1"], "suppressed": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `features` | array of string | required | Feature ids or names. |
| `suppressed` | boolean |  | true: suppress, false: unsuppress. |

#### feature_dynamic_suppression

Set or remove a feature's dynamic suppression expression (edits the document (one undoable history entry)).

The Dynamic suppression dialog (a feature's Edit expression… / Remove expression): the feature is active while `unsuppressed_if` is true (an expression of variables and configuration inputs, e.g. "#holes > 2"). Empty or omitted removes the expression (feature_suppress with suppressed false does too). With `folder` instead of `feature`: the folder row's Edit dynamic suppression, written onto every feature in the folder.

Examples:

```json
{"feature": "Hole 1", "unsuppressed_if": "#holes > 0"}
{"feature": "Hole 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `feature` | string |  | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |
| `folder` | string |  | Instead of `feature`: a folder's name (feature_list lists folders). |
| `unsuppressed_if` | string |  | Unsuppressed if: expression. |

#### feature_clear_missing

Clear missing references from a feature's selections (edits the document (one undoable history entry)).

A feature dialog selection's Clear missing references: removes from the feature's selections (`param`, or all of them, rows of lists included) the references whose creating feature was deleted or is suppressed (a derived part's source features count as present; Assembly context geometry is never missing). One edit, as the dialog's ✓ ("Edit : <feature>"). Returns how many were removed.

Examples:

```json
{"feature": "Fillet 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `feature` | string | required | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |
| `param` | string |  | Only this selection field (its parameter id, feature_get). |

#### feature_dependencies

Show dependencies: the features a feature uses and the features using it.

Parents are the earlier features whose geometry, sketches, planes or #variables the feature references; children are the later features referencing it. In history order.

Examples:

```json
{"feature": "Extrude 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `feature` | string | required | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |

#### feature_add_folder

Add features to a new folder (edits the document (one undoable history entry)).

Add selection to folder… (or, without `features`, the list's New folder: an empty folder at the rollback bar). Folders hold a contiguous run: the features gather after the first one. Features all in one folder make a nested folder. feature_list lists folders.

Examples:

```json
{"features": ["Sketch 1", "Extrude 1"], "name": "Base"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `features` | array of string |  | Feature ids or names. |
| `name` | string |  | Folder name. |

#### feature_rename_folder

Rename a feature folder (edits the document (one undoable history entry)).

Examples:

```json
{"folder": "Base", "name": "Base plate"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `folder` | integer or string | required | Folder id or name (feature_list). |
| `name` | string | required | New name. |

#### feature_unpack_folder

Unpack a feature folder (edits the document (one undoable history entry)).

Removes the folder; its features (and sub-folders) stay in place, in the enclosing folder.

Examples:

```json
{"folder": "Base plate"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `folder` | integer or string | required | Folder id or name (feature_list). |

#### feature_rollback

Move the rollback bar (edits the document (one undoable history entry)).

Give `after` (the bar goes below that feature), `index` (number of features before the bar) or neither (to the end). New features are inserted at the bar.

Examples:

```json
{"after": "Extrude 1"}
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `after` | string |  | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |
| `index` | integer |  | Features above the bar. |

#### feature_rename

Rename a feature (edits the document (one undoable history entry)).

Examples:

```json
{"feature": "Extrude 1", "name": "Base"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `feature` | string | required | Feature id or name (`type:name` when two features share the name, e.g. `extrude:Pad`). |
| `name` | string | required | New name. |

#### feature_reorder

Move features to another place in the list (edits the document (one undoable history entry)).

Like dragging rows in the feature list: a feature moved above something it depends on moves all the same and then fails on its missing selection (as Onshape).

Examples:

```json
{"features": ["Fillet 1"], "to": 3}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `features` | array of string | required | Feature ids or names to move. |
| `to` | integer | required | Row index to drop them at. |

#### feature_set_visibility

Hide or show parts, sketches, planes, mate connectors or default geometry (edits the document (one undoable history entry)).

Targets are reference ids: `body:…` parts (or any face/edge of one), `sketch:…`, `fplane:…`, `mc:…`, `feature:…` (a feature that made parts hides its parts), `plane:top|front|right`, `origin`.

Examples:

```json
{"targets": ["body:…"], "hidden": true}
{"targets": ["plane:top", "sketch:…"], "hidden": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `targets` | array of string | required | Reference ids. |
| `hidden` | boolean |  | true: hide, false: show. |

#### feature_size_plane

Size a plane to the Part Studio (plane menu) (edits the document (one undoable history entry)).

Size to Part Studio: the plane is drawn large enough to cover the shown parts (10 % over). `plane`: `plane:top|front|right` or a Plane feature's `fplane:…`.

Examples:

```json
{"plane": "plane:front"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `plane` | string | required | Plane reference id. |

#### feature_show_all

Show all parts, sketches, planes and default geometry (edits the document (one undoable history entry)).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |

### sketch

#### sketch_create

Create a sketch on a plane or planar face (edits the document (one undoable history entry)).

Inserts a Sketch feature ("Insert feature : Sketch 1") at the rollback bar. Returns its id and plane frame: sketch coordinates (x, y) map to world = origin + x*xdir + y*ydir. On `plane:top` x = world X, y = world Y; on `plane:front` x = X, y = Z; on `plane:right` x = Y, y = Z.

Examples:

```json
{"plane": "plane:top"}
{"plane": "face:…", "name": "Boss profile"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `plane` | string or object | required | Plane: `plane:top`, `plane:front`, `plane:right`, a Plane feature (`fplane:…`, or its name), a default plane's name (`Top`), a planar face id, a mate connector or `{"mate_connector": {its parameters}}` (one made in the field, feature_schema mateConnector); or `{"query": {query_entities arguments}}` matching one planar face (e.g. the top face: {"query": {"kind": "faces", "normal": [0, 0, 1], "near": [0, 0, 1000], "limit": 1}}). |
| `name` | string |  | Name (default "Sketch N"). |
| `disable_imprinting` | boolean |  | The dialog's Disable imprinting (default off). |

#### sketch_draw

Draw sketch geometry with a sketch tool (line, rectangle, circle, arc, spline, slot, polygon, ellipse, point...) (edits the document (one undoable history entry)).

Runs the sketch editor's drawing tool on the clicks you give, exactly as clicking in the sketch: inference snaps to existing points/curves within 9 µm (a line to horizontal / vertical, a point to another's x or y, only when it practically is) and adds the same automatic constraints (coincident, horizontal, vertical, tangent...). Coordinates are sketch-plane (x, y) in workspace units, or length expressions ("10 mm"); a point of three coordinates [x, y, z] is a model (Part Studio) position, projected onto the sketch plane: easiest on a face, whose sketch axes may be turned (the reply's `frame` gives them). One call = one edit of the sketch ("Edit : Sketch 1"); `shapes` draws many shapes in that one edit. Returns the created entity ids (`entity:…`), the sketch's solve state and its regions (`region:…` ids for Extrude etc.). Tools:
- line: Clicks chain segments: [p0, p1, p2...] makes p0-p1, p1-p2...; repeat the first point to close the loop. As in Onshape the closing segment takes no Horizontal / Vertical, even drawn exactly level or plumb (the others do).
- midpoint_line: [midpoint, end].
- corner_rectangle: [corner, opposite corner]. Horizontal/vertical and coincident constraints, like the UI.
- center_rectangle: [center, corner].
- aligned_rectangle: [corner, second corner (edge direction), third point (width)].
- circle: [center, point on the circle].
- three_point_circle: [p1, p2, p3] on the circle.
- three_point_arc: [start, end, point on the arc].
- tangent_arc: [start at the end of a curve, end].
- center_point_arc: [center, start, end] (counter-clockwise).
- point: One click per point.
- spline: Fit spline through the clicked points (2 or more).
- bezier: Bezier through control points.
- conic: [start, end, control].
- slot: [a point on an existing line, arc or spline (its centerline; solid or construction, it stays as it is)]: a slot around it, Ø20 mm wide; `width` sets its Ø dimension. As in Onshape the Slot tool draws no centerline of its own (a click on empty space does nothing: draw the line or arc first) and the pointer doesn't set the width (a further click only commits it).
- inscribed_polygon: [center, the middle of an edge] (the construction circle touches the edges); `sides` sets the number of sides (default 6).
- circumscribed_polygon: [center, vertex] (the construction circle goes through the vertices); `sides` as above.
- ellipse: [center, major axis end, point setting the minor radius].
- elliptical_arc: [center, major axis end, start point (also sets the minor radius), end point] (counter-clockwise).

Examples:

```json
{"sketch": "Sketch 1", "tool": "corner_rectangle", "points": [[0, 0], [80, 40]]}
{"sketch": "Sketch 1", "tool": "circle", "points": [[40, 20], [45, 20]]}
{"sketch": "Sketch 1", "tool": "line", "points": [[0, 0], [30, 0], [30, 20]]}
{"sketch": "Sketch 2", "tool": "point", "points": [[10, 10, 6], [70, 10, 6]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `tool` | one of `line`, `midpoint_line`, `corner_rectangle`, `center_rectangle`, `aligned_rectangle`, `circle`, `three_point_circle`, `three_point_arc`, `tangent_arc`, `center_point_arc`, `point`, `spline`, `bezier`, `conic`, `slot`, `inscribed_polygon`, `circumscribed_polygon`, `ellipse`, `elliptical_arc` |  | Drawing tool (required without `shapes`). |
| `points` | array of array of number or string |  | The clicks, in order: [[x, y], ...] in sketch coordinates, or [[x, y, z], ...] model positions (required without `shapes`). |
| `shapes` | array of object |  | Many shapes in one edit, each drawn exactly as its own call would (instead of tool / points / sides / construction). Much faster for many shapes. A line's `direction` [x, y] with its two clicks at one point: a line a sketch fillet consumed, which keeps that direction. `clockwise`: its circles and arcs stored clockwise, as Onshape stores a mirror copy (their edges run clockwise; the geometry is the same). |
| `construction` | boolean |  | Make the new geometry construction geometry. |
| `sides` | string or number |  | Polygon sides, 3 to 1000: a number or an expression, e.g. `#sides`, kept with the polygon and followed (default 6). |
| `rho` | number |  | A conic's ρ (0 < ρ < 1; default 0.5), as typed in its box while drawing: its Rho dimension. |
| `minor_radius` | string or number |  | elliptical_arc: its radius across the major axis; the start point then sets only the start's angle, taken on that ellipse. Default: the ellipse through the start point. |
| `width` | string or number |  | A slot's width (e.g. "10 mm", an expression kept as typed): the value of its Ø dimension, as typed into it after drawing (default Ø20 mm). |
| `start_derivative` | array of number or string |  | spline: the open spline's derivative at its start, [x, y] (per unit of its 0–1 parameter, as Onshape stores `startDerivative`; its end handle placed for it). With `end_derivative`. |
| `end_derivative` | array of number or string |  | spline: the derivative at its end (Onshape's `endDerivative`). With `start_derivative`. |
| `degree` | integer |  | bezier: a B-spline of this degree on those control points (any number of them; Onshape's stored B-splines, a Use's or an offset's) instead of the tool's one span. With `knots`. |
| `knots` | array of number |  | bezier: its knot vector, clamped (control points + degree + 1 values, as Onshape stores a B-spline's). |
| `weights` | array of number |  | bezier: a rational B-spline's weights, one per control point. |
| `tangent_arc_switch` | array of integer |  | line: press the Line/tangent arc switch (Shift+A) before these clicks (0-based): that click draws a tangent arc, then the chain goes on with lines (as in Onshape). |
| `apart` | array of integer |  | These clicks (0-based) don't snap onto existing points: an end placed on another's, kept a point of its own (it may still snap onto a curve there). |

#### sketch_constrain

Add a geometric constraint between sketch entities (edits the document (one undoable history entry)).

Selects the entities and applies the constraint tool, as in the UI (select-first). Entity ids come from `sketch_draw` / `sketch_get` (`entity:…`; curves, or their points). Constraints:
- coincident: points/curves coincide (point on curve, collinear lines, same circle)
- concentric: centers of circles/arcs coincide
- parallel: lines parallel
- tangent: curves tangent
- horizontal: lines horizontal, or two points level
- vertical: lines vertical, or two points aligned vertically
- midpoint: a point at the midpoint of a line or arc
- perpendicular: lines perpendicular
- equal: equal lengths / radii
- symmetric: two entities symmetric about a line (the last entity)
- mirror: a Mirror's constraint: two lines or arcs mirrored about a line (the last entity), their ends free; other entities symmetric
- fix: fix in place
- normal: line normal to a curve
- pierce: a point, or a curve through it, where external geometry pierces the sketch plane
- curvature: curvature continuity at a joint
- flow: flow (G3) continuity at a joint: tangent, equal curvature and equal rate of change of curvature (a spline, conic or Bezier with a line, arc or spline)

Examples:

```json
{"sketch": "Sketch 1", "constraint": "horizontal", "entities": ["entity:…"]}
{"sketch": "Sketch 1", "constraint": "coincident", "entities": ["entity:…", "origin"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `constraint` | one of `coincident`, `concentric`, `parallel`, `tangent`, `horizontal`, `vertical`, `midpoint`, `perpendicular`, `equal`, `symmetric`, `mirror`, `fix`, `normal`, `pierce`, `curvature`, `flow` | required | Constraint. |
| `entities` | array or string | required | Sketch entity ids, or the origin (`origin`) to constrain to it; or `"all"`: every entity of the sketch, curves and points (a whole sketch fixed in one call). Fix on a line holds the line where it lies, its ends free to slide along it (Onshape's): fix the ends too, or give `with_ends`. |
| `with_ends` | boolean |  | The curves' end points too, as if selected with them (Fix on lines with their ends: the lines pinned whole). |

#### sketch_dimension

Add a driving dimension (value or expression) to sketch entities (edits the document (one undoable history entry)).

The Dimension tool: placed as a reference, made driving unless that over-constrains the sketch, then set to `value` when given ("20 mm", "#width", "45 deg"; a bare number uses workspace units). Kinds: auto (what the Dimension tool infers from the entities and `label` position), distance (point/line/circle to point/line/circle; `mode` center|minimum|maximum for circles), horizontal_distance, vertical_distance (between two points or curves; Onshape has no horizontal dimension of one line, which always gets its aligned length: give the line's two end points), length (line or arc), radius, diameter, angle (two lines), arc_angle, centerline (twice the distance to a line: revolve diameters).

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "value": "80 mm"}
{"sketch": "Sketch 1", "entities": ["entity:…", "origin"], "value": "#offset"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string |  | One or two sketch entity ids (`entity:…`) or `origin` (or give `dimensions`). |
| `dimensions` | array of object |  | Many dimensions in one edit (one undo step): [{entities, value?, kind?, mode?, label?}], each as the single form's fields; the reply's `dimensions` lists their ids in order. One that fails adds none. |
| `value` | string or number |  | Value or expression. Without it the dimension keeps the measured value, as when the Dimension tool's value box is accepted unchanged. A distance is no coordinate: as in Onshape a negative value flips the geometry to the other side of its reference, a positive one keeps the side it is on. |
| `kind` | one of `auto`, `distance`, `horizontal_distance`, `vertical_distance`, `length`, `radius`, `diameter`, `angle`, `arc_angle`, `centerline` |  | Dimension kind (default auto). |
| `mode` | one of `center`, `minimum`, `maximum`, `near_far` |  | Distance to a circle/arc measured to its center (default), nearest or farthest point; between two circles near_far measures from the first's nearest point to the second's farthest. |
| `label` | array of number or string |  | Label position in sketch coordinates (also picks the auto kind: above/below two points gives a horizontal distance, beside them a vertical one; between two lines, the quadrant an angle measures). |

#### sketch_set_dimension

Change a sketch dimension's value or expression (edits the document (one undoable history entry)).

Like double-clicking a dimension and typing a value. Negative distances and angles flip the geometry, as in Onshape.

Examples:

```json
{"sketch": "Sketch 1", "dimension": "dim:12", "value": "60 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `dimension` | string | required | Dimension id (`dim:…` from sketch_get / sketch_dimension). |
| `value` | string or number | required | Value or expression; a negative distance flips the geometry to the other side of its reference (Onshape), a positive one keeps the side. |

#### sketch_dimension_options

A sketch dimension's menu: driving / driven, tolerance and precision, configure (edits the document (one undoable history entry)).

The sketch dimension's context menu: Change to driven / driving dimension (`driving`), Tolerance and precision… (`tolerance` none, symmetrical, deviation, limits, min, max or basic, with `upper` / `lower` values and `precision` decimals or "default"; not on angles of some kinds, as the menu), Configure dimension with a List or Checkbox `configure` input (each configuration starts with the current value; set them with config_set_value on the sketch with `param` the reply's `configured_param`), Unconfigure dimension (`unconfigure`).

Examples:

```json
{"sketch": "Sketch 1", "dimension": "dim:12", "driving": false}
{"sketch": "Sketch 1", "dimension": "dim:12", "tolerance": "symmetrical", "upper": "0.05 mm", "precision": 2}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `dimension` | string | required | Dimension id (`dim:…`). |
| `driving` | boolean |  | Driving (true) or driven (false). |
| `tolerance` | one of `none`, `symmetrical`, `deviation`, `limits`, `min`, `max`, `basic` |  | Tolerance type. |
| `upper` | string or number |  | Symmetrical ± / Deviation + / Limits upper value. |
| `lower` | string or number |  | Deviation − / Limits lower value. |
| `precision` | integer or string |  | Decimals 0–8, or "default" (the workspace precision). |
| `configure` | string |  | Configuration input (id or name) to configure the dimension with. |
| `unconfigure` | boolean |  | Unconfigure the dimension. |

#### sketch_delete

Delete sketch entities, constraints or dimensions (edits the document (one undoable history entry); deletes or overwrites).

Deleting a curve deletes its constraints; its points stay when other curves use them.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"]}
{"sketch": "Sketch 1", "constraints": ["con:7"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string |  | Entity ids. |
| `constraints` | array of string |  | Constraint or dimension ids (`con:…`, `dim:…`). |

#### sketch_set_construction

Toggle construction geometry (edits the document (one undoable history entry)).

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Entity ids. |
| `construction` | boolean |  | true: construction. |

#### sketch_get

A sketch's entities, constraints, dimensions, solve state and regions.

Entities with ids and geometry (sketch coordinates, workspace units), constraints and dimensions (`dim:…`, value and expression), DOF and status (fully defined, under defined, over defined), regions (`region:…` ids, area, `center` of the outer loop's box, a point `inside` the region, the outer loop's `bounds`, the `boundary` curves and of them the `outer` loop's) for Extrude / Revolve, and the plane frame.

Examples:

```json
{"sketch": "Sketch 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `at` | array of number or string |  | Only the regions holding this point: sketch [x, y], or a model position [x, y, z] projected onto the sketch plane. |

#### sketch_paste

Copy a sketch onto another plane (Copy sketch / Paste sketch) (edits the document (one undoable history entry)).

The context menus' Copy sketch then Paste sketch on a plane or planar face: a copy of `sketch` (its entities, constraints and dimensions; or of each of `sketches`, copied together) on `plane`, at the rollback bar of `to_tab` (default: the sketch's own Part Studio). One edit ("Paste sketch"). Returns the (first) new sketch, and with `sketches` the new sketches' `names`.

Examples:

```json
{"sketch": "Sketch 1", "plane": "plane:front"}
{"sketches": ["Sketch 1", "Sketch 2"], "plane": "plane:right"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string |  | Sketch feature id or name to copy. |
| `sketches` | array of string |  | Several sketches copied together (ids or names), pasted in one edit. |
| `plane` | string | required | Plane to paste onto: `plane:top` (or `Top`), a Plane feature (`fplane:…` or its name), a planar face id or a mate connector. |
| `to_tab` | string |  | Part Studio to paste into (default: the same one). |

#### sketch_export

Export a sketch or a planar face as DXF (Export as DXF/DWG…).

The context menus' Export as DXF/DWG… of a sketch (its curves) or of a planar face (its boundary), in the plane's coordinates, millimeters, at the dialog's default version (Release 14), as live's: every curve exactly (LINE / CIRCLE / ARC / ELLIPSE / SPLINE by its control points) on layer MODELSKETCH_VISIBLE; construction curves, points and external references left out. `format` svg writes the same geometry as SVG.

Examples:

```json
{"sketch": "Sketch 1", "file": "/tmp/profile.dxf"}
{"face": "face:…", "file": "/tmp/face.svg", "format": "svg"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string |  | Sketch feature id or name. |
| `face` | string |  | Instead: a planar face id (`face:…`). |
| `file` | string | required | Output path. |
| `format` | one of `dxf`, `svg` |  | File format. |

#### sketch_copy_entities

Copy sketch entities and paste them into this or another sketch (edits the document (one undoable history entry)).

Copy sketch entities (the curve menu), then Paste sketch entities in the target sketch: the curves with the constraints among them, moved by `offset` (sketch coordinates of the target; the app pastes where they were and lets you drag them). Returns the pasted entities as `created`.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "offset": [20, 0]}
{"sketch": "Sketch 1", "entities": ["entity:…"], "to": "Sketch 2"}
{"sketch": "Sketch 1", "entities": ["entity:…"], "to": "Sketch 1", "to_tab": "Part Studio 2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Entity ids (`entity:…`) to copy. |
| `to` | string |  | Sketch to paste into (default: the same one). |
| `to_tab` | string |  | With `to`: the Part Studio that sketch is in (the clipboard reaches across tabs; default this one). |
| `offset` | array of number or string |  | [x, y] move (lengths; default [0, 0]). |

#### sketch_trim

Trim sketch curves (the Trim tool) (edits the document (one undoable history entry); deletes or overwrites).

Each click in `points` removes the piece of the curve under it, up to the nearest intersections (a curve crossing nothing is deleted; a lone point is deleted). With `path`, the pointer is dragged along the points instead and every curve the path crosses is trimmed. Give `entities` (same length as `points`) to say which curve each click is on; otherwise the curve within 6 µm of the click is used.

Examples:

```json
{"sketch": "Sketch 1", "points": [[15, 0]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `points` | array of array of number or string |  | Clicks on the pieces to remove, in sketch coordinates. |
| `entities` | array of string |  | The curve under each click (optional). |
| `path` | array of array of number or string |  | Drag path (2 or more points): trims every curve it crosses. |

#### sketch_extend

Extend lines or arcs to a boundary curve (the Extend tool) (edits the document (one undoable history entry)).

Clicks go in pairs, as in Onshape: first the line or arc to extend, then the boundary curve. The boundary counts whole (a line as its infinite line, an arc as its circle); the end that reaches it first moves onto it. `entities` (optional, same length) names the curve under each click.

Examples:

```json
{"sketch": "Sketch 1", "points": [[29, 10], [40, 0]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `points` | array of array of number or string | required | Clicks in pairs: on the curve to extend, then on its boundary. |
| `entities` | array of string |  | The curve under each click (optional). |

#### sketch_split

Split sketch curves at points (the Split tool) (edits the document (one undoable history entry); deletes or overwrites).

Each click splits the curve under it at the closest point on the curve. `entities` (optional, same length) names the curve under each click.

Examples:

```json
{"sketch": "Sketch 1", "points": [[20, 0]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `points` | array of array of number or string | required | Split positions. |
| `entities` | array of string |  | The curve under each click (optional). |

#### sketch_spline_point

Add a control point to a spline or bezier (edits the document (one undoable history entry)).

The Spline control point tool: inserts a point into the spline / bezier at the click.

Examples:

```json
{"sketch": "Sketch 1", "entity": "entity:…", "point": [12, 4]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entity` | string | required | Spline or bezier entity id. |
| `point` | array of number or string | required | Where on the curve (or its control polygon). |

#### sketch_fillet

Fillet sketch corners (the Sketch fillet tool) (edits the document (one undoable history entry)).

Each corner point in `entities` is filleted; two curves given one after the other are filleted where they meet (the tool's two-curve mode). All fillets of one call are one tool session: the first gets a radius dimension set to `radius` (a value or expression) and the others are Equal to it, as in Onshape (sk28-fillet-four-corners). That dimension already sizes the fillet, as live's does: to change it, change it with sketch_set_dimension (its id is in sketch_get) rather than adding another radius dimension, which over-defines the sketch (live adds it driven). A corner too small for the radius is an error ("The current fillet radius produces invalid geometry.").

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…", "entity:…"], "radius": "5 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Corner points (entity ids), or pairs of curves. |
| `radius` | string or number |  | Radius (default: the tool's, as in Onshape: 5 mm (0.5 in in inch documents) at first, then the last radius used in this Part Studio). |

#### sketch_chamfer

Chamfer sketch corners (the Sketch chamfer tool) (edits the document (one undoable history entry)).

Like sketch_fillet, with an equal-distance chamfer: each corner point (or pair of curves) gets a chamfer line, the first with distance dimensions set to `distance`.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…", "entity:…"], "distance": "2 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Corner points, or pairs of curves. |
| `distance` | string or number |  | Chamfer distance (default: the tool's, 5 mm / 0.25 in). |

#### sketch_offset

Offset sketch curves or model edges (the Offset tool) (edits the document (one undoable history entry)).

Offsets the curves (a connected chain offsets as one) by `distance`. Model edges (`edge:…`), a model face (`face:…`: its outer loop) and other sketches' curves offset as Onshape's tool does: the copies stay linked to the edge and follow it when the model changes. The default side is the one the tool's arrow shows first; `toward` picks the side whose offset passes nearer that point, `flip` flips the side.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "distance": "3 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Curves to offset: this sketch's (`entity:…`), model edges (`edge:…`), a model face (`face:…`, its outer loop) or other sketches' curves. |
| `distance` | string or number |  | Offset distance (default: the tool's, 5 mm / 0.25 in). |
| `toward` | array of number or string |  | A point on the side to offset to. |
| `flip` | boolean |  | Offset to the other side. |

#### sketch_mirror

Mirror sketch entities about a line (the Mirror tool) (edits the document (one undoable history entry)).

Copies the entities mirrored about `axis` and adds symmetric constraints. The axis is a sketch line, or model geometry (an edge, a plane) whose projection is used.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "axis": "entity:…"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Entities to mirror. |
| `axis` | string | required | Mirror line: a sketch line id, or an edge / plane id. |

#### sketch_linear_pattern

Pattern sketch entities in a line or grid (the sketch Linear pattern tool) (edits the document (one undoable history entry)).

Copies the entities `count` times (the seed included) `distance` apart along `angle`, optionally in a second direction (`second_count`, `second_distance`, `second_angle`, default 90 deg). Counts are 1 to 2500, at most 10000 instances together. Give `pattern` (an id from the reply or sketch_get) to edit an existing pattern instead.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "count": 4, "distance": "15 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string |  | Seed entities (not needed when editing). |
| `count` | string or number |  | Instances in the first direction, 1 to 2500: a number or an expression, e.g. `max(#rows - 1, 1)`, kept with the pattern and followed (default 3). |
| `distance` | string or number |  | Spacing (default 25 mm / 1 in). |
| `angle` | string or number |  | First direction (default 0 deg: +x). |
| `second_count` | string or number |  | Instances in the second direction, 1 to 2500: a number or an expression (default 1). |
| `second_distance` | string or number |  | Second spacing. |
| `second_angle` | string or number |  | Second direction (default 90 deg). |
| `pattern` | integer |  | Pattern id to edit. |

#### sketch_circular_pattern

Pattern sketch entities around a center (the sketch Circular pattern tool) (edits the document (one undoable history entry)).

Copies the entities around `center`: `count` instances (the seed included, 2 to 2500) over `angle` (default 360 deg, spread evenly; a partial angle puts the last instance at the angle). Give `pattern` to edit an existing pattern; a polygon's (kind `polygon` in `sketch_get`) takes only `count`, its number of sides (3 or more), as its count label does.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "count": 6, "center": [0, 0]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string |  | Seed entities (not needed when editing). |
| `center` | array or string |  | Center: [x, y], a point entity id or `origin` (default: the origin). |
| `count` | string or number |  | Instances, 2 to 2500: a number or an expression, e.g. `#holes`, kept with the pattern and followed (default 3). A polygon's: its sides, 3 to 1000. |
| `angle` | string or number |  | Total angle, clockwise from the seed as Onshape's (default 360 deg; a negative angle runs counter-clockwise). |
| `pattern` | integer |  | Pattern id to edit. |

#### sketch_transform

Move, rotate or scale sketch entities (the Transform tool) (edits the document (one undoable history entry)).

Rotates by `rotate` and scales by `scale` about `center` (default: the selection's center), then translates by `translate`, as the tool's triad does.

Examples:

```json
{"sketch": "Sketch 1", "entities": ["entity:…"], "translate": [10, 0]}
{"sketch": "Sketch 1", "entities": ["entity:…"], "rotate": "45 deg"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entities` | array of string | required | Entities to transform. |
| `translate` | array of number or string |  | Translation [dx, dy]. |
| `rotate` | string or number |  | Rotation angle (counter-clockwise). |
| `scale` | number |  | Scale factor. |
| `center` | array of number or string |  | Pivot [x, y] (default: where the Transform tool's manipulator sits, the entities' lowest end or centre, the leftmost of equals). |

#### sketch_use

Use (project) model geometry into the sketch (the Use tool) (edits the document (one undoable history entry)).

Projects each reference onto the sketch plane as fixed geometry linked to the model (it follows model changes): edges and vertices (`edge:…`, `vertex:…` from query_entities; a mesh part's nodes, `meshpoint:…`), other sketches' entities, a planar face (all its edges), a curved face (its silhouettes) or a plane (its trace line). Returns the created entity ids.

Examples:

```json
{"sketch": "Sketch 2", "references": ["edge:…"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `references` | array of string | required | Model reference ids. |

#### sketch_intersection

Add a face's intersection with the sketch plane (the Intersection tool) (edits the document (one undoable history entry)).

Sections the face with the sketch plane; the curves stay linked to the face.

Examples:

```json
{"sketch": "Sketch 2", "face": "face:…"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `face` | string | required | Face id (`face:…`) crossing the sketch plane. |

#### sketch_text

Add or edit sketch text (the Text tool) (edits the document (one undoable history entry)).

Places a text box with its lower-left corner at `corner` and `height` (default 10 mm), with the Text dialog's options; or, with `edit` (an entity of an existing text), changes that text. Text is limited to 250 characters.

Examples:

```json
{"sketch": "Sketch 1", "text": "REV A", "corner": [0, 0], "height": "5 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `text` | string |  | The text (default "Default text" for a new box). |
| `corner` | array of number or string |  | Lower-left corner (new text). |
| `height` | string or number |  | Height of the first line (new text). |
| `font` | string |  | Font family. |
| `bold` | boolean |  | Bold. |
| `italic` | boolean |  | Italic. |
| `flip_horizontal` | boolean |  | Flip horizontal: the letters mirrored left to right (reversed), the baseline kept. |
| `flip_vertical` | boolean |  | Flip vertical: the letters upside down, the baseline kept. |
| `expression` | boolean |  | Convert to expression (`#var` in the text shows its value). |
| `edit` | string |  | An entity id of the text to edit. |

#### sketch_insert_dxf

Import a DXF or DWG drawing into the sketch (Insert DXF or DWG) (edits the document (one undoable history entry)).

Adds the drawing's curves, unconstrained, in the file's units unless `units` is given, centered on the sketch origin unless `use_origin`. Points, texts and other entities are dropped with a `warning`.

Examples:

```json
{"sketch": "Sketch 1", "file": "/tmp/outline.dxf", "units": "Millimeter"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `file` | string | required | Path of the .dxf / .dwg file. |
| `units` | one of `From file`, `Millimeter`, `Centimeter`, `Meter`, `Inch`, `Foot`, `Yard` |  | Drawing units (default "From file"; millimeters when the file has none). |
| `use_origin` | boolean |  | Keep the file's origin at the sketch origin. |

#### sketch_insert_image

Import an image into the sketch (Insert image) (edits the document (one undoable history entry)).

Places a PNG, JPEG, GIF or BMP image in the rectangle from the first corner toward the second (the aspect ratio is kept, as when drawing the rectangle): a file of this computer (Import…), or one of your images library (Libraries › ‹you› images: an image's `value` from documents_images_library).

Examples:

```json
{"sketch": "Sketch 1", "file": "/tmp/logo.png", "points": [[0, 0], [40, 20]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `file` | string |  | Path of the image. |
| `image` | string |  | An image of your images library (its `value`), instead of `file`. |
| `points` | array of array of number or string | required | [corner, opposite corner]. |

#### sketch_edit_image

Show another file in an inserted image (Edit image) (edits the document (one undoable history entry)).

The image's box stays where it is and takes the new file's aspect ratio (its height kept).

Examples:

```json
{"sketch": "Sketch 1", "entity": "entity:…", "file": "/tmp/logo2.png"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `sketch` | string | required | Sketch feature id or name. |
| `entity` | string | required | An edge or corner of the image's box. |
| `file` | string |  | Path of the new image. |
| `image` | string |  | An image of your images library (its `value`), instead of `file`. |

### variable

#### variable_list

The variables of a Part Studio, an Assembly or a Variable Studio, with their values.

Part Studio: Variable features (#name) in feature order with kind, expression, evaluated value and description, plus the values of every variable visible at the end of the feature list (including Variable Studio and configuration variables) and the inserted Variable Studio tables (`studio_tables`). Assembly (`tab` names it): its Variable table, the values its expressions see (`visible_at_end`: the inserted Variable Studios', then its configuration variables) and `studio_tables`. Variable Studio (`tab` names it): its table rows in order (name, type, expression, value, description).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `copy` | boolean |  | The table's Copy table (Part Studio: the Variables panel's; Variable Studio: its ⋯ menu's), `copied` being the text it puts on the clipboard (a header row, then name, type, value, description per variable, tab-separated). A row's Copy copies its description (`description` here). |

#### variable_create

Create a variable (#name) in a Part Studio or a Variable Studio (edits the document (one undoable history entry)).

Part Studio: the Variable table's add row, a Variable feature at the rollback bar, or right above the feature `before` (where the table puts it while that feature is edited: the feature can then use it); a name an earlier Variable feature assigns is redefined from there on (a second `#name = …`, as the Variable dialog allows). Variable Studio: the table's last row ("Add variable", a Length variable), then its type, value and description cells, one edit each, as typed in the table; a name the studio has becomes `<name>_0` (`renamed`, with Onshape's `message`). Use it in any expression as #name.

Examples:

```json
{"name": "wall", "value": "2.5 mm"}
{"name": "holes", "kind": "NUMBER", "value": 4}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `name` | string | required | Identifier: a letter or underscore, then letters, digits or underscores. |
| `value` | string or number | required | Expression ("20 mm", "#a * 2"); a bare number takes the workspace unit. |
| `kind` | one of `LENGTH`, `ANGLE`, `NUMBER`, `ANY` |  | LENGTH, ANGLE, NUMBER or ANY; by default the value's own (`15 deg` ANGLE, `2 mm^2` ANY), else LENGTH. |
| `description` | string |  | Description. |
| `before` | string |  | Part Studio: the feature (name or id) it goes right above. Default: the rollback bar. |

#### variable_set

Change a variable's value, kind, name or description (edits the document (one undoable history entry)).

Part Studio: renaming updates every expression that uses the variable, as the panel does. Variable Studio: each given field is one edit of its table cell ("Change variable type", "Edit variable", "Edit variable description", "Rename variable").

Examples:

```json
{"variable": "wall", "value": "3 mm"}
{"name": "wall", "value": "3 mm"}
{"variable": "wall", "new_name": "thickness"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `variable` | string |  | The variable to change: its name (with or without #) or feature id. When omitted, `name` names it. |
| `value` | string or number |  | New expression. |
| `kind` | one of `LENGTH`, `ANGLE`, `NUMBER`, `ANY` |  | New kind. |
| `new_name` | string |  | New name (renames it). In a Variable Studio every tab that sees the studio follows and a taken name becomes `<name>_0`, with Onshape's `message`. |
| `name` | string |  | With `variable`: the new name (as `new_name`). Without it: the variable to change, as variable_create names it. |
| `description` | string |  | New description. |

#### variable_delete

Delete a variable (edits the document (one undoable history entry); deletes or overwrites).

Expressions that use it fail to regenerate, as in Onshape.

Examples:

```json
{"variable": "wall"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `variable` | string | required | Variable name or feature id. |

#### variable_move

Move a variable up or down in the Variable table or a Variable Studio (edits the document (one undoable history entry)).

Examples:

```json
{"variable": "wall", "by": -1}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `variable` | string | required | Variable name or feature id. |
| `by` | integer | required | -1: up, 1: down (a Variable Studio's row: any number of rows, as its row dragged there). |

#### variable_insert_studio

Insert a Variable Studio (or some of its variables) into a Part Studio, Assembly or Variable Studio (edits the document (one undoable history entry)).

The Variable table's Insert Variable Studio dialog: the studio's variables become #names in `tab`'s expressions, shown as a read-only table under its own variables. Inserting a studio again replaces its reference. `variables` inserts only those (the dialog's variable rows); a configured studio is inserted in one configuration (`configuration`: its inputs by name or id, e.g. {"Size": "Large"}; default: its defaults); `document` + `version` insert another document's studio at a named version. One edit ("Insert Variable Studio"). The document's first Variable Studio is inserted into every Part Studio and Assembly already ("Insert into all Part Studios and Assemblies", variable_studio_settings). Returns `tab`'s inserted tables.

Examples:

```json
{"studio": "Variable Studio 2"}
{"tab": "Assembly 1", "studio": "Sizes", "variables": ["width"], "configuration": {"Size": "Large"}}
{"studio": "Variable Studio 1", "document": "/home/me/library.noshape", "version": "V1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | The Part Studio, Assembly or Variable Studio whose Variable table gets it, by name or id. Default: the first Part Studio. |
| `studio` | string | required | The Variable Studio tab, by name or id (in `document` when given). |
| `variables` | array of string |  | Only these variables (names, with or without #). Default: the whole table. |
| `configuration` | object or string |  | A configured studio's configuration: input name or id -> option name or id (List), true/false (Checkbox), an expression (Variable); or "default" (Reset to default) or "last_viewed" (Set to last viewed: the configuration the studio shows). |
| `document` | string |  | Another .noshape document's studio (with `version`). |
| `version` | string |  | With `document`: the name of one of its versions (the dialog lists named versions only). |

#### variable_remove_studio

Remove an inserted Variable Studio from a Variable table (Remove reference) (edits the document (one undoable history entry); deletes or overwrites).

The inserted table's menu › Remove reference: its variables stop being available in `tab` (expressions using them then fail). Also removes an automatically inserted studio from this one tab. One edit ("Remove reference").

Examples:

```json
{"studio": "Variable Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | The Part Studio, Assembly or Variable Studio whose Variable table gets it, by name or id. Default: the first Part Studio. |
| `studio` | string | required | The inserted Variable Studio, by tab name or id. |

#### variable_move_studio

Move an inserted Variable Studio's table up or down (its menu's Move up / Move down) (edits the document (one undoable history entry)).

The order decides which table's variable wins when two define the same name (the later one). One edit ("Move table up" / "Move table down").

Examples:

```json
{"studio": "Variable Studio 2", "by": -1}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | The Part Studio, Assembly or Variable Studio whose Variable table gets it, by name or id. Default: the first Part Studio. |
| `studio` | string | required | The inserted Variable Studio, by tab name or id. |
| `by` | one of -1, 1 | required | -1: up, 1: down. |

#### variable_create_studio

Create a Variable Studio from a Part Studio's or Assembly's Variable table (edits the document (one undoable history entry)).

The Variable table's Create Variable Studio: a new Variable Studio tab right after `tab` ("Variable Studio N"), shown in `tab`'s Variable table at once (the document's first studio is inserted into all Part Studios and Assemblies; a later one only into `tab`). One edit ("Insert tab : Variable Studio"). Then add its variables with variable_create {"tab": <its name>, ...}.

Examples:

```json
{}
{"tab": "Assembly 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Assembly, by name or id. Default: the first Part Studio. |

#### variable_studio_settings

A Variable Studio's "Insert into all Part Studios and Assemblies" checkbox and its table's column widths (edits the document (one undoable history entry)).

`insert_into_all` on: the studio's variables are available in every Part Studio and Assembly of the document (except where its reference was removed). A configured studio can't be inserted into all (the checkbox is greyed). One edit ("Insert into all Part Studios and Assemblies" / "Do not insert into all Part Studios and Assemblies"), not an undo step. `column_widths`: the table's four column widths in px (Name, Variable type, Value, Description; each at least 40), as dragging a header's edge: one undoable edit "Resize table column". Without either, replies with both.

Examples:

```json
{"tab": "Variable Studio 1", "insert_into_all": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | The Variable Studio, by name or id. |
| `insert_into_all` | boolean |  | The checkbox. |
| `column_widths` | array of number |  | Four widths in px. |

#### variable_tolerances

A Variable Studio's default tolerance rules (Edit default tolerances): read, set (edits the document (one undoable history entry)).

What the pencil beside a Part Studio's Default tolerances section edits: per type of size (linear, angular, chamfer_angle, chamfer_distance, fillet_radius; custom_linear and custom_angular, a class of a custom feature's sizes, as often as you like) one rule: `constant` (one tolerance), `precision` (by the size's decimals) or `range` (by the size: the nearest `up_to` above it, else the nearest `over` below it, else none). Without a rule of their own, chamfer distances and fillet radii go by the linear one. `rules` replaces them all, [] takes them out; they are kept in the order of the types above, ranges by size. One edit ("Edit default tolerances"). Without `rules`, only reads. A Part Studio goes by them once part_default_tolerances selects the studio.

Examples:

```json
{"tab": "Variable Studio 1", "rules": [{"type": "linear", "constant": "0.3 mm"}, {"type": "fillet_radius", "range": [{"up_to": "3 mm", "tolerance": 0.1}, {"over": "3 mm", "tolerance": {"upper": 0.4, "lower": -0.2}}]}, {"type": "custom_linear", "name": "Press fit", "class_id": "pressFit", "constant": {"upper": "0.03 mm", "lower": "0.01 mm"}}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | The Variable Studio, by name or id. |
| `rules` | array of object |  | The rules. |

### config

#### config_list

The Part Studio's configuration inputs, configurations and configured parameters.

Inputs (List with its configurations, Checkbox, Variable with default and range) with ids, and every configured parameter with its value per configuration. A Variable Studio's configured cells are a variable's Value or Description, and `active` is the configuration it shows (saved with it).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `copy` | boolean |  | Variable Studio: each input's ⋯ › Copy table text (`copied`: input id -> tab-separated text). |

#### config_add_input

Add a configuration input (List, Checkbox or configuration Variable) (edits the document (one undoable history entry)).

"Configure Part Studio" › List / Checkbox / Variable. A List starts with one configuration "Default" (add more with config_add_option). A Variable input is a #variable whose value each configuration can set.

Examples:

```json
{"kind": "list", "name": "Size"}
{"kind": "variable", "name": "length", "value": "40 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `kind` | one of `list`, `checkbox`, `variable` | required | Input kind. |
| `name` | string |  | Name (a List: "Configuration", then "List input 1"...; required for a Checkbox, whose id is made from it as live's ("My flag" → My_flag), and for a variable: its shown name, its FeatureScript id made from it, the reply's `input`, which `#` names: `#len`). |
| `default` | boolean |  | Checkbox: Default (checked, as live's dialog opens). |
| `variable_kind` | one of `LENGTH`, `ANGLE`, `INTEGER`, `REAL`, `TEXT` |  | Variable: kind (default LENGTH). |
| `value` | string or number |  | Variable: default value expression. |
| `range` | array of string |  | Variable: [min, max] expressions. |

#### config_edit_input

Rename a configuration input or change a configuration variable's default and range (edits the document (one undoable history entry)).

`name` renames the input as its ⋯ › Rename: the shown name only ("size (#len)"); a configuration variable keeps its FeatureScript id, so its `#id` uses keep working, in Part Studios and Assemblies (live 2458). Changing the id is config_edit_ids. `value` / `range`: a variable's default and range (Edit definition…).

Examples:

```json
{"input": "Size", "name": "Length class"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input id or name. |
| `name` | string |  | New name. |
| `value` | string or number |  | Variable input: new default. |
| `range` | array of string |  | Variable input: new [min, max] expressions (with `value`). |

#### config_delete_input

Delete a configuration input and what it configures (edits the document (one undoable history entry); deletes or overwrites).

Examples:

```json
{"input": "Size"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input id or name. |

#### config_add_option

Add a configuration to a List input (edits the document (one undoable history entry)).

Returns its id as `option`. Configured parameters take the default configuration's value in it until set with config_set_value.

Examples:

```json
{"input": "Size", "name": "Large"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | List input id or name. |
| `name` | string | required | Configuration name (e.g. "Large"). |

#### config_edit_option

Rename or delete a configuration of a List input (edits the document (one undoable history entry)).

A List keeps at least one configuration. The row menu's Set as default, Move up / down and Duplicate row (one edit each) work in Part Studios and Variable Studios.

Examples:

```json
{"input": "Size", "option": "Large", "name": "XL"}
{"input": "Size", "option": "XL", "delete": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | List input id or name. |
| `option` | string | required | Configuration id or name. |
| `name` | string |  | New name. |
| `delete` | boolean |  | Delete it. |
| `set_default` | boolean |  | Set as default. |
| `move` | one of -1, 1 |  | Move up (-1) / down (1). |
| `duplicate` | boolean |  | Duplicate row under it, with its values ("Copy of <name>" in a Part Studio or an assembly, "<name> copy" in a Variable Studio). |

#### config_configure

Make a parameter (or suppression) of a feature, assembly instance or mate, or a Variable Studio cell, configured by an input (edits the document (one undoable history entry)).

Every configuration starts with the current value; then set values with config_set_value. Part Studio: `feature` and `param`, a parameter id of the feature (see feature_schema) or "suppressed" (Configure suppression). Assembly: `instance` with `param` "suppressed"; `mate` with "suppressed", "offset", "offset_x", "offset_y", "offset_z", "rotation" or "flip_primary"; `pattern` with "suppressed", "distance", "count", "distance2", "count2" (a linear pattern's second direction) or "angle" (circular); `connector` (an assembly mate connector) with "suppressed", "realign", "move", "translation_x", "translation_y", "translation_z", "rotation_axis", "rotation", "flip_primary" or "reorient_secondary". Variable Studio: `variable` and `field` (the cell's Configure with <input>; a configuration Variable `input` is the Value's "Set to #<input>"), or `unconfigure`.

Examples:

```json
{"feature": "Extrude 1", "param": "depth", "input": "Size"}
{"feature": "Fillet 1", "param": "suppressed", "input": "Lite"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `feature` | string |  | Feature id or name (Part Studio). |
| `instance` | string |  | Instance id or name (Assembly). |
| `mate` | string |  | Mate id or name (Assembly). |
| `pattern` | string |  | Linear or circular pattern name (Assembly). |
| `connector` | string |  | Assembly mate connector name (Assembly). |
| `variable` | string |  | Variable name (Variable Studio). |
| `field` | one of `value`, `description` |  | Variable Studio: the Value (default) or Description cell. |
| `param` | string |  | Parameter id, or "suppressed" (Part Studio, Assembly; required there). |
| `input` | string |  | List or Checkbox input id or name (required, except to unconfigure). |
| `unconfigure` | boolean |  | Unconfigure: a Part Studio feature's `param` (the dialog's configure mode, clicking the configured field again; the feature keeps its own value) or a Variable Studio cell (its Unconfigure). |

#### config_set_value

Set a configured parameter's value in one configuration (edits the document (one undoable history entry)).

`configuration` is the List configuration's id or name, or true/false for a Checkbox. `value` uses the feature parameter's JSON form ("40 mm", an enum id, true/false...).

Examples:

```json
{"feature": "Extrude 1", "param": "depth", "configuration": "Large", "value": "40 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `feature` | string |  | Feature id or name (Part Studio). |
| `instance` | string |  | Instance id or name (Assembly). |
| `mate` | string |  | Mate id or name (Assembly). |
| `pattern` | string |  | Linear or circular pattern name (Assembly). |
| `connector` | string |  | Assembly mate connector name (Assembly). |
| `variable` | string |  | Variable name (Variable Studio). |
| `field` | one of `value`, `description` |  | Variable Studio: the Value (default) or Description cell. |
| `param` | string |  | Parameter id, or "suppressed" (see config_configure; Part Studio, Assembly). |
| `configuration` | string or boolean | required | Configuration id/name, or true/false. |
| `value` | any | required | The value. |

#### config_activate

Choose the configuration the Part Studio shows (the Configurations box).

Sets the active value of configuration inputs; later regenerations, queries, renders, exports and feature edits use it (feature_edit then edits that configuration's configured values). A Variable Studio's shown configuration is saved with it (one edit per input changed, "Change configuration"). `values` maps each input (id or name) to a List configuration (id or name), true/false for a Checkbox, or an expression for a configuration Variable ("40 mm"). Inputs not given keep their current value; `reset: true` returns every input to its default first. View state: no history entry, as in the app.

Examples:

```json
{"values": {"Size": "Large"}}
{"reset": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `values` | object |  | Input -> value. |
| `reset` | boolean |  | Start from the default configuration. |
| `remember` | boolean |  | Part Studio, assembly: the app shows these values too, now if it has the document open and each time it opens it (as a choice in its Configurations box; not written into the document). |

#### config_copy_inputs

Copy configuration inputs from another Part Studio, an Assembly or a Variable Studio (edits the document (one undoable history entry)).

Copy input / Copy all inputs in `from` (a Part Studio, or an Assembly's Copy all inputs), then Paste inputs in this Part Studio: the inputs whose ids this Part Studio doesn't have yet (with their options and visibility conditions; conditions on inputs not pasted are repaired). Inputs with the same id can then drive Derived features (config_propagate). A Variable Studio pastes into its own panel (`tab`) and can be `from`.

Examples:

```json
{"from": "Part Studio 1", "tab": "Part Studio 2"}
{"from": "Assembly 1", "tab": "Part Studio 1"}
{"from": "Part Studio 1", "tab": "Part Studio 2", "inputs": ["Size"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `from` | string | required | Part Studio or Assembly to copy from. |
| `inputs` | array of string |  | Input ids or names (default all). |

#### config_duplicate_input

Assembly input ⋯ › Copy input: a copy of the input (edits the document (one undoable history entry)).

The Assembly's Configuration panel, input ⋯ › Copy input: a copy "<name> copy" of `input` (new ids, the same options) after the others. One edit ("Copy configuration input"). In a Part Studio, Copy input copies to the clipboard: use config_copy_inputs.

Examples:

```json
{"tab": "Assembly 1", "input": "Configuration"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input id or name. |

#### config_propagate

Input propagation: drive Derived features' configuration from this Part Studio's input (edits the document (one undoable history entry)).

Input propagation…: for a List or Checkbox `input`, the Derived features whose source has an input with the same id and kind take each option's same option (a configured column per feature). `features` limits it (default all candidates). On an Assembly: the instances whose source Part Studio or assembly has an input with the same id and kind follow the assembly's input (`instances` limits it). The reply lists the candidates and which are propagated.

Examples:

```json
{"input": "Size"}
{"input": "Size", "features": ["Derived 1"]}
{"tab": "Assembly 1", "input": "Size", "instances": ["Part 1 <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input id or name. |
| `features` | array of string |  | Part Studios: Derived features (ids or names). |
| `instances` | array of string |  | Assemblies: instances (ids or names). |

#### config_edit_ids

Edit FeatureScript IDs of a configuration input and its options (edits the document (one undoable history entry)).

Edit FeatureScript IDs… (Part Studios and Variable Studios; an Assembly has none, as live): the input's id and, for a List, its options' ids (`options`: {current option id or name: new id}); configured values follow. As live's "Break references and change ID", expressions using a variable's old `#id` aren't rewritten: they fail as undefined until changed (live 2458).

Examples:

```json
{"input": "Size", "id": "size", "options": {"Large": "large"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input id or name. |
| `id` | string |  | New input id. |
| `options` | object |  | Option renames: {option: new id}. |

#### config_visibility

Set an input's visibility conditions (edits the document (one undoable history entry)).

Visibility conditions…: when the input shows and which List options do. `visibility` is {"conditions": [{"input": id, "test": {"Is": [option ids or "true"/"false"]} | {"Between": [a, b]}}], "option_rules": [{"show": {"Options": [ids]} | {"Range": [a, b]}, "always": bool, "conditions": [...]}]}; null: always shown. config_list shows each input's `visible_when`.

Examples:

```json
{"input": "Hole size", "visibility": {"conditions": [{"input": "With_holes", "test": {"Is": ["true"]}}], "option_rules": []}}
{"input": "Hole size", "visibility": null}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input id or name. |
| `visibility` | object or null |  | The conditions; omitted or null: always shown. |

#### config_reorder_inputs

Move a configuration input onto another's place (edits the document (one undoable history entry)).

Examples:

```json
{"input": "Lite", "to": "Size"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the first Part Studio. |
| `input` | string | required | Input to move. |
| `to` | string | required | Input whose place it takes. |

### assembly

#### assembly_insert

Insert a part (or a whole Part Studio, or a subassembly) into an Assembly (edits the document (one undoable history entry)).

The Insert dialog. Inserting the same item again offsets the new instance along X so they don't overlap. `document` + `version` insert from another document at a named version (the dialog's Other documents: a part, a whole Part Studio, or an Assembly as one subassembly, "Versioned … from other document"); `document` + `part_number` (+ `revision`) one of its released items at the version it was released at (View released items). Returns the instance id; place it with mates or assembly_transform.

Examples:

```json
{"source": "Part Studio 1", "part": "Part 1"}
{"source": "Part Studio 1"}
{"source": "Bracket", "configuration": {"Size": "Large"}}
{"document": "/path/to/library.noshape", "part_number": "PRT-0042", "revision": "B"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `source` | string |  | Part Studio or Assembly tab (name or id) to insert from (in `document` when given); required but with `part_number`. |
| `part` | string |  | A part of that Part Studio (`body:…` id or part name); default: the whole Part Studio. |
| `rigid` | boolean |  | The whole Part Studio (no `part`): true (default) as one instance (the dialog's "Insert entire Part Studio as rigid"); false each of its parts as an instance of its own, as the dialog does with that off; the reply lists them in `inserted`. |
| `sketch` | string |  | A sketch of that Part Studio (feature id or name): the Insert dialog's sketches. |
| `configuration` | object or string |  | Configuration of the source: {input id: value}, or the Insert dialog's "default" (Reset to default) / "last_viewed" (Set to last viewed: the configuration the source shows; not with `document`). |
| `document` | string |  | Another .noshape document to insert from (with `version`). |
| `version` | string |  | With `document`: the name of one of its versions (the dialog lists named versions). |
| `part_number` | string |  | With `document`: View released items: its released part or assembly with this part number, inserted at the version it was released at (no `source` / `part` / `version`). |
| `revision` | string |  | With `part_number`: the revision (default the newest released one; obsoleted ones are not offered). |

#### assembly_list

An assembly's instances, mates and degrees of freedom.

Solves the assembly and lists the instances (id, name, source, placement: translation in workspace units and rotation quaternion xyzw, fixed/hidden/suppressed, remaining DOF, `error` when its row is red, e.g. "Failed to resolve instance."), every part occurrence with nested ones (path "Sub <1> > Part 1 <1>", where its Part Studio coordinates are in the assembly), the Mate features list's mates (id, name, type, ok, error message; a Replicate's or part pattern's mates are its `patterns` entry's `mates`) and the mate relations (id, name, type, mates, ratio, reverse, suppressed, ok / inactive / message).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |

#### assembly_entities

An instance's faces, edges or vertices, in assembly (world) coordinates, with ids for mates.

Like query_entities for one instance: ids, surface/curve type, centroid/midpoint, normal, axis and radius, all placed where the instance is in the assembly. The same filters, in assembly coordinates: `surface`, `curve`, `normal`, `direction`, `near` (closest first) and `at` (the closest entity to each point, in order).

Examples:

```json
{"instance": "Part 1 <1>", "kind": "faces", "surface": "cylinder"}
{"instance": "Bracket <1>", "kind": "faces", "at": [[0, 0, 5], [30, 8.8, 9]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name; a part inside a subassembly by its path ("Sub <1> > Part 1 <1>"), a subassembly for all its parts. |
| `kind` | one of `faces`, `edges`, `vertices` | required | Which entities. |
| `surface` | string |  | Faces: only this surface type (plane, cylinder, ...). |
| `curve` | one of `line`, `circle`, `other` |  | Edges: only this curve type. |
| `normal` | array of number |  | Faces: outward normal in assembly coordinates. |
| `direction` | array of number |  | Edges: lines parallel to this direction (either way) or circles around it, within 1°. |
| `near` | array of number or string |  | Sort by distance from this point (assembly coordinates, workspace units). |
| `at` | array of array of number or string |  | Points: the closest entity to each, in order (replaces `near` / `limit`). |
| `limit` | integer |  | At most this many (default 200). |

#### assembly_connectors

The implicit mate connector points on an instance's face, edge or vertex.

The points Onshape offers while hovering an entity (centroid, vertices, edge midpoints, circle centers, cylinder axis ends...), each with its world position and Z axis, ready to pass as a mate connector.

Examples:

```json
{"instance": "Part 1 <1>", "entity": "face:…"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name; a part inside a subassembly by its path ("Sub <1> > Part 1 <1>"). |
| `entity` | string | required | Face, edge or vertex id from assembly_entities. |

#### assembly_mate

Add or edit a mate between mate connectors (Fastened, Revolute, Slider, Planar, Cylindrical, Pin slot, Ball, Parallel, Tangent, Width) (edits the document (one undoable history entry)).

The mate dialog: picks two connectors, solves the mate (the first connector's instance moves to the second, as in Onshape), and commits. A mate connector: {"instance": instance id or name (a part inside a subassembly by its path, "Sub <1> > Part 1 <1>"), "entity": a face/edge/vertex id of that instance (from assembly_entities), "inference": where on it (center, centroid, midpoint, vertex (an edge's start), vertex_end (its end), top_axis, mid_axis, bottom_axis, origin; default: the entity's first implicit point, its centroid or center)}, or a candidate from assembly_connectors {"instance", "reference", "align"}, or {"origin": true} for the assembly origin, or {"connector": an assembly mate connector id or name}. Optional "flip": true flips that connector's primary axis, "reorient": 0–3 quarter turns of its secondary axis, "move": {"x", "y", "z", "rotation_axis": "x"|"y"|"z", "rotation"} moves it (the mate dialog's connector Move; expressions). Offsets are expressions ("5 mm", "90 deg").

Examples:

```json
{"type": "fastened", "a": {"instance": "Base <1>", "entity": "face:…"}, "b": {"origin": true}}
{"type": "revolute", "a": {"instance": "Pin <1>", "entity": "face:…"}, "b": {"instance": "Base <1>", "entity": "face:…"}}
{"mate": "Revolute 1", "limits": {"rz": {"min": "-30 deg", "max": "45 deg"}}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `mate` | string |  | Edit this existing mate (id `mate:…` or name), as its Edit… dialog: fields not given keep their values. Without it a new mate is added (`type`, `a`, `b` required). |
| `type` | one of `fastened`, `revolute`, `slider`, `planar`, `cylindrical`, `pinslot`, `ball`, `parallel`, `tangent`, `width` |  | Mate type. |
| `a` | object |  | First connector (its instance moves). Width: the first tab connector. |
| `b` | object |  | Second connector. Width: the first width connector. Tangent: may be left out, the mate is then made in error ("Tangent mate needs two entities."), as ✓ after one pick. |
| `c` | object |  | Width: the second width connector. |
| `d` | object |  | Width: the second tab connector (optional). |
| `name` | string |  | Name (default "Fastened 1", ...). |
| `flip_primary` | boolean |  | Flip primary axis: true flips it, as the dialog's button (Onshape's primaryAxisAlignment; default: keep the moving instance's current orientation, like the dialog). |
| `reorient_secondary` | integer |  | Reorient secondary axis: quarter turns about the primary axis (the dialog's button clicks, 0-3). |
| `offset` | object |  | Offset: {"x", "y", "z": length, "rotation": angle} expressions where the mate type allows them. |
| `rotation_axis` | one of `x`, `y`, `z` |  | Axis of the rotation offset (a new mate's: x, as the dialog's "Rotate about X"). |
| `limits` | object |  | Limits: {"<axis>": {"min": expr, "max": expr}} for the mate type's axes (Revolute rz; Slider z; Cylindrical z, rz; Pin slot x, rz; Planar x, y, rz; Parallel x, y, z, rz; Ball cone). |
| `tangent_propagation` | boolean |  | Tangent mates: Tangent propagation. |
| `solve_all` | boolean |  | Solve every mate (the dialog's Solve) instead of only moving this mate's first instance. |
| `reset` | boolean |  | With `mate`: the mate menu's Reset, its degrees of freedom back to 0 ("Reset : <mate>"; not Fastened, Tangent or Width). |
| `apply_limit` | object |  | With `mate`: the mate menu's Apply limit position ▸ Min / Max <axis> limit: the mate moved to that limit, the others as they are ("Apply limit position : <mate>"); `message` is live's toast ("Min Z angle limit has been applied to Revolute 1"). `axis` defaults to the mate's first limited one. |

#### assembly_snap

Snap mode: move an instance's connector onto another's and fasten them (edits the document (one undoable history entry)).

Snap mode (Shift+S): a mate connector on each of two instances; the first one's instance moves its connector onto the second, the frames aligned (not flipped: top face onto top face sinks it in, the tops flush), (the second moves when the first is fixed and it isn't), and a Fastened mate joins them. One edit ("Insert : Fastened (snap)"). Refused as the app refuses: the same instance, both instances fixed. A mate connector: {"instance": instance id or name (a part inside a subassembly by its path, "Sub <1> > Part 1 <1>"), "entity": a face/edge/vertex id of that instance (from assembly_entities), "inference": where on it (center, centroid, midpoint, vertex (an edge's start), vertex_end (its end), top_axis, mid_axis, bottom_axis, origin; default: the entity's first implicit point, its centroid or center)}, or a candidate from assembly_connectors {"instance", "reference", "align"}, or {"origin": true} for the assembly origin, or {"connector": an assembly mate connector id or name}. Optional "flip": true flips that connector's primary axis, "reorient": 0–3 quarter turns of its secondary axis, "move": {"x", "y", "z", "rotation_axis": "x"|"y"|"z", "rotation"} moves it (the mate dialog's connector Move; expressions).

Examples:

```json
{"a": {"instance": "Bolt <1>", "entity": "face:…"}, "b": {"instance": "Base <1>", "entity": "face:…"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `a` | object | required | The connector on the instance to move. |
| `b` | object | required | The connector to snap onto. |

#### assembly_transform

Move an instance to a placement (edits the document (one undoable history entry)).

Sets the instance's translation (workspace units) and optional rotation (axis + angle) as when dragging it or using Transform; mates then pull mated instances.

Examples:

```json
{"instance": "Part 1 <2>", "translation": ["50 mm", 0, 0]}
{"instance": "Part 1 <2>", "translation": [0, 0, 0], "axis": [0, 0, 1], "angle": "90 deg"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name; an instance of a flexible subassembly instance by its path, "Sub <1> > Part 1 <1>", at any depth through flexible subassemblies (placed in this assembly, one place per occurrence, the subassemblies untouched). |
| `translation` | array of number or string | required | [x, y, z]. |
| `axis` | array of number |  | Rotation axis. |
| `angle` | number or string |  | Rotation angle ("90 deg"). |
| `also` | array of object |  | More instances moved in the same edit and solved once, as live's occurrence transforms of several: a flexible subassembly's instances placed together, its mates not pulling one back toward the others' old places. |

#### assembly_set_state

Fix/unfix, hide/show or suppress/unsuppress instances (edits the document (one undoable history entry)).

Examples:

```json
{"instances": ["Base <1>"], "fixed": true}
{"instances": ["Cover <1>"], "hidden": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names; an instance inside a subassembly instance by its path, "Sub <1>/Part 1 <1>" (fixed and hidden only: kept on this assembly). |
| `fixed` | boolean |  | Fix or unfix. |
| `hidden` | boolean |  | Hide or show. |
| `suppressed` | boolean |  | Suppress or unsuppress. |
| `state` | one of `fixed`, `unfixed`, `hidden`, `shown`, `suppressed`, `unsuppressed` |  | One of the above by name (instead of its boolean). |

#### assembly_delete

Delete instances, mates or other assembly features (edits the document (one undoable history entry); deletes or overwrites).

Examples:

```json
{"instances": ["Part 1 <3>"]}
{"mates": ["Fastened 2"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string |  | Instance ids or names. |
| `mates` | array of string |  | Mate, relation, group, mate connector or pattern ids or names (a pattern takes its instances with it). |

#### assembly_measure

Measure entities in an assembly (lengths, areas, radii, distances, angles).

The Measure tool in an assembly: one entity gives its length / area / radius...; two give the minimum distance (with dx, dy, dz) and the angle between them, where the parts sit. The assembly's mate connectors in `connectors` are measured from their origins. Values in workspace units.

Examples:

```json
{"entities": [{"instance": "Part 1 <1>", "entity": "face:…"}, {"instance": "Part 1 <2>", "entity": "face:…"}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `entities` | array of object |  | Picks: {"instance": name, id or "Sub <1> > Part 1 <1>", "entity": a face / edge / vertex id (assembly_entities)}. |
| `connectors` | array of string |  | Mate connectors of the assembly, by name or id. |

#### assembly_mass_properties

Mass and section properties of an assembly or some of its instances.

Volume, surface area, and with a material (or density, or a mass override) on every part: mass, center of mass and inertia about the center of mass, as the Mass and section properties tool shows them. Parts' and subassemblies' mass overrides count; the whole assembly's own override replaces its mass (`mass_overridden`). Lengths in workspace units.

Examples:

```json
{}
{"instances": ["Part 1 <1>"]}
{"variance": true}
{"faces": [{"instance": "Part 1 <1>", "entity": "face:…"}], "reference": {"origin": true}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string |  | Top-level instances (name or id); default the whole assembly. |
| `faces` | array of object |  | The Face tab: planar, coplanar faces [{instance, entity}] (an instance by name, id or "Sub <1> > Part <1>" path; a face id from assembly_entities); replies their surface area, perimeter, area moments Lxx / Lxy / Lyy and polar moment Lzz (length⁴) instead of the instances' values. |
| `reference` | object |  | A mate connector, as assembly_mate's ends: inertia (and the Face tab's moments) about its origin, in its axes. |
| `variance` | boolean |  | Show calculation variance (instances): `variance` holds each value's ± bound (none for an overridden mass). |

#### assembly_update_references

Update references to other documents' versions (the Reference manager) (edits the document (one undoable history entry)).

The toolbar's Update all references and an instance's Change to version…: every instance (or `instances`) referencing another document's version moves to its latest named version, or to `version` (the dialog's Selective update; `document` picks one referenced document by file name). This document's own parts and subassemblies: assembly_change_to_version. One edit per reference ("Update to V2"). A linked assembly whose own references are out of date is brought up to date too: its document gets a new version, the innermost first (`versions_made`).

Examples:

```json
{}
{"document": "library", "version": "V1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string |  | Only these instances (Change to version…), names or ids. |
| `document` | string |  | Only this referenced document (file name, with or without .noshape). |
| `version` | string |  | A named version to move to (default: each document's latest). |

#### assembly_properties

An assembly's Properties (its top row's Properties…, Tab › Properties…) (edits the document (one undoable history entry)).

Without fields, replies with the assembly's properties. Name (the tab's), description, part number, revision, Subassembly BOM behavior, a mass override (kg), vendor, project, product line, titles, Not revision managed, Exclude from all BOMs, Unit of measure and custom properties; State is set by releases. Fields not given keep their value; an empty text clears it. One edit ("Properties : <name>"). In a version (history_view) they are the version's own: name, part_number, revision, mass_override and not_revision_managed can't be edited there; the others are kept with the version, not written into the workspace.

Examples:

```json
{}
{"part_number": "FR-1", "bom_behavior": "Show Assembly only"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `name` | string |  | Name (the tab's). |
| `description` | string |  | Description. |
| `part_number` | string |  | Part number. |
| `revision` | string |  | Revision. |
| `bom_behavior` | one of `Show Assembly and components`, `Show Assembly only`, `Show components only` |  | Subassembly BOM behavior. |
| `mass_override` | number or null |  | Mass override in kg (null: computed). |
| `vendor` | string |  | Vendor. |
| `project` | string |  | Project. |
| `product_line` | string |  | Product line. |
| `title1` | string |  | Title 1. |
| `title2` | string |  | Title 2. |
| `title3` | string |  | Title 3. |
| `not_revision_managed` | boolean |  | Not revision managed. |
| `exclude_from_bom` | boolean |  | Exclude from all BOMs. |
| `unit_of_measure` | one of `No value`, `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard`, `Gram`, `Kilogram`, `Ounce`, `Pound`, `Liter`, `Gallon`, `Each`, `Fluid ounce`, `Milliliter`, `Centiliter`, `Package` |  | Unit of measure. |
| `custom` | object |  | Custom properties: name → value ("" or null clears); company_custom_properties defines them. |

#### assembly_linked_part_properties

Properties… of an instance of another document's part (at a version) (edits the document (one undoable history entry)).

Without fields, replies with the part's properties at the version the instance uses. Description, part number, revision, vendor, project, product line, titles, Exclude from all BOMs, Unit of measure and custom properties are saved into that version of the other document (every instance of it at that version shows them; its workspace keeps its own); Name, Not revision managed and the mass are greyed in the dialog and can't be set here. State is set by releases.

Examples:

```json
{"instance": "Part 1 <1>"}
{"instance": "Part 1 <1>", "part_number": "BRK-200", "vendor": "Acme"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | An instance of another document's part, id or name. |
| `description` | string |  | Description. |
| `part_number` | string |  | Part number. |
| `revision` | string |  | Revision. |
| `vendor` | string |  | Vendor. |
| `project` | string |  | Project. |
| `product_line` | string |  | Product line. |
| `title1` | string |  | Title 1. |
| `title2` | string |  | Title 2. |
| `title3` | string |  | Title 3. |
| `exclude_from_bom` | boolean |  | Exclude from all BOMs. |
| `unit_of_measure` | one of `No value`, `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard`, `Gram`, `Kilogram`, `Ounce`, `Pound`, `Liter`, `Gallon`, `Each`, `Fluid ounce`, `Milliliter`, `Centiliter`, `Package` |  | Unit of measure. |
| `custom` | object |  | Custom properties: name → value ("" or null clears); company_custom_properties defines them. |

#### assembly_linked_assembly_properties

Properties… of an instance of another document's assembly (at a version) (edits the document (one undoable history entry)).

Without fields, replies with the assembly's properties at the version the instance uses. Description, part number, revision, Subassembly BOM behavior, vendor, project, product line, titles, Exclude from all BOMs, Unit of measure and custom properties are saved into that version of the other document (every use of the version shows them; its workspace doesn't, and Undo doesn't take them back); Name, Not revision managed and the mass override stay as the version has them.

Examples:

```json
{"instance": "Assembly 1 <1>"}
{"instance": "Assembly 1 <1>", "description": "Gearbox, bought in"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | An instance of another document's assembly, id or name. |
| `description` | string |  | Description. |
| `part_number` | string |  | Part number. |
| `revision` | string |  | Revision. |
| `bom_behavior` | one of `Show Assembly and components`, `Show Assembly only`, `Show components only` |  | Subassembly BOM behavior. |
| `vendor` | string |  | Vendor. |
| `project` | string |  | Project. |
| `product_line` | string |  | Product line. |
| `title1` | string |  | Title 1. |
| `title2` | string |  | Title 2. |
| `title3` | string |  | Title 3. |
| `exclude_from_bom` | boolean |  | Exclude from all BOMs. |
| `unit_of_measure` | one of `No value`, `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard`, `Gram`, `Kilogram`, `Ounce`, `Pound`, `Liter`, `Gallon`, `Each`, `Fluid ounce`, `Milliliter`, `Centiliter`, `Package` |  | Unit of measure. |
| `custom` | object |  | Custom properties: name → value ("" or null clears); company_custom_properties defines them. |

#### assembly_pin_reference

Pin reference / Unpin reference of an instance of another document's version (edits the document (one undoable history entry)).

The instance menu's Pin reference: the instance stays on its version when references are updated (update_references and the Reference manager leave it), its row shows the pinned icon, and Edit in context isn't offered; `pinned: false` is Unpin reference. One edit ("Pin reference" / "Unpin reference").

Examples:

```json
{"instance": "Part 1 <1>"}
{"instance": "Part 1 <1>", "pinned": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | An instance of another document's version, id or name. |
| `pinned` | boolean |  | false: Unpin reference (default true). |

#### assembly_derived_mirror

A "<assembly>-Mirrored" assembly's Derived mirror: its Mirror strategy per part (edits the document (one undoable history entry)).

The "Derived mirror" node a Mirror's Derived subassembly makes (its dialog: Assembly to mirror, Mirror strategy…): the source assembly's instances mirrored in its XY plane. Without `strategy`, replies with the node's source and rows. `strategy`: per source part instance {"instance", "action", "placement"}, as assembly_pattern's: `transform` places the same part by `placement`, `derived` uses its Part Studio's "<Part Studio>-Mirrored" part (made when missing: "Create mirrored Part Studio"). One edit ("Edit : Derived mirror").

Examples:

```json
{"tab": "Assembly 1-Mirrored"}
{"tab": "Assembly 1-Mirrored", "strategy": [{"instance": "Plate <1>", "action": "derived"}, {"instance": "Pin <1>", "placement": "origin_xy"}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `node` | string |  | The Derived mirror instance (default: the assembly's one). |
| `strategy` | array of object |  | Rows by the source assembly's part instances (ids or names); rows left out keep theirs. |

#### assembly_pattern

Pattern instances: linear, circular, mirror, part pattern or replicate (edits the document (one undoable history entry)).

The Linear / Circular pattern, Mirror, Part pattern and Replicate dialogs. Linear copies the seeds along a direction (an edge, a face's normal or a mate connector's Z axis), optionally in a second direction; circular copies them about an axis; mirror copies them across a plane. Part pattern re-creates the seed's mate on every copy of its target made by a Part Studio pattern; replicate re-creates it on all matching geometry (every hole of the same size). Give `edit` to change an existing pattern: fields left out keep their values. One edit ("Insert : Linear pattern 1").

Examples:

```json
{"kind": "circular", "seeds": ["Bolt <1>"], "direction": {"instance": "Base <1>", "entity": "edge:…"}, "count": 6}
{"kind": "mirror", "seeds": ["Bracket <1>"], "direction": {"instance": "Base <1>", "entity": "face:…"}, "strategy": [{"instance": "Bracket <1>", "action": "derived"}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `kind` | one of `linear`, `circular`, `mirror`, `part_pattern`, `replicate` |  | Pattern type (required for a new pattern). |
| `seeds` | array of string |  | Instances to pattern (ids or names); replicate: the first is the matched mate's, the others follow it through their mates to it (a bolt and its washer); a part pattern uses the first. |
| `direction` | object |  | Linear: the direction; circular: the axis; mirror: the plane. A mate connector, as in assembly_mate (an edge, a face or {"connector": ...}). |
| `distance` | string or number |  | Linear: the spacing (default 25 mm); circular: the angle (default 360 deg). |
| `count` | integer or string |  | Instance count, the seed included, 1 to 2500 (default 2): a number, or an expression in the variables of the assembly ("#n", "max(#n - 1, 1)"), which is kept and follows them. |
| `opposite` | boolean |  | Opposite direction. |
| `equal_spacing` | boolean |  | Linear: `distance` is the total; circular: spread over the angle (default true for circular). |
| `second` | object or boolean |  | Linear: a second direction {"direction": connector, "distance", "count", "opposite", "equal_spacing", "centered"} (distance and count are given and default as the first's); false removes it. |
| `third` | object or boolean |  | Linear, with a second direction: a third, as `second`; false removes it. |
| `centered` | boolean |  | Linear / circular: the seed in the middle, `count` instances (the seed included) each way. |
| `handed` | boolean |  | Mirror: every seed's Mirror action Derived (shorthand for `strategy`). |
| `strategy` | array of object |  | Mirror: the Mirror strategy table, per seed {"instance", "action", "placement"}. `transform` (default) places a rigid copy of the part; `derived` uses its opposite-handed version from the Part Studio's "<Part Studio>-Mirrored" Part Studio, and a subassembly's "<assembly>-Mirrored" assembly (a "Derived mirror" of its instances, assembly_derived_mirror; either made when missing: one more edit, "Create mirrored Part Studio", in the folder "Mirrored parts and assemblies"). `placement` (Derived): auto (default) or the bounding box / origin plane the copy is placed by. Seeds left out keep their row (a new pattern: transform, auto). |
| `mate` | string |  | Part pattern / replicate: the seed's mate to follow (default: the seed's only mate). |
| `scope` | one of `faces_in_parts`, `faces_in_features`, `individual_faces`, `edges_on_plane`, `edges_on_face`, `individual_edges` |  | Replicate: where to match (default: faces_in_parts, or edges_on_face when the seed mate is on an edge). |
| `scope_refs` | array of object |  | Replicate: "Parts to find match in": [{"instance": id or name, "entity": a face / edge id (none: the whole part)}]. |
| `name` | string |  | Pattern name (default "Linear pattern 1"...). |
| `edit` | string |  | An existing pattern to edit (id or name). |

#### assembly_dissolve_pattern

Dissolve a pattern: its instances and mates become regular ones (edits the document (one undoable history entry)).

The pattern's context menu › Dissolve pattern. One edit ("Dissolve pattern").

Examples:

```json
{"pattern": "Circular pattern 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `pattern` | string | required | Pattern id or name. |

#### assembly_bom

The Bill of Materials of an Assembly.

The BOM table with the assembly's columns and type (flattened or structured), as the BOM panel shows it; `csv` writes it the way ⋯ › Export to CSV does. `type`, `columns`, `show_excluded` and `show_top_level` override the stored table settings for this call only; assembly_bom_settings changes them.

Examples:

```json
{}
{"type": "structured", "csv": "/tmp/bom.csv"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `type` | one of `flattened`, `structured` |  | BOM type. |
| `columns` | array of string |  | Columns by name ("Item", "Quantity", "Part number", "Material", "Mass"...). |
| `show_excluded` | boolean |  | Show excluded and suppressed items. |
| `show_top_level` | boolean |  | Show the top level assembly row. |
| `csv` | string |  | Write the table to this CSV file. |
| `copy` | boolean |  | Copy table (the BOM's ⋯ menu): `copied` is the text it puts on the clipboard (tab-separated rows), with its toast message. |

#### assembly_bom_settings

Change the BOM table's type and columns (edits the document (one undoable history entry)).

The BOM panel's settings: BOM type, the columns (Item stays first) and the ⋯ menu's Show excluded/suppressed and Show top level assembly row. Each change is its own edit, as in the panel ("BOM type", "Add column Material", "Move left"...).

Examples:

```json
{"type": "flattened", "columns": ["Item", "Quantity", "Part number", "Name"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `type` | one of `flattened`, `structured` |  | BOM type. |
| `columns` | array of string |  | The columns in order (Item is always first). |
| `show_excluded` | boolean |  | Show excluded and suppressed items. |
| `show_top_level` | boolean |  | Show the top level assembly row. |
| `suppress` | array of string |  | Suppress from this BOM: the rows of these instances of the assembly itself (not a subassembly's). |
| `unsuppress` | array of string |  | Unsuppress in this BOM: the rows of these instances. |

#### assembly_interference

Interference detection: overlaps between instances.

Analysis tools › Interference detection: the overlapping solid parts among the given top-level instances (default: all), with the overlap's volume and size. Parts of one Part Studio instance aren't checked against each other. A pair whose overlap can't be computed is listed in `not_computed` with the reason: only without such pairs does an empty `interferences` mean that nothing overlaps.

Examples:

```json
{}
{"instances": ["Bolt <1>", "Base <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string |  | Top-level instances (ids or names); default all. |
| `include_standard` | boolean |  | Include standard content (fasteners). |
| `top_only` | boolean |  | Show top level only: one row per pair of top-level instances. |

#### assembly_change_to_version

Change to version: instances show a version of this document (edits the document (one undoable history entry)).

Instance › Change to version… (the Reference manager): the `instances` (default all) that reference this document's workspace (parts, Part Studios, subassemblies) show version `version` instead ("Change to version : V1"); instances already showing a version of this document move to `version` ("Update to V1"). Versions: history_create_version. Sketch, mirrored and standard content instances are left alone.

Examples:

```json
{"version": "V1"}
{"version": "V2", "instances": ["Part 1 <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `version` | string | required | Version name. |
| `instances` | array of string |  | Instance ids or names (default all). |

#### assembly_group

Group instances so they move as one rigid body (edits the document (one undoable history entry)).

The Group dialog (one or more instances, or a pattern: a pattern's copy stands for its pattern, whose copies all join). Give `edit` to change an existing group's instances. One edit ("Insert : Group" / "Edit : Group").

Examples:

```json
{"instances": ["Cover <1>", "Screw <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names (two or more, or a pattern's copy). |
| `edit` | string |  | An existing group to edit (id or name). |

#### assembly_relation

Couple two mates: gear, rack and pinion, screw or linear relation (edits the document (one undoable history entry)).

The mate relation dialogs. Gear couples two revolute (or cylindrical) mates by `ratio`; rack and pinion a revolute and a slider by the distance per revolution; screw one cylindrical mate's rotation and translation (one mate); linear two sliders. The coupling is measured from the mates' current positions. One edit ("Insert : Gear relation").

Examples:

```json
{"type": "gear", "mates": ["Revolute 1", "Revolute 2"], "ratio": 2}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `type` | one of `gear`, `rack_and_pinion`, `screw`, `linear` | required | Relation type. |
| `mates` | array of string | required | The two mates (ids or names); screw: one cylindrical mate. A flexible subassembly's mate through its instances: "Sub <1> > Revolute 1" (listed as "inst:N > mate:M"). |
| `ratio` | string or number |  | Gear / linear: the ratio (default 1); rack and pinion / screw: the distance per revolution (default 25 mm). An expression in the assembly's variables (#name). |
| `reverse` | boolean |  | Reverse direction. |
| `edit` | string |  | An existing relation to edit (id or name). |

#### assembly_mate_connector

Create or edit an assembly mate connector (edits the document (one undoable history entry)).

The Mate connector dialog: a connector on an instance's geometry (or the assembly origin), moved with its instance; mates use it as {"connector": "mc:<id>" or its name}. One edit ("Insert : Mate connector 1").

Examples:

```json
{"on": {"instance": "Base <1>", "entity": "face:…", "inference": "center"}, "name": "Top center"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `on` | object |  | Origin entity (required for a new connector): a mate connector argument as in assembly_mate ({"instance", "entity", "inference"} or {"origin": true}). |
| `between` | object |  | Origin type Between entities: the origin is halfway between `on` and this entity (same instance). |
| `primary_axis` | object |  | Realign: the Z axis along this entity (face normal, edge direction). |
| `secondary_axis` | object |  | Realign: the X axis toward this entity's direction. |
| `flip_primary` | boolean |  | Flip primary axis. |
| `reorient` | integer |  | Reorient secondary axis: quarter turns about Z. |
| `offset` | object |  | Move: {"x", "y", "z": distances, "rotation": angle, "rotation_axis": "x" \| "y" \| "z" (default z)}, in the connector's frame. |
| `hidden` | boolean |  | Hide the connector. |
| `name` | string |  | Name (default "Mate connector 1"...). |
| `edit` | string |  | An existing assembly mate connector to edit (id or name). |

#### assembly_replace

Replace instances with another part, sketch, Part Studio or assembly (edits the document (one undoable history entry)).

Replace instances: each instance (with `all`, every instance of the same source) gets the new source and keeps its position and its mates' connectors (a connector whose geometry the replacement lacks makes its mate fail). The source: a Part Studio (whole, a `part` or a `sketch`) or an Assembly of this document, with `document` + `version` one of another document's named versions (the Replace dialog's Other documents) or + `part_number` (and `revision`) one of its released items (View released items), or with `component` Standard content. One edit per instance ("Replace instance : Part 2").

Examples:

```json
{"instance": "Bolt <1>", "source": "Part Studio 2", "part": "Long bolt"}
{"instance": "Bolt <1>", "document": "/path/to/library.noshape", "part_number": "PRT-0042"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string |  | Instance id or name. |
| `instances` | array of string |  | Several instances (ids or names), as the dialog's Instances to replace. |
| `source` | string |  | Part Studio or Assembly tab (name or id), in `document` when given; required but with `component`. |
| `component` | string |  | Standard content: the component (with `standard`, `category`, `class` when its name is ambiguous, and `size`, `length`). |
| `standard` | string |  | Standard content: the standard. |
| `category` | string |  | Standard content: the category. |
| `class` | string |  | Standard content: the class. |
| `size` | string |  | Standard content: the size (default its default). |
| `length` | string |  | Standard content: the length. |
| `part` | string |  | A part of that Part Studio (`body:…` id or part name); default: the whole Part Studio. |
| `sketch` | string |  | A sketch of that Part Studio (feature id or name). |
| `configuration` | object |  | Configuration of the source: {input id: value}. |
| `document` | string |  | Another .noshape document (with `version`). |
| `version` | string |  | With `document`: the name of one of its versions. |
| `part_number` | string |  | With `document`: View released items: its released part or assembly with this part number, at the version it was released at (no `source` / `part` / `version`). |
| `revision` | string |  | With `part_number`: the revision (default the newest released one). |
| `all` | boolean |  | Replace all instances of the same source. |

#### assembly_reorder

Reorder a mate, mate connector, relation or group in the list (drag and drop) (edits the document (one undoable history entry)).

Drags `feature` onto `before` in the Mate features list (rows of one kind among themselves, as the list allows). One edit ("Reorder").

Examples:

```json
{"feature": "Revolute 2", "before": "Fastened 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `feature` | string | required | The row to move: name or id. |
| `before` | string | required | The row it lands on (it goes before it): name or id. |

#### assembly_mate_value

Type a mate's value: the parts move so that degree of freedom reads it (edits the document (one undoable history entry)).

A mate's value box (while dragging, or its indicator's): the instances move so `dof` (rz, x, y or z, as the mate allows) reads `value` as Onshape shows it, the other mates enforced. One edit ("Move : <mate>").

Examples:

```json
{"mate": "Revolute 1", "dof": "rz", "value": "30 deg"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `mate` | string | required | Mate name or id. |
| `dof` | one of `rz`, `x`, `y`, `z` | required | The degree of freedom. |
| `value` | string or number | required | The value ("30 deg", "12 mm"; bare numbers in the document's units). |

#### assembly_rename

Rename an instance, mate, relation, group, pattern or mate connector (edits the document (one undoable history entry)).

Rename in the instance list. One edit ("Rename : <new name>").

Examples:

```json
{"instance": "Part 1 <1>", "name": "Base"}
{"feature": "Revolute 1", "name": "Hinge"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string |  | Instance id or name. |
| `feature` | string |  | Mate, relation, group, pattern or connector id or name. |
| `name` | string | required | The new name. |

#### assembly_set_feature_state

Suppress or unsuppress mates, relations, groups, patterns and mate connectors; show or hide mate connectors (edits the document (one undoable history entry)).

The list's Suppress / Unsuppress ("Suppress mate", "Suppress pattern", "Suppress mate connector"; a configured mate changes in the default configuration) and Hide / Show of mates, groups (their row menu's "Hide" / "Show") and mate connectors ("Hide mate connector"). Features already in the asked state are left alone.

Examples:

```json
{"features": ["Slider 1"], "suppressed": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `features` | array of string | required | Feature ids or names. |
| `suppressed` | boolean |  | Suppress or unsuppress. |
| `hidden` | boolean |  | Mates, groups and mate connectors: hide or show. |

#### assembly_named_position

Named positions: add, update, apply, duplicate, rename, reorder, delete, set a driving value (edits the document (one undoable history entry)).

The Named positions panel. `add` stores the current state ("Named position 1"...); `update` stores the current state in an existing position; `apply` moves the assembly to a position (its driving mates' values are imposed, the other mates stay); `set_value` sets a driving mate's value in a position (see assembly_named_position_drivers). Each action is one edit with the panel's text ("Insert : Named position 1", "Apply named position : Open"...).

Examples:

```json
{"action": "add", "name": "Open"}
{"action": "apply", "position": "Open"}
{"action": "set_sub", "position": "Named position 1", "instance": "Assembly 2 <1>", "sub_position": "Open"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `action` | one of `add`, `update`, `apply`, `duplicate`, `delete`, `rename`, `move_up`, `move_down`, `set_value`, `set_sub` | required | What to do. |
| `position` | string |  | The position: its name or 1-based row (all actions but add). |
| `name` | string |  | add: the new position's name; rename: the new name. |
| `mate` | string |  | set_value: the driving mate (id or name). |
| `dof` | one of `rz`, `tx`, `ty`, `tz` |  | set_value: the mate's value: rz = rotation about Z, tx / ty / tz = translation. |
| `value` | string or number |  | set_value: the value (angle or length expression). |
| `instance` | string |  | set_sub: a subassembly column (see assembly_add_to_named_positions): instance id or name. |
| `sub_position` | string |  | set_sub: one of that subassembly's own named positions. |

#### assembly_add_to_named_positions

Add a subassembly to named positions (instance menu) (edits the document (one undoable history entry)).

The subassembly instance menu's "Add to named positions…": the subassembly becomes a column of the Named positions table, where each position picks one of the subassembly's own named positions (assembly_named_position set_sub; applying the position locks the subassembly to it). With no named position yet, "Named position 1" is made from the current state. Returns the toast.

Examples:

```json
{"instance": "Assembly 2 <1>"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | The subassembly instance: id or name. |

#### assembly_named_position_drivers

Choose the mates (and their degrees of freedom) that drive named positions (edits the document (one undoable history entry)).

The Driving mate selector: each driver is a mate and one of its free values (revolute: rz; slider: tz; cylindrical: tz, rz; pin slot: tx, rz; planar: tx, ty, rz; parallel: tx, ty, tz, rz). Replaces the list. One edit ("Driving mate selector").

Examples:

```json
{"drivers": [{"mate": "Revolute 1", "dof": "rz"}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `drivers` | array of object | required | [{"mate": id or name, "dof": "rz" \| "tx" \| "ty" \| "tz"}] |

#### assembly_exploded_view

Exploded views: add, rename, duplicate or delete a view or a step, reorder steps (edits the document (one undoable history entry); deletes or overwrites).

The Exploded views panel: `add` creates "Explode N" (renamed to `name` if given); `rename` renames a view (or its `step`); `duplicate` copies a view after it ("<view> Copy 1", the row menu's Duplicate); `delete` deletes a view (or its `step`); `move` drags `step` to row `to` in the explode mode's step list ("Reorder : Explode steps"); `lines` (with `on`) is the view's Show all explode lines / Hide all explode lines (every step's lines; one edit with that name); `reset` is Reset starting position: the view starts from where the parts stood when it was added, after it from where they are now. Add steps with assembly_explode_step.

Examples:

```json
{"action": "add", "name": "Exploded 1"}
{"action": "move", "view": "Exploded 1", "step": 3, "to": 1}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `action` | one of `add`, `rename`, `duplicate`, `delete`, `move`, `lines`, `reset` | required | What to do. |
| `on` | boolean |  | lines: show (true) or hide (false) all explode lines. |
| `view` | string |  | The view: its name or 1-based row. |
| `step` | integer |  | A step of the view (1-based). |
| `name` | string |  | add / rename: the name. |
| `to` | integer |  | move: the step's new row (1-based). |

#### assembly_explode_step

Add or edit an explode step: move or rotate instances (edits the document (one undoable history entry)).

An explode step of a view: translate the instances `distance` along `direction`, or rotate them by `angle` about `direction` (through `pivot`, the picked connector's origin, or the instances' center). `direction` is a world vector [x, y, z] or a mate connector (its Z axis). One edit ("Edit : Explode step").

Examples:

```json
{"view": "Exploded 1", "instances": ["Cover <1>"], "direction": {"instance": "Cover <1>", "entity": "face:…"}, "distance": "40 mm"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `view` | string | required | The view: its name or 1-based row. |
| `instances` | array of string | required | Instance ids or names. |
| `direction` | array or object | required | Direction / rotation axis: [x, y, z] or a mate connector (see assembly_mate). |
| `flip` | boolean |  | The other way along the direction (or about the axis): the dialog's icon right of Direction. |
| `distance` | string or number |  | Translate by this distance. |
| `angle` | string or number |  | Rotate by this angle instead. |
| `pivot` | array of number |  | Rotation pivot [x, y, z] in document units. |
| `lines` | boolean |  | Show explode lines. |
| `line_entities` | array of object |  | The dialog's "Edges, vertices, or faces" the explode lines start from: [{"instance", "entity"}] (default the instances' centers; on edit, kept unless given). |
| `step` | integer |  | Edit this step (1-based) instead of adding one. |

#### assembly_animate

Animate a mate: the assembly at a step of the Animate dialog's run (not saved).

The mate context menu's Animate… dialog: the mate's degree of freedom `dof` runs from `start` to `end` in `steps` steps (defaults as the dialog fills them: the mate's limits, else 0 → 360 deg or 0 → 25 mm; 300 steps). Returns the chooser's degrees of freedom, the run's values and the instances' placements at step `frame` (value = start + (end − start)·frame/steps; Single playback stops on the last step, Loop and Reciprocate repeat these). Like the dialog, nothing is saved: the assembly goes back to its positions when the dialog closes.

Examples:

```json
{"mate": "Revolute 1", "frame": 75}
{"tab": "Assembly 1", "mate": "Cylindrical 1", "dof": "tz", "start": "0 mm", "end": "40 mm", "steps": 40, "frame": 10}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `mate` | string |  | The mate (id or name); default the first unsuppressed mate with degrees of freedom. |
| `dof` | one of `rz`, `tx`, `ty`, `tz` |  | The degree of freedom ("Select degree of freedom"): rz = rotation about Z, tx / ty / tz = translation; needed when the mate has several. |
| `start` | string or number |  | Start value (angle or length expression). |
| `end` | string or number |  | End value. |
| `steps` | integer |  | Steps. |
| `frame` | integer |  | The step to show (0 = start; default the last step, the end). |

#### assembly_display_state

Display states: add, apply, update, rename, remove (edits the document (one undoable history entry)).

The Display states panel: `add` saves which instances and mates are hidden now as a new state `name` ("Add display state : Front"); `apply` shows and hides them as the state says (instances added since keep theirs); `update` saves the current visibility into the state; `rename` to `name`; `remove`. One edit each with the panel's text.

Examples:

```json
{"action": "add", "name": "Pin hidden"}
{"action": "apply", "state": "Pin hidden"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `action` | one of `add`, `apply`, `update`, `rename`, `remove` | required | What to do. |
| `state` | string |  | The display state: its name or 1-based row (all actions but add). |
| `name` | string |  | add: the new state's name; rename: the new name. |

#### assembly_move_to_subassembly

Move instances to a new subassembly (edits the document (one undoable history entry)).

Move to new subassembly: a new Assembly tab holds the instances and the mates among them, and one instance of it takes their place. Patterns whose seeds and references all move go along with their copies.

Examples:

```json
{"instances": ["Wheel <1>", "Axle <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names. |

#### assembly_create_subassembly

Create an empty subassembly (edits the document (one undoable history entry)).

Create empty subassembly: a new, empty Assembly tab and an instance of it here.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |

#### assembly_dissolve_subassembly

Dissolve subassemblies into this assembly (edits the document (one undoable history entry)).

Dissolve subassembly: the subassembly's instances and mates move up into this assembly; its tab is emptied when nothing else uses it.

Examples:

```json
{"instances": ["Assembly 2 <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names. |

#### assembly_move_instance

Drag instances in the instance list: reorder, into a folder or a subassembly (edits the document (one undoable history entry)).

The instance list's drag and drop, one of: `before` (dropped on an instance row: placed above it, joining its folder; "end": the end of the list) → "Reorder instances"; `folder` (dropped on a folder row) → "Add to folder"; `subassembly` (dropped on a subassembly instance: they move into that subassembly, keeping their places, with the mates among them) → "Move to subassembly". Pattern and mirror copies don't move into a subassembly.

Examples:

```json
{"instances": ["Bolt <1>"], "before": "Base <1>"}
{"instances": ["Bolt <1>", "Bolt <2>"], "subassembly": "Fasteners <1>"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names. |
| `before` | string |  | Instance id or name to drop above, or "end". |
| `folder` | string |  | Folder id or name (assembly_list `folders`). |
| `subassembly` | string |  | Subassembly instance id or name. |

#### assembly_add_folder

Add instances or mate features to a new folder (edits the document (one undoable history entry)).

Add selection to folder… in the instance list or the Mate features list. Rename it with assembly_rename (`feature`: the folder), unpack it with assembly_unpack_folder.

Examples:

```json
{"instances": ["Bolt <1>", "Bolt <2>"], "name": "Fasteners"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string |  | Instance ids or names. |
| `features` | array of string |  | Mate, relation, group, pattern or connector ids or names. |
| `name` | string |  | Folder name. |

#### assembly_unpack_folder

Unpack an assembly folder (edits the document (one undoable history entry)).

The folder goes; its instances and features stay.

Examples:

```json
{"folder": "Fasteners"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `folder` | string | required | Folder id or name (assembly_list `folders`). |

#### assembly_copy

Copy and paste instances (edits the document (one undoable history entry)).

Copy then Paste (Ctrl+C, Ctrl+V): new instances named "<name> <n>", with the mates and mate connectors among the copied instances; never fixed. `offset` moves the copies (the app places them at the cursor).

Examples:

```json
{"instances": ["Bolt <1>"], "offset": ["30 mm", 0, 0]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names. |
| `to` | string |  | Assembly tab to paste into (default: the same one). |
| `offset` | array of number or string |  | [x, y, z] lengths (default [0, 0, 0]). |

#### assembly_set_configuration

Change an instance's configuration (edits the document (one undoable history entry)).

Change configuration… of an instance of a configured Part Studio or assembly.

Examples:

```json
{"instance": "Bracket <1>", "configuration": {"Size": "Large"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name. |
| `configuration` | object | required | {input id: value} (list inputs: the configuration id; checkboxes: true / false). |

#### assembly_edit_part_studio

Change what an instance of a whole Part Studio brings in (edits the document (one undoable history entry)).

Edit… of a Part Studio inserted as one rigid instance (Edit Part Studio instance): whether its parts, its sketches and its surfaces come in, and its configuration. One undo step; what isn't given stays, and with nothing changed no step is made.

Examples:

```json
{"instance": "Part Studio 1 <1>", "surfaces": true, "configuration": {"Size": "Large"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name of a whole Part Studio. |
| `parts` | boolean |  | Its parts come in (on when inserted). |
| `sketches` | boolean |  | Its sketches come in (off when inserted). |
| `surfaces` | boolean |  | Its surfaces come in (off when inserted). |
| `configuration` | object |  | {input id: value} (list inputs: the configuration id; checkboxes: true / false). |

#### assembly_lock

Lock a subassembly at a position or let it follow (edits the document (one undoable history entry)).

A subassembly instance's Lock / follow position menu: `flexible` (Unlock), `current` (lock at the current position) or a named position of the subassembly.

Examples:

```json
{"instance": "Arm <1>", "lock": "current"}
{"instance": "Arm <1>", "lock": "flexible"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Subassembly instance id or name. |
| `lock` | string | required | "flexible", "current" or a named position name. |

#### assembly_instance_properties

Set instance properties: reference designator, tessellation (edits the document (one undoable history entry)).

Instance properties… (Reference designator) and Use best available tessellation / Use automatic tessellation setting.

Examples:

```json
{"instances": ["Resistor <1>"], "reference_designator": "R1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Instance ids or names. |
| `reference_designator` | string |  | Reference designator (one instance; empty clears). |
| `best_tessellation` | boolean |  | Use best available tessellation (false: automatic). |

#### assembly_dynamic_suppression

Set or remove an instance, mate or folder's dynamic suppression (edits the document (one undoable history entry)).

Dynamic suppression ▸ Add expression…: suppressed unless `unsuppressed_if` is true. Empty or omitted removes it.

Examples:

```json
{"instance": "Option <1>", "unsuppressed_if": "#withOption"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string |  | Instance id or name. |
| `mate` | string |  | Mate id or name. |
| `folder` | string |  | Instance folder id or name. |
| `unsuppressed_if` | string |  | Unsuppressed if: expression. |

#### assembly_standard_content

Browse the standard content catalogue.

The Insert dialog's Standard content pickers. With nothing: the standards; with `standard`: its categories; then classes, components; with a full component: its sizes, lengths, other selects, materials and finishes and the defaults.

Examples:

```json
{}
{"standard": "ISO", "category": "Bolts & screws", "class": "Socket head screws", "component": "Hex socket head cap screw ISO 4762"}
```

| field | type | | description |
|---|---|---|---|
| `standard` | string |  | Standard. |
| `category` | string |  | Category. |
| `class` | string |  | Class. |
| `component` | string |  | Component. |
| `size` | string |  | Size (for its lengths; default the component's default size). |

#### assembly_insert_standard

Insert standard content (bolts, screws, nuts, washers, pins…) (edits the document (one undoable history entry)).

The component: `standard` ("ANSI", "ISO", "DIN"…), `category`, `class` and `component` as the tab's pickers name them (see assembly_standard_content; `component` alone is enough when its name is unique), `size`, `length`, `params` ({label: option} for the component's other selects, e.g. {"Head slot": "checked", "Series": "Wide"}), `material`, `finish`. Missing values are the dialog's defaults.

Examples:

```json
{"component": "Hex socket head cap screw ISO 4762", "holes": [{"instance": "Base <1>", "entity": "face:…"}], "auto_size": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `standard` | string |  | Standard. |
| `category` | string |  | Category. |
| `class` | string |  | Class. |
| `component` | string |  | Component. |
| `size` | string |  | Size (default: the component's default, or auto-size from the first hole with `auto_size`). |
| `length` | string |  | Length (default: the size's first). |
| `params` | object |  | Other selects: {label: option}. |
| `material` | string |  | Material. |
| `finish` | string |  | Finish. |
| `holes` | array of object |  | Faces or edges to fasten into: [{"instance", "entity"}] (a circular edge or cylindrical face: one hole; a planar face: every hole in it). One instance per hole, each with a Fastened mate. Without holes: one unplaced instance. |
| `toward` | array of number |  | For an edge or cylinder: the hole end whose face points most this way (assembly coordinates; the dialog uses the view direction). Default [0, 0, 1]. |
| `auto_size` | boolean |  | Auto-size: the size fitting the first hole (bolts and screws thinner than it, nuts and washers round up). |
| `placement` | one of `insert`, `closest`, `furthest` |  | Insert, Insert closest to selection (against the face, under what is there) or Insert furthest from selection (at the end of the stack). |
| `flip` | boolean |  | Flip the part on its mate connector (the `a` key). |

#### assembly_standard_properties

A standard content part's Part number and Description.

The Insert panel's pencil and a standard content instance's Properties…: the Part number and Description of one configuration, kept on this computer for every document (company / user wide, as live), not in the document. Give `instance` (a standard content instance of the assembly) or the component as assembly_insert_standard takes it. Without `part_number` / `description`, reads them; `description` null (or the generated text) goes back to the generated one. Returns the part number, the description shown and the generated description.

Examples:

```json
{"instance": "Hex socket head cap screw M6x1.00 x 20 <1>", "part_number": "SHCS-0620", "description": "M6 x 20 cap screw"}
{"component": "Hex socket head cap screw ISO 4762", "size": "M6x1.00"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string |  | A standard content instance (id or name); else the component fields. |
| `standard` | string |  | Standard. |
| `category` | string |  | Category. |
| `class` | string |  | Class. |
| `component` | string |  | Component. |
| `size` | string |  | Size (default: the component's default, or auto-size from the first hole with `auto_size`). |
| `length` | string |  | Length (default: the size's first). |
| `params` | object |  | Other selects: {label: option}. |
| `material` | string |  | Material. |
| `finish` | string |  | Finish. |
| `part_number` | string |  | Part number (empty: none). |
| `description` | string or null |  | Description (null: the generated one). |

#### assembly_edit_standard

Edit standard content instances (size, length, selects, material, finish) (edits the document (one undoable history entry)).

Edit standard content instance…: the instances take the new values and keep their mates.

Examples:

```json
{"instances": ["Hex socket head cap screw M6x1.00 x 20 <1>"], "length": "30"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instances` | array of string | required | Standard content instance ids or names (same component). |
| `size` | string |  | Size (default: the component's default, or auto-size from the first hole with `auto_size`). |
| `length` | string |  | Length (default: the size's first). |
| `params` | object |  | Other selects: {label: option}. |
| `material` | string |  | Material. |
| `finish` | string |  | Finish. |

#### assembly_edit_in_context

Edit in context: open an instance's Part Studio with the assembly around it as context geometry (edits the document (one undoable history entry)).

Instance › Edit in context (help: Modeling in context): the instance's Part Studio shows the rest of the assembly, placed around the part, as its Assembly context. Without `context`, a new snapshot "Context N" (Edit in context, or Create new context once the Part Studio has contexts); with `context`, that existing context of this assembly (Edit Context N). List its geometry with query_entities `context: true` and reference it in features; a context no feature references goes away on context_exit. Not undoable, like the app. Replies with the Part Studio and the context (context_list's fields).

Examples:

```json
{"instance": "Part 1 <1>"}
{"instance": "Part 1 <1>", "context": "Context 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the first Assembly. |
| `instance` | string | required | A part or Part Studio instance (id or name), or one inside subassemblies by path ("Sub <1>/Part 1 <1>"); another document's part opens that document (its Main), the context stored in its Part Studio (live 2464). |
| `context` | string |  | An existing context of this assembly to edit in (default: a new one). |

#### assembly_version_and_update

Create version and update in assembly: a version of an instance's other document, the instance moved to it (edits the document (one undoable history entry)).

The in-context banner of another document's assembly (live 2464) › Create version and update in assembly: the instance's document (another one's part, edited in context) gets its next version "V<n>" from its Main, and the instance moves to it ("Update to V<n>"). Replies with the version and the instance's new reference.

Examples:

```json
{"instance": "Part 1 <1>"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the first Assembly. |
| `instance` | string | required | An instance of another document's part (id or name). |

#### assembly_where_used

Where an assembly is used: the tabs that show it (menu › Where used…).

The tabs of this document that use the assembly, or the subassembly of an instance, this document's or another one's at any version: assemblies, drawings and Derived features.

Examples:

```json
{}
{"instance": "Assembly 2 <1>"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the first Assembly. |
| `instance` | string |  | A subassembly instance (id or name); default the assembly itself. |

#### assembly_create_part_studio_in_context

Create Part Studio in context: a new Part Studio with the assembly as context, its origin at a connector (edits the document (one undoable history entry)).

Toolbar › Create Part Studio in context and its "Origin of new Part Studio" dialog: a new Part Studio ("Part Studio N", after the assembly) whose origin sits at `origin` (an assembly mate connector, id or name; default the assembly origin), showing the whole assembly as its Assembly context. Model there, then context_insert_in_assembly places its parts at that origin. One edit ("Create Part Studio in context").

Examples:

```json
{"origin": "Mate connector 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the first Assembly. |
| `origin` | string |  | An assembly mate connector (assembly_mate_connector) for the new Part Studio's origin. |

#### assembly_update_context

Update context: re-snapshot a Part Studio's Assembly context from the assembly as it is now (edits the document (one undoable history entry)).

Instance › Update context ▸ <context>: a new snapshot around the context's primary instance (or this instance when that one is gone); features referencing it regenerate. `out_of_date` in context_list says when an update is available. One edit ("Update context : Context 1").

Examples:

```json
{"instance": "Part 1 <1>", "context": "Context 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the first Assembly. |
| `instance` | string | required | An instance of the context's Part Studio. |
| `context` | string | required | Context name ("Context 1") or id (context_list). |

#### assembly_set_primary_instance

Set as primary instance: re-anchor a context on another instance of the same part (edits the document (one undoable history entry)).

Instance › Set as primary instance ▸ <context> (other instances of the context's part): the context is re-anchored on this instance and re-snapshotted around it ("Update context : Context 1").

Examples:

```json
{"instance": "Part 1 <2>", "context": "Context 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the first Assembly. |
| `instance` | string | required | Another instance of the context's part. |
| `context` | string | required | Context name ("Context 1") or id (context_list). |

#### assembly_switch_to_tab

The Part Studio or Assembly an instance comes from (instance menu › Switch to …).

Instance (or BOM row) menu › Switch to <Part Studio> / <Assembly>: the source tab (id, name, kind), the part and the configuration the instance shows; the window shows the tab (live mode). Instances from another document: assembly_open_linked_document.

Examples:

```json
{"instance": "Bracket <1>"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name. |

#### assembly_open_linked_document

The document version an instance comes from (instance menu › Open linked document).

For an instance inserted from another document: its path, the version and the tab; with the app open (live mode) that version opens in a window on the tab, as the menu item does.

Examples:

```json
{"instance": "Motor <1>"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Assembly tab, by name or id. Default: the tab the window shows if it is an Assembly (tab_activate, an import), else the first Assembly. |
| `instance` | string | required | Instance id or name. |

### context

#### context_list

A Part Studio's Assembly contexts.

The Assembly contexts section above the Feature list: each context's `id`, `name`, `assembly`, whether it is `shown` and `referenced` (only referenced contexts persist), `out_of_date` (an update is available), its `follow_position` (Follow position ▸, whose only choice is "Current assembly position"), its `primary` instance, whether it has an `origin` (created in context: context_insert_in_assembly works) and its `instances` (instance and part names).

Examples:

```json
{"tab": "Part Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |

#### context_show

Show an Assembly context, or None (edits the document (one undoable history entry)).

The Assembly contexts dropdown: show `context`, or None without it (the context stays). Not undoable ("Assembly context").

Examples:

```json
{"tab": "Part Studio 1", "context": "Context 1"}
{"tab": "Part Studio 1", "context": null}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |
| `context` | string or null |  | Context name or id; omitted or null: None. |

#### context_update

Update context: re-snapshot the assembly around the context's primary instance (edits the document (one undoable history entry)).

Context ⋯ › Update context ("Update context : Context 1"); features referencing it regenerate.

Examples:

```json
{"tab": "Part Studio 1", "context": "Context 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |
| `context` | string | required | Context name ("Context 1") or id (context_list). |

#### context_rename

Rename an Assembly context (edits the document (one undoable history entry)).

Context ⋯ › Rename… ("Rename context").

Examples:

```json
{"tab": "Part Studio 1", "context": "Context 1", "name": "Housing"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |
| `context` | string | required | Context name ("Context 1") or id (context_list). |
| `name` | string | required | The new name. |

#### context_delete

Delete an Assembly context (edits the document (one undoable history entry); deletes or overwrites).

Context ⋯ › Delete ("Delete context"); features referencing its geometry lose those references.

Examples:

```json
{"tab": "Part Studio 1", "context": "Context 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |
| `context` | string | required | Context name ("Context 1") or id (context_list). |

#### context_exit

Exit context: stop showing the assembly (edits the document (one undoable history entry)).

The in-context banner's ✕ (or going back to the assembly): no context shown; a context no feature references goes away. Not undoable ("Exit context").

Examples:

```json
{"tab": "Part Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |

#### context_insert_in_assembly

Insert and go to assembly: insert a Part Studio created in context at its origin (edits the document (one undoable history entry)).

The in-context banner's Insert and go to assembly and its "Select items to insert" dialog, in a Part Studio created in context (assembly_create_part_studio_in_context): `parts` and `sketches` (names) become instances of the context's assembly at the Part Studio's origin. One edit on the assembly ("Insert and go to assembly"); replies with the new instance ids.

Examples:

```json
{"tab": "Part Studio 2", "parts": ["Part 1"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name or id. Default: the first Part Studio. |
| `parts` | array of string |  | Part names (query_parts). |
| `sketches` | array of string |  | Sketch names. |

#### context_go_to_assembly

The assembly of the Assembly context a Part Studio shows (in-context banner › Go to assembly).

Modeling in context: the shown context's assembly tab; the window switches to it (live mode).

Examples:

```json
{"tab": "Part Studio 2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab (default: the first). |

### drawing

#### drawing_templates

List the drawing templates.

Create Drawing's standard templates: file, sheet setup, standard (ANSI / ISO) and units.

Examples:

```json
{}
```

#### drawing_create

Create a Drawing tab of a part, Part Studio or assembly (edits the document (one undoable history entry)).

Create Drawing: a Drawing tab with the template's sheet, placed after the source tab. With `suggested_views` the source's suggested views (Front, Top, Right projections and an isometric, scaled to fit) are laid out, as the dialog's checkbox does. Returns the tab and its views.

Examples:

```json
{"source": "Part Studio 1", "template": "ISO A3", "suggested_views": true}
{"source": "Assembly 1", "custom_template": {"standard": "ANSI", "size": "B"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `source` | string |  | Part Studio or assembly tab (name or id). Omit for an empty drawing. |
| `part` | string |  | Only this part (`body:…` id from query_parts, or its name). |
| `sketch` | string |  | Only this sketch of the source Part Studio (feature id or name): Create Drawing of Sketch N. |
| `configuration` | object |  | Configuration of the source: {input id: value}. |
| `template` | string |  | Existing templates: file or setup name (`drawing_templates`), e.g. "ANSI_A_INCH.dwt", "ISO A3". Default ANSI_A_INCH.dwt, the dialog's preselected row. |
| `custom_template` | object |  | The Custom template tab instead of `template`: {"standard": "ANSI" \| "ISO" \| "JIS" (default ANSI, as the dialog in any units), "language": English (default), French, German, Spanish, Italian, Japanese, Korean, ChineseSimplified, ChineseTraditional or the list's own name, "size": ANSI A (default), A Portrait, B, C, D; ISO / JIS A4 (default), A4 Portrait, A3, A2, A1, A0, "units": Millimeters, Centimeter, Meter, Inches, Feet and inches, Foot, Yard, "decimal_separator": "period" \| "comma", "projection": "third_angle" \| "first_angle", "border": bool (default true), "horizontal_zones" / "vertical_zones": 0–20 even (default per size), "start_zones": "bottom_right" (default) \| "top_left", "title_block": bool (default true)}. Choosing a standard sets the units, separator and projection like the dialog (ANSI: Inches, period, third angle; ISO: Millimeters, comma, first angle; JIS: Millimeters, comma, third angle). |
| `dwt` | string |  | Created by me: a DWT file tab of this document; its sheet formats and drawing properties go over the template. |
| `dwt_path` | string |  | Created by me: a local .dwt file (as `dwt`). |
| `name` | string |  | Tab name (default "<part> Drawing N" / "<sketch> Drawing N" / "Drawing N"). |
| `suggested_views` | boolean |  | Suggested views (true) or No views (false, the dialog's default; place views with drawing_insert_view). |

#### drawing_get

A drawing sheet's views (with their edges in sheet coordinates), annotations and tables.

Coordinates are sheet millimeters from the sheet's lower-left corner. Each view lists its kind, parent, scale, sheet bounds, `error` when it couldn't be computed (the app's red frame) and the model edges as drawn (lines with end points, circles/arcs with center and radius, all in sheet mm) so you can click them with drawing_dimension. `sketch` lists the sheet sketch: its entities (id, type, end points / center and radius, `construction`, `external` for view geometry used by a constraint) and its constraints (kind and entity ids).

Examples:

```json
{"drawing": "Part 1 Drawing 1"}
{"drawing": "Part 1 Drawing 1", "edges": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `edges` | boolean |  | Include each view's edges: its model edges (line / circle / arc / curve) and the silhouettes of curved faces (`silhouette`), in sheet mm. |

#### drawing_insert_view

Insert a base view of a part or assembly (edits the document (one undoable history entry)).

Insert view: the view centered at `position` (sheet mm) in the given orientation, at `scale` (paper per model, e.g. 0.5 for 1:2; default the sheet scale). One edit ("Insert view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "source": "Part Studio 1", "orientation": "isometric", "position": [330, 230]}
{"drawing": "Part 1 Drawing 1", "document": "/home/ann/Documents/noshape/Bracket library.noshape", "version": "V1", "source": "Part Studio 1", "part": "Part 1", "position": [150, 150]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `source` | string | required | Part Studio or assembly tab (with `document`: its name in that document's version). |
| `document` | string |  | Insert view › Other documents: another document's file (path); `version` names its version. The view shows that version (the Sheets panel's reference row: ⧫ and the version, Pin reference, Update linked document...: drawing_update_references). |
| `version` | string |  | With `document`: its named version ("V1"). |
| `part` | string |  | Only this part (`body:…` id or name). |
| `configuration` | object |  | The source's configuration, as set in the dialog's row: {input id or name: value} (a list input takes its option's id or name); default the source's default. |
| `sketch` | string |  | Insert a sketch of the source Part Studio (a sketch view, facing its plane). |
| `flat` | boolean |  | A sheet metal part's flat pattern. |
| `orientation` | one of `front`, `back`, `top`, `bottom`, `left`, `right`, `isometric` |  | View orientation. |
| `named_view` | string |  | View orientation › a named view of the source Part Studio (instead of `orientation`). |
| `position` | array of number | required | View center on the sheet (mm). |
| `scale` | number |  | View scale (paper / model). |
| `simplification` | one of `none`, `auto`, `absolute`, `ratio_to_studio`, `ratio_to_part` |  | View simplification: None, Automatic, Absolute size, Ratio to Part Studio / assembly size, Ratio to part size. |
| `simplification_value` | string |  | Its value: a length ("1 mm", default 1 mm) or a percentage ("1 %", default 1 %). |
| `sketch_appearances` | boolean |  | Show sketch appearances. |
| `model_annotations` | boolean |  | Show annotations from model. |
| `explode_position` | string |  | Assemblies: Explode/Position, an exploded view or named position name (default "Default"). |
| `display_state` | string |  | Assemblies: Display state name (default Show all). |

#### drawing_projected_view

Project a view from a parent view (edits the document (one undoable history entry)).

Projected view: the parent view projected toward `position` (sheet mm): above/below/left/right of the parent gives the orthographic projection (aligned with the parent), diagonal gives an isometric. One edit ("Projected view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "parent": 3, "position": [330, 120]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `parent` | integer | required | Parent view id (drawing_get). |
| `position` | array of number | required | Where to place it (mm). |

#### drawing_dimension

Dimension view geometry (the drawing Dimension tools) (edits the document (one undoable history entry)).

Clicks the dimension tool on the view geometry at `picks` (sheet mm; click on an edge, or on a vertex / circle center to pick the point; drawing_get gives edge coordinates), then places the dimension at `place`. Linear dimensions are horizontal, vertical or aligned by where `place` is, as with the mouse. The dimension is associative to the model. Kinds:
- smart: the Dimension tool (d): click one edge (a line gives its length, a circle its diameter, an arc its radius) or two entities (points, lines, circles: distance, angle between lines, wall thickness of concentric circles)
- point_to_point: 2 point linear: two vertices / circle centers
- point_to_line: a point and a line
- line_to_line: two parallel lines
- radius: one circle or arc
- diameter: one circle or arc, or a cylinder's silhouette (across to the other)
- angle: two lines
- angle_3_point: vertex, then a point on each leg
- arc_length: one arc
- chamfer: the chamfer edge, then the edge it meets (Drawing properties decide a callout or two linear dimensions)
- max_min: a circle (where on it picks maximum or minimum), then a point, another circle or a straight edge (square to it)
- foreshorten: a hole or cylinder axis seen side-on, then the edge or point the diameter reaches

Examples:

```json
{"drawing": "Part 1 Drawing 1", "picks": [[180, 180]], "place": [180, 200]}
{"drawing": "Part 1 Drawing 1", "kind": "diameter", "picks": [[205.5, 160]], "place": [220, 175]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `kind` | one of `smart`, `point_to_point`, `point_to_line`, `line_to_line`, `radius`, `diameter`, `angle`, `angle_3_point`, `arc_length`, `chamfer`, `max_min`, `foreshorten` |  | Dimension tool. |
| `picks` | array of array of number | required | The picking clicks (sheet mm). |
| `place` | array of number | required | Where the dimension text goes (sheet mm). |
| `mid_quad` | boolean |  | Shift+Q (Quad & mid snap point): the clicks also snap to edge midpoints and circle quadrant points, for this dimension. |

#### drawing_update

Update an out-of-date drawing from the current model (edits the document (one undoable history entry)).

After the model changes, a drawing's views keep the geometry they were made from and the drawing is out of date (`out_of_date` in drawing_get; the app's yellow Update button). Update remakes every view from the current document. One edit ("Update") when out of date; otherwise nothing changes.

Examples:

```json
{"drawing": "Part 1 Drawing 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |

#### drawing_export

Export a drawing (PDF, DWG, DXF, DWT, SVG, PNG, JPEG, TIFF, inspection lists) (edits the document (one undoable history entry)).

The Export Drawing modal with every option. PDF holds every sheet, DWT the first two, DXF / DWG a layout per sheet of `sheets`; SVG and the raster formats (300 dpi) the active sheet. `version` from the format's list (PDF 1.4–1.7, default 1.5; DWG / DXF Release 11-12 … 2018, default 2000 / Release 14; DWT 2013 / 2018). Inspection list / Drawing definition list are the CSV lists. An option not given takes the value the app's Export Drawing last exported that format with (version, sheets, overridden dimensions, text, color; hide inspection items and exclude off-sheet content), as Onshape remembers them; the first time the defaults above.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "format": "PDF", "file": "/tmp/drawing.pdf"}
{"drawing": "Part 1 Drawing 1", "format": "DXF", "file": "/tmp/drawing.dxf"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `format` | one of `PDF`, `DWG`, `DXF`, `DWT`, `SVG`, `PNG`, `JPEG`, `TIFF`, `Inspection list`, `Drawing definition list` | required | Format. |
| `file` | string |  | Output path (required unless `options` is "store"; then only its name is used, default "<drawing>.<ext>"). |
| `options` | one of `download`, `download_and_store`, `store` |  | Options: write `file`, and / or keep the file as a file tab right after the drawing ("Store <file>"). |
| `version` | string |  | The format's Version (e.g. "1.7", "2018", "Release 14"). |
| `sheets` | string |  | DWG / DXF: "all" (default), "current" or a range "1-3, 5" (PDF: every sheet; DWT: the first two; SVG and rasters: the active sheet). |
| `overridden_dimensions` | one of `show_underlines`, `hide_underlines` |  | Overridden dimensions. |
| `text` | one of `normal`, `selectable`, `export_as_text`, `explode_notes`, `explode_all` |  | PDF Text (normal / selectable) or DWG / DXF / DWT Text (export_as_text / explode_notes / explode_all; explode_notes explodes every text as explode_all, as live does). |
| `color` | one of `color`, `black_and_white`, `grayscale` |  | PDF Color (default color; only PDF has it). |
| `units` | one of `Use drawing units`, `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard` |  | DWG / DXF Units (default "Use drawing units"). |
| `splines_as_polylines` | boolean |  | Export splines as polylines. |
| `z_zero` | boolean |  | DWG / DXF / DWT: Set z-height to zero and normals to positive. |
| `hide_inspection_items` | boolean |  | Hide inspection items. |
| `exclude_off_sheet` | boolean |  | DWG / DXF / DWT: Exclude off-sheet content. |

#### drawing_section_view

Section view of a view (full, partial, jogged by snap points) (edits the document (one undoable history entry)).

The Section view tool: the cutting line goes through `point` (sheet mm; a vertex or circle center there is snapped) across the whole parent view, `direction` vertical (the dialog's default), horizontal or angular (`angle`, default 45 deg). With `partial` the line runs from `point` to `end` (snapped to horizontal / vertical within 8 deg, as the second click) and only cuts along its length. `jogs`: snap points of the view the line jogs through. The view goes to `position`, projected perpendicular to the line. One edit ("Section view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "parent": 3, "point": [205.5, 160], "position": [300, 160]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `parent` | integer | required | View to section (drawing_get). |
| `point` | array of number | required | A point of the cutting line (sheet mm). |
| `direction` | one of `vertical`, `horizontal`, `angular` |  | Cutting line direction (full sections). |
| `angle` | number |  | Angular: the line's angle in degrees. |
| `opposite` | boolean |  | Angular: Opposite direction. |
| `partial` | boolean |  | Partial section: the line from `point` to `end` only. |
| `end` | array of number |  | Partial: the line's other end (sheet mm). |
| `jogs` | array of array of number |  | Full sections: snap points the line jogs through, in order. |
| `position` | array of number | required | Where the section view goes (sheet mm). |
| `label` | string |  | Section id (default the sheet's next letter). |
| `cut_only` | boolean |  | Show cut geometry only. |
| `flip` | boolean |  | Flip the view direction. |
| `depth` | number |  | Section depth (model mm). |
| `depth_to` | array of number |  | Section depth up to this vertex / circle center (sheet mm). |
| `depth_offset` | number |  | With `depth_to`: Offset (model mm) past that point along the line of sight; negative is Opposite direction, back toward the cut (live: a limit on a face leaves the face out). |
| `exclude` | array of string |  | Parts excluded from the cut (`body:…`). |
| `cut_from_section` | boolean |  | Sectioning a section view: cut from the section. |

#### drawing_edit_section

Edit section…: a section view's id, Show cut geometry only, direction, depth and Exclude from cut (edits the document (one undoable history entry)).

A section view's menu › Edit section…: what isn't given stays. `cut_only` Show cut geometry only (off while a depth is set, as the dialog); `flip` Opposite direction; `depth` Section depth Blind in model mm (0 clears it); `depth_to` Up to entity: a vertex or circle center of the parent view (sheet mm), with `depth_offset` (model mm past it; negative is Opposite direction; 0 clears it); `exclude` the parts excluded from the cut (names as drawing_get's `exclude_from_cut` lists them, or `body:…`; assembly views only, as the dialog's Exclude from cut; [] unticks it).

Examples:

```json
{"drawing": "Assembly 1 Drawing 1", "view": 5, "exclude": ["Part 2"]}
{"drawing": "Part 1 Drawing 1", "view": 5, "depth": 10}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | The section view (drawing_get). |
| `label` | string |  | Section id. |
| `cut_only` | boolean |  | Show cut geometry only. |
| `flip` | boolean |  | Opposite direction. |
| `depth` | number |  | Section depth, Blind (model mm; 0 clears it). |
| `depth_to` | array of number |  | Section depth Up to entity: a vertex or circle center of the parent view (sheet mm). |
| `depth_offset` | number |  | Up to entity: Offset (model mm; negative: Opposite direction; 0 clears it). |
| `exclude` | array of string |  | Exclude from cut: the parts (names or `body:…`); [] unticks it. |

#### drawing_jogged_section_view

Jogged section view (an orthogonal cutting line through several points) (edits the document (one undoable history entry)).

The Jogged section view tool: clicks `points` (sheet mm, at least 2) on the parent view; each one continues the cutting line horizontally or vertically (in the view's frame) toward it, and finishing (Enter) extends both ends past the view. The section goes to `position`, projected from the first segment. One edit ("Section view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "parent": 3, "points": [[190, 150], [205, 150], [205, 170]], "position": [300, 160]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `parent` | integer | required | View to section. |
| `points` | array of array of number | required | The cutting line's clicks (sheet mm). |
| `position` | array of number | required | Where the section view goes (sheet mm). |

#### drawing_aligned_section_view

Aligned section view (two cutting legs about a center, unfolded) (edits the document (one undoable history entry)).

The Aligned section view tool: `center` (sheet mm) on the parent view, then `a` and `b`, the directions of the two cutting legs from it (each leg is extended past the view). The view goes to `position`, projected from the first leg. One edit ("Aligned section view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "parent": 3, "center": [200, 160], "a": [200, 190], "b": [230, 160], "position": [320, 160]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `parent` | integer | required | View to section. |
| `center` | array of number | required | The legs' common point (sheet mm). |
| `a` | array of number | required | A point along the first leg (sheet mm). |
| `b` | array of number | required | A point along the second leg (sheet mm). |
| `position` | array of number | required | Where the view goes (sheet mm). |

#### drawing_detail_view

Detail view of a region of a view (circle, rectangle, spline or polygon profile) (edits the document (one undoable history entry)).

The Detail view tool: the circle centered at `center` (sheet mm; a vertex or circle center there is snapped) with `radius` (sheet mm), or a rectangle / spline / polygon `profile` through `points`, on the parent view, shown at `scale` (default twice the parent's) at `position`. One edit ("Detail view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "parent": 3, "center": [205.5, 160], "radius": 12, "position": [380, 60]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `parent` | integer | required | View to detail. |
| `profile` | one of `circle`, `rectangle`, `spline`, `polygon`, `existing` |  | The dialog's profile tool; `existing`: Esc, then an existing closed sketch curve of the sheet picked at `at`. |
| `at` | array of number |  | Existing: a point on the closed sketch curve (sheet mm). |
| `center` | array of number |  | Circle: the center (sheet mm; a vertex or circle center there is snapped). |
| `radius` | number |  | Circle: the radius (sheet mm). |
| `points` | array of array of number |  | Rectangle: two corners; spline / polygon: at least 3 points (sheet mm), closed. |
| `position` | array of number | required | Where the detail view goes (sheet mm). |
| `scale` | number |  | View scale (default 2 x the parent's). |
| `label` | string |  | Detail id (default the sheet's next letter). |
| `style` | one of `in_line`, `connected`, `leader` |  | Label style (default Drawing properties'). |
| `show_profile` | boolean |  | Show the detail profile (default Drawing properties'). |
| `clip_border` | boolean |  | Clip the border (default Drawing properties'). |

#### drawing_edit_detail

Edit a detail view: move / resize its circle, its label and leader, Edit detail's options (edits the document (one undoable history entry)).

The detail circle's grips and menu and Edit detail... (live asb 10-23 views (1), (2)): `center` moves the circle (sheet mm, in its parent), `radius` resizes it (sheet mm; the detail view grows with it); `leader` true puts the label on a leader with an arrow to the circle (Add leader), false back beside it; `label_at` places the label on its leader (sheet mm); the Detail view panel's `scale`, `label`, `style`, `show_profile` and `clip_border`. One edit ("Edit detail view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 5, "center": [208, 160], "radius": 15}
{"drawing": "Part 1 Drawing 1", "view": 5, "leader": true, "scale": 3}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | The detail view (drawing_get). |
| `center` | array of number |  | New circle centre (sheet mm). |
| `radius` | number |  | New circle radius (sheet mm). |
| `profile` | one of `circle`, `rectangle`, `spline`, `polygon` |  | Edit closed profile: × then draw another (circle: `center` and `radius`; the others: `points`, sheet mm). |
| `points` | array of array of number |  | profile rectangle (two corners), spline or polygon (at least 3 points), sheet mm. |
| `leader` | boolean |  | Label on a leader (Add leader) or beside the circle. |
| `label_at` | array of number |  | The label's position on its leader (sheet mm). |
| `scale` | number |  | View scale. |
| `label` | string |  | View label (detail id). |
| `style` | one of `in_line`, `connected`, `leader` |  | Profile style. |
| `show_profile` | boolean |  | Show detail view profile. |
| `clip_border` | boolean |  | Clip border to geometry. |

#### drawing_auxiliary_view

Auxiliary view: normal to an edge, in line with a sketch line / centerline, or down a hole's axis (edits the document (one undoable history entry)).

The Auxiliary view tool. `edge` is a click (sheet mm) on the fold line for `mode`: normal, a straight model edge of the parent view (the view looks along it); in_line, a sheet sketch line or a centerline annotation; axis, a hole's axis seen side-on (its centerline or silhouette; the view looks down it). The view goes to `position` (at least 15 mm from the parent, perpendicular to the fold line). One edit ("Auxiliary view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "edge": [190, 175], "position": [260, 260]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `mode` | one of `normal`, `in_line`, `axis` |  | The dialog's tab. |
| `view` | integer |  | Edit auxiliary view… on this auxiliary view (its id) instead of placing one: `label`, `reverse`, `show_reference` change it ("Edit auxiliary view"). |
| `edge` | array of number |  | A point on the fold line (sheet mm; a new view). |
| `position` | array of number |  | Where the view goes (sheet mm; a new view). |
| `label` | string |  | Auxiliary id (default the sheet's next letter). |
| `reverse` | boolean |  | Reverse the direction. |
| `show_reference` | boolean |  | Show the view reference indicator. |

#### drawing_break_view

Break a view (remove a band between two points) (edits the document (one undoable history entry)).

The Break view tool: removes the band between `from` and `to` (sheet mm) across the view: `vertical` break lines cut along x, horizontal ones along y. One edit ("Break view").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3, "from": [190, 150], "to": [220, 150]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View to break. |
| `index` | integer |  | Edit... on break `index` of the view (0 = first): its `style` and `gap` change ("Break view"). |
| `from` | array of number |  | First break line (sheet mm; a new break). |
| `to` | array of number |  | Second break line (sheet mm; a new break). |
| `orientation` | one of `vertical`, `horizontal` |  | Break line orientation. |
| `style` | one of `zigzag`, `straight`, `curve`, `small_zigzag` |  | Break line style. |
| `gap` | number |  | Gap (sheet mm; default 6 mm, 0.25 in in inch drawings). |

#### drawing_crop_view

Crop a view to a rectangle or circle (edits the document (one undoable history entry)).

The Crop view tools: a rectangle with corners `from` and `to`, a circle centered at `from` through `to` (sheet mm; `from` snaps to a vertex there), or a closed polygon / spline through `points` (sheet mm, at least 3; vertices snap). One edit ("Crop view"); a view's new crop replaces its old one.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3, "from": [180, 140], "to": [230, 180]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View to crop. |
| `shape` | one of `rectangle`, `circle`, `polygon`, `spline`, `existing` |  | Crop shape; `existing`: the dialog with no shape pressed, an existing closed sketch curve of the sheet picked at `at`. |
| `at` | array of number |  | Existing: a point on the closed sketch curve (sheet mm). |
| `from` | array of number |  | Rectangle corner / circle center (sheet mm). |
| `to` | array of number |  | Opposite corner / a point on the circle (sheet mm). |
| `points` | array of array of number |  | Polygon / spline points (sheet mm). |

#### drawing_broken_out_section

Broken-out section: cut away a closed profile of a view (edits the document (one undoable history entry)).

The Broken-out section tool: the closed spline profile through `points` (sheet mm, at least 3; vertices snap) cut into the view to a blind `depth` from the model's nearest point (default 25 mm, 1 in in inch drawings, as the dialog), or up to the model point snapped at `depth_to` (plus `offset`). `index` edits the view's existing broken-out section instead. One edit ("Broken-out section"). Projected views of the view show the cut too.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "points": [[195, 150], [215, 150], [215, 170], [195, 170]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer |  | View to cut (default: the view under the first point). |
| `points` | array of array of number | required | Profile points (sheet mm). |
| `depth` | string or number |  | Blind depth: a length ("5 mm"; a bare number is in workspace units). |
| `depth_to` | array of number |  | Up to entity: a model point (vertex, circle center...) of a view of the same model (sheet mm). |
| `offset` | string or number |  | Up to entity: the Offset past the point (a length; negative stops short). |
| `exclude` | array of string |  | Exclude from cut: parts left whole (`body:…`). |
| `index` | integer |  | Edit the view's broken-out section number `index` (0-based, drawing_get) instead of adding one. |

#### drawing_edit_hatch

Edit hatch section...: restyle one hatch region of a view's cut (edits the document (one undoable history entry)).

The view menu's Edit hatch section... (live asb 10-23 views (4)): the hatch region of view `view`'s cut under `at` (sheet mm) takes `standard` (ansi, iso, general) and `pattern` (its name as listed, e.g. "ANSI32 steel", "ISO02W100", "Solid"; general "None" leaves the region unhatched), `scale` and `angle` ("auto" or numbers; angle in degrees, the pattern's own when auto) and `color` ("#rrggbb", default the drawing's); `reset` puts the region back to the drawing's hatch. Each region is separate. One edit ("Edit hatch").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 4, "at": [300, 150], "pattern": "ANSI32 steel", "angle": 90}
{"drawing": "Part 1 Drawing 1", "view": 4, "at": [300, 150], "standard": "general", "pattern": "None"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | The view (drawing_get). |
| `at` | array of number | required | A point inside the hatch region (sheet mm). |
| `standard` | one of `ansi`, `iso`, `general` |  | Pattern group (the dialog's tab). |
| `pattern` | string |  | Pattern name (default the group's first in the dialog's order). |
| `scale` | string or number |  | Scale (auto = 1). |
| `angle` | string or number |  | Angle in degrees (auto = the pattern's own). |
| `color` | string |  | Color "#rrggbb" (default the drawing's). |
| `reset` | boolean |  | Back to the drawing's section hatch. |

#### drawing_element_properties

Read or set the drawing's own properties (Tab › Properties: part number, revision, description, titles) (edits the document (one undoable history entry)).

The drawing element's Properties (right-click its tab › Properties). Live (behaviours "dx title block mappings"): the title block's DWG NO. is the drawing's Part number and REV its Revision ("-" when unset), never the part's; TITLE shows the sheet reference part's Title 1–3; DRAWN's date is when the drawing was made (`created`). Without `set`, replies with them; `set` changes the ones it names (part_number, revision, description, title1, title2, title3, drawn_by, approver, revision_description; strings; created (Date drawn) and approved (Date approved) as YYYY-MM-DD). One edit ("Properties"). In a version (history_view) they are the version's own: part_number, revision, approver, approved (and revision_description unless the version released the drawing) can't be edited there, the others are kept with the version, not written into the workspace.

Examples:

```json
{"drawing": "Part 1 Drawing 1"}
{"drawing": "Part 1 Drawing 1", "set": {"part_number": "D-200", "revision": "C"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `set` | object |  | Properties to change: part_number, revision, description, title1, title2, title3, drawn_by, approver, created, approved, revision_description. |
| `custom` | object |  | Custom properties: name → value ("" or null clears); company_custom_properties defines them. |

#### drawing_format_line

Delete, drag or re-layer a format line (edits the document (one undoable history entry)).

Right-click a line of the sheet's format (frame, zone divider, title block line; live: each is selected alone) at `point` (sheet mm, within 2 mm): `delete` (Delete: the template no longer draws it on this sheet) `layer` (Move to ▸ "Border frame", "Border zones" or "Title block": its color and thickness follow that layer's) or `move` (drag it by [dx, dy] sheet mm; the zone letters and ticks stay). Not with Formats locked. drawing_get's `format_edits` lists the edited lines (`offset`: how far it was dragged). One edit ("Delete" / "Move to" / "Move").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "point": [10, 100], "delete": true}
{"drawing": "Part 1 Drawing 1", "point": [200, 30], "layer": "Border zones"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `point` | array of number | required | On the format line (sheet mm). |
| `delete` | boolean |  | Delete it. |
| `layer` | one of `Border frame`, `Border zones`, `Title block` |  | Move it to this format layer. |
| `move` | array of number |  | Drag it by [dx, dy] (sheet mm). |

#### drawing_title_field

Edit a title block field: its cell's note (edits the document (one undoable history entry)).

Double-click a title block cell (live qa4 round 5 s11 (4)): each field's cell is a note, editable while the formats are locked. `text` replaces field `field` (as drawing_get's `title_fields`, e.g. "Title", "Drawn by"; the ANSI / ISO block's TITLE is three fields, "Title", "Title 2", "Title 3", a line each; a key the layout lacks is added). Lines split on \n; property codes like {part.name} expand. `explode` (the field's right-click › Explode note): the field becomes a note of its own in its cell (drawing_get's annotations; the format stops drawing it) drawn as lines in DWG / DXF exports. One edit ("Edit title block", or "Explode note" without `text`).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "field": "Title", "text": "BRACKET"}
{"drawing": "Part 1 Drawing 1", "field": "Title", "text": "{part.name}\nBRACKET"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `field` | string | required | The field (drawing_get `title_fields`). |
| `text` | string |  | Its text. |
| `explode` | boolean |  | Explode note: the field as a note of its own, exploded in DWG / DXF exports. |

#### drawing_hatch_region

Hatch closed profiles of the sheet sketch or of views (edits the document (one undoable history entry)).

The Hatch region dialog: each of `points` (sheet mm) picks the smallest closed sheet-sketch profile around it, else the smallest closed region of the visible edges of the view there (not detail or break views); a region per profile. Pattern tab `standard` and `pattern` (its name as listed in the dialog, e.g. "ANSI31 general", or just its first word "ANSI31"; default the tab's default), `scale` and `angle` ("Auto" or a number; not on the General tab), `color` (default: the drawing's hatch color). `hatch` edits that hatch region instead (its profile replaced when `points` are given). One edit ("Hatch region" / "Edit hatch"); replies with the hatch ids.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "points": [[20, 20], [60, 20], [60, 50]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `points` | array of array of number |  | Points inside the profiles to hatch (sheet mm). |
| `standard` | one of `ansi`, `iso`, `general` |  | Pattern tab. |
| `pattern` | string |  | Pattern name. |
| `scale` | string or number |  | Pattern scale ("Auto" = 1). |
| `angle` | string or number |  | Pattern angle in degrees ("Auto": the pattern's own). |
| `color` | array of integer |  | Color [r, g, b] (default: the drawing's hatch color). |
| `hatch` | integer |  | Hatch region id to edit (drawing_get). |

#### drawing_image

An image's context menu: Move to sheet, Show / Hide image borders (edits the document (one undoable history entry)).

Right-click an image: `move_to` (Move to sheet ›) moves image `image` to that sheet at the same place, numbered after its images ("Move image to sheet"; replies with that sheet and the new id); `borders` is Show image borders (true) / Hide image borders (false), for every image of the drawing ("Image borders"). Delete an image with drawing_delete.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "image": 1, "move_to": 2}
{"drawing": "Part 1 Drawing 1", "image": 1, "borders": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `image` | integer | required | Image id (drawing_get `images`). |
| `move_to` | integer or string |  | Sheet to move it to: number (1 = first) or name. |
| `borders` | boolean |  | Show (true) or hide (false) image borders. |

#### drawing_custom_table

Insert a custom table, or edit a custom table's properties (edits the document (one undoable history entry)).

The Custom table dialog: custom table `table` (its name or display name) defined by a Feature Studio of this document, computed on Part Studio `studio` (default: the Part Studio of `view`, else the first one shown in the drawing; with `document`, that document's Part Studio at its `version`: Select a Part Studio › Other documents), placed with its `corner` at `position` (sheet mm). With `id`: Custom table properties of that table (Part Studio, table, order, corner; unset fields kept). One edit ("Custom table" / "Custom table properties"). Its rows are in drawing_get's tables.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "table": "Hole report", "position": [20, 270]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `table` | string |  | Custom table name or display name. |
| `feature_studio` | string |  | Feature Studio tab (name or id) defining it, when several define the name. |
| `studio` | string |  | Part Studio tab (name or id; with `document`, its name there). |
| `document` | string |  | Select a Part Studio › Other documents: another document's file (path) whose Part Studio `studio` to use. |
| `version` | string |  | With `document`: its named version ("V1"). |
| `view` | integer |  | A view whose Part Studio to use. |
| `configuration` | object or null |  | Select a Part Studio › a configured studio's inputs: {input name or id: value} (a list input takes its option's name); null: its default. Kept while the Part Studio stays. |
| `position` | array of number |  | Where the fixed corner goes (sheet mm; inserting). |
| `corner` | one of `top_left`, `top_right`, `bottom_left`, `bottom_right` |  | Fixed corner. |
| `bottom_to_top` | boolean |  | Row order bottom to top. |
| `id` | integer |  | Custom table to edit (drawing_get). |

#### drawing_insert_image

Insert an image on the sheet (edits the document (one undoable history entry)).

Toolbar › Insert image: image file tab `file` of the document (PNG, JPEG, GIF), or a local file `path` imported first as a file tab (its own edit "Import <name>", as the picker's Import). Placed as a drag from `position` to `to` (sheet mm; the image's aspect kept), or without `to` 30 mm high with its lower-left corner at `position`. One edit ("Insert image"); replies with the image id.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "file": "/tmp/logo.png", "position": [20, 20]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `file` | string |  | Image file tab (name or id). |
| `path` | string |  | Local image file to import and insert. |
| `position` | array of number | required | Drag start / lower-left corner (sheet mm). |
| `to` | array of number |  | Drag end (sheet mm). |

#### drawing_insert_cad

Insert a DXF or DWG as drawing sketch geometry (edits the document (one undoable history entry)).

Toolbar › Insert DXF or DWG: the model-space wireframe of DXF / DWG file tab `file` (or local file `path`, imported first as a file tab: its own edit "Import <name>") becomes sheet sketch geometry and its TEXT / MTEXT editable notes, at the file's own coordinates (its unit, else the drawing's; blocks and polylines exploded, colors dropped). One edit ("Insert DXF or DWG"); replies with the number of entities and of notes.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "file": "/tmp/border.dxf"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `file` | string |  | DXF / DWG file tab (name or id). |
| `path` | string |  | Local DXF / DWG file to import and insert. |

#### drawing_sketch

Drawing sketch tools: line, circles, rectangles, tangent arc, spline, points, trim (edits the document (one undoable history entry)).

The drawing toolbar's sketch tools on the sheet sketch, on clicks `picks` (sheet mm) as in the editor: a click snaps to a sketch point (within 6 px), else to a view snap point (vertex, center...), and lines within 1.5° of horizontal / vertical get that constraint. line: a chain through the clicks; circle (center, then a point on it), corner_rectangle / center_rectangle (two corners / center and corner) and tangent_arc (a line or arc end point, then the arc's end): pairs of clicks; circle_3_point: triples; spline: one spline through all clicks; spline_point: each click on a spline adds a point there; point: a sketch point per click; trim: each click trims the curve under it (or deletes a point). One edit with the tool's name ("Line", "Center point circle", ...).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "tool": "line", "picks": [[20, 20], [80, 20]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `tool` | one of `line`, `circle`, `circle_3_point`, `tangent_arc`, `corner_rectangle`, `center_rectangle`, `spline`, `spline_point`, `point`, `trim` | required | Sketch tool. |
| `picks` | array of array of number | required | Clicks (sheet mm). |

#### drawing_delete

Delete views, annotations, tables, images, hatches, sketch entities or view breaks (edits the document (one undoable history entry); deletes or overwrites).

Select and Delete on the sheet (ids from drawing_get). Deleting a view deletes its projected / section / detail children's link and its label; deleting an annotation deletes the callouts grouped with it; a datum shown from the model is hidden instead. One edit ("Delete").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "views": [5]}
{"drawing": "Part 1 Drawing 1", "annotations": [12, 13], "breaks": [{"view": 3, "index": 0}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `views` | array of integer |  | View ids. |
| `annotations` | array of integer |  | Annotation ids (dimensions, notes, callouts...). |
| `tables` | array of integer |  | Table ids. |
| `images` | array of integer |  | Image ids. |
| `hatches` | array of integer |  | Hatch region ids. |
| `sketch_entities` | array of integer |  | Drawing sketch entity ids. |
| `breaks` | array of object |  | View breaks: [{"view": id, "index": n}] (drawing_get lists a view's breaks). |

#### drawing_edit_dimension

Edit a dimension or hole callout: text, precision, units, tolerance, dual, parentheses (edits the document (one undoable history entry)).

The dimension palette (double-click a dimension or hole callout): text above / below, prefix, suffix, the value (typing it overrides a linear dimension's text; empty puts the measured value back), precision, units, tolerance and its values, Parentheses, Inspection dimension, Dual dimension, a radial dimension's radius / diameter; hole callouts: Override precision/tolerance. Tolerance values are in the dimension's units (or with units: "0.05 mm"). One edit ("Edit dimension" / "Edit hole callout").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "annotation": 12, "tolerance": "Symmetrical", "tolerance_value": 0.1, "precision": 1}
{"drawing": "Part 1 Drawing 1", "annotation": 4, "tolerance": "Fit", "hole_class": "H7", "shaft_class": "g6", "fit_type": "clearance", "fit_stacking": "stacked_with_line"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `annotation` | integer | required | Dimension or hole callout id (drawing_get). |
| `above` | string |  | Text above. |
| `below` | string |  | Text below. |
| `prefix` | string |  | Prefix. |
| `suffix` | string |  | Suffix. |
| `value` | string |  | Dimensions: the value text (an override, drawn underlined; empty: the measured value). |
| `precision` | integer or string |  | Decimals 0–8, or "drawing" (the drawing's). |
| `units` | string |  | Millimeters, Centimeters, Meters, Inches, Inches fractional, Feet and inches, Feet, Yards, or "drawing". |
| `tolerance` | string |  | None, Symmetrical, Deviation, Limits, Basic (not hole callouts), MIN, MAX, Fit, Fit with tolerance, Fit (Tolerance only). |
| `tolerance_value` | number or string |  | Symmetrical: ± value. |
| `upper` | number or string |  | Deviation / Limits: upper value. |
| `lower` | number or string |  | Deviation / Limits: lower value. |
| `hole_class` | string |  | Fits: hole class ("H7"). |
| `shaft_class` | string |  | Fits: shaft class ("g6"). |
| `parentheses` | boolean |  | Parentheses (a reference value). |
| `inspection` | boolean |  | Inspection dimension (oval frame). |
| `dual` | one of `single`, `drawing`, `dual` |  | Single unit, Single unit (Drawing) or Dual unit. |
| `dual_precision` | integer or string |  | The dual row: decimals 0–8, or "drawing". |
| `dual_units` | string |  | The dual row: units as `units`, or "drawing". |
| `dual_show_units` | boolean or string |  | The dual row's Show/hide units: true / false, or "drawing". |
| `diameter` | boolean |  | Radial dimensions: diameter (true) or radius (false). |
| `override_tolerance` | boolean |  | Hole callouts: Override precision/tolerance. |
| `fit_type` | one of `user_defined`, `clearance`, `transition`, `interference` |  | Fits: Fit type. |
| `fit_standard` | one of `drawing`, `iso`, `ansi` |  | Fits: Fit standard. |
| `fit_precision` | integer or string |  | Fit with tolerance / Fit (Tolerance only): Fit tolerance precision, decimals 0–6 or "drawing". |
| `fit_stacking` | one of `stacked_without_line`, `stacked_diagonally`, `stacked_with_line` |  | Fits: stacking. |
| `show_hole_class` | boolean |  | Fits: Toggle hole class visibility. |
| `show_shaft_class` | boolean |  | Fits: Toggle stacked visibility (the shaft class). |
| `count_type` | one of `none`, `count_by_view`, `count_by_face`, `count_by_pattern`, `count_by_part`, `count_by_face_excluding_patterns` |  | Hole callouts: Count type. |
| `reset_text_position` | boolean |  | Radial dimensions: Reset text position (the value back at 45°). |

#### drawing_format_painter

Format painter: copy a dimension's or annotation's format to others (edits the document (one undoable history entry)).

The Format painter dialog: from annotation `source` (a dimension, note, GD&T frame..., drawing_get ids) to each of `targets`, pasting its style (on by default), tolerance and precision, and / or content. One edit ("Format painter").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "source": 12, "targets": [13, 14], "tolerance_precision": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `source` | integer | required | Annotation to copy from. |
| `targets` | array of integer | required | Annotations to paint. |
| `style` | boolean |  | Paste style. |
| `tolerance_precision` | boolean |  | Paste tolerance and precision. |
| `content` | boolean |  | Paste content. |

#### drawing_inspection

Inspection items: number annotations (manual, reorder, automatic), edit, move, remove, hide, border shape (edits the document (one undoable history entry)).

The Inspection item tool and its menus. add: number `annotations` in order, from `number` (the dialog's Number field, or Reorder inspection items) or the drawing's next number, with the dialog's `shape`, `border_size` and `text_height` ("Inspection item"). automatic: number every dimension and annotation of `scope` (drawing, sheet, or the view `view`) ("Inspection items"). edit: annotation `id` gets `number` ("Edit inspection item"). move: `id`'s number moves to annotation `to` ("Move inspection item"). remove: `annotations` lose theirs ("Remove inspection item"); remove_all ("Remove all inspection items"). hide / show: the toolbar's Hide inspection items toggle ("Hide inspection items" / "Show inspection items"). shape: the bubbles' border `shape` ("Inspection border shape"). drawing_get lists each annotation's `inspection` number (and its own `inspection_shape` / `inspection_border_size` / `inspection_text_height`).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "action": "automatic", "scope": "sheet"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `action` | one of `add`, `automatic`, `edit`, `move`, `remove`, `remove_all`, `hide`, `show`, `shape` | required | What to do. |
| `annotations` | array of integer |  | Annotations (add, remove). |
| `number` | integer |  | First number (add: reorder) / the number (edit). |
| `id` | integer |  | Annotation (edit, move). |
| `to` | integer |  | Annotation the number moves to (move). |
| `scope` | one of `drawing`, `sheet`, `view` |  | Automatic scope. |
| `view` | integer |  | View (scope view). |
| `shape` | one of `circle`, `diamond`, `double_circle`, `flag`, `hexagon`, `octagon`, `rectangle`, `square_circle`, `triangle` |  | Border shape: the drawing's (shape), or the added items' own (add; omitted: the drawing's). |
| `border_size` | integer |  | Border size in characters, 0 Tight Fit (add; omitted: the drawing's). |
| `text_height` | number |  | The number's text height in mm (add; omitted: the drawing's Inspection items › Text). |

#### drawing_properties

Read or change the Drawing properties (units, precision, text, arrows, views, tables, inspection...) (edits the document (one undoable history entry)).

The Drawing properties panel: without `set`, replies with the properties (`properties`: field names and values, lengths in mm; unset optional fields and false flags are left out). `projection` ("third_angle" | "first_angle", the Views tab's Projection angle): changing it moves the views as Onshape does (the rows swap: a view above or below its parent keeps its orientation, one beside it shows the other side). `set` changes the fields it names (same names and value shapes; null clears an optional one), as the panel does: with `locked` on before and after, nothing else changes; choosing `units` sets the drawing's metric flag. One edit ("Drawing properties").

Examples:

```json
{"drawing": "Part 1 Drawing 1"}
{"drawing": "Part 1 Drawing 1", "set": {"projection": "first_angle"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `set` | object |  | Fields to change (see the reply without `set`). |

#### drawing_centerline

Centerlines: 2 point, edge to edge, 3 point / 2 point circle (edits the document (one undoable history entry)).

The centerline tools, on clicks `picks` (sheet mm): two_point (two points of one view: snap points, else the clicks themselves; centerline ends snap too), edge_to_edge (two edges, a cylinder's silhouettes too: their middle line; one silhouette alone: the cylinder's axis), circle_3_point (three snap points) and circle_2_point (center, then a point on the circle). Associative to the model points snapped. One edit with the tool's name.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "kind": "edge_to_edge", "picks": [[190, 150], [190, 170]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `kind` | one of `two_point`, `edge_to_edge`, `circle_3_point`, `circle_2_point` | required | Centerline tool. |
| `picks` | array of array of number | required | The clicks (sheet mm). |

#### drawing_virtual_sharp

Virtual sharp where two straight edges would meet (edits the document (one undoable history entry)).

The Virtual sharp tool: clicks on two straight edges of one view (sheet mm). Associative: dimensions can attach to it. One edit ("Virtual sharp").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "picks": [[190, 150], [200, 140]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `picks` | array of array of number | required | A point on each edge (sheet mm). |

#### drawing_hole_callout

Hole / thread callout on a hole seen as a circle (edits the document (one undoable history entry)).

The Hole/thread callout tool: `hole` is a click on the hole's circle (sheet mm); the callout text (diameter, depth, thread from the Hole feature) goes to `position`. One edit ("Hole callout").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "hole": [210.5, 160], "position": [230, 180]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `hole` | array of number | required | A point on the hole's circle (sheet mm). |
| `position` | array of number | required | Where the callout text goes (sheet mm). |

#### drawing_callout

Callout (balloon) with or without a leader (edits the document (one undoable history entry)).

The Callout tool and its dialog: with `anchor` (a click on an edge or point, or on a dimension's lines or text: the callout is attached to it, follows it and goes when it is deleted; sheet mm) the leader starts there (in an assembly view an empty `text` shows the part's BOM item number); without it the callout sits alone at `position`. One edit ("Callout").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "anchor": [200, 160], "position": [230, 185], "text": "1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `anchor` | array of number |  | Where the leader starts (sheet mm). Omit for a callout without a leader. |
| `position` | array of number | required | Where the callout goes (sheet mm). |
| `text` | string |  | Centre text (empty: the BOM item number in assembly views). The dialog's property lists, in this and the other texts: the part the callout points at as `{part.name}`, `description`, `number`, `revision`, `state`, `vendor`, `project`, `product_line`, `material`, `title1` to `title3`, `category`, `not_revision_managed`, `exclude_from_bom`, `unit_of_measure`, `mass`; its BOM row as `{bom.item}`, `number`, `description`, `quantity`; `{instance.designator}`. "----" where there is no value. |
| `above` | string |  | Text above. |
| `below` | string |  | Text below. |
| `left` | string |  | Text left. |
| `right` | string |  | Text right. |
| `border` | one of `none`, `circle`, `diamond`, `double_circle`, `flag`, `hexagon`, `octagon`, `rectangle`, `split_circle`, `square_circle`, `triangle`, `underline` |  | Border shape. |
| `chars` | integer |  | Border size in characters (0: tight fit). |
| `height` | number |  | Text height (mm). |

#### drawing_ordinate

Ordinate dimensions from a datum point (edits the document (one undoable history entry)).

The Ordinate dimension tool: `origin` is the datum (a vertex or circle center, sheet mm), `side` a click that sets the measured direction (beside the origin: horizontal values; above or below: vertical), then each of `points` adds an ordinate to the group. One edit per click, as with the mouse ("Ordinate dimension", then "Add to ordinate group"). With `group` (an ordinate dimension's id: its menu's Add to ordinate group), `points` go into that group, measured from its origin.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "origin": [180, 140], "side": [180, 130], "points": [[205.5, 160], [220, 140]]}
{"drawing": "Part 1 Drawing 1", "group": 9, "points": [[230, 140]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `origin` | array of number |  | The datum point (sheet mm); required without `group`. |
| `side` | array of number |  | Where the values line up (sheet mm); required without `group`. |
| `points` | array of array of number |  | Points to dimension (vertices, circle centers; sheet mm). |
| `group` | integer |  | An existing ordinate dimension to add `points` to. |

#### drawing_datum

Datum feature symbol (edits the document (one undoable history entry)).

The Datum tool: the triangle at `anchor` (sheet mm): on a GD&T frame edge or a dimension's lines when there (it follows them), else on the geometry (a vertex or edge point), the label box at `position` (at least 3 mm away). The label is the next free letter (A, B, …; I, O, Q, S, X, Z skipped) unless given. One edit ("Datum").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "anchor": [200, 140], "position": [200, 125], "label": "A"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `anchor` | array of number | required | Where the triangle attaches (sheet mm). |
| `position` | array of number | required | Where the label box goes (sheet mm). |
| `label` | string |  | Datum letter. |

#### drawing_datum_target

Datum target: area, style, origin and its distances (edits the document (one undoable history entry)).

The Datum dialog's Datum target tab, ✓ once per call ("Datum target"): the target at `anchor` (sheet mm; on a view's geometry it follows the view, in space a sheet point), its callout at `position` (at least 4 mm away), labelled the next set's first (A1, then B1…) unless `label`. `origin` (a point of the target's view) positions it: Length by `distance_x` along the X direction (the view's, or `x_edge`'s / a quarter turn clockwise from `y_edge`'s straight edge) and `distance_y` across it, `flip_x` / `flip_y` putting each on the other side; Angle by `diameter_distance` round the origin and `angle` (deg) from the reference (the view's X, or `reference_edge`), `flip` / `rotate` measuring the other way round or from the reference's other end, with `instances` targets spaced round the origin (the other way with `opposite_direction`) and `radial_lines`. Distances not given keep the target where it is (the flips from its side). A Custom area outlines the closed region round the target and has no origin. A new target shows no dimensions until drawing_annotation_edit show_dimensions.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "anchor": [150, 120], "position": [165, 135], "area": "circle", "diameter": "5 mm", "origin": [120, 100], "distance_x": "20 mm", "distance_y": "10 mm"}
{"drawing": "Part 1 Drawing 1", "anchor": [150, 120], "position": [165, 135], "origin": [130, 120], "positioning": "angle", "diameter_distance": "40 mm", "angle": 30, "instances": 4}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `anchor` | array of number | required | The target point (sheet mm). |
| `position` | array of number | required | Where the callout goes (sheet mm). |
| `label` | string |  | Label (default: the next set's, A1, B1…). |
| `area` | one of `point`, `dot`, `circle`, `rectangle`, `custom` |  | Target area. |
| `diameter` | string or number |  | Circle's area size ("25 mm"; a bare number is in workspace units; default 25 mm). |
| `width` | string or number |  | Rectangle's area width (default: no area size). |
| `height` | string or number |  | Rectangle's area height (default: the width). |
| `area_precision` | integer or string |  | Area size decimals 0–6, or "drawing". |
| `style` | one of `inside`, `outside`, `moveable_horizontal`, `moveable_horizontal_outside`, `moveable_rotational`, `moveable_rotational_outside` |  | Callout style. |
| `origin` | array of number |  | The point the distances measure from (sheet mm; in the target's view). |
| `positioning` | one of `length`, `angle` |  | Length or Angle. |
| `x_edge` | array of number |  | Length: a straight edge setting the X direction (sheet mm). |
| `y_edge` | array of number |  | Length: a straight edge setting the Y direction (sheet mm). |
| `distance_x` | string or number |  | Length: X distance. |
| `distance_y` | string or number |  | Length: Y distance. |
| `flip_x` | boolean |  | Length: the X distance to the other side. |
| `flip_y` | boolean |  | Length: the Y distance to the other side. |
| `reference_edge` | array of number |  | Angle: the Reference line, a straight edge (sheet mm). |
| `diameter_distance` | string or number |  | Angle: Diameter distance. |
| `angle` | number |  | Angle: degrees from the reference. |
| `flip` | boolean |  | Angle: measured the other way round. |
| `rotate` | boolean |  | Angle: measured from the reference's other end. |
| `instances` | integer |  | Angle: Instance count. |
| `radial_lines` | boolean |  | Angle: Radial lines. |
| `opposite_direction` | boolean |  | Angle: the instances go round the other way. |
| `precision_1` | integer or string |  | X / Diameter distance decimals 0–6, or "drawing". |
| `precision_2` | integer or string |  | Y distance / Angle decimals 0–6, or "drawing". |

#### drawing_centermark

Centermarks: single, circular (bolt circle) or linear (edits the document (one undoable history entry)).

The Centermark tool and dialog: `holes` are clicks on hole circles of one view (sheet mm). single: a mark on each, one edit each ("Centermark"). circular: marks aligned to the pattern, with the bolt circle and reference center (and radial lines) as the dialog's options; linear: marks with connecting lines; one edit ("Circular centermark" / "Linear centermark").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "holes": [[205.5, 160]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `kind` | one of `single`, `circular`, `linear` |  | Centermark type. |
| `holes` | array of array of number | required | A point on each hole's circle (sheet mm). |
| `reference_center` | boolean |  | Circular: mark the pattern's center. |
| `bolt_circle` | boolean |  | Circular: the bolt circle through the holes. |
| `radial_lines` | boolean |  | Circular: lines from the center to each hole. |
| `align_to_pattern` | boolean |  | Circular: marks rotated to the pattern. |
| `connecting_lines` | boolean |  | Linear: lines between the marks. |

#### drawing_centermark_resize

Lengthen or shorten a centermark's arms (drag of an arm end's grip) (edits the document (one undoable history entry)).

A centermark's arm-end grip dragged along its arm: all four arms end `reach` sheet mm from the center ("Resize centermark"). A Single mark takes any length; an automatic one never shorter than its default (live: the drag is refused), and keeps its length on reload without touching Drawing properties.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "center": [200.5, 160], "reach": 12}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `center` | array of number | required | The mark's center (sheet mm). |
| `reach` | number | required | How far the arm ends sit from the center (sheet mm). |

#### drawing_note

Note (text) with an optional leader (edits the document (one undoable history entry)).

The Note tool and panel: `text` (several lines with \n) placed at `position` (sheet mm); with `leader` (a vertex, circle center or edge point, sheet mm) a leader points there. `height` sets the text height (sheet mm; it becomes the drawing's note height default, as typing it in the panel does). One edit ("Note"). The panel's options: `font`, `bold`, `italic`, `underline`, `strikethrough`, `color`, `line_spacing`, `space_before` / `space_after`, `align` / `valign` (notes without leaders), `list`, `order`, `width`, flag notes (`flags`, `flag_shape`, `flag_size`). With `annotation`, Edit note… on that note: the fields given change it ("Edit note"; text "" deletes it: "Delete note").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "text": "BREAK ALL SHARP EDGES", "position": [30, 40]}
{"drawing": "Part 1 Drawing 1", "annotation": 7, "list": "numbers", "flags": [0], "font": "Tinos", "bold": true, "color": "FF0000"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `annotation` | integer |  | Edit… this note (its id, drawing_get) instead of placing one. |
| `text` | string |  | The note's text (required for a new note; editing: "" deletes the note). |
| `position` | array of number |  | Where the text goes (sheet mm; a new note). |
| `leader` | array of number |  | Where the leader points (a snap point, sheet mm; a new note). |
| `height` | number |  | Text height (mm). |
| `font` | one of `APMONO`, `ARComp`, `ARIsoP1`, `ARItal`, `ARMono`, `ARSimp`, `ARTxt`, `Arimo`, `DejaVu Sans`, `DejaVu Sans Mono`, `DejaVu Serif`, `Noto Sans`, `Noto Sans Chinese Simplified`, `Noto Sans Chinese Simplified Light`, `Noto Sans Chinese Traditional`, `Noto Sans Chinese Traditional Light`, `Noto Sans Japanese`, `Noto Sans Korean`, `Noto Sans UI`, `Noto Serif`, `Open Sans`, `Tinos` |  | Font family (the panel's Font list; Noto Sans is the note style's own). |
| `bold` | boolean |  | Bold (not with an SHX font). |
| `italic` | boolean |  | Italic (not with an SHX font). |
| `underline` | boolean |  | Underline. |
| `strikethrough` | boolean |  | Strikethrough. |
| `color` | string |  | Color: hex RRGGBB (the Note color dialog; 000000 is the ink, no override). |
| `line_spacing` | one of 1.0, 1.5, 2.0, 2.5, 3.0 |  | Line spacing. |
| `space_before` | boolean |  | Add (true) / Remove (false) space before paragraph. |
| `space_after` | boolean |  | Add (true) / Remove (false) space after paragraph. |
| `align` | one of `left`, `center`, `right`, `justify` |  | Horizontal alignment (notes without leaders). |
| `valign` | one of `top`, `middle`, `bottom` |  | Vertical alignment (notes without leaders). |
| `list` | one of `none`, `numbers`, `bullets`, `uppercase_letters`, `lowercase_letters` |  | List. |
| `order` | one of `top_to_bottom`, `bottom_to_top` |  | Note order. |
| `width` | number or null |  | Bounding box width (mm; lines wrap at it); null: as wide as the text. |
| `angle` | number |  | Rotation (degrees, counter-clockwise, whole degrees as the rotate grip; notes without leaders). |
| `flags` | array of integer |  | Flag notes: the flagged list items (0 = first line); [] clears. |
| `flag_shape` | one of `none`, `circle`, `diamond`, `double_circle`, `flag`, `hexagon`, `octagon`, `rectangle`, `square_circle`, `triangle`, `underline` |  | Flag notes border shape (default: the drawing's). |
| `flag_size` | integer |  | Flag notes border size in characters (0 = Tight fit). |

#### drawing_gdt

Geometric tolerance (feature control frame) (edits the document (one undoable history entry)).

The Geometric tolerance tool and dialog: the frame at `position` (sheet mm). Each row: `symbol` (position, concentricity, symmetry, parallelism, perpendicularity, angularity, cylindricity, flatness, roundness, straightness, profile_of_a_surface, profile_of_a_line, circular_runout, total_runout; later rows default to composite), `tolerance` with optional `before` / `after` (e.g. "Ø", "Ⓜ"), up to three `datums` ("A", "B Ⓜ"), and `prefix` / `suffix` texts; `upper` / `lower` texts above and below; `anchor`: its leader's point on the geometry. One edit ("Geometric tolerance").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "position": [240, 120], "rows": [{"symbol": "position", "tolerance": "⌀0.1", "datums": ["A", "B"]}]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `position` | array of number | required | Where the frame goes (sheet mm). |
| `rows` | array of object | required | Frame rows, top to bottom. |
| `upper` | string |  | Text above the frame. |
| `lower` | string |  | Text below the frame. |
| `leader` | one of `leader`, `all_around`, `all_over` |  | Leader type. |
| `anchor` | array of number |  | Where the leader points (sheet mm: a view's edge, vertex or circle point snaps to it), as clicking the geometry first does; else no leader (drawing_annotation_edit add_leader adds more). |

#### drawing_surface_finish

Surface finish symbol (edits the document (one undoable history entry)).

The Surface finish symbol tool and panel: the symbol at `position` (sheet mm) with `value` in its first right cell (the panel starts empty) and the rest of the dialog in `spec`. On a view's edge or a dimension's extension line it stands on it, turned square to it (drawing_annotation_edit `flip`: the other side); elsewhere it is free. One edit ("Surface finish").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "position": [210, 175], "value": "Ra 1.6"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `position` | array of number | required | Where the symbol sits (sheet mm). |
| `value` | string |  | The first right cell (the roughness, e.g. "Ra 3.2"). |
| `spec` | object |  | The rest of the dialog: `kind` (Basic, RemovalRequired, RemovalProhibited, IsoBasic, IsoRemovalRequired, IsoRemovalProhibited), `all_around`, `parens`, `left` (3 cells, top to bottom), `right` (the right cells after the first; more than 2 adds rows), `lay` (Angular, Circular, MultiDirectional, Parallel, Perpendicular, Protuberant, Radial). |

#### drawing_weld

Weld symbol (edits the document (one undoable history entry)).

The Weld symbol tool and dialog: the arrow points at `target` (a vertex, edge or point of a view, sheet mm), the reference line starts at `position`. `spec` is the dialog: `arrow` and `other` sides ({joint, size, depth, length, pitch, contour, finish, root, groove}; joints: None, SquareGroove, VGroove, UGroove, JGroove, BevelGroove, BevelButtBroadRoot, VFlareGroove, BevelFlareGroove, Bead, Fillet, PlugSlot, Seam, Spot, SeamCentered and SpotCentered on the other side only; contours: None, Flat, Convex, Concave; finishes: "", C, G, H, M, R, U), `spacer` (None, DoubleV, DoubleBevel, DoubleU, DoubleJ, DoubleFlareV, DoubleFlareBevel), `stagger`, `stagger_right`, `symmetric`, `flip`, `flip_id_line`, `all_around`, `flag` (None, Up, Down), `reference` (tail text). One edit ("Weld symbol").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "target": [200, 150], "position": [230, 120], "spec": {"arrow": {"symbol": "fillet", "size": "5"}}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `target` | array of number | required | What the arrow points at (sheet mm). |
| `position` | array of number | required | Where the reference line starts (sheet mm). |
| `spec` | object |  | The Weld symbol dialog (see the description); empty: no joint symbol. |

#### drawing_edge_condition

Edge condition symbol (edits the document (one undoable history entry)).

The Edge condition symbol tool and panel (ISO 13715): the leader points at `target` (an edge of a view, sheet mm), the glyph's corner at `position`. `direction` (Undefined, Vertical, Horizontal, Asymmetric), `main` (the main value, drawn as typed), `rows` (up to two {sign: None, +, -, ±; value: a number in drawing units or a length}: the first is drawn, both with Asymmetric), `all_around`, `parens` (the symbol in parentheses). One edit ("Edge condition symbol").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "target": [200, 150], "position": [215, 165], "rows": [{"sign": "+", "value": 0.3}]}
{"drawing": "Part 1 Drawing 1", "target": [200, 150], "position": [185, 165], "direction": "Asymmetric", "rows": [{"sign": "+", "value": "0.3 mm"}, {"sign": "-", "value": "0.1 mm"}], "all_around": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `target` | array of number | required | The edge the leader points at (sheet mm). |
| `position` | array of number | required | Where the symbol goes (sheet mm): its glyph's corner. |
| `direction` | one of `Undefined`, `Vertical`, `Horizontal`, `Asymmetric` |  | Direction. |
| `main` | string |  | The main value (left of the glyph), as typed. |
| `rows` | array of object |  | The panel's two rows: {sign, value}. |
| `all_around` | boolean |  | All around. |
| `parens` | boolean |  | ( ): the symbol in parentheses. |

#### drawing_revision_table

Revision table (rows from the document's releases) (edits the document (one undoable history entry)).

The Revision table tool and dialog: the table with its fixed corner at `position` (sheet mm). Its rows are the drawing's revisions from releases. One edit ("Revision table").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "position": [415, 290]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `position` | array of number | required | Where the fixed corner goes (sheet mm). |
| `corner` | one of `top_left`, `top_right`, `bottom_left`, `bottom_right` |  | The table's fixed corner. |
| `visible_rows` | integer |  | Rows shown. |
| `newest_top` | boolean |  | Newest revision at the top. |
| `see_sheet1` | boolean |  | Show "See sheet 1" on other sheets (else Linked; live's new table: See sheet 1). |
| `hide_callouts` | boolean |  | Hide revision callouts. |

#### drawing_revision_callout

Revision callout (triangle with the revision) (edits the document (one undoable history entry)).

Add revision callout: the triangle at `position` (sheet mm) with `revision` (default: the latest revision, else "A"). One edit ("Revision callout").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "position": [100, 100], "revision": "B"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `position` | array of number | required | Where the callout goes (sheet mm). |
| `revision` | string |  | Revision label. |

#### drawing_table

General table (rows x columns of text) (edits the document (one undoable history entry)).

The Table tool and dialog: an empty table of `rows` x `columns` (defaults 2 x 2; 1–60 x 1–20) with an optional title row and header row, its fixed corner at `position` (sheet mm). One edit ("Table"). Fill it with drawing_table_cell.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "position": [20, 280], "rows": 3, "columns": 2, "header_row": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `position` | array of number | required | Where the fixed corner goes (sheet mm). |
| `rows` | integer |  | Rows. |
| `columns` | integer |  | Columns. |
| `title_row` | boolean |  | A title row on top. |
| `header_row` | boolean |  | A header row. |
| `corner` | one of `top_left`, `top_right`, `bottom_left`, `bottom_right` |  | The table's fixed corner. |

#### drawing_table_cell

Type text into a general table cell (edits the document (one undoable history entry)).

The cell editor of a general table: `text` into cell (`row`, `column`), counted from 0 (the header row, if any, is row 0). The table grows when the cell lies beyond it. The cell panel's options: `font`, `bold`, `italic`, `underline`, `strikethrough`, `align`, `valign`, `height` (mm, null: the table's); drawing_get lists a table's `cell_formats`. One edit ("Edit cell").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "table": 5, "row": 0, "column": 0, "text": "Finish"}
{"drawing": "Part 1 Drawing 1", "table": 5, "row": 1, "column": 0, "bold": true, "valign": "top", "height": 5}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `table` | integer | required | Table id (drawing_get). |
| `row` | integer | required | Row. |
| `column` | integer | required | Column. |
| `text` | string |  | Cell text (kept when only the panel's options are given). |
| `font` | one of `APMONO`, `ARComp`, `ARIsoP1`, `ARItal`, `ARMono`, `ARSimp`, `ARTxt`, `Arimo`, `DejaVu Sans`, `DejaVu Sans Mono`, `DejaVu Serif`, `Noto Sans`, `Noto Sans Chinese Simplified`, `Noto Sans Chinese Simplified Light`, `Noto Sans Chinese Traditional`, `Noto Sans Chinese Traditional Light`, `Noto Sans Japanese`, `Noto Sans Korean`, `Noto Sans UI`, `Noto Serif`, `Open Sans`, `Tinos` |  | Cell panel: Font. |
| `bold` | boolean |  | Cell panel: Bold (not with an SHX font). |
| `italic` | boolean |  | Cell panel: Italic (not with an SHX font). |
| `underline` | boolean |  | Cell panel: Underline. |
| `strikethrough` | boolean |  | Cell panel: Strikethrough. |
| `align` | one of `left`, `center`, `right` |  | Cell panel: Horizontal alignment. |
| `valign` | one of `top`, `middle`, `bottom` |  | Cell panel: Vertical alignment. |
| `height` | number or null |  | Cell panel: Text height (mm); null: the table's. |

#### drawing_view_table

Place a BOM, cut list or hole table of a view (edits the document (one undoable history entry)).

The BOM table, Cut list table and Hole table tools: the table of `view` with its anchor corner at `position` (sheet mm): the reply's `corner`, a BOM's top right as in Onshape (A3: [410, 287] is the frame's top right). A reply `warning` says when the table runs off the sheet. A cut list table may instead take `composite` (its dialog's Insert › Select a composite part): `{studio, part}`, a composite part of any Part Studio of the document (a Cut list feature's), whose members it lists; no `view` then. A hole table measures from `origin` (a vertex or circle center of the view, sheet mm); `more_views` adds further views of the same part, each `{view, origin}` (live request 1744: a hole seen again is listed once, the others join their size's rows; tags in the first view only). One edit with the tool's name.

Examples:

```json
{"drawing": "Assembly 1 Drawing 1", "kind": "bom", "view": 3, "position": [410, 287]}
{"drawing": "Part 1 Drawing 1", "kind": "hole", "view": 3, "origin": [180, 140], "position": [20, 280]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `kind` | one of `bom`, `cut_list`, `hole` | required | Table tool. |
| `view` | integer |  | The view the table lists (not with `composite`). |
| `composite` | object |  | Cut list table: the composite part listed, `{studio, part}` (Part Studio and part, each a name or id). |
| `origin` | array of number |  | Hole table: the origin vertex (sheet mm). |
| `more_views` | array of object |  | Hole table: further views of the same part, each {view, origin}. |
| `position` | array of number | required | Where the table goes (sheet mm). |
| `template` | one of `follow_assembly`, `onshape_default` |  | BOM: Template (Follow assembly / Onshape Default BOM). |
| `bom_type` | one of `flattened`, `structured_top_level`, `structured_multi_level` |  | BOM: BOM type. |
| `order` | one of `top_to_bottom`, `bottom_to_top` |  | BOM, cut list: Order. |
| `corner` | one of `top_right`, `top_left`, `bottom_right`, `bottom_left` |  | Select fixed corner (`position` is that corner; default top right). |
| `file` | string |  | BOM data…: a CSV file tab of this document (its rows become the table, the first one the header). |
| `path` | string |  | BOM data…: a local CSV file (imported as a tab first). |
| `assembly` | string |  | BOM: the Source is an assembly (name or id) instead of a view's: one of this document's (Current document › Assemblies), or with `document` one of that document's (Other documents…); no `view`. |
| `document` | string |  | BOM: Other documents…: the other document's path, its `assembly` at `version`. |
| `version` | string |  | With `document`: its version by name (default its latest version, else its Main workspace as it is now). |

#### drawing_view_display

Show/hide, View orientation and Tangent edges of a view (edits the document (one undoable history entry)).

The view menu's Show/hide ▸ toggles (true shows, false hides; the menu only offers what applies to the view), View orientation ▸ and Tangent edges ▸. Each field given is one edit with the menu's edit text ("Hidden lines", "View orientation", "Tangent edges"...), in the order listed.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3, "tangent_edges": "phantom", "hidden_lines": true}
{"drawing": "Part 1 Drawing 1", "view": 3, "orientation": "isometric"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View id (drawing_get). |
| `tangent_edges` | one of `hidden`, `solid`, `phantom` |  | Tangent edges ▸ Hidden / Solid / Phantom. |
| `orientation` | string |  | View orientation ▸: front, back, top, bottom, left, right, isometric, or (base views) a named view of the source. On a projected view its base turns so that this view shows it, the family following. |
| `hidden_lines` | boolean |  | Show/Hide hidden lines |
| `shaded` | boolean |  | Show/Hide shaded view |
| `threads` | boolean |  | Show/Hide threads |
| `faulty_parts` | boolean |  | Show/Hide faulty parts |
| `part_intersections` | boolean |  | Show/Hide part intersections (assembly views; live draws nothing different) |
| `sketches` | boolean |  | Show/Hide sketches (assembly views: the inserted sketches) |
| `offset_cut_lines` | boolean |  | Show/Hide offset cut lines (section views: a line across the hatch where the cutting line steps) |
| `sketch_points` | boolean |  | Show/Hide sketch points (views showing sketches) |
| `auto_centermarks` | boolean |  | Show/Hide auto centermarks (showing them again brings back deleted ones) |
| `centerlines` | boolean |  | Show/Hide centerlines (views with cylinder axes seen from the side) |
| `center_of_mass` | boolean |  | Show/Hide center of mass (part views, not flat patterns) |
| `bend_lines` | boolean |  | Show/Hide bend lines (flat pattern views) |
| `bend_notes` | boolean |  | Show/Hide bend notes (flat pattern views) |

#### drawing_view_edit

Rotate, order, align, move to sheet or copy a view; remove its crop, breaks or broken-out sections (edits the document (one undoable history entry)).

The view menu's actions, one edit each:
- `rotate`: `by` degrees counter-clockwise (Rotate ▸ 90° counter-clockwise = 90, clockwise = -90, 180°) or `to` an absolute angle (Custom angle…; 0 = Reset rotation). "Rotate view". Views without children and not aligned with a parent (none, a detail view's, or its alignment suppressed), as the rotation angle.
- `rotate_to_edge`: Rotate view ▸ Vertical to… / Horizontal to… (`direction`): turn by the smallest angle so the straight edge of the view at `edge` (sheet mm) is vertical / horizontal; the same views.
- `order`: Order ▸ Bring to front / Send to back (`to`: front | back).
- `align`: Align views ▸ Vertically / Horizontally (`direction`): the view's center lines up with view `with`'s.
- `suppress_alignment`: (Un)suppress alignment with parent (`on`, default true); projected, auxiliary and section views; a rotated view can't be re-aligned.
- `flip_direction`: section views: Flip direction (the view looks the other way across the cutting line).
- `cutting_line_angle`: section views with a two-point cutting line: Cutting line angle… `to` degrees (the line turned about its middle, its length kept). "Cutting line angle".
- `remove_crop`, `remove_breaks` (Remove all breaks), `remove_broken_out` (Remove section, broken-out section `index`); a removed crop or broken-out section leaves its boundary on the sheet as a sketch circle, polygon or spline (live).
- `move_to_sheet`: Move to sheet… `to_sheet` (number or name; omitted: a new sheet); the view moves alone, linked to its parent.
- `unpin_reference`: Unpin view reference (every view of the same source and part shows the workspace again).
- `copy`: Copy then Paste: the view with its derived views, annotations and tables, pasted centered `at` (sheet mm) on sheet `to_sheet` (default this one); "Paste views"; the reply's `pasted` lists the new view ids.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3, "action": "rotate", "by": -90}
{"drawing": "Part 1 Drawing 1", "view": 4, "action": "align", "with": 3, "direction": "vertical"}
{"drawing": "Part 1 Drawing 1", "view": 3, "action": "move_to_sheet", "to_sheet": 2}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View id (drawing_get). |
| `action` | one of `rotate`, `rotate_to_edge`, `order`, `align`, `suppress_alignment`, `flip_direction`, `cutting_line_angle`, `remove_crop`, `remove_breaks`, `remove_broken_out`, `move_to_sheet`, `unpin_reference`, `copy` | required | The menu action. |
| `by` | number |  | rotate: degrees counter-clockwise to add. |
| `to` | number or string |  | rotate: the absolute angle (degrees); order: "front" or "back". |
| `edge` | array of number |  | rotate_to_edge: a point on a straight edge of the view (sheet mm). |
| `direction` | one of `vertical`, `horizontal` |  | rotate_to_edge, align. |
| `with` | integer |  | align: the view to line up with. |
| `on` | boolean |  | suppress_alignment: suppress (true) or unsuppress. |
| `to_sheet` | integer or string |  | move_to_sheet / copy: the target sheet, number (1 = first) or name. |
| `index` | integer |  | remove_broken_out: which broken-out section (0-based, drawing_get; default 0). |
| `at` | array of number |  | copy: where the copy's center goes (sheet mm; default 20 mm right of and below the view). |

#### drawing_view_properties

Read or change a view's View properties (edits the document (one undoable history entry)).

The View properties dialog of one view (live drawing/177). Without `set`, replies with its fields as the dialog opens (`properties`). `set` changes the fields it names (same names), then ✓: scale ("1:2", or null to inherit), sheet_scale (inherit from the sheet rather than the parent), rotation (degrees; views without a parent or children), tangent_edges, best_quality, orientation / named_view (base views), explode_position and display_state (assemblies; child views: null = Follow parent), suppress_alignment, sync_breaks (projected and section views: Synchronize breaks from parent), cut_from_section, sketch_appearances, model_annotations, simplification + simplification_value, name, view_label, label (section / detail views: the letter), prefix / suffix (section / detail views; "\n" starts a line), scale_label, sheet (moves the view, linked to its parent). One edit ("View properties").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3}
{"drawing": "Part 1 Drawing 1", "view": 3, "set": {"scale": "1:2", "name": "Main", "view_label": true}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View id (drawing_get). |
| `set` | object |  | Fields to change (see the reply without `set`). |

#### drawing_view_show_hide

Show/hide parts, sketches or edges of a view (edits the document (one undoable history entry)).

The Show/hide parts…, Show/hide sketches… and Show/hide edges… dialogs, ✓ each (one edit each: "Show/hide parts", "Show/hide sketches", "Show/hide edges"). `hidden_parts`: the parts left out of the view (names; views of a whole Part Studio or assembly). `shown_sketches`: the source's sketches shown (names; part views). `toggle_edges`: points on model edges of the view (sheet mm), each hidden, or shown again when hidden; `show_all_edges` first shows every hidden edge.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3, "hidden_parts": ["Part 2"]}
{"drawing": "Part 1 Drawing 1", "view": 3, "toggle_edges": [[190, 175]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View id (drawing_get). |
| `hidden_parts` | array of string |  | Part names to hide (replaces the list; [] shows all). |
| `shown_sketches` | array of string |  | Sketch names to show (replaces the list). |
| `toggle_edges` | array of array of number |  | Edge points (sheet mm) to hide / show. |
| `show_all_edges` | boolean |  | Show every hidden edge first. |

#### drawing_view_move

Drag a view on its sheet (edits the document (one undoable history entry)).

Drag `view` by `by` (sheet mm, [dx, dy]), as a drag in the sheet: the views aligned with it follow, each only across its alignment axis (Front dragged: Top follows in x, Right in y), a view dragged across its axis takes its parent along (Right dragged down moves Front down), an isometric or detail view follows its parent whole, and one with "Suppress alignment with parent" stays; the notes and callouts attached to a moved view go along. One edit ("Move view"). Replies with the sheet (`views` with their positions).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 1, "by": [40, -20]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View id (drawing_get). |
| `by` | array of number | required | The drag, sheet mm [dx, dy]. |
| `with` | array of integer |  | Other views selected with it (ids): they move by the same drag. |

#### drawing_view_linestyle

Adjust linestyle of model edges in a view (edits the document (one undoable history entry)).

View menu › Adjust linestyle… (live drawing/443–446): the model edges of `view` at `edges` (points on them, sheet mm) get Linestyle `linestyle` (solid, phantom, center, dashed, dotted; default solid), Dashes `dashes` (scale, default 1; not for solid), Thickness `thickness` (mm, one of 0.13–2.00; default 0.35) and `color` ([r, g, b] 0–255; default the drawing's); `revert` instead puts them back to the drawing properties. One edit ("Adjust linestyle").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 3, "edges": [[190, 175]], "linestyle": "phantom", "thickness": 0.5}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | View id (drawing_get). |
| `edges` | array of array of number | required | Points on the model edges (sheet mm). |
| `linestyle` | one of `solid`, `phantom`, `center`, `dashed`, `dotted` |  | Linestyle. |
| `dashes` | number |  | Dash scale (not for solid). |
| `thickness` | number |  | Line thickness, mm. |
| `color` | array or null |  | Line color. |
| `revert` | boolean |  | Revert to drawing properties. |

#### drawing_sheet

Add, rename, duplicate, copy, move or delete a sheet, or change its Sheet properties (edits the document (one undoable history entry)).

The Sheets panel's sheet menu and the Sheet properties dialog, on sheet `sheet` (default: the one shown):
- `add`: Insert sheet after it (same size, scale and title block; "Add sheet").
- `rename`: Rename… to `name` ("Rename sheet").
- `duplicate`: Duplicate, right after it, "<name> copy" ("Duplicate sheet").
- `copy`: Copy then Paste: appended at the end, "<name> (1)" ("Paste sheet").
- `move`: Move up / Move down to position `to` (1 = first; "Move sheet").
- `delete`: Delete (never the last sheet; "Delete sheet").
- `properties`: without `set`, replies with the dialog's fields (`properties`); `set` changes scale ("1:2"), size ("A3", "A Portrait"…, "Custom"), width / height (mm; Custom), zones ([horizontal, vertical], 0–20 even; Custom), zone_start (bottom_right | top_left), border (Custom), dwt (a DWT file tab: Select a DWT) or dwt: null (Format › Custom), reference ("Unassigned": the title block's part properties empty; null: the sheet's part); one edit each ("Select a DWT", "Format", "Sheet scale", "Sheet size", "Sheet zones", "Sheet border", "Sheet reference").
Replies with the sheet acted on (`sheet`, 1 = first) and the sheet list.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "action": "add"}
{"drawing": "Part 1 Drawing 1", "sheet": 2, "action": "rename", "name": "Details"}
{"drawing": "Part 1 Drawing 1", "action": "properties", "set": {"scale": "1:2", "size": "A2"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `action` | one of `add`, `rename`, `duplicate`, `copy`, `move`, `delete`, `properties` | required | The sheet menu action. |
| `name` | string |  | rename: the new name. |
| `to` | integer |  | move: the new position (1 = first). |
| `set` | object |  | properties: fields to change (see the reply without `set`). |

#### drawing_table_edit

Edit a table from its menus: cells, merge, rows / columns, size, split, order, corner, text height (edits the document (one undoable history entry)).

The table context menus, one edit each. Cells are (`row`, `column`) counted from 0 below the title (the header is row 0); a block of cells runs to (`to_row`, `to_column`).
- `format_cell`: Format cell… (`scope` cell | row | column | table; `align` left | center | right, `bold`, `height` mm or null for the table's) ("Format cells").
- `merge_right` / `merge_below` ("Merge cells"), `unmerge` ("Unmerge cells").
- General tables, a block selected: `merge` (`mode` all | horizontal | vertical), `insert` (`at` column_left | column_right | row_above | row_below), `remove` / `duplicate` (`what` columns | rows); edit texts the menu's ("All", "Column Left", "Rows"…).
- `columns_equally` / `rows_equally`: Size ▸ — of the block's columns / rows when a block is given (two or more), else the whole table.
- `resize`: Resize… column `column`'s `width` and the row `height` (mm) ("Resize cell").
- BOM, cut list, hole and custom tables: `split` below displayed row `row` ("Split table"; the reply's `table` is the new part), `unsplit` ("Unsplit table").
- Hole tables: `flip_x`, `flip_y`, `precision` (`decimals` 0–4 or null for the drawing's).
- `order` (`to` top_to_bottom | bottom_to_top; BOM, cut list and hole tables), `show_location` (`on`: a hole table's X LOC / Y LOC columns, Show location data), `collapse_tags` (`on`: with location data off, a row per hole size tagged by its letter, the view's tags too; Collapse tags), `bom_type` (`to` flattened | structured_top_level | structured_multi_level; structured is Multi level).
- `fixed_corner` (`to` top_right | top_left | bottom_right | bottom_left; the table stays put), `text_height` (`to` 2.5 | 3 | 3.5 | 5 mm), `fit` (Fit to content).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "table": 2, "action": "merge_right", "row": 1, "column": 0}
{"drawing": "Part 1 Drawing 1", "table": 2, "action": "insert", "row": 0, "column": 1, "at": "column_right"}
{"drawing": "Part 1 Drawing 1", "table": 4, "action": "split", "row": 5}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `table` | integer | required | Table id (drawing_get). |
| `action` | one of `format_cell`, `merge_right`, `merge_below`, `merge`, `unmerge`, `insert`, `remove`, `duplicate`, `columns_equally`, `rows_equally`, `resize`, `split`, `unsplit`, `flip_x`, `flip_y`, `precision`, `show_location`, `collapse_tags`, `order`, `bom_type`, `fixed_corner`, `text_height`, `fit` | required | The menu action. |
| `row` | integer |  | The cell's row (0 = header / first row). |
| `column` | integer |  | The cell's column. |
| `to_row` | integer |  | A block's last row (default `row`). |
| `to_column` | integer |  | A block's last column (default `column`). |
| `scope` | one of `cell`, `row`, `column`, `table` |  | format_cell: what it applies to. |
| `align` | one of `left`, `center`, `right` |  | format_cell: horizontal alignment (default: the cell's). |
| `bold` | boolean |  | format_cell: bold (default: the cell's). |
| `height` | number or null |  | format_cell: text height mm (null: the table's); resize: row height mm. |
| `width` | number |  | resize: column width mm. |
| `mode` | one of `all`, `horizontal`, `vertical` |  | merge. |
| `at` | one of `column_left`, `column_right`, `row_above`, `row_below` |  | insert. |
| `what` | one of `columns`, `rows` |  | remove, duplicate. |
| `decimals` | integer or null |  | precision. |
| `on` | boolean |  | show_location, collapse_tags. |
| `to` | string or number |  | order, bom_type, fixed_corner, text_height: the choice. |

#### drawing_annotation_edit

Edit an annotation from its menus: jogs, leaders, nodes, foreshorten, groups, align centermark, stacked callouts (edits the document (one undoable history entry)).

The annotation context menus, one edit each with the menu's edit text:
- Linear dimensions: `add_jog` / `remove_jog` on extension line `line` (0 / 1; a 45° jog, 11.2 mm; a short line first moves the dimension line out); linear and ordinate dimensions: `break` (`on`: Break / Unbreak dimension).
- `add_leader` to `point` (sheet mm; a vertex or edge point of a view, else the sheet) on GD&T frames, callouts, surface finish and weld symbols and notes (a note's starts at its landing's bend; a note's or callout's at `from_node` [leader, node]); `remove_leaders` (a callout's added ones).
- Note and callout leaders (a callout's leader 0 is the one to its anchor, then the added ones; drawing_get `leaders`): `add_node` on leader `leader` at `point` (on the leader line), `remove_node` (`leader`, `node`; its branches then start at the bend), `delete_leader` (`leader`; a callout's leader 0 leaves it in space), `move_leader` (Move by grip: leader `leader`'s end to `point`; onto a vertex, circle center or edge it attaches there, elsewhere it stays on the sheet; a callout's leader 0 only onto a model point).
- Radius dimensions with their text inside the arc: `foreshorten` (the leader jogs to end at `point`); `remove_foreshorten` (the straight leader back, the value where it was).
- Surface finish symbols on an edge: `flip` (to the edge's other side).
- Datum targets: a new one draws no position dimensions (as live); `show_dimensions` (`all`: All targets, else This target; basic, boxed dimensions from its origin), `hide_dimension`.
- Notes and callouts: `group` with view `view` (they move with it; `with`: more annotation ids), `remove_from_group`; `group_annotation` with `with`, `remove_annotation_from_group`.
- Centermarks: `align_centermark` to the straight edge at `point`.
- Centerlines (drag their grips): `centerline_end` slides tip `end` along the line to `point` (how far the line runs past its picked point, or short of it); `attach_centerline` puts end `end` on the view's point at `point`; `move_centerline` puts an edge to edge one's middle at `point`.
- Callouts (with a BOM table in the drawing): `stacked_callouts` — the `parts` (names) stacked under it (Add stacked callouts…; [] clears).
- Ordinate dimensions: `reset_ordinate` (Reset ordinate; as in the editor nothing moves: the values always sit on the group's text line, so no edit).
- Linear dimensions: `orientation` (`value` horizontal / vertical / aligned: "Dimension orientation"); dimensions: `flip_arrows` (the flip node: "Flip arrows"); maximum / minimum dimensions: `arc_condition` (`end` 0 / 1, `value` center / minimum / maximum: "Arc condition").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "annotation": 12, "action": "add_jog", "line": 0}
{"drawing": "Part 1 Drawing 1", "annotation": 14, "action": "add_leader", "point": [190, 175]}
{"drawing": "Part 1 Drawing 1", "annotation": 15, "action": "group_annotation", "with": [16]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `annotation` | integer | required | Annotation id (drawing_get). |
| `action` | one of `add_jog`, `remove_jog`, `add_leader`, `remove_leaders`, `add_node`, `remove_node`, `delete_leader`, `move_leader`, `foreshorten`, `remove_foreshorten`, `hide_dimension`, `show_dimensions`, `flip`, `group`, `remove_from_group`, `group_annotation`, `remove_annotation_from_group`, `align_centermark`, `centerline_end`, `move_centerline`, `attach_centerline`, `stacked_callouts`, `break`, `reset_ordinate`, `orientation`, `flip_arrows`, `arc_condition` | required | The menu action. |
| `line` | one of 0, 1 |  | add_jog / remove_jog: the extension line. |
| `point` | array of number |  | foreshorten: where the jogged leader ends; add_leader: where it points; add_node: on the leader line; move_leader: where the leader's end goes; align_centermark: on a straight edge; centerline_end: where the end goes (projected onto the line); move_centerline: the new middle (sheet mm). |
| `leader` | integer |  | add_node / remove_node / delete_leader / move_leader: the leader (a note's 0 = first; a callout's 0 = the one to its anchor). |
| `node` | integer |  | remove_node: the node (0 = nearest the note). |
| `from_node` | array of integer |  | add_leader on a note or callout: branch from [leader, node]. |
| `all` | boolean |  | show_dimensions: All targets. |
| `view` | integer |  | group: the view to group with. |
| `with` | array of integer |  | group / group_annotation: the other annotations. |
| `parts` | array of string |  | stacked_callouts: part names. |
| `on` | boolean |  | break: Break (true) or Unbreak (false) dimension. |
| `value` | one of `horizontal`, `vertical`, `aligned`, `center`, `minimum`, `maximum` |  | orientation: horizontal / vertical / aligned; arc_condition: center / minimum / maximum. |
| `end` | one of 0, 1 |  | arc_condition: the end (0 = end 1); centerline_end / attach_centerline: the end (0 = first). |

#### drawing_mbd

MBD status: the model datums of the drawing's Part Studios, and a row's Show (edits the document (one undoable history entry)).

The MBD status panel: each model datum (from the Part Studios the views show; `all_sheets` or the shown sheet's) with whether some view shows it. `show` (a row's Show: `name`) puts a hidden one back where it was; refused, as live, when its view shows no model annotations. One edit ("Show").

Examples:

```json
{"drawing": "Drawing 1"}
{"drawing": "Drawing 1", "show": "Datum A"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `all_sheets` | boolean |  | List every sheet's (the panel's All models), not only the shown sheet's. |
| `show` | string |  | Show this row (its name). |

#### drawing_table_properties

A placed table's properties (BOM, cut list, revision, custom or general table) (edits the document (one undoable history entry)).

The table's right-click › … table properties dialog, one edit with its name. BOM: `structured`, `bottom_to_top`, `template` (follow_assembly: the assembly BOM's columns | onshape_default: Item, Quantity, Part number, Description), `corner` ("BOM table properties"); cut list: `bottom_to_top`, `corner` ("Cut list table properties"); revision: `see_sheet1`, `visible_rows` (1-100), `newest_top`, `hide_callouts`, `corner` ("Revision table properties"); custom: `bottom_to_top`, `corner` ("Custom table properties"; its table and Part Studio: drawing_custom_table with `id`); general and hole tables: Table properties… `corner`, the table staying where it is ("Table fixed corner"). Fields not given keep their values; a field the table's dialog doesn't have is refused.

Examples:

```json
{"drawing": "Assembly 1 Drawing 1", "table": 1, "structured": true, "corner": "top_left"}
{"drawing": "Part 1 Drawing 1", "table": 2, "visible_rows": 8, "newest_top": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `table` | integer | required | Table id (drawing_get). |
| `corner` | one of `top_left`, `top_right`, `bottom_left`, `bottom_right` |  | Fixed corner. |
| `structured` | boolean |  | BOM: Structured (else Flattened). |
| `bom_type` | one of `flattened`, `structured_top_level`, `structured_multi_level` |  | BOM: BOM type (Flattened / Structured - Top level / Structured - Multi level; `structured` true is Multi level). |
| `template` | one of `follow_assembly`, `onshape_default` |  | BOM: Template (Follow assembly \| Onshape Default BOM). |
| `bottom_to_top` | boolean |  | BOM, cut list, custom: rows bottom to top. |
| `see_sheet1` | boolean |  | Revision: "See sheet 1" on the other sheets (else Linked). |
| `visible_rows` | integer |  | Revision: visible rows. |
| `newest_top` | boolean |  | Revision: order Bottom to top (newest at the top). |
| `hide_callouts` | boolean |  | Revision: hide callouts no longer in the table. |
| `configuration` | object or null |  | Cut list: Change configuration... — the table's own configuration of the Part Studio, {input name or id: value} (a list input takes its option's name); the views keep theirs (live). null: back to its view's. |

#### drawing_copy

Copy views (with their derived views, annotations and tables), or annotations and tables.

Copy (Ctrl+C, the view and annotation menus): with `views`, those views with the views derived from them and their annotations; else the `annotations` and `tables`. Kept for drawing_paste in this session, and returned as `clipboard` (the editor's clipboard text, to paste into another session or drawing).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "views": [2]}
{"drawing": "Part 1 Drawing 1", "annotations": [3, 4]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `views` | array of integer |  | View ids. |
| `annotations` | array of integer |  | Annotation ids (without `views`). |
| `tables` | array of integer |  | Table ids (without `views`). |

#### drawing_paste

Paste copied views, annotations and tables centered at a point (edits the document (one undoable history entry)).

Paste (Ctrl+V, the drawing menus): what drawing_copy copied (or `clipboard` text), centered on `position` (sheet mm), one edit "Paste views". Returns the new view ids and annotation ids. Views paste only between drawings of one workspace, as in Onshape: views copied in another document or workspace are refused ("Views could not be copied between documents." / "… between workspaces.").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "position": [300, 150]}
{"drawing": "Part 1 Drawing 1", "sheet": 2, "position": [200, 150]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `position` | array of number | required | Where the copy's center goes (sheet mm). |
| `clipboard` | string |  | Clipboard text from drawing_copy (default: this session's copy). |

#### drawing_change_configuration

Show another configuration in the views of a reference (edits the document (one undoable history entry)).

Sheets panel › reference › Change configuration... (Onshape): every base view of `view`'s reference (its Part Studio, part and version) that shows the same configuration as `view`, on every sheet, shows `configuration`, with the views derived from them; views of the reference at another configuration keep theirs. Inputs not given keep the reference's current values. With `family`, as in a view's own menu, only the views hanging from the same base view change. One edit "Change configuration".

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 1, "configuration": {"Size": "Large"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | A view of the reference. |
| `family` | boolean |  | Only `view`'s family: its base view and the views derived from it. Default: every view of the reference at the same configuration. |
| `configuration` | object | required | {input id or name: value} (list option id or name, true/false, an expression). |

#### drawing_paste_table

Paste spreadsheet cells as a new table (edits the document (one undoable history entry)).

Paste as table: spreadsheet cells (the HTML a spreadsheet copies, else its text: rows of tab-separated cells) become a general table with its top-left corner at `position` (sheet mm); one edit "Paste as table". From HTML the table keeps merged cells, text size, bold / italic / underline / strikethrough and cell widths and heights (background, text color and links are dropped; a partly-formatted cell loses its formatting); every cell is centred. Returns the table id.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "text": "Item\tQty\nBolt\t4", "position": [20, 280]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `text` | string |  | Rows separated by newlines, cells by tabs. |
| `html` | string |  | The clipboard's HTML (text/html) with a <table>: used when it has one. |
| `position` | array of number | required | Top-left corner (sheet mm). |

#### drawing_replace

Replace a view's model reference, or a BOM table's assembly (edits the document (one undoable history entry)).

With `view`: the reference's Replace… (sheets panel reference row): on every sheet, the base views showing that view's source (and part) at its version and configuration show `source` (and `part`) instead, with the views derived from them. With `family` too, as from a base view's own row, only the views hanging from the same base view change. With `table` (a BOM table): its Replace, every base view on the sheet showing the table's assembly at its version shows `source`. One edit "Replace".

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 1, "source": "Part Studio 2"}
{"drawing": "Assembly 1 Drawing 1", "table": 1, "source": "Assembly 2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer |  | A view whose reference to replace. |
| `family` | boolean |  | With `view`: only its family, its base view and the views derived from it. Default: every view of the reference at the same configuration. |
| `table` | integer |  | A BOM table whose source to replace (instead of `view`). |
| `source` | string | required | The new Part Studio or Assembly (tab name or id). |
| `part` | string |  | With `view`: the new part (id or name) of a Part Studio; default the whole Part Studio. |
| `configuration` | object |  | The configuration of `source`: {input name or id: value} (a list input takes its option's name). Default its default, whatever the old views showed. |
| `document` | string |  | Other documents: `source` is of this document's file (path), at `version`. |
| `version` | string |  | With `document`: its named version ("V1"). |

#### drawing_replicate

Replicate annotations from one view onto another (beta) (edits the document (one undoable history entry)).

Select for replication ▸ View (or Region… with `region`), then Replicate annotations on view `to`: a copy of each annotation where `to` shows the same geometry (each reference the same model point, or a vertex / circle center at the mapped spot); the others are skipped. With a region, `at` is where its box's center goes on `to` (sheet mm; the first reference snaps to the nearest matching vertex or center inside the placed box). One edit "Replicate annotations"; the reply's message is the editor's ("Successfully replicated 7/7 annotations").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "from": 1, "to": 5}
{"drawing": "Part 1 Drawing 1", "from": 1, "region": [[180, 150], [230, 190]], "to": 5, "at": [320, 170]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `from` | integer | required | The view whose annotations to replicate. |
| `region` | array of array of number |  | Region…: two opposite corners (sheet mm); only the annotations drawn inside. |
| `to` | integer | required | The view to copy them onto. |
| `at` | array of number |  | With `region`: the box's center on `to` (sheet mm). |

#### drawing_switch_to_reference

The Part Studio, Assembly or Feature Studio a view or table refers to (Switch to …).

Switch to reference (view reference menu), Switch to <assembly> (BOM table), Switch to Custom tables : <Part Studio> / Switch to <Feature Studio> (custom table): the target tab (id, name, kind), the part a view shows, a pinned version. With the app open on the document (live mode) the window switches to that tab, as the menu item does. Open linked document (a view of another document's version): the document, version and tab; that version opens in its own window.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 1}
{"drawing": "Part 1 Drawing 1", "table": 3, "feature_studio": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer |  | A view. |
| `table` | integer |  | A BOM or custom table (instead of `view`). |
| `feature_studio` | boolean |  | Custom table: its Feature Studio instead of its Part Studio. |

#### drawing_pin_reference

Pin reference / Unpin reference on a view of another document's version (edits the document (one undoable history entry)).

The Sheets panel reference row's Pin reference (`pin` true, default) or Unpin reference (false) for a view inserted from another document's version (drawing_insert_view with `document`): every view of that reference keeps its version, with no update notice, and Update all (drawing_update_references) leaves it. One edit ("Pin reference" / "Unpin reference").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "view": 1}
{"drawing": "Part 1 Drawing 1", "view": 1, "pin": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `view` | integer | required | A view of the reference. |
| `pin` | boolean |  | Pin (true) or unpin (false). |

#### drawing_update_references

The drawing's Reference manager: views and tables of other documents' versions moved to a newer version (edits the document (one undoable history entry)).

Update linked document... (the reference row's menu or its blue update icon): every view and table of another document's version (not pinned) moves to that document's latest named version (Update all), or to `version` (Selective update; `document` picks one referenced document by file name). Replies with what moved (`updated`: document, from, to) and what is still behind (`outdated`). One edit per document ("Change to version : <version>").

Examples:

```json
{"drawing": "Part 1 Drawing 1"}
{"drawing": "Part 1 Drawing 1", "document": "Bracket library", "version": "V1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `document` | string |  | Only this referenced document (file name, with or without .noshape). |
| `version` | string |  | A named version to move to (default: each document's latest). |

#### drawing_open_feature_studio

The Feature Studio a custom table comes from (Open Feature Studio in linked document).

A custom table's Feature Studio: in a linked document (a table defined in another document's version) the document's path, the version and the Feature Studio tab, and with the app open (live mode) the document opens in a window, as "Open Feature Studio in linked document" does; in this document the tab, switched to ("Switch to <Feature Studio>").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "table": 3}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `table` | integer | required | A custom table. |

#### drawing_constrain

Constrain sheet sketch geometry: horizontal, vertical, coincident, perpendicular, parallel, tangent (edits the document (one undoable history entry)).

The drawing's sketch constraint tools. `picks` are clicks (sheet mm) as with the tool on: each takes a sheet sketch point (within 6 px), else a sketch curve, else a view's straight edge or face-on circle (copied into the sketch as fixed geometry first, its own edit "Use view geometry"); a constraint is made each time the picks complete it (Horizontal / Vertical: one line or two points; the others two), so `picks` can make several. `entities` instead are selected sketch entity ids (drawing_get `sketch`): the constraint key with them selected applies at once. One edit per constraint, named as the tool ("Perpendicular").

Examples:

```json
{"drawing": "Part 1 Drawing 1", "kind": "horizontal", "entities": [12]}
{"drawing": "Part 1 Drawing 1", "kind": "perpendicular", "picks": [[40, 250], [120, 150]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `kind` | one of `horizontal`, `vertical`, `coincident`, `perpendicular`, `parallel`, `tangent` | required | The constraint. |
| `picks` | array of array of number |  | Clicks [x, y] (sheet mm) with the tool on. |
| `entities` | array of integer |  | Selected sheet sketch entity ids (instead of `picks`). |

#### drawing_measure

Measure points, straight edges and circles of a view (the Measure panel).

The drawing's Measure ([): each of `picks` is a click on the sheet (sheet mm) taking a snap point, else a straight edge, else a face-on circle, as the editor's. All picks must be in the first pick's view. Replies the picks as the panel names them ("Line 1"), its rows in model units (a point alone: none; a line: Length; a circle: Diameter, Length; two points: Min distance, dx, dy; a point and a line: Min distance, Length; a point or a line and a circle: Min / Max / Center distance, Length; two circles: Min / Center distance, Length; two lines: Parallel distance or an oblique pair's Angle, Min distance, Length; three picks or more: the curves' Length) and its relation ("Point-Line", "Parallel lines"…). Each row has `mm` (or `deg`) and `text` as the panel shows it in `unit` (default the drawing's), with `dual` the other unit system in brackets.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "picks": [[120, 150], [140, 162]]}
{"drawing": "Part 1 Drawing 1", "picks": [[120, 150]], "unit": "inches", "dual": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `picks` | array of array of number | required | Clicks [x, y] on the sheet (sheet mm), in order. |
| `unit` | one of `inches`, `millimeters`, `centimeters`, `feet`, `meters`, `yards` |  | The panel's unit (default the drawing's own). |
| `dual` | boolean |  | Show dual unit. |

#### drawing_arrange

Move to ▸ layer, Bring to front / Send to back, Move to sheet… on annotations, sketch entities, tables and images (edits the document (one undoable history entry)).

The context menus of annotations, tables and images, one edit each with the menu's name. `action`: `move_to` (Move to ▸ `layer`: drawing | border_frame | border_zones | title_block; annotations (several), sheet sketch entities (several), a table or an image; "Move to"), `bring_to_front` / `send_to_back` (a table or an image: the stacking order among the sheet's tables / images), `move_to_sheet` (a table: Move to sheet… `to_sheet`, number (1 = first) or name, omitted: a new sheet; it keeps its place and gets a new id there, the reply's `table`; "Move to sheet"). drawing_get lists a `layer` other than drawing.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "action": "move_to", "annotations": [7, 8], "layer": "title_block"}
{"drawing": "Part 1 Drawing 1", "action": "move_to_sheet", "table": 3, "to_sheet": 2}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `action` | one of `move_to`, `bring_to_front`, `send_to_back`, `move_to_sheet` | required | The menu action. |
| `annotations` | array of integer |  | Annotation ids (move_to). |
| `table` | integer |  | Table id. |
| `image` | integer |  | Image id. |
| `sketch_entities` | array of integer |  | Sheet sketch entity ids (move_to; drawing_get `sketch`). |
| `layer` | one of `drawing`, `border_frame`, `border_zones`, `title_block` |  | move_to: the layer. |
| `to_sheet` | integer or string |  | move_to_sheet: the sheet, number (1 = first) or name; omitted: a new sheet. |

#### drawing_move

Drag an annotation, table, image, view label, break line or cutting line (edits the document (one undoable history entry)).

Select and drag on the sheet, one edit with the drag's name. Exactly one of: `annotation` (a dimension's line follows the pointer as in the editor, a note or symbol moves; the other members of its annotation group follow unless `alone`, Shift: "Move annotation"), `table` ("Move table"), `image` ("Move image"), `view_label` (a view id: its label, "Move view label"), `break_line` (a broken view's id, with `index`: the break slides along the part keeping its width, "Move break"), `cutting_line` (a section view's id: its line moves sideways on the parent, "Move cutting line"). `by` is the drag (sheet mm); for annotations, tables and images `to` (sheet mm) is where their position goes instead.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "annotation": 7, "by": [10, 5]}
{"drawing": "Part 1 Drawing 1", "table": 3, "to": [200, 80]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `annotation` | integer |  | Annotation id (drawing_get). |
| `table` | integer |  | Table id. |
| `image` | integer |  | Image id. |
| `view_label` | integer |  | View id: drag its label. |
| `break_line` | integer |  | Broken view id: drag break `index`. |
| `index` | integer |  | break_line: the break (0 = first). cutting_line: the end, with `part`. |
| `cutting_line` | integer |  | Section view id: drag its cutting line. |
| `part` | one of `line`, `end`, `letter` |  | cutting_line: what is dragged: the line; its end `index` (0 = first, 1 = last), which slides along the line with its arrow and letter; or that end's letter alone. |
| `by` | array of number |  | The drag [dx, dy] (sheet mm). |
| `to` | array of number |  | annotation / table / image: where its position goes (sheet mm). |
| `alone` | boolean |  | annotation: Shift (its group doesn't follow). |

#### drawing_styles

Styles panel: an annotation's own font, height, color, arrowheads and dimension text (edits the document (one undoable history entry)).

The Styles panel with `annotations` selected, one edit "Style". A value sets the selection's own style; null puts the drawing's back ("(Drawing)"); `revert`: Revert to drawing properties (all of them). All annotations: `font`, `bold`, `italic`, `height` (mm), `color` (hex RRGGBB), `arrow` (arrowhead size, mm), `arrow_type`. Dimensions only: `justify`, `alignment` (horizontal | with_line), `text_gap`, `geometry_gap`, `extension` (mm); linear dimensions: `show_first_extension`, `show_second_extension`; chamfer dimensions: `chamfer_content`. Datums: `datum_size`. Callouts: `stack`, `stack_gap`. A field the selection's panel doesn't have is refused. drawing_get lists each annotation's own `annotation_style`.

Examples:

```json
{"drawing": "Part 1 Drawing 1", "annotations": [7, 8], "font": "Tinos", "height": 5, "color": "0000FF", "arrow_type": "open"}
{"drawing": "Part 1 Drawing 1", "annotations": [7], "revert": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `annotations` | array of integer | required | The selected annotations (ids, drawing_get). |
| `revert` | boolean |  | Revert to drawing properties. |
| `font` | one of `APMONO`, `ARComp`, `ARIsoP1`, `ARItal`, `ARMono`, `ARSimp`, `ARTxt`, `Arimo`, `DejaVu Sans`, `DejaVu Sans Mono`, `DejaVu Serif`, `Noto Sans`, `Noto Sans Chinese Simplified`, `Noto Sans Chinese Simplified Light`, `Noto Sans Chinese Traditional`, `Noto Sans Chinese Traditional Light`, `Noto Sans Japanese`, `Noto Sans Korean`, `Noto Sans UI`, `Noto Serif`, `Open Sans`, `Tinos`, null |  | Font. |
| `bold` | boolean |  | Bold (not with an SHX font). |
| `italic` | boolean |  | Italic (not with an SHX font). |
| `height` | number or null |  | Text height (mm). |
| `color` | string or null |  | Color: hex RRGGBB. |
| `arrow` | number or null |  | Arrowhead size (mm). |
| `arrow_type` | one of `none`, `filled`, `unfilled`, `open`, `oblique`, `filled_dot`, null |  | Arrowhead type. |
| `justify` | one of `left`, `center`, `right`, `auto`, null |  | Dimensions: Text justification. |
| `alignment` | one of `horizontal`, `with_line`, null |  | Dimensions: Text alignment (Horizontal / Align with dimension line). |
| `text_gap` | number or null |  | Dimensions: Text gap (mm). |
| `geometry_gap` | number or null |  | Dimensions: Geometry gap (mm). |
| `extension` | number or null |  | Dimensions: Extension past line (mm). |
| `show_first_extension` | boolean |  | Linear dimensions: Show first extension line. |
| `show_second_extension` | boolean |  | Linear dimensions: Show second extension line. |
| `chamfer_content` | one of `angle_x_length`, `length_x_angle`, `length_x_length`, `c_length`, null |  | Chamfer dimensions: content. |
| `datum_size` | number or null |  | Datums: Datum size (mm). |
| `stack` | one of `auto`, `right`, `left`, `up`, `down`, null |  | Callouts: Stack direction. |
| `stack_gap` | number or null |  | Callouts: Stack gap size (mm). |

#### drawing_sketch_styles

Styles panel: sheet sketch entities' linestyle, pitch scale, thickness and color (edits the document (one undoable history entry)).

The Styles panel with sheet sketch entities selected (ids: drawing_get `sketch`), one edit "Style". `line`: Linestyle; `pitch`: Pitch scale (not for Solid lines; null: 1.00); `thickness` (mm, one of the list; null: the drawing's); `color` (hex RRGGBB; null: the drawing's); `revert`: Revert to drawing properties (Linestyle Solid, the drawing's color).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "sketch_entities": [12, 15], "line": "center", "thickness": 0.35, "color": "0000FF"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `sketch_entities` | array of integer | required | The selected sketch entity ids. |
| `revert` | boolean |  | Revert to drawing properties. |
| `line` | one of `solid`, `phantom`, `center`, `dashed`, `dotted` |  | Linestyle. |
| `pitch` | one of 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0, 5.0, null |  | Pitch scale. |
| `thickness` | one of 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.53, 0.6, 0.7, 0.8, 0.9, 1.0, 1.2, 1.4, 1.6, 2.0, null |  | Thickness (mm). |
| `color` | string or null |  | Color: hex RRGGBB. |

#### drawing_hatch_styles

Styles panel: hatch regions' pattern, scale, angle and color (edits the document (one undoable history entry)).

The Styles panel with hatch regions selected (ids: drawing_get), one edit "Style". `standard`: Hatch pattern group (another group takes its default pattern and Auto angle); `pattern`: its name as listed (or its first word); `scale`: "Auto" or 1–10; `angle`: "Auto" or 0–180 in 15° steps (the pattern's lines' angle on the sheet); no Scale or Angle on General; `color` (hex RRGGBB; null: the drawing's); `revert`: Revert to drawing properties (ANSI's default pattern, Auto scale and angle, the drawing's color).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "hatches": [1], "standard": "iso", "pattern": "ISO02W100", "scale": 2, "angle": 45}
{"drawing": "Part 1 Drawing 1", "hatches": [1], "revert": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `hatches` | array of integer | required | The selected hatch region ids. |
| `revert` | boolean |  | Revert to drawing properties. |
| `standard` | one of `ansi`, `iso`, `general` |  | Hatch pattern group. |
| `pattern` | string |  | Pattern name. |
| `scale` | string or number |  | "Auto" or 1–10. |
| `angle` | string or number |  | "Auto" or 0–180 (15° steps). |
| `color` | string or null |  | Color: hex RRGGBB. |

#### drawing_switch_sheet

Show another sheet (sheet tabs; First / Last / Next / Previous sheet) (edits the document (one undoable history entry)).

The sheet the drawing shows: `sheet` (number or name) or `step` first | last | next | previous (Home / End / Page down / Page up). As in Onshape a sheet switch is an undoable change ("Switch sheet"); the window follows it (live mode).

Examples:

```json
{"drawing": "Part 1 Drawing 1", "step": "next"}
{"drawing": "Part 1 Drawing 1", "sheet": "Sheet2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `sheet` | integer or string |  | Sheet: number (1 = first) or name ("Sheet1"). Default: the sheet the drawing shows. |
| `step` | one of `first`, `last`, `next`, `previous` |  | Instead of `sheet`. |

#### drawing_sheets_panel

The Sheets panel: every sheet with its views and tables (Ctrl+S, Display sheet menu).

What the Sheets panel lists: each sheet (number, name, the one shown) with its views (id, kind, label) and tables (id, kind). `open` (default true) opens it in the window (live mode); false closes it.

Examples:

```json
{"drawing": "Part 1 Drawing 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `drawing` | string | required | Drawing tab, by name ("Part 1 Drawing 1") or id. |
| `open` | boolean |  | Open (true) or close the panel. |

### ui

#### ui_state

The document window's state: the tab shown, panels, the version viewed, compare and repair.

What the window shows besides the model: the tab shown (`active_tab`), the version viewed (`viewing`, null: the workspace), the Tab manager (open, search), the drawings whose Sheets panel is open, compare mode (base and target) and the Repair panel. Set by the window tools (tab_activate, tab_manager, history_view, history_compare, history_repair_view, drawing_sheets_panel…); with the app open (live mode) they change its window too, and the tab shown, the 3D tabs' cameras and the Part Studios' selections are the window's own (where the user orbited, what they picked), and `window` is what the active Part Studio shows: the focused field, the open dialog with each field's text and state, an open list or menu, the selection, the feature list and the message bar (tests/ui-parity/README.md's state).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |

#### ui_preferences

Graphics preferences (the camera menu's Graphics preferences…), the Sketch dialog's options, the look and dark mode.

The user's Graphics preferences: `graphics` without fields replies with them (ambient_occlusion 0–1, ground_shadow and soft_light 0–1: the new look's shadow and light, fov_deg 20–120, line widths in px 0.1–3, shininess 0.01–1, colors "#rrggbb", construction [dash, gap, dash, gap] px); with fields, those change and are saved (per user, for every document), as the dialog's ✓ does. render_image draws with them; with the app open (live mode) every window applies them at once. `dark_mode` turns dark mode on or off (Preferences › Theming, the account menu's View in dark mode beta), saved and applied at once with the app open. `look` is Preferences › Theming › Look: "classic", "new" or the file of a theme of the user's own in the themes folder (docs/THEMES.md; the reply's `themes` lists them, each with its mode or its `faults`); `mode` is "light", "dark" or "system" (as the computer is set; an own theme has its own). `sketch_options` are the Sketch dialog's checkboxes (show_constraints, show_expressions, show_errors; live's defaults: errors only), kept per user as accepting a sketch with them changed does: every sketch opened next shows them.

Examples:

```json
{}
{"graphics": {"fov_deg": 60, "line_width": 1.5, "sketch_constrained": "#202020"}}
{"sketch_options": {"show_constraints": true}}
{"look": "new", "mode": "system"}
```

| field | type | | description |
|---|---|---|---|
| `graphics` | object |  | Preferences to change, by name (see the reply). |
| `dark_mode` | boolean |  | Dark mode on (true) or off (false). |
| `look` | string |  | "classic", "new" or a file from the reply's `themes`. |
| `mode` | one of `light`, `dark`, `system` |  | Light, dark or as the computer is set. |
| `sketch_options` | object |  | The Sketch dialog's Show constraints / Show expressions / Show errors to change: `show_constraints`, `show_expressions`, `show_errors` (booleans). |

#### ui_toolbar

The Part Studio's or Assembly's toolbar customization (Customize toolbar…) and the S shortcut toolbars.

The user's toolbar settings (per user, for every document): `removed` (tool ids taken off the Part Studio toolbar), `group_order` (the tool sets' order, indices of the default sets), `hide_search` (Hide "Search tools"), `shortcut_tools` (the S toolbar's feature tool ids; null: Onshape's ten), `sketch_shortcut_tools` / `drawing_shortcut_tools` (the sketch and drawing S toolbars' tools by name; null: the defaults), `custom_features` (Add custom features: the custom features of document versions on the ⊞ tool, their `type` ids from feature_types with `document` and `version`; set the list to add or Remove one). Without `set` replies with them; `set` changes the given ones and saves them, as Customize toolbar… and Preferences › Shortcut toolbars do. With `tab` an Assembly, the assembly toolbar's: `removed` (its tool ids, `sets` lists them), `order` (the tool sets' order), `hide_search`, `shortcut_tools` (Preferences › Shortcut toolbars › Assembly: tool ids; null: Onshape's eleven). With the app open the windows' toolbars follow.

Examples:

```json
{}
{"set": {"removed": ["helix"], "shortcut_tools": ["sketch", "extrude", "fillet"]}}
{"tab": "Assembly 1", "set": {"removed": ["tb-gear"], "hide_search": true}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | An Assembly tab for the assembly toolbar (default: the Part Studio toolbar). |
| `set` | object |  | Settings to change (see the reply). |
| `add_custom_features` | array of string |  | Add custom features (the ⊞ panel's rows): custom feature `type` ids to put on the toolbar (a Feature Studio's row: all of its features), for every Part Studio of this user, kept alphabetical; the reply's `messages` are live's toasts. |
| `remove_custom_features` | array of string |  | Custom feature `type` ids taken off the toolbar (a second click in the panel, or Remove in the ▾). |
| `document` | string |  | With add_custom_features: the document the features come from (a .noshape path), for the toast's version. |
| `version` | string |  | With `document`: its named version ("V1"): the toast says "from version V1" ("from published version V1" when published). |

#### ui_custom_colors

The user's Custom colors in the color dialogs (Appearance; + and a swatch's Update color / Delete).

The colors saved with + under Custom colors, per user, for every part and document, in the order they were added. `add` puts one at the end, `update` gives the one at that index another `color`, `delete` takes one away. Without arguments: reads them.

Examples:

```json
{}
{"add": "#3a7bd5"}
{"update": 0, "color": "#ff8800"}
{"delete": 0}
```

| field | type | | description |
|---|---|---|---|
| `add` | string |  | A color to save (#rrggbb), also when it is already there. |
| `update` | integer |  | The index of the color to change (with `color`). |
| `color` | string |  | With `update`: its new color (#rrggbb). |
| `delete` | integer |  | The index of the color to take away. |

#### ui_search_tools

Search tools… (Alt+C): the tools a text finds, in Onshape's order.

The toolbar's Search tools box: in a Part Studio the tools (features, custom features included; with `sketch`, in a sketch: the sketch toolbar's tools by their plain names) whose names hold the typed letters in order, ranked by where the first letter matches, then how tightly the letters sit; in an Assembly the toolbar tools whose names start with the text, then contain it, then hold its letters in order (shorter names first; at most 10). Each with its id (feature_add `type` / the assembly tool's icon) and key. Start one with feature_add or the assembly ops.

Examples:

```json
{"text": "fil"}
{"text": "rect", "sketch": true}
{"tab": "Assembly 1", "text": "mate"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Assembly tab, by name or id. Default: the window's tab. |
| `text` | string | required | The search text. |
| `sketch` | boolean |  | Part Studio: search as in a sketch (the sketch tools). |

#### ui_shortcuts

The keyboard shortcuts (Help › Keyboard shortcuts, the Shift+/ sheet).

The sheet's rows per tab (General, Part Studio, Assembly, 3D view, Sketch, Feature Studio, Drawing): each action with a key (the user's customized key, else Onshape's default; `customized`, `disabled`) and the Onshape-controlled ones (`locked`), by name. `tab` keeps one tab; `search` matches names and keys, as the sheet's search box.

Examples:

```json
{"tab": "Sketch"}
{"search": "fillet"}
```

| field | type | | description |
|---|---|---|---|
| `tab` | one of `General`, `Part Studio`, `Assembly`, `3D view`, `Sketch`, `Feature Studio`, `Drawing` |  | Only this tab. |
| `search` | string |  | Search text (names and keys). |

#### ui_notifications

The Notifications panel: list, Only show unread, Mark all as read, Expand all, Delete all.

The bell's Notifications panel (the app's own: imports and their steps, kept for the app's session): the notifications newest first as the panel lists them (all, or only the unread with `only_unread`), each with its title, message, time (s since 1970), unread, expanded, failed, steps and link, and the bell's unread count. `only_unread` sets the panel's Only show unread switch; `action` is the panel's ⋮ menu: mark_all_read, expand_all, delete_all. Without the app open (live mode) there are none.

Examples:

```json
{}
{"only_unread": true}
{"action": "mark_all_read"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `only_unread` | boolean |  | Only show unread. |
| `action` | one of `mark_all_read`, `expand_all`, `delete_all` |  | The ⋮ menu's Mark all as read, Expand all or Delete all. |

#### ui_select

The window's selection: select, clear, Select ▸ related entities, Select other…, same configuration.

What is selected in a Part Studio, Assembly or Drawing window (per tab; `get` reads it). Part Studios: `set` / `add` / `remove` entity ids (query_entities: parts, faces, edges, vertices, sketches, planes), `clear` (Clear selection), `related` (the context menu's Select ▸ item `criterion` grown from the first of `refs`; Bounded faces stops at the other `refs`, which stay selected), `create_selection` (Create selection…: the same from the `refs` (its Selection field), with `patterns` (Include patterns) the pattern instances too, then Add selection: added to the selection), `select_other` (Select other…: the faces under graphics-area point `at` [x, y] through the window's camera (view_camera), nearest first; `index` picks one, else the list is returned; in an assembly the instances). Assemblies: `set` / `add` / `remove` instances (ids or names), `clear`, `same_configuration` (Select instances with same configuration as the first of `refs`; `same_part` for same part and same configuration). Drawings: `clear`. With the app open the window selects the same.

Examples:

```json
{"action": "set", "refs": ["body:…"]}
{"action": "related", "refs": ["face:…"], "criterion": "Tangent connected faces"}
{"action": "select_other", "at": [640, 400], "index": 1}
{"tab": "Assembly 1", "action": "same_configuration", "refs": ["Part 1 <1>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Drawing tab, by name or id. Default: the window's tab. |
| `action` | one of `get`, `set`, `add`, `remove`, `clear`, `related`, `create_selection`, `select_other`, `same_configuration` | required | What to do. |
| `refs` | array of string |  | Entity ids, or in an assembly instance ids or names. |
| `criterion` | one of `Tangent connected faces`, `Loop/chain connected edges`, `Tangent connected edges`, `Parallel edges`, `Equal length/radius edges`, `All faces of part`, `Protrusion faces`, `Pocket faces`, `Hole faces`, `Fillet faces`, `Loop/chain connected edges`, `Bounded faces` |  | related: the Select ▸ item. |
| `at` | array of number |  | select_other: the point [x, y] in graphics-area pixels. |
| `index` | integer |  | select_other: select the index-th entity under the point (0 = nearest). |
| `same_part` | boolean |  | same_configuration: same part and same configuration. |
| `patterns` | boolean |  | create_selection: Include patterns. |

#### ui_list

The feature and instance lists: expand / collapse folders, subassemblies and mates, filter the feature list, find an instance.

View state of a tab's lists (`get` reads it). Part Studios: `expand_all` / `collapse_all` (Expand all in list / Collapse all in list: the folders), `expand` / `collapse` folders `items` (names), `filter` (Filter feature list: `text` as the list's search box takes it — names and type names, or `:errors`, `:suppressed`, `:variable "name"`, `:type x`, …; "" clears; returns the features shown). Assemblies: `expand_all` / `collapse_all` (the instance tree, patterns and mates), `expand` / `collapse` `items`: subassembly instances (Expand selected / Collapse selected) or mates (a mate row's Expand / Collapse), `find` (Find in instance list: selects the instance, its list row shown). Variable Studios: `expand_all` / `collapse_all` (the Configurations panel's ⋯ › Expand all / Collapse all: its inputs). Any of the three: `collapse_tables` (the Variable table's ⋯ › Collapse all tables). With the app open the window shows the same.

Examples:

```json
{"action": "collapse_all"}
{"action": "filter", "text": ":variable \"width\""}
{"tab": "Assembly 1", "action": "expand", "items": ["Subassembly 1 <1>"]}
{"tab": "Assembly 1", "action": "find", "items": ["Part 1 <2>"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Variable Studio tab, by name or id. Default: the window's tab. |
| `action` | one of `get`, `expand_all`, `collapse_all`, `expand`, `collapse`, `filter`, `find`, `collapse_tables` | required | What to do. |
| `items` | array of string |  | expand / collapse / find: folder names (Part Studio); instance or mate ids or names (Assembly). |
| `text` | string |  | filter: the feature list's search text. |

### history

#### history_view

View the document at a version or history entry (Versions and history › Open), or return to the workspace (edits the document (one undoable history entry)).

Open a version or change read-only, as the history panel's Open does: every later call reads the document as it was then, edits are refused ("This is a read-only view of history…") until `to` "workspace". Replies with what the version holds (tabs; Part Studios' features and parts). With the app open (live mode) its window shows it.

Examples:

```json
{"to": "V1"}
{"to": "workspace"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `to` | string | required | A version name or id, a microversion id (history_list), or "workspace". |

#### history_compare

Compare two history points (Versions and history › Compare).

Compare mode between `base` (default: what the window shows, the workspace or the version viewed) and `target` (a version, a change or "workspace"): each tab's state (differs, same, not_supported for drawings, only_in_base) and, per Part Studio that differs, its features' changes (added, removed, modified, moved; parameters changed). `stop` leaves compare mode. With the app open (live mode) the window enters compare mode.

Examples:

```json
{"target": "V1"}
{"stop": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `target` | string |  | Version name or id, microversion, or "workspace". |
| `base` | string |  | The other side (default: what the window shows). |
| `stop` | boolean |  | Leave compare mode. |

#### history_repair_view

View a history entry in the Repair panel (Versions and history › View in repair).

The Part Studios as they were at `at` (a version or a change), to repair references broken since: their features (with status) and parts. With the app open (live mode) the Repair panel opens on it. `close` closes it.

Examples:

```json
{"at": "V1"}
{"close": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `at` | string |  | Version name or id, or microversion. |
| `close` | boolean |  | Close the Repair panel. |

#### history_undo

Undo the last edit (edits the document (one undoable history entry)).

With `tab`, undoes the last edit of that tab (Onshape's undo is per tab); otherwise the last edit of the document. `description` names the edit undone.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Tab whose edit to undo. |

#### history_redo

Redo the last undone edit (edits the document (one undoable history entry)).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Tab whose edit to redo. |

#### history_list

The edit history of the current branch, newest first.

Microversions with their description ("Part Studio 1 :: Insert feature : Extrude 1"), author and time (ms since 1970), plus versions and branches. The Versions and history panel's search ▾ filters them: `tab` (changes to that tab), `kinds` (changes to tabs of these kinds), `modified_by`, a `from` / `to` time range, and `search` (text in the description); `limit` counts the entries that pass.

Examples:

```json
{"limit": 10}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `limit` | integer |  | At most this many entries (default 50). |
| `search` | string |  | Only entries whose description contains this (any case). |
| `tab` | string |  | Only changes to this tab (name or id). |
| `kinds` | array of one of `partstudio`, `assembly`, `drawing`, `featurestudio`, `file` |  | Only changes to tabs of these kinds. |
| `modified_by` | one of `any`, `only_me`, `not_me` |  | Modified by (default any). |
| `from` | integer |  | Only changes at or after this time (ms since 1970). |
| `to` | integer |  | Only changes at or before this time (ms since 1970). |

#### history_create_version

Create a named version of the current state, or of a history entry (Create version here…) (edits the document (one undoable history entry)).

As the Create version dialog: `name` is required, at most 255 characters (as the dialog: its message says 256). `at` makes the version at a history entry (an `id` from history_list) instead of the workspace's latest state. `publish` ticks "Publish FeatureScript" (offered when the document has a Feature Studio, and for a history entry).

Examples:

```json
{"name": "V1", "description": "First prototype"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | Version name ("V1"). |
| `description` | string |  | Description. |
| `at` | string |  | A history entry's microversion id (history_list): Create version here… |
| `publish` | boolean |  | Publish FeatureScript: the version's Feature Studios become available to other documents. |

#### history_version_properties

A version's or workspace's Properties… (name and description) (edits the document (one undoable history entry)).

The Versions and history panel's row menu › Properties…: renames `version` or `branch` (a workspace) and sets its description. Not an undoable edit (as in the app).

Examples:

```json
{"version": "V1", "name": "Prototype", "description": "First prototype"}
{"branch": "experiment", "description": "Trying a thinner wall"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `version` | string |  | Version name or id; the document's Start by its name ("Start" until renamed). |
| `branch` | string |  | Branch (workspace) id, or its name when no other workspace has it. |
| `name` | string |  | New name. |
| `description` | string |  | New description (empty clears it). |

#### history_publish

A version's Publish FeatureScript…: publish its custom features and tables (edits the document (one undoable history entry)).

The version row menu › Publish FeatureScript…: allowed once every requirement is met (at least one custom feature or table, a PDF in the document, no FeatureScript errors or warnings, every custom feature described and used in a Part Studio, every Feature Studio committed); the error lists the unmet ones. Published versions are found by the documents page's advanced search (Published FeatureScript).

Examples:

```json
{"version": "V2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `version` | string | required | Version name or id; the document's Start by its name ("Start" until renamed). |

#### history_create_branch

Create a branch (workspace) from the current state, or from a version (Branch to create workspace…), and switch to it (edits the document (one undoable history entry)).

The Create workspace dialog (a version row's Branch to create workspace…): `name` (required, at most 256 characters: "Name is required and cannot exceed 256 characters."), `description` (at most 10000 characters; the workspace's Properties… show it), and Open new workspace (`open`, default on: switch to it; off: stay where you are).

Examples:

```json
{"name": "experiment"}
{"name": "B2", "version": "V1", "description": "Try a bigger hole", "open": false}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | Branch name. |
| `version` | string |  | The version (name or id) to branch from, as its row's Branch to create workspace…; default: the current state. |
| `description` | string |  | Description. |
| `open` | boolean |  | Open new workspace (default true). |

#### history_switch_branch

Switch to another branch (edits the document (one undoable history entry)).

Examples:

```json
{"branch": "experiment"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `branch` | string | required | Branch name or id. |

#### history_delete_branch

Delete a workspace (its row's Delete); deleting the current one lands viewing the version it was branched from (edits the document (one undoable history entry); deletes or overwrites).

The workspace row's Delete (live: "This will delete workspace B2.", for the current workspace "…and navigate you to V1."). The default workspace can't be deleted. Its history stays in the graph; history_restore_branch brings it back (☰ › Restore deleted workspaces…). Returns the notice ("Deleted workspace B2.") and `viewing`: the version now viewed when the current workspace was deleted.

Examples:

```json
{"branch": "experiment"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `branch` | string | required | Workspace name or id. |

#### history_restore_branch

Restore a deleted workspace (☰ › Restore deleted workspaces…, or the delete notice's Restore) (edits the document (one undoable history entry)).

Examples:

```json
{"branch": "experiment"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `branch` | string | required | Deleted workspace name or id. |

#### history_merge

Merge another workspace or a version into the current one (Merge into current workspace…) (edits the document (one undoable history entry)).

As the Merge dialog: the overall strategy (`strategy`) opens on what the dialog opens on (Merge changes when both workspaces changed something it can merge, Replace when only the source changed, else Keep); `tabs` sets a changed tab's own strategy. With Merge changes, a tab changed only in the source is replaced, one changed only in the current workspace kept, and a Part Studio or Assembly edited on both sides merges feature by feature. Returns the changed tabs with their strategies, the app's notice ("Merged B1 into Main.") and `revert_to`: its "Revert to before this merge" is history_restore to that microversion.

Examples:

```json
{"branch": "experiment"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `branch` | string |  | Workspace to merge from (name or id). |
| `version` | string |  | A version to merge from instead (name or id). |
| `strategy` | one of `keep`, `merge`, `replace` |  | Overall merge strategy: Keep <current workspace>, Merge changes, Replace with <source>. |
| `tabs` | object |  | Tab merge strategy per changed tab (by name): keep, merge (Part Studios and Assemblies edited on both sides) or replace. |

#### history_restore

Restore the document to an earlier microversion or version (edits the document (one undoable history entry)).

Adds a new microversion with that state (history is kept), named `Restore 2m 55s back: "<the restored point's change>"`. The Restore dialog's Keep per tab: `keep` lists the tabs that stay as they are.

Examples:

```json
{"to": "V1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `to` | string | required | Microversion id or version name/id (from history_list). |
| `keep` | array of string |  | Tabs (names or ids) kept as they are (Tab restore strategy: Keep); the others are restored. |

### part

#### part_where_used

Where a part is used (part menu › Where used…).

The assemblies, drawings and Derived features that use the part: in this document's workspace (version "Main") and in the other documents on this computer, each with the version of this document it uses. Live's panel lists versions only; this also reads the workspace.

Examples:

```json
{"part": "Part 1"}
{"part": "Part 1", "documents": ["~/Documents/noshape/Gearbox.noshape"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `part` | string | required | Part id (`body:…`) or name. |
| `documents` | array of string |  | Other documents to search (paths; default: the recent documents and the documents folder). |

#### part_rename

Rename a part (Parts list › Rename) (edits the document (one undoable history entry)).

The part's name in the parts list, BOMs and drawings ("Rename : <name>").

Examples:

```json
{"part": "Part 1", "name": "Base plate"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `part` | string | required | Part id (`body:…` from query_parts) or name. |
| `name` | string | required | New name. |

#### part_set_properties

Set a part's properties, or several parts' at once (the Properties dialog) (edits the document (one undoable history entry)).

Name, description, part number, revision, vendor, project, product line, titles, Not revision managed, Exclude from all BOMs, Unit of measure a mass override (kg) and the Mass properties panel's center of mass and inertia overrides; State is set by releases. Fields not given keep their value; an empty text clears it. Fields configured for the active configuration keep the part's own value, as in the dialog. With `parts` (the Parts list's Properties… on several parts) the given fields go to each part and the others keep each part's own value.

Examples:

```json
{"part": "Part 1", "part_number": "BP-100", "revision": "A"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `part` | string |  | Part id (`body:…`) or name. |
| `parts` | array of string |  | Several parts' ids or names (instead of `part`). |
| `reset` | boolean |  | Reset all first: each part's regenerated name and no metadata (description, part number, revision, the meta fields, mass override); the fields given then apply. |
| `name` | string |  | Name. |
| `description` | string |  | Description. |
| `part_number` | string |  | Part number. |
| `revision` | string |  | Revision. |
| `mass_override` | number or null |  | Mass override in kg (null: computed). |
| `center_of_mass_override` | array or null |  | Mass properties › Center of mass Override: [x, y, z] in the Part Studio (numbers in the document's length unit or "10 mm"; null: computed). The inertia is then about it. |
| `inertia_override` | array or null |  | Mass properties › Mass moments of inertia Override about the centre of mass, kg·(length unit)², row by row as the panel shows them (Lxx, Lxy, Lxz, Lyx, …; null: computed). |
| `vendor` | string |  | Vendor. |
| `project` | string |  | Project. |
| `product_line` | string |  | Product line. |
| `title1` | string |  | Title 1. |
| `title2` | string |  | Title 2. |
| `title3` | string |  | Title 3. |
| `not_revision_managed` | boolean |  | Not revision managed. |
| `exclude_from_bom` | boolean |  | Exclude from all BOMs. |
| `unit_of_measure` | one of `No value`, `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard`, `Gram`, `Kilogram`, `Ounce`, `Pound`, `Liter`, `Gallon`, `Each`, `Fluid ounce`, `Milliliter`, `Centiliter`, `Package` |  | Unit of measure. |
| `custom` | object |  | Custom properties: name → value ("" or null clears); company_custom_properties defines them. |

#### part_configured_properties

Configured part properties: add a property column, set a value, delete a column or the table (edits the document (one undoable history entry)).

The Configuration panel's configured properties table of a part (Configure part properties): without `action`, replies with the table (`properties`, `rows`: each row's configuration and values). `add_property` adds a column ("Add configured property"; the first one creates the table with a row for the active configuration; values start from the part's own); `configure_property` is the Appearances row's Configure appearance (the same, but a new table gets a row for every configuration of the first List input); `set` sets `property` to `value` in the row of the active configuration (or `configuration`: {input: value}), adding that row when missing ("Edit configured properties"); `delete_column` is a column's right-click › Delete column ("Delete configured property"); `delete_table` is ⋯ › Delete table ("Delete configured properties table").

Examples:

```json
{"part": "body:F1a2b.0", "action": "add_property", "property": "Description"}
{"part": "body:F1a2b.0", "action": "set", "property": "Description", "value": "Long bracket"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `part` | string | required | Part id (`body:…`) or name. |
| `action` | one of `add_property`, `configure_property`, `set`, `delete_column`, `delete_table` |  | What to do (default: read the table). |
| `property` | one of `Appearance`, `Name`, `Description`, `Part number`, `Revision`, `Vendor`, `Project`, `Product line`, `Material`, `Title 1`, `Title 2`, `Title 3`, `Not revision managed`, `Exclude from all BOMs`, `Unit of measure`, `Mass`, `Tessellation quality` |  | The property (column). |
| `value` | string |  | set: the value ("true" / "false" for checkboxes). |
| `configuration` | object |  | set: the row's configuration, input (id or name) → value or option (default: the active one). |

#### part_annotation

Part Studio annotations: add a datum or an MBD dimension, list, delete (edits the document (one undoable history entry)).

Inspection panel › Datum / Dimension and the annotations' right-click › Delete annotation (Model definitions; annotations aren't features). `add_datum` puts datum `letter` (default the next free letter) on planar face `face`, lying in the face's plane at its center ("Datum"); `add_dimension` measures `entities` (distance between two of them, angle between two planar faces, radius of a cylindrical face, minimum / maximum distance), lying in `plane`, its text at `position`, with an optional `tolerance` ("Dimension"; drawings of the part show it in the views facing its plane); `delete` removes annotation `annotation` ("Delete annotation"); `move` is dragging its letter box: `offset` [right, up] from the triangle in screen pixels along the symbol's plane axes, drawn with a dashed leader ([0, 0] puts it back; "Move annotation"). Without `action`, lists them (with each moved box's `offset`).

Examples:

```json
{"action": "add_datum", "face": "face:eJyrVkr…"}
{"action": "delete", "annotation": 1}
{"action": "move", "annotation": 1, "offset": [40, 25]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `action` | one of `add_datum`, `add_dimension`, `delete`, `move` |  | What to do (default: list). |
| `entities` | array of string |  | add_dimension: the measured entities (faces, edges, vertices; one cylindrical face for a radius). |
| `measure` | one of `distance`, `angle`, `radius`, `minimum`, `maximum` |  | add_dimension: what it measures (default distance; radius with one entity). |
| `plane` | one of `top`, `front`, `right` |  | add_dimension: the plane it lies in (default: the first of front, top, right containing the measurement). |
| `position` | array of number |  | add_dimension: its text position [x, y, z] mm (default 10 mm off the measurement). |
| `tolerance` | object |  | add_dimension: {type: Default \| Symmetrical \| Deviation \| Limits \| Min \| Max \| Basic, upper, lower, precision}. |
| `face` | string |  | add_datum: a planar face id. |
| `letter` | string |  | add_datum: the datum letter. |
| `annotation` | integer |  | delete / move: the annotation id. |
| `offset` | array of number |  | move: [right, up] in screen pixels. |

#### part_default_tolerances

A Part Studio's default tolerances (Model definitions): read, select, remove (edits the document (one undoable history entry)).

Model definitions › Select default tolerances… and the field's Remove: `standard` is what every dimension whose tolerance type is Default gets: one of the library's (ISO 2768-c, ISO 2768-f, ISO 2768-m, ISO 2768-v, Precision (.xxx default)) or a Variable Studio with tolerance rules (variable_tolerances); "none" removes it. `document` + `version` take another document's Variable Studio at a named version. Replies with the `standard` applied (and the `version` of another document's), its `tolerances` (the Default tolerances section) and the `characteristics` (Type, Nominal value, Tolerance, Upper limit, Lower limit). Without `standard`, only reads.

Examples:

```json
{"standard": "ISO 2768-m"}
{"tab": "Part Studio 1", "standard": "Variable Studio 1"}
{"tab": "Part Studio 1", "standard": "none"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `standard` | string |  | The default tolerances: a library name, a Variable Studio's name or id, or "none" (default: read them). |
| `document` | string |  | Another .noshape document's Variable Studio (with `version`). |
| `version` | string |  | With `document`: the name of one of its versions. |

#### part_set_material

Assign a material to parts (density for mass properties) (edits the document (one undoable history entry)).

The Material panel: a library material by name (`material_list`), or a custom material with `density`. One edit ("Assign material").

Examples:

```json
{"parts": ["Part 1"], "material": "Aluminum - 6061"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Part ids (`body:…`) or names. |
| `part` | string |  | One part (instead of `parts`). |
| `material` | string |  | Library material name, e.g. "Aluminum - 6061"; or the custom material's name with `density`. |
| `library` | string |  | Library to take it from (default: the first that has it). |
| `density` | number |  | Custom material: density in kg/m³. |

#### part_set_appearance

Set the color and transparency of parts, faces or a feature (the Appearance editor) (edits the document (one undoable history entry)).

Give `parts`, `faces`, `feature` or `features`. Color as "#3b61b4" or [r, g, b] (0–255, sRGB); transparency 0 (opaque) to 1. Parts also take the tessellation quality. Give one of the three or more: what isn't given stays as it is. One edit ("Edit appearance").

Examples:

```json
{"parts": ["Part 1"], "color": "#3b61b4"}
{"faces": ["face:…"], "color": [200, 40, 40], "transparency": 0.3}
{"features": ["Sketch 1", "Extrude 1"], "color": "#00ff00"}
{"parts": ["Part 1"], "tessellation": "fine"}
{"parts": ["Part 1"], "transparency": 0.5}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Part ids or names. |
| `faces` | array of string |  | Face ids (`face:…`); also features (`feature:…`), one appearance for them all. |
| `feature` | string |  | Feature id or name (its faces; a sketch: its curves). |
| `features` | array of string |  | Several features (ids or names): the feature list's Add appearance to N features… / Edit appearance of N sketches…, one feature appearance each. |
| `color` | string or array |  | "#rrggbb" or [r, g, b] (not given: stays as it is). |
| `transparency` | number |  | 0 opaque … 1 invisible (not given: stays as it is). |
| `tessellation` | one of `auto`, `coarse`, `medium`, `fine`, `very_fine` |  | Parts: tessellation quality (not given: stays as it is). |

#### part_remove_appearance

Remove custom appearances (Appearance panel › Remove appearance) (edits the document (one undoable history entry); deletes or overwrites).

A part's own appearance (`parts`), or face / feature appearances by index (`appearances`, from part_appearances).

Examples:

```json
{"parts": ["Part 1"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Part ids or names. |
| `appearances` | array of integer |  | Face / feature appearance indices. |

#### part_appearance_row

Rename, suppress or unsuppress a face appearance (Appearance panel › its row's menu) (edits the document (one undoable history entry)).

Face / feature appearance `index` (from part_appearances): `name` renames it (the panel's Rename… dialog), `suppressed` suppresses it (its faces show their part's colour, the row greyed) or brings it back. Edit appearance… is part_set_appearance with the faces, Delete is part_remove_appearance.

Examples:

```json
{"index": 0, "name": "Red top"}
{"index": 0, "suppressed": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `index` | integer | required | Face / feature appearance index. |
| `name` | string |  | New name. |
| `suppressed` | boolean |  | Suppress (true) or unsuppress (false). |

#### part_appearances

The Part Studio's custom appearances and materials (the Appearance panel).

Each part's material, density and own appearance, the face / feature appearances with their index, and the face appearances an import made (`imported`: one per face whose file colour differs from its part's, with its `source` feature).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |

### company

#### company_custom_properties

Company settings › Custom properties: list, create, edit, delete.

Custom property definitions (kept for every document on this computer, as a company's are for its documents). Without `action`, lists them. `create` adds `name` with `type` (string, integer, double, boolean, date, enum with `values`), `applies` (part, assembly, drawing; default [part]), `state` (pending, active, inactive; default active), `default` and `description`; `edit` changes the fields given of property `name` (`new_name` renames it; items keep values under the old name); `delete` removes it. Active properties show at the bottom of the Properties dialogs of what they apply to and in drawings' Insert property lists (`{part.custom.<name>}`, `{drawing.custom.<name>}`); values are set with part_set_properties / drawing_element_properties `custom`.

| field | type | | description |
|---|---|---|---|
| `action` | one of `create`, `edit`, `delete` |  | What to do (default: list). |
| `name` | string |  | The property's name. |
| `new_name` | string |  | edit: a new name. |
| `type` | one of `string`, `integer`, `double`, `boolean`, `date`, `enum` |  | Value type. |
| `values` | array of string |  | enum: the values. |
| `applies` | array of one of `part`, `assembly`, `drawing` |  | What it applies to. |
| `state` | one of `pending`, `active`, `inactive` |  | Publish state (only active ones show). |
| `default` | string |  | Default value. |
| `description` | string |  | Description. |

#### company_release_settings

Company settings › Release management: read or change.

Release management settings (kept for every document on this computer, as a company's are for its documents): the revision scheme (`scheme`: "Alphabetical", "Numeric", …, or {"Custom": [labels]}), `unreleased_suffix`, `managed_workflows`, `access` [3], `require_new_revision`, watermarks (`show_watermark`, `hide_watermark_unmanaged`, `watermarks`), release `conditions` [8], the Create Release candidate dialog's `require_approver`, `no_creator_approver`, `require_all_approvers`, `require_note`, `allow_other_documents`, `custom_display_names` / `display_names` [4], `auto_obsolete` and the `revision_table` template. Without `set`, returns them; `set` changes the fields it names (as Save release settings).

| field | type | | description |
|---|---|---|---|
| `set` | object |  | The fields to change, as returned. |

#### company_numbering_schemes

Company settings › Numbering schemes: read or change.

Numbering scheme settings: `release_objects`, `standard_content`, `items` and `release_names` (each its number generation, prefixes, minimum length and next number), `drawing_reuse` and `propagation`. Without `set`, returns them; `set` changes the fields it names (as Save).

| field | type | | description |
|---|---|---|---|
| `set` | object |  | The fields to change, as returned. |

#### company_revisions

Company settings › Revision tools › Find revisions: a part number's revisions of one object type.

Revision tools › Reset part number type › Find revisions: `part_number` and `object_type` (Part, Assembly, Drawing or Blob), the revisions released with them across the documents on this computer (recently opened, the documents folder, the watched folders and the documents open here; `documents` lists others), newest first: part number, type, revision, document name, release name, state, created, re-releasable and can change type.

Examples:

```json
{"part_number": "PRT-002", "object_type": "Part"}
```

| field | type | | description |
|---|---|---|---|
| `part_number` | string | required | Part number. |
| `object_type` | one of `Part`, `Assembly`, `Drawing`, `Blob` | required | Object type. |
| `documents` | array of string |  | Search these documents (paths) instead. |

#### company_reset_part_number_type

Company settings › Revision tools › Reset part number type (edits the document (one undoable history entry); deletes or overwrites).

Reset part number type (after its confirmation, "This action cannot be undone."): every revision company_revisions finds for `part_number` and `object_type` is marked obsolete and re-releasable, so the part number can be released again with another object type. Revision history still shows the previous revisions. Refused when none is left to reset (the dialog's button is disabled then). Returns the revisions as Find revisions lists them afterwards.

Examples:

```json
{"part_number": "PRT-002", "object_type": "Part"}
```

| field | type | | description |
|---|---|---|---|
| `part_number` | string | required | Part number. |
| `object_type` | one of `Part`, `Assembly`, `Drawing`, `Blob` | required | Object type. |
| `documents` | array of string |  | Search these documents (paths) instead. |

### material

#### material_list

List the materials of the material libraries.

The Material panel's libraries: the Onshape Material Library and the document's Material Library tabs, with each material's category and density (kg/m³).

Examples:

```json
{"search": "steel"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `search` | string |  | Only materials whose name or category contains this. |

#### material_library_update

Replace a Material Library tab's materials with a CSV file's (edits the document (one undoable history entry); deletes or overwrites).

A Material Library tab's menu › Update…: the CSV (columns Category, Name, Density [kg/m^3], then any extra columns; one material per row) from local file `path`, or its text as `csv`, replaces the library ("Update material library"). Its materials are then in material_list and part_set_material. Make the tab with tab_create kind materiallibrary.

Examples:

```json
{"tab": "Material Library 1", "path": "/tmp/materials.csv"}
{"tab": "Material Library 1", "csv": "Category,Name,Density [kg/m^3]\nMetals,Brass C360,8500\n"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Material Library tab, by name or id. |
| `path` | string |  | Local CSV file. |
| `csv` | string |  | The CSV text (instead of `path`). |

#### material_library_export

Export a Material Library tab as a CSV file.

A Material Library tab's menu › Export…: the library as CSV (the columns library_update reads) written to `path`; without `path`, replies with the text.

Examples:

```json
{"tab": "Material Library 1", "path": "/tmp/materials.csv"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | Material Library tab, by name or id. |
| `path` | string |  | Where to write the CSV file. |

### query

#### query_parts

The parts, surfaces and curves of a Part Studio.

Each body with its id (`body:…`), name, kind, volume and centroid (solids), surface area, bounding box and face/edge/vertex counts; a closed composite part also its `members`, the parts it consumed, each with its own. Lengths in the workspace units (see `units`).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `configuration` | object |  | In this configuration: {input: option or value} by id or name (config_list); the other inputs as shown. |
| `check` | boolean |  | Also each solid's `valid`: whether it passes OCCT's shape check (closed shells, faces and edges that agree); slower. |

#### query_entities

Faces, edges or vertices with stable ids and their geometry, to select for features.

Lists the faces / edges / vertices of the parts (or of `part`) with an id to pass to selection parameters, the feature that made them, and geometry: faces: surface type, area, centroid, normal (planar), axis and radius (cylinders, cones...); edges: curve type, length, endpoints, midpoint, center/radius (circles); vertices: position. Filters narrow the list: `surface`/`curve` type, `normal` (planar faces whose outward normal is within 1° of it), `direction` (line edges along it, either way, or circles around it; planar faces facing along it either way, turned faces around it), `created_by` (feature id or name; also `feature`), `of` (next to every one of these entities: `{"kind": "edges", "of": ["face:…"]}` is a face's edges, two faces give their common edge), `near` (closest first: by the distance to the entity, then to its centroid; max `limit`). `at` picks several entities in one call: for each point, the closest entity that passes the filters (in the points' order). With `context: true`, the shown Assembly context's geometry instead (Modeling in context: assembly_edit_in_context); `part` is then an instance name.

Examples:

```json
{"kind": "faces", "surface": "plane", "normal": [0, 0, 1]}
{"kind": "edges", "created_by": "Extrude 1"}
{"kind": "edges", "direction": [0, 0, 1]}
{"kind": "edges", "at": [[0, 0, 3], [80, 0, 3], [40, 44, 6]]}
{"kind": "faces", "context": true, "surface": "plane"}
{"kind": "edges", "of": ["face:…"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `kind` | one of `faces`, `edges`, `vertices` | required | Which entities. A mesh part (imported STL, OBJ, …) has no edges or vertices: `vertices` lists its nodes (`meshpoint:…` ids), which a sketch can Use. |
| `part` | string |  | Only this part (`body:…` id or part name). |
| `surface` | one of `plane`, `cylinder`, `cone`, `sphere`, `torus`, `bspline`, `extruded`, `revolved`, `other` |  | Faces: only this surface type. |
| `curve` | one of `line`, `circle`, `ellipse`, `bspline`, `other` |  | Edges: only this curve type. |
| `normal` | array of number |  | Faces: outward normal direction, e.g. [0,0,1] for faces facing +Z. |
| `created_by` | string |  | Only entities made by this feature (id or name; `feature` is taken for it too). |
| `direction` | array of number |  | Edges: lines parallel to this direction (either way) or circles whose axis it is; faces: planar faces whose normal is along it (either way) or cylinders, cones... whose axis it is; within 1°. E.g. [0,0,1] for vertical edges, or for horizontal faces and vertical holes. Not for vertices. |
| `of` | array of string |  | Only those next to every one of these faces / edges / vertices (ids): a face's edges, vertices or neighbouring faces, an edge's two faces or its vertices, a vertex's edges or faces; two faces: their common edges. |
| `near` | array of number or string |  | Sort by distance from this point (workspace units). |
| `at` | array of array of number or string |  | Points (workspace units): the closest entity to each, in order (replaces `near` / `limit`). |
| `limit` | integer |  | At most this many results (default 200). |
| `context` | boolean |  | The shown Assembly context's instances instead of the parts. |
| `sketches` | boolean |  | Vertices: the sketches' points too (`entity:…` ids), those a pattern copied included (live's vertices of a feature pattern's sketch copies). |

#### query_datums

Planes, the origin, sketches and mate connectors of a Part Studio.

Default planes (`plane:top`, `plane:front`, `plane:right`), Plane features (`fplane:…`), sketches (`sketch:…`) with their plane frames and whether they're hidden, and mate connectors (`mc:…`).

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `configuration` | object |  | In this configuration: {input: option or value} by id or name (config_list); the other inputs as shown. |

#### query_measure

Measure entities (lengths, areas, radii, distances, angles).

The Measure tool: one entity gives its length/area/radius...; two give the minimum distance (with dx, dy, dz) and the angle between them. Values in workspace units. A whole part among them gives no measurement, as Onshape (live 2463: its readout and Measure panel stay empty; measure its faces, edges or vertices, or its volume with query_mass).

Examples:

```json
{"entities": ["face:…", "face:…"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `entities` | array of string | required | Reference ids. |

#### query_mass_properties

Mass properties: volume, surface area, mass, center of mass, inertia.

Of the given parts, or all parts. Mass, center of mass and inertia need a material (or density) on every part, as in Onshape; mass overrides apply. Inertia (kg·length²) is about the center of mass, or about mate connector `reference`'s axes.

Examples:

```json
{}
{"parts": ["Part 1"]}
{"parts": ["Part 1"], "variance": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Part ids (`body:…`) or names; default all. |
| `faces` | array of string |  | The Face tab instead: planar faces in one plane (`face:…` ids): `surface_area`, `perimeter`, `centroid`, the area moments about it (Lxx, Lxy, Lyy) and `Lzz`. |
| `reference` | string |  | Mate connector id (`mc:…`) for the inertia axes. |
| `configuration` | object |  | In this configuration: {input: option or value} by id or name (config_list); the other inputs as shown. |
| `variance` | boolean |  | Show calculation variance: `variance` holds each value's ± bound (none for an overridden value). |

### analysis

#### analysis_curvature_map

Curvature color map: the parts' surface curvature.

The Curvature color map (Analysis tools menu) as numbers: each part's surface sampled at its mesh vertices with the Curvature menu's `kind` — gaussian (1/length², default), mean (1/length), max_radius or min_radius (length) — giving each part's min / max over its curved surface, the share that is flat, and the `points` most extreme spots (largest curvature, smallest radius).

Examples:

```json
{}
{"parts": ["Part 1"], "kind": "min_radius", "points": 5}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Part ids (`body:…`) or names; default all shown parts. |
| `kind` | one of `gaussian`, `mean`, `max_radius`, `min_radius` |  | Curvature. |
| `points` | integer |  | Extreme spots to list. |

#### analysis_thickness

Thickness analysis: the parts' wall thickness.

The Thickness analysis tool (Analysis tools menu): each part's surface sampled and measured with the color bar's Method — rolling_ball (default: the largest ball touching both walls), ray (straight through the part), or their _gradient forms (the rate of change, %). Returns each part's min / max / mean over its samples and, with `below`, the share of the surface thinner than that and up to `points` of the thinnest spots (location, thickness).

Examples:

```json
{}
{"parts": ["Part 1"], "below": "1.5 mm", "points": 5}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Part ids (`body:…`) or names; default all shown parts. |
| `method` | one of `rolling_ball`, `rolling_ball_gradient`, `ray`, `ray_gradient` |  | Method. |
| `below` | number or string |  | Report surface thinner than this (a length, or % for gradients). |
| `points` | integer |  | Thinnest spots to list. |

#### analysis_curvature

Curvature of edges, sketch curves and faces (Curve/surface analysis).

The minimum radius of curvature over the selection and where it is, the inflection points of sketch curves, the number of curvature combs (one per curve; U and V isoparametric curves per face), and for each selected spline curve or face (`splines`) the Details panel's degree, control points and spans (`u`, and `v` for a face), its Knot points and its Control point grid's points.

Examples:

```json
{"entities": ["edge:…"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `entities` | array of string | required | Edges, faces (`edge:…`, `face:…`) or sketch curves (`entity:…`). |
| `extend` | boolean |  | Extend across face: include the tangent-connected faces. |
| `u_curves` | integer |  | Faces: U curves (default 8). |
| `v_curves` | integer |  | Faces: V curves (default 8). |

#### analysis_deviation

Deviation between two curve chains or two surfaces (Deviation analysis).

Minimum and maximum distance from the first selection to the second, with the points on each.

Examples:

```json
{"first": "face:…", "second": "face:…"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `first` | array of string | required | Edges / sketch curves (or faces with `surface`). |
| `second` | array of string | required | The chain / faces to measure to. |
| `surface` | boolean |  | Surface deviation (faces) instead of curves: the second's faces measured against the first's, signed by the first's side. |
| `absolute` | boolean |  | Surface: Absolute values (no sign). |

#### analysis_connection

Continuity where curves and faces meet (Connection analysis).

Each joint between the curves (G0 position, G1 tangent, G2 curvature, G3, or none) and each shared edge segment between the faces, with Onshape's tolerances (G1 0.3°, G2 2.5 %, G3 5 % unless given).

Examples:

```json
{"entities": ["edge:…"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `entities` | array of string | required | Edges, sketch curves and faces. |
| `g1_deg` | number |  | G1 angle tolerance (degrees). |
| `g2` | number |  | G2 relative tolerance. |
| `g3` | number |  | G3 relative tolerance. |

#### analysis_dihedral

Dihedral angle along edges (Dihedral analysis).

The minimum and maximum angle between the faces along the edges (degrees; with `radians` also in radians, as the dialog's Show values in radians). Enable threshold display: `threshold` {high, low} (the dialog's High / Low threshold, angles 0 to 180 deg; default 180 deg and 0 deg) counts the comb's teeth drawn above the high one (yellow) and below the low one (purple).

Examples:

```json
{"entities": ["edge:…"]}
{"entities": ["edge:…"], "radians": true, "threshold": {"high": "120 deg", "low": "30 deg"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `entities` | array of string | required | Edges. |
| `radians` | boolean |  | Show values in radians: `min` / `max` in radians. |
| `threshold` | object |  | Enable threshold display: {"high": "120 deg", "low": "30 deg"} (bare numbers in degrees). |

#### analysis_interference

Interference detection between parts.

Every pair of the parts whose material overlaps, with the overlap volume and its bounding box. A pair whose overlap can't be computed is listed in `not_computed` with the reason: only without such pairs does an empty `interferences` mean that nothing overlaps.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `parts` | array of string |  | Parts (`body:…`). Default: every part. |

#### analysis_draft

Draft analysis: each face's draft angle toward a pull direction.

The Draft analysis tool (Analysis tools menu): with mold split direction `pull` (a plane, planar face, sketch, mate connector or straight edge; `flip` reverses it), minimum draft `angle` (default 3 deg) and Show undercut regions (`undercut`, default on), each face of the checked `parts` (default all shown) is classed as Onshape's legend colors it — steep (under the minimum), undercut, side_1 (toward the pull) or side_2 — with its draft angle range (degrees). Faces mixing classes report the share of each.

Examples:

```json
{"pull": "plane:top", "angle": "3 deg"}
{"pull": "plane:top", "flip": true, "undercut": false, "parts": ["Part 1"]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `pull` | string | required | Mold split direction: a plane, planar face, sketch, mate connector or straight edge id. |
| `flip` | boolean |  | Reverse the pull direction. |
| `angle` | number or string |  | Minimum draft angle (0–90 deg). |
| `undercut` | boolean |  | Show undercut regions. |
| `parts` | array of string |  | Entities to check: part ids (`body:…`) or names; default all shown parts. |

#### analysis_flatten

Flatten surfaces: a planar sheet of faces with its distortion, optionally exported.

The Flatten surfaces tool (Analysis tools menu): `faces` (contiguous) opened along `rips` (edges; closed faces open along their seams) flattened with minimum strain. Returns the 3D and flat areas, the strain range (negative: compressed, positive: stretched), the flat size and the boundary loops. `export` writes the sheet: DXF or SVG (`inner_edges`: the faces' shared edges too), STL or PARASOLID placed on the XY plane (best fit to the faces' footprint, outer side up) or at mate connector `position` (`angle`, `offset`).

Examples:

```json
{"faces": ["face:eJyrVkr…"]}
{"faces": ["face:eJyrVkr…"], "rips": ["edge:eJyrVkr…"], "export": {"format": "DXF", "file": "/tmp/flat.dxf"}}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `faces` | array of string | required | Faces to flatten. |
| `rips` | array of string |  | Rip edges. |
| `export` | object |  | {"format": "DXF" \| "SVG" \| "STL" \| "PARASOLID", "file": path, "inner_edges": bool, "position": mate connector id, "angle": degrees, "offset": length, "origin": vertex id} |

### sheetmetal

#### sheetmetal_table

The sheet metal table: a model's bends (radius, angle, direction, K factor) and other joints.

The "Sheet metal table and flat view" panel: the sheet metal models (the Sheet metal context select), and for `model` its Bends rows in the table's order (name as "Bend A" / "Hem B", radius, angle, Up / Down from the flat pattern's bend lines, K factor, the bend's face ids) and its Other joints rows (name, style); `flat_faces`: the planar faces of its parts' flats where live lays them out (fixed face on z = 0; part "Flat pattern of <part>", area, normal, offset along it, centre: where a sketch on it has its origin), whose ids a sketch can take as its plane (sketch_create: a sketch on the flat, shown only in the flat view).

Examples:

```json
{}
{"model": "Sheet metal model 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `model` | string |  | The sheet metal model: its feature (id or name, e.g. "Sheet metal model 1"). Default: the panel's, the first by name. |

#### sheetmetal_edit_bend

Change a bend's radius or K factor in the sheet metal table (adds a Modify joint) (edits the document (one undoable history entry)).

Typing in a Bends row's Radius or K factor cell: a "Modify joint" of that bend with the value overridden, at the rollback bar or before the model's Finish sheet metal model; a later edit of the same bend changes that Modify joint (live). One edit per field ("Modify joint"). A bare radius is in the workspace's length unit.

Examples:

```json
{"bend": "Bend A", "radius": "3 mm"}
{"bend": 0, "k_factor": 0.45}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `model` | string |  | The sheet metal model: its feature (id or name, e.g. "Sheet metal model 1"). Default: the panel's, the first by name. |
| `bend` | string or integer | required | The Bends row: its name ("Bend A", "Hem B") or its index in sheetmetal_table's `bends`. |
| `radius` | string or number |  | New inner radius ("3 mm", 3). |
| `k_factor` | string or number |  | New K factor (0.45). |

#### sheetmetal_move_bend

Move a bend up or down in the sheet metal table (edits the document (one undoable history entry)).

A Bends row's menu › Move up / Move down (the table's order is stored with the Part Studio). One edit ("Move up" / "Move down").

Examples:

```json
{"bend": "Bend B", "by": -1}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `model` | string |  | The sheet metal model: its feature (id or name, e.g. "Sheet metal model 1"). Default: the panel's, the first by name. |
| `bend` | string or integer | required | The Bends row: its name ("Bend A", "Hem B") or its index in sheetmetal_table's `bends`. |
| `by` | one of -1, 1 | required | -1: up, 1: down. |

#### sheetmetal_convert_to_rip

Convert a bend to a rip (a Modify joint: Rip, Edge joint) (edits the document (one undoable history entry)).

A Bends row's menu › Convert <bend> to rip: a Modify joint of the bend set to Rip / Edge joint, at the rollback bar or before the model's Finish. One edit ("Convert joint to rip.").

Examples:

```json
{"bend": "Bend A"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `model` | string |  | The sheet metal model: its feature (id or name, e.g. "Sheet metal model 1"). Default: the panel's, the first by name. |
| `bend` | string or integer | required | The Bends row: its name ("Bend A", "Hem B") or its index in sheetmetal_table's `bends`. |

#### sheetmetal_edit_joint

Change an Other joints row's Type (Bend / Rip) or Style in the sheet metal table (a Modify joint) (edits the document (one undoable history entry)).

An Other joints row's Type ▾ / Style ▾: a Modify joint of the rip set to Bend (the model's radius; the joint moves to the Bends table) or to Rip in the picked style. A rip a Modify joint made has that feature changed; another gets a new Modify joint at the rollback bar or before the model's Finish. One edit ("Modify joint").

Examples:

```json
{"joint": "Joint C", "style": "Butt joint - Direction 1"}
{"joint": "Joint C", "type": "Bend"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `model` | string |  | The sheet metal model: its feature (id or name, e.g. "Sheet metal model 1"). Default: the panel's, the first by name. |
| `joint` | string or integer | required | The Other joints row: its name ("Joint C") or its index in sheetmetal_table's `joints`. |
| `type` | one of `Bend`, `Rip` |  | Type ▾: Bend turns the rip into a bend. |
| `style` | one of `Edge joint`, `Butt joint - Direction 1`, `Butt joint - Direction 2` |  | Style ▾ of a rip. |

#### sheetmetal_export_flat

Export a sheet metal part's flat pattern as DXF, DWG or SVG.

The flat view's menu › Export DXF/DWG of Flat pattern of <part>…, with the dialog's options and live's defaults: the outline's exact lines, arcs, circles, ellipses and splines on SHEETMETAL_CUT_LINES, bend centerlines on SHEETMETAL_BEND_LINES_UP / _DOWN, the visible sketches on the flat on MODELSKETCH_VISIBLE; or an SVG of the flat.

Examples:

```json
{"part": "Part 1", "file": "/tmp/flat.dxf"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `part` | string | required | The sheet metal part (`body:…` id or name). |
| `file` | string | required | Where to write it. |
| `format` | one of `DXF`, `DWG`, `SVG` |  | File format. |
| `version` | one of `Release 11-12`, `Release 13`, `Release 14`, `2000`, `2004`, `2007`, `2010`, `2013`, `2018` |  | DXF / DWG version (default: Release 14 for DXF, 2000 for DWG). |
| `scope` | one of `part`, `model`, `part studio` |  | Single flat pattern part only, all flat pattern parts in the current model, or all in the Part Studio. |
| `units` | one of `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard` |  | Units (default: the workspace units). |
| `bend_centerlines` | boolean |  | Include bend centerlines. |
| `bend_tangent_lines` | boolean |  | Include bend tangent lines. |
| `cbore_lines` | boolean |  | Include counterbore and countersink lines. |
| `form_outlines` | boolean |  | Include form feature outlines. |
| `form_centermarks` | boolean |  | Include form feature centermarks. |
| `visible_sketches` | boolean |  | Include visible sketches (sketches on the flat). |

### release

#### release_create

Release a tab or parts: part numbers, revisions, a version named after the release (edits the document (one undoable history entry)).

Release… (a tab's menu, or a part's; only with Company settings' managed workflows on, see company_release_settings): the Release candidate dialog with its items, then Release. Items as the dialog lists them: a Part Studio's parts (or `parts` only), an Assembly with its Bill of Materials, a Drawing with what its views show, a Variable Studio or file itself; `include_drawings` adds the drawings showing them. Each item's part number is its own (Properties) unless `part_numbers` gives one ({item name or part id: number}); its revision is the next of the revision scheme (A, B, …; `revisions` overrides, {item name or part id: revision}). A revision the dialog can't take (not in the scheme, or not after the part number's released one) becomes its proposed one, as the dialog's Revision field does, its note in `revision_notes`. The dialog's checks refuse it with their messages (a part number missing, Company settings' release conditions). Releasing records the release at a new version named `name` with the items' part numbers, revisions and state Released as that version's properties (the workspace keeps its own: history_view the version to see them); with Company settings' automatic obsoletion on, a new revision obsoletes the part number's previous one.

Examples:

```json
{"tab": "Part Studio 1", "name": "Release 1", "part_numbers": {"Part 1": "PRT-0001"}}
{"tab": "Assembly 1", "name": "R2", "notes": "first build", "include_drawings": true}
{"tab": "Part Studio 1", "tabs": ["Drawing 1"], "name": "Release 2", "generate_part_numbers": true, "draft": true}
{"from_draft": "Release 2"}
{"tab": "Part Studio 1", "name": "Large", "configuration": {"Size": "Large"}, "part_numbers": {"Part 1": "PRT-0002"}}
{"from_release": "Release 1", "name": "Release 1 rework"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | The tab to release (name or id). Required unless `from_draft` gives the items. |
| `tabs` | array of string |  | More tabs whose items join the candidate (the dialog's + Add items). |
| `from_draft` | string |  | Start from this saved draft's items, name and notes (Release drafts › Review Release); the other fields change them. |
| `from_release` | string |  | Clone: start from this release's items, name and notes as the current workspace has them (the review's Clone, "Recreate Release from the current workspace": names and part numbers as they are now, each at its next revision); the other fields change them. |
| `draft` | boolean |  | Save draft instead of releasing: the candidate is kept in the document by its name (no checks but the name). |
| `generate_part_numbers` | boolean |  | Generate part numbers for the items without one (Company settings' sequential numbering scheme). |
| `revert` | array of string |  | Items (names or part ids) reverted to their last released revision (the State column's Revert). |
| `parts` | array of string |  | Part Studio: only these parts (ids or names). |
| `configuration` | object |  | Configured Part Studio: the parts of this configuration ({input name or id: value}; the dialog's Configuration inputs, then Generate). Default: the default configuration. |
| `all_configurations` | boolean |  | Part Studio with `parts`: each part once per configuration (the part's Release all configurations…; the list inputs' options combined, at most 100). Every row is named as the part; `part_numbers` / `revisions` name one as its tooltip reads, "Part 1 / Size / Small". |
| `instance` | string |  | Assembly: only this instance's (its Release…): its part, another document's part at its version (linked to that version), or a subassembly's contents. |
| `name` | string |  | Release name (the version's name); required unless `from_draft` names it. |
| `notes` | string |  | Release notes (the version's description). |
| `part_numbers` | object |  | {item name or part id: part number}. |
| `revisions` | object |  | {item name or part id: revision}. |
| `include_drawings` | boolean |  | Include associated drawings (those made from another workspace's state are left out and listed as `drawings_left_out`). |
| `approvers` | array of string |  | Approvers: Submit instead of Release. The candidate's version is made now and it waits, Pending, for release_approve or release_reject. The only person offered is the local user (Preferences' name; no user directory in a local app). |
| `observers` | array of string |  | Observers (the local user). |
| `version` | string |  | Release from inside this version (its own Release…): recorded at that version; no new version is made. |

#### release_approve

Approve a Pending release candidate (edits the document (one undoable history entry)).

A submitted candidate's approver › Release (from Release drafts): `comment` is added to the candidate's comments, then it is released at the version made when it was submitted; its items' states become Released. Only an approver of the candidate (the local user, when listed in its Approvers) can release it.

Examples:

```json
{"name": "Release 3", "comment": "Checked the hole sizes."}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | The candidate's release name. |
| `comment` | string | required | Comment (required, as in the dialog). |

#### release_reject

Reject a Pending release candidate (edits the document (one undoable history entry)).

A submitted candidate's Reject (its approver's, or its creator's "Reject and override other approvers"): `comment` is added to the candidate's comments; the candidate stays, Rejected; its items stay as they were (release them with another candidate).

Examples:

```json
{"name": "Release 3", "comment": "Wrong hole size."}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | The candidate's release name. |
| `comment` | string | required | Comment (required, as in the dialog). |

#### release_discard

Discard a Pending or Rejected release candidate (edits the document (one undoable history entry); deletes or overwrites).

Discard Release candidate: "The Release candidate will be discarded and all items will be returned to their initial states." It stays in Release drafts, Discarded; its part numbers are no longer pending.

Examples:

```json
{"name": "Release 3"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | The candidate's release name. |

#### release_comment

Comment on a release draft, candidate or release (edits the document (one undoable history entry)).

The Release dialog's Comments: `text` added by the local user (kept with the document; no notifications).

Examples:

```json
{"name": "Release 3", "text": "Checked against the drawing."}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | The draft's, candidate's or release's name. |
| `text` | string | required | The comment. |

#### release_drafts

The saved Release candidate drafts.

Release drafts (the document's panel): each saved candidate's name, notes, time and items, then the submitted candidates with their state (Pending, Rejected), approvers and observers. Reopen a draft with release_create `from_draft`, delete it with release_draft_delete; approve or reject a Pending one with release_approve / release_reject.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |

#### release_draft_delete

Delete a saved Release candidate draft (edits the document (one undoable history entry); deletes or overwrites).

Review Release › Save draft ▾ › Delete draft: the draft named `name` is removed.

Examples:

```json
{"name": "Release 2"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | The draft's name. |

#### release_obsolete

Obsolete a released revision of a part number (edits the document (one undoable history entry)).

Revision history › Obsolete revision: the Create Obsolete candidate dialog for that revision, then Obsolete. The revision (default: the newest) is recorded obsolete at a new version named `name` (default "Obsolete <part number> <revision>"); `notes` (Reason for obsoletion) is required. `re_releasable` keeps the revision free to be released again. A revision already obsoleted is refused.

Examples:

```json
{"part_number": "PRT-0001", "notes": "Replaced by PRT-0002"}
{"part_number": "PRT-0001", "revision": "A", "notes": "Wrong material", "re_releasable": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `part_number` | string | required | The released part number. |
| `revision` | string |  | The revision to obsolete (default: the newest). |
| `name` | string |  | Obsoletion name (the version's name). |
| `notes` | string | required | Reason for obsoletion. |
| `re_releasable` | boolean |  | Mark revision as re-releasable. |

#### release_re_releasable

Mark an obsoleted revision as re-releasable (or not) (edits the document (one undoable history entry)).

View obsoletion › Mark revision as re-releasable, then Apply: the obsoletion named `name` lets its revision be released again (`re_releasable` true) or not.

Examples:

```json
{"name": "Obsolete PRT-0001 A", "re_releasable": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `name` | string | required | The obsoletion's name. |
| `re_releasable` | boolean | required | Re-releasable. |

#### release_revision_history

A part number's revisions: release, version, state.

Revision history (a released part's or tab's menu): the part number's revisions, newest first, each with its release's name and time, the version it was released at, the item type, and whether it is obsolete (by an obsoletion, or by a later revision). Without `part_number`, the release log's packages.

Examples:

```json
{"part_number": "PRT-0001"}
{}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `part_number` | string |  | The part number. |

### render

#### render_named_view

Save or delete a named view of a Part Studio or an Assembly (edits the document (one undoable history entry)).

The Named views dialog's "+" (save the view: the window's camera with `view: "window"`, else a standard orientation zoomed to fit; with an optional section like render_image's) or its remove button (`delete`). An empty name or a used one saves nothing, as in the app. Not undo steps, as in the app. render_image and view_camera (`view`) take named views; drawing_insert_view a Part Studio's.

Examples:

```json
{"name": "Section A", "view": "front", "section": [{"plane": "plane:right"}]}
{"name": "Section A", "delete": true}
{"tab": "Assembly 1", "name": "Top", "view": "window"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Assembly tab, by name or id. Default: the first Part Studio. |
| `name` | string | required | View name: not empty, not one the tab has already. |
| `view` | string |  | What to save: "window" (the window's camera, view_camera) or a standard orientation zoomed to fit (default isometric). |
| `section` | array of object |  | Section planes saved with the view (as render_image). |
| `delete` | boolean |  | Delete the named view instead. |

#### render_image

Render a Part Studio or an Assembly to a PNG image from a standard or named view.

Draws the parts, sketches, planes and origin as the 3D view does (Onshape's look: white background, shaded with edges), zoomed to fit, from a standard or named view or any direction (`view_direction`, `up`). With `tab` an Assembly: the solved assembly in its active configuration (standard views; sections on plane:top|front|right; `section_exclude` instance names). The view menu's options as in the app: `perspective`, `tangent_edges`, `hidden_edges`, `boundary_edges`, `isolate` / `transparent` (Make isolate / Make transparent), `normal_to` (View normal to), `high_quality` (View in high quality), and the analysis displays `zebra` (Zebra stripes) and `reflection` (Reflection analysis). Returned as an image (MCP image content) and, with `file`, written to disk.

Examples:

```json
{"view": "isometric", "file": "/tmp/part.png"}
{"view_direction": [-1, 1, 1], "up": [0, 0, 1]}
{"tab": "Assembly 1", "view": "isometric", "section": [{"plane": "plane:front"}]}
{"view": "front", "section": [{"plane": "plane:right"}], "display_mode": "hidden_line"}
{"view": "front", "perspective": true, "tangent_edges": "phantom", "hidden_edges": true}
{"isolate": ["Part 1"], "zebra": {"stripes": 20}}
{"normal_to": "plane:front", "reflection": {"image": "Blue sky", "rotation": 45}}
{"tab": "Assembly 1", "exploded_view": "Explode 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Assembly tab, by name or id. Default: the first Part Studio. |
| `section` | array of object |  | Section view: up to 3 planes [{"plane": a plane / planar face / sketch / mate connector id, or a cylinder or cone face (the plane through its axis), "offset": length along its normal (default 0), "flip": cut the other side}]; the side the normal points to is cut away. A named `view` keeps its own section unless this is given. |
| `section_exclude` | array of string |  | Section view › Items to exclude: parts (`body:…`) left whole. |
| `view` | string |  | isometric (default), front, back, left, right, top, bottom, dimetric, trimetric, the name of a saved named view, or "window": the window's camera (as the app shows it in live mode, else as view_camera set it; perspective and fit options then don't apply). |
| `view_direction` | array of number |  | A free camera instead of `view`: the world direction it looks along [x, y, z] (view_camera returns it; isometric is [-1, 1, -1], isometric from below [-1, 1, 1]), zoomed to fit. |
| `up` | array of number |  | With `view_direction`: the world direction shown up [x, y, z] (default world Z; looking along Z, the Top / Bottom view's). |
| `width` | integer |  | Pixels (default 800; with `view` "window" the graphics area's width, or its aspect when only `height` is given). |
| `height` | integer |  | Pixels (default 600; with `view` "window" the graphics area's height, or its aspect when only `width` is given). |
| `display_mode` | one of `shaded_with_edges`, `shaded`, `hidden_line`, `translucent` |  | Render style (default shaded_with_edges). |
| `show_sketches` | boolean |  | Draw sketches. |
| `show_planes` | boolean |  | Draw the default and construction planes. |
| `perspective` | boolean |  | Perspective view (default orthographic). |
| `tangent_edges` | one of `visible`, `phantom`, `hidden` |  | Tangent edges visible / phantom / hidden. |
| `hidden_edges` | boolean |  | Hide/show hidden edges: draw the hidden ones. |
| `boundary_edges` | boolean |  | Part Studios: Highlight boundary edges. |
| `isolate` | array of string |  | Make isolate: these parts (Part Studio ids or names) or instances (Assembly; one inside a subassembly instance by its path, "Sub <1>/Part 1 <1>"), the rest as ghosts. |
| `transparent` | array of string |  | Make transparent: these parts or instances as ghosts. |
| `normal_to` | string |  | Part Studios: View normal to a planar face, plane, sketch or mate connector (replaces `view`): its id (`plane:top`, `face:…`, `sketch:…`, `mc:…`) or its name (`Top`, `Plane 1`, `Sketch 1`). |
| `high_quality` | boolean |  | View in high quality (finer tessellation). |
| `zebra` | object |  | Zebra stripes: {"stripes": 35, "flip": false, "show_edges": true}. |
| `reflection` | object |  | Reflection analysis: {"image": an environment map name ("Blue sky", default the first) or an image file path, "rotation": degrees, "opposite": bool, "blur": bool, "show_edges": bool (default false)}. |
| `exploded_view` | string |  | Assemblies: draw this exploded view (its name) exploded. |
| `explode_progress` | integer |  | Assemblies: with `exploded_view`, only its first steps (its rollback bar); default all. |
| `file` | string |  | Also write the PNG here (`output` is taken for it too). |

#### render_print

☰ › Print… in a Part Studio or an Assembly: the framed view as an image (Download image) or a PDF page (Print).

The Print setup panel: the paper and orientation (remembered for next time, as the panel's selects) frame the middle 90 % of the graphics area in the paper's shape; that part of the view is rendered on white at about 300 dpi (Letter Portrait 2547 × 3296 px). `output` png is Download image (the file live names after the tab, "Part Studio 1.png"), pdf is Print's page. The view is the window's (view_camera) when it has one, else `view` as render_image's, framed as the window's graphics area of `width` × `height` (default its own); without the window the whole view is the page (886 px high in the paper's shape by default), so a fitted view fits it.

Examples:

```json
{"paper": "A4", "orientation": "Landscape", "file": "/tmp/Part Studio 1.png"}
{"tab": "Assembly 1", "output": "pdf", "file": "/tmp/Assembly 1.pdf"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Assembly tab, by name or id. Default: the first Part Studio. |
| `paper` | one of `Letter`, `Legal`, `Tabloid`, `A0`, `A1`, `A2`, `A3`, `A4`, `A5`, `A6`, `A7`, `A8`, `A9`, `A10`, `ANSI C`, `ANSI D`, `ANSI E` |  | Paper (default the last chosen, first Letter). |
| `orientation` | one of `Portrait`, `Landscape` |  | Portrait or Landscape (default the last chosen). |
| `output` | one of `png`, `pdf` |  | png: Download image (default); pdf: Print's page. |
| `file` | string | required | Write the image or the PDF here. |
| `view` | string |  | As render_image's (default "window" when the window shows the tab, else isometric). |
| `width` | integer |  | The graphics area's width in pixels. |
| `height` | integer |  | The graphics area's height in pixels. |

#### render_file_page

Render a PDF file tab's page to a PNG image.

A PDF imported as a file tab, as its tab shows it: the page (1 = the first) on white at `scale` pixels per point (default 1.5; 1 = 72 dpi). Returns the page count; the image as MCP image content and, with `file`, written to disk.

Examples:

```json
{"tab": "plan.pdf"}
{"tab": "plan.pdf", "page": 2, "scale": 3, "file": "/tmp/plan-2.png"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | The PDF's file tab, by name ("plan.pdf") or id. |
| `page` | integer |  | Page number (default 1). |
| `scale` | number |  | Pixels per point (default 1.5). |
| `file` | string |  | Also write the PNG here. |

### view

#### view_camera

Move the graphics area's camera as the view menus do (zoom to fit / selection / window, zoom in / out, previous view, standard views, view normal to, align vertical, perspective).

The camera of a Part Studio's or Assembly's graphics area, or a drawing's zoom, as the window has it (kept per tab for the session; `get` reads it). 3D tabs: `zoom_fit` (Zoom to fit: the shown parts, sketches, planes and origin; an assembly's instances), `view` (a standard view zoomed to fit, `view` default isometric; or a saved named view: its camera, as the Named views dialog's pick, which in the app also restores its section; or a free camera: `view_direction` and `up`, zoomed to fit), `zoom_selection` (the `refs`, else the window's selection (ui_select): parts, faces, edges, vertices, sketches, planes; an assembly's instances), `zoom_in` / `zoom_out` (Z / Shift+Z: ×1.75 about the centre, within Onshape's limits), `zoom_window` (`box`: two corners in graphics-area pixels), `previous` (Previous view: back one change), `normal_to` (View normal to the first of `refs`: a planar face, plane, sketch or mate connector; in an assembly a planar face {"instance", "entity"}; again on the same plane turns to its back), `normal_to_sketch` (View normal to sketch plane: `refs` [the sketch]), `align_vertical` (Align view with vertical axis: `refs` [a straight edge]), `perspective` (`on`). Drawings: `zoom_fit` / `zoom_sheet`, `zoom_in` / `zoom_out` (×2 / ×½), `zoom_window`. The graphics area is 1280×800 px until `viewport` sets it. With the app open the window does the same move at its own size. Returns the camera: the viewing direction and up (world), the target point and the visible height (document units), projection, `standard_view` (the standard view, else the view cube face looked at square on: `bottom` after `normal_to` twice on Top); a drawing's zoom (px per mm) and the sheet point at the centre (mm).

Examples:

```json
{"action": "zoom_fit"}
{"action": "normal_to", "refs": ["plane:top"]}
{"action": "view", "view_direction": [-1, 1, 1]}
{"tab": "Drawing 1", "action": "zoom_window", "box": [[400, 200], [800, 500]]}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio, Assembly or Drawing tab, by name or id. Default: the window's tab. |
| `action` | one of `get`, `zoom_fit`, `zoom_sheet`, `view`, `zoom_selection`, `zoom_in`, `zoom_out`, `zoom_window`, `previous`, `normal_to`, `normal_to_sketch`, `align_vertical`, `perspective` | required | What to do. |
| `view` | string |  | view: a standard view (isometric (default), front, back, left, right, top, bottom, dimetric, trimetric) or a saved named view (render_named_view; as the Named views dialog's pick). |
| `refs` | array of string or object |  | zoom_selection / normal_to / normal_to_sketch / align_vertical: entity ids (query_entities), planes, sketches and mate connectors also by name (`Top`, `Sketch 1`); in an assembly instance ids or names, and for normal_to {"instance", "entity": a planar face id}. |
| `box` | array of array of number |  | zoom_window: [[x, y], [x, y]] corners in graphics-area pixels from the top left. |
| `on` | boolean |  | perspective: on or off. |
| `viewport` | array of number |  | The graphics area's size [width, height] in pixels from now on (default 1280×800). |
| `view_direction` | array of number |  | view: a free camera instead of `view`: the world direction it looks along [x, y, z] (as returned; isometric is [-1, 1, -1], isometric from below [-1, 1, 1]), zoomed to fit. |
| `up` | array of number |  | view, with `view_direction`: the world direction shown up [x, y, z] (default world Z; looking along Z, the Top / Bottom view's). |

#### view_display

Display settings of a Part Studio or Assembly window: isolate, transparent (and the dialog's transparency, select transparent, expand), boundary edges, orient on edit, thickness off, the Assembly context banner, mates, snap mode, the active exploded view.

What the view and context menus change without editing the document, kept per tab (`ui_state`; nothing given: read them). `isolate` (Isolate…: these parts, the rest as ghosts) or `transparent` (Make transparent…: these as ghosts) replace the current isolation; `exit_isolate` ends it. The Isolate / Make transparent dialog (with one shown): `transparency` (its slider, 0 to 1), `select_transparent` (Select transparent geometry), `expand` (Expand's steps: a Part Studio's distance slider 0 to 10; an assembly's one instance group per step, by `expand_by` connectivity (its default) or distance); `expanded` lists what Expand added. Part Studios: `highlight_boundary` (Highlight boundary edges), `orient_on_edit` (Orient normal to sketch on edit), `thickness_analysis: false` (Turn thickness analysis off), `context_hidden` (the Assembly context banner's Hide/show instances), `context_show_internal` / `context_select_transparent` / `context_transparency` (its Show internal geometry, Select transparent geometry and transparency slider, 0 to 1). Assemblies (instances for isolate / transparent): `show_mates` (Hide/show mates: the mate indicators), `show_mates_mode` (Show mates mode), `snap_mode` (Snap mode), `exploded_view` (an exploded view's Activate <view>: shown exploded, zoomed to fit; null: Done) and `explode_progress` (its rollback bar: the steps shown); `exploded` lists where the shown steps move the instances. With the app open the window does the same; render_image `view: "window"` draws with them.

Examples:

```json
{"isolate": ["Part 1"]}
{"exit_isolate": true, "highlight_boundary": true}
{"tab": "Assembly 1", "show_mates": true, "snap_mode": false}
{"isolate": ["Part 1"], "transparency": 0.5, "expand": 3}
{"tab": "Assembly 1", "exploded_view": "Explode 1", "explode_progress": 1}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio or Assembly tab, by name or id. Default: the window's tab. |
| `isolate` | array of string |  | Isolate…: parts (ids or names) or, in an assembly, instances (one inside a subassembly instance by its path, "Sub <1>/Part 1 <1>"). |
| `transparent` | array of string |  | Make transparent…: parts or instances. |
| `exit_isolate` | boolean |  | Exit isolate. |
| `transparency` | number |  | The Isolate / Make transparent dialog's transparency slider, 0 (left) to 1. |
| `select_transparent` | boolean |  | The Isolate / Make transparent dialog's Select transparent geometry. |
| `expand` | integer |  | The dialog's Expand slider in steps: a Part Studio's 0 to 10 (distance), an assembly's 0 to its number of instance groups. |
| `expand_by` | one of `connectivity`, `distance` |  | Assembly: Expand: connectivity (mates; the default) or distance. Changing it starts at 0 steps. |
| `highlight_boundary` | boolean |  | Part Studio: Highlight boundary edges. |
| `orient_on_edit` | boolean |  | Part Studio: Orient normal to sketch on edit (kept per user, for every Part Studio, as live's account setting). |
| `thickness_analysis` | boolean |  | Part Studio: false = Turn thickness analysis off (run the analysis with analysis_thickness). |
| `context_hidden` | array of string |  | Part Studio: the shown Assembly context's Hide/show instances: the top-level instances (names or ids, context_list) to hide; [] shows all. |
| `context_show_internal` | boolean |  | Part Studio: the Assembly context banner's Show internal geometry. |
| `context_select_transparent` | boolean |  | Part Studio: the Assembly context banner's Select transparent geometry. |
| `context_transparency` | number |  | Part Studio: the Assembly context banner's transparency slider, 0 to 1. |
| `show_mates` | boolean |  | Assembly: Hide/show mates. |
| `show_mates_mode` | boolean |  | Assembly: Show mates mode. |
| `snap_mode` | boolean |  | Assembly: Snap mode. |
| `exploded_view` | string or null |  | Assembly: Activate <view> (an exploded view's name: shown exploded, zoomed to fit); null: Done (assembled again). |
| `explode_progress` | integer |  | Assembly: the active exploded view's rollback bar: the steps shown, 0 to its number of steps. |

### export

#### export_parts

Export a Part Studio's parts or an Assembly to a CAD or mesh file (STEP, Parasolid, IGES, ACIS, STL, OBJ, 3MF, glTF, GLB, JT, PVZ, Rhino; an Assembly's URDF) (edits the document (one undoable history entry)).

Onshape's Export dialog. Exports the visible parts (or `parts`) to `file`; with `tab` an Assembly, its visible instances (or `parts`: instance ids or names) — STEP, Parasolid and IGES keep the assembly (the root product / ASSEMBLY / subfigures, each part once, placed by its instances), the other formats get the placed parts; with `tab` a CAD file's tab (a STEP in CAD Imports, its menu's Export…), the file's parts converted to PARASOLID, ACIS, IGES, PVZ, JT, RHINO, GLTF, GLB, OBJ or 3MF, the stored file named after the file without its extension. Options as in the dialog: `y_up` (models oriented Y axis up), `version` (format version: STEP AP242/AP214/AP203, Parasolid 38.1..., Rhino 8...), `units` (mesh formats and STEP with custom units), `resolution` (coarse/medium/fine/custom for mesh formats; Coarse / Medium / Fine are chordal 0.24 / 0.12 / 0.06 mm at 12.5 / 6.25 / 2.5°; Custom's fields: STL `chordal_tolerance` / `angular_deviation` deg / `min_facet_width` in the STL's `units` (metres unless `units` says otherwise); an STL is facetted as Onshape's are at these values (its Coarse / Medium / Fine: the same triangle counts and smoothness), the other mesh formats `distance_tolerance` m / `angular_tolerance` deg / `max_chord_length` m; unset fields keep the last-used ones, first Medium's), `stl_text`, `individual` (one file per part, zipped), `include_hidden`, STEP `preprocessing` / `derived_tolerances` / `mbd_text_height`, IGES `iges_compatibility`, PVZ `group_composites`, glTF `compress`, URDF `geometry_format`. An option not given takes the value the app's Export dialog last exported with (per format, as Onshape remembers them; the first time Onshape's defaults: Medium, STL in Meter and Binary, the latest versions); `options` defaults to download.

Examples:

```json
{"format": "STEP", "file": "/tmp/bracket.step"}
{"format": "STL", "file": "/tmp/bracket.stl", "parts": ["Part 1"]}
{"tab": "Assembly 1", "format": "STEP", "file": "/tmp/assembly.step"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Part Studio tab, by name ("Part Studio 1") or id. Default: the tab the window shows if it is a Part Studio (tab_activate, an import), else the first Part Studio. |
| `format` | one of `PARASOLID`, `ACIS`, `STEP`, `IGES`, `PVZ`, `JT`, `RHINO`, `GLTF`, `GLB`, `OBJ`, `3MF`, `STL`, `Inspection list` | required | File format ("Inspection list": a part's, with `parts`: its Part Studio's Model definitions Characteristics as CSV, as a part row's Export…). |
| `file` | string |  | Output path; without an extension the format's is added ("part" -> "part.x_t"); individual files go in a .zip. Required unless `options` is "store" (then only its name is used; default "<tab>.<ext>"). |
| `options` | one of `download`, `download_and_store`, `store` |  | Options: write `file` (Download), and / or keep the file as a file tab right after the tab (Store file in a new tab; one edit "Store <file>"). |
| `parts` | array of string |  | Part ids (`body:…`) or names; default all visible parts. |
| `y_up` | boolean |  | Export models oriented Y axis up. |
| `version` | string |  | Format version (e.g. "AP214", "35.1", "7"). |
| `document_version` | string |  | A Part Studio's parts as they are in this version of the document (its name or id), the document left as it is: Revision history's Export of a released part. |
| `units` | one of `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard` |  | File units (STL, OBJ...; STEP: custom units). |
| `resolution` | one of `Coarse`, `Medium`, `Fine`, `Custom` |  | Mesh resolution (default Medium); Custom takes the fields below. |
| `chordal_tolerance` | number |  | Custom, STL: Chordal tolerance (mm). |
| `angular_deviation` | number |  | Custom, STL: Angular deviation (deg). |
| `min_facet_width` | number |  | Custom, STL: Minimum facet width (mm): the mesh's segments no shorter than about it. |
| `distance_tolerance` | number |  | Custom, glTF / GLB / OBJ / 3MF: Distance tolerance (m). |
| `angular_tolerance` | number |  | Custom, glTF / GLB / OBJ / 3MF: Angular tolerance (deg). |
| `max_chord_length` | number |  | Custom, glTF / GLB / OBJ / 3MF: Maximum chord length (m; kept, not applied by our mesher). |
| `stl_text` | boolean |  | STL as text instead of binary. |
| `individual` | boolean |  | Export unique parts as individual files (zipped). |
| `apply_export_rules` | boolean |  | With individual files: Apply export rules to contents (default on, remembered). |
| `include_hidden` | boolean |  | Include hidden parts. |
| `preprocessing` | one of `None`, `Automatic`, `Remove small entities only (advanced)`, `Remove small entities only (basic)`, `Remove small entities only (advanced) and convert all surfaces to b-surfaces` |  | STEP: Preprocessing (default None). |
| `derived_tolerances` | boolean |  | STEP: Include derived tolerances in export. |
| `mbd_text_height` | number |  | STEP: Use custom annotation text height for MBD export: the annotations' text height in mm (default 4). |
| `iges_compatibility` | boolean |  | IGES: Use compatibility mode for surfaces and curves. |
| `group_composites` | boolean |  | PVZ: Group composite parts into a single part file. |
| `compress` | boolean |  | glTF / GLB: Compress. |
| `geometry_format` | one of `STL`, `GLTF`, `GLB`, `OBJ` |  | URDF: Geometry format (default STL). |
| `rigid_subassemblies_single_link` | boolean |  | URDF of an Assembly: Export rigid subassemblies as a single link (a rigid subassembly's or fastened parts one link with a visual per part, the mate connectors folded into their parts). |

### import

#### import_files

Import CAD or mesh files (STEP, IGES, Parasolid, ACIS, JT, Rhino, SolidWorks/Inventor/NX/Solid Edge parts and assembly zips, STL, OBJ, 3MF, glTF); other files as file tabs (edits the document (one undoable history entry)).

The Import dialog: each file becomes a Part Studio with an Import feature (or all of them one Part Studio with `combine`); a native assembly zip becomes an Assembly and its Part Studio. The files are kept as file tabs in a "CAD Imports" folder unless `keep_files` is false. One edit ("Import <files>"). Any other file (an image, PDF, text, Markdown, CSV, DXF / DWG…) becomes a file tab, one edit each ("Import <file>"), as the app's + › Import…. Returns the new tabs and the imported parts (`first`: the first new tab). The window stays on its tab, as live's.

Examples:

```json
{"files": ["/tmp/bracket.step"]}
{"files": ["/tmp/a.x_t", "/tmp/b.x_t"], "combine": true}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `files` | array of string | required | Paths of the files. |
| `combine` | boolean |  | Combine to a single Part Studio (default: one Part Studio per file). |
| `appearances` | boolean |  | Import appearances. |
| `density` | boolean |  | Import material density: offered (and used) only when a file is one of Onshape's types for it (Parasolid x_t / x_b, SOLIDWORKS, Solid Edge, NX / Creo prt / asm, CATIA, zip); not STEP. |
| `y_up` | boolean |  | Orient imported models with Y axis up. |
| `mesh_unit` | one of `Centimeter`, `Foot`, `Inch`, `Meter`, `Millimeter`, `Yard` |  | STL / OBJ units (default: STL Millimeter, OBJ Meter). |
| `composite` | boolean |  | Create a composite part. |
| `join` | boolean |  | Join adjacent surfaces. |
| `iges_postprocessing` | boolean |  | IGES postprocessing (IGES files): their straight edges read as lines. |
| `keep_files` | boolean |  | Keep the files as file tabs in "CAD Imports". |
| `upload_only` | boolean |  | Upload only: every file kept as it is, as a file tab after the import's tab, nothing translated. A bare assembly file (.sldasm, .iam, .catproduct, .asm) needs it, as the dialog: Onshape needs a zip of the assembly and all of its references to translate it. |
| `after` | string |  | Tab to put the new tabs after (default: the open tab, as the app). |

#### import_update

Update… a file tab with another file (CAD Imports › ‹file› › Update…): its imported Part Studios follow in place (edits the document (one undoable history entry)).

A file tab's context menu › Update…: the tab holds the new file (its name stays). A CAD file is translated again into every Import feature made from the old one, in place: the same Part Studios, so their parts follow (a whole-studio Derived of one takes the new part count; a part-picked Derived keeps its parts, with their new geometry, and leaves new ones out), as live. A CAD file imported nowhere is imported anew after the open tab, as the app. One edit ("Update ‹file›"). Returns the Part Studios updated and their parts.

Examples:

```json
{"tab": "bracket.step", "file": "/tmp/bracket-v2.step"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string | required | The file tab (name or id). |
| `file` | string | required | Path of the new file. |

### featurestudio

#### featurestudio_std

The FeatureScript standard library Noshape ships (Help › FeatureScript documentation): its modules, or one module's source.

Without `module`: `version` and the `modules` by name ("geometry.fs", "evaluate.fs", …). With one: its `source`, as the read-only std document the app opens shows it.

Examples:

```json
{}
{"module": "common.fs"}
```

| field | type | | description |
|---|---|---|---|
| `module` | string |  | A module's file name ("common.fs"). |

#### featurestudio_get

A Feature Studio's FeatureScript source, its compile notices and the features it defines.

The text the editor shows (the saved draft, else the committed source), whether it has uncommitted changes, the notices (errors, warnings, info with line and column) and the custom features it defines. Part Studios use the committed source.

Examples:

```json
{"tab": "Feature Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Feature Studio tab (name or id); default: the first. |

#### featurestudio_edit

Replace a Feature Studio's source (saved, not yet committed) (edits the document (one undoable history entry); deletes or overwrites).

Typing in the Feature Studio: the text is saved as a draft ("Edit Feature Studio"); Part Studios keep the committed source until featurestudio_commit. Returns the compile notices.

Examples:

```json
{"tab": "Feature Studio 1", "source": "FeatureScript 2581;\n…"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Feature Studio tab (name or id); default: the first. |
| `source` | string | required | The whole FeatureScript source. |

#### featurestudio_commit

Commit a Feature Studio (or all) so Part Studios use its features (edits the document (one undoable history entry)).

Commit (Ctrl+S) / Commit all (`all`): the draft becomes the source Part Studios use; one edit per Feature Studio ("Commit Feature Studio"). Returns the custom feature types now available to feature_add and the compile notices (as featurestudio_edit, each with its `tab`): a source with errors is committed too.

Examples:

```json
{"tab": "Feature Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Feature Studio tab (name or id); default: the first. |
| `all` | boolean |  | Commit every Feature Studio with uncommitted changes. |

#### featurestudio_monitor

The FeatureScript notices panel's Monitor for a Part Studio: notices and println output.

Regenerates the Part Studio and returns what its FeatureScript notices panel's Monitor shows: the compile warnings of the Feature Studios its custom features come from and each custom feature's runtime notices (message, severity, `line` / `column`, stack of `at` line:col and `in` module (function), ending with the Part Studio and feature), in Onshape's order, then the text the features printed (`println`).

Examples:

```json
{"part_studio": "Part Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `part_studio` | string |  | Part Studio tab (name or id); default: the first. |

#### featurestudio_format

Format Studio: re-indent a Feature Studio's source (edits the document (one undoable history entry)).

The ⋯ menu's Format Studio: every line re-indented by its brace depth (4 spaces), line ends trimmed; saved as a draft like typing ("Edit Feature Studio") when it changes. Returns the source and notices (`changed`: whether it did).

Examples:

```json
{"tab": "Feature Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Feature Studio tab (name or id); default: the first. |

#### featurestudio_import

Import: add an import(...) line for another tab (Part Studio, Feature Studio, Variable Studio, file) to a Feature Studio (edits the document (one undoable history entry)).

The Import panel: the `import(path : …, version : …);` line for a tab of this document (its workspace, or a `version` of it) or of another `document` (at a version: its latest when none is given), after the source's last import (else after the FeatureScript header); saved as a draft. Returns the `line`, the source and notices.

Examples:

```json
{"tab": "Feature Studio 1", "import": "Part Studio 1"}
{"tab": "Feature Studio 1", "import": "Gears", "document": "/home/me/lib.noshape", "version": "V1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `tab` | string |  | Feature Studio tab (name or id); default: the first. |
| `import` | string | required | The tab to import, by name or id: a Part Studio, Feature Studio, Variable Studio or file (not the Feature Studio itself). |
| `version` | string |  | A version by name: of this document (default: its workspace), or of `document` (default: its latest). |
| `document` | string |  | Other documents: another document's path. |

#### featurestudio_profile

Monitor ▾ › Profile: time a Part Studio's full regeneration per Feature Studio line.

Regenerates the Part Studio from scratch with FeatureScript line timing on, as Profile does: `total_ms` (the editor's badge, "288ms to fully regenerate …") and for each Feature Studio the lines that ran with their time (`label`: the bar's "<1ms" / "15ms").

Examples:

```json
{"part_studio": "Part Studio 1"}
```

| field | type | | description |
|---|---|---|---|
| `doc` | string |  | Path of the .noshape document. Default: the current document (the last one created or opened). |
| `part_studio` | string |  | Part Studio tab (name or id); default: the first. |

### agents

#### agents_status

The coding agents on this computer and whether Noshape is connected to them.

Claude Code (`claude` on PATH or where its installers put it), the Codex CLI (`codex`) and Claude Desktop (its folder: macOS ~/Library/Application Support/Claude, Windows %APPDATA%\Claude): for each, `found`, its configuration file and `state`: missing (not installed), not_connected, connected (noshape's MCP server starts this binary) or elsewhere (`connected_command`: another noshape binary). `found_names` lists the ones installed.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `command` | string |  | The noshape binary agents start (`<command> mcp`). Default: this one (the app, or noshape-cli). |

#### agents_connect

Register Noshape's MCP server with the coding agents installed (Help › Connect to coding agents…).

Adds `noshape` (`<command> mcp`) to each agent's MCP servers, user-wide: Claude Code with `claude mcp add --scope user`, the Codex CLI with `codex mcp add` (older versions: a [mcp_servers.noshape] table in ~/.codex/config.toml), Claude Desktop in claude_desktop_config.json (other servers kept). A file is backed up first (`<file>.noshape-backup`). An entry already starting this binary is left as it is; one starting another binary is updated. Restart Claude Desktop to load it.

Examples:

```json
{}
{"agents": ["claude_code", "codex"]}
```

| field | type | | description |
|---|---|---|---|
| `agents` | array of one of `claude_code`, `codex`, `claude_desktop` |  | Agents to connect (claude_code, codex, claude_desktop). Default: every one installed. |
| `command` | string |  | The noshape binary agents start (`<command> mcp`). Default: this one (the app, or noshape-cli). |

#### agents_disconnect

Remove Noshape's MCP server from the coding agents (deletes or overwrites).

Removes the `noshape` entry from each agent's MCP servers (with its own command where it has one, else from its configuration file, backed up first). Other servers are kept. With `command`, only entries that start that binary (the uninstallers pass their own, so another install's entry stays).

Examples:

```json
{"agents": ["claude_desktop"]}
```

| field | type | | description |
|---|---|---|---|
| `agents` | array of one of `claude_code`, `codex`, `claude_desktop` |  | Agents to disconnect. Default: every one connected. |
| `command` | string |  | Only entries that start this noshape binary. Default: any noshape entry. |

### cli

#### cli_status

Whether the `noshape` command is on PATH.

`installed` and `path`: a `noshape` on PATH (or in /usr/local/bin, ~/.local/bin) that starts this binary; `on_path`: its folder is on PATH; `other`: a `noshape` on PATH that starts another binary.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `command` | string |  | The noshape binary agents start (`<command> mcp`). Default: this one (the app, or noshape-cli). |

#### cli_install

Put the `noshape` command on PATH (Help › Install command line tool…).

macOS and Linux: a link `noshape` to this binary in `dir`, default /usr/local/bin (macOS asks for an administrator's password through the system prompt when needed), else ~/.local/bin, with a note when that folder isn't on PATH. An existing link is replaced. Windows: the app's folder is added to the user's PATH (the installer does this already).

Examples:

```json
{}
{"dir": "~/.local/bin"}
```

| field | type | | description |
|---|---|---|---|
| `dir` | string |  | Folder for the link (macOS, Linux). Default: /usr/local/bin, else ~/.local/bin. |
| `command` | string |  | The noshape binary agents start (`<command> mcp`). Default: this one (the app, or noshape-cli). |

### app

#### app_user_guide

Noshape's user guide, as Help › Help shows it (Markdown).

`guide`: the guide's Markdown; with `section`, that section (what a dialog's ? opens), and `sections` lists them all. The FeatureScript standard library is featurestudio_std's, the keyboard shortcuts ui_shortcuts'.

Examples:

```json
{}
```

| field | type | | description |
|---|---|---|---|
| `section` | string |  | A section's title ("Compare", "Variable Studios"…). |

#### app_system_check

What Help › System check shows: the system, its memory and the documents folder's disk, and the graphics adapter Noshape draws with.

`os`, `arch`, `cpus`; `memory` (`total`, `available` bytes; available is null where the system doesn't say); `disk` (the documents folder's: `path`, `free`, `total` bytes); `graphics` (`adapter`, "name (Backend)", and `software`: true for a software renderer such as llvmpipe or WARP, which draws slowly). `problems` lists what the dialog marks: a software renderer, under 4 GB of memory, under 1 GB free on the disk.

Examples:

```json
{}
```

#### app_about

What Help › About shows: the version, the copyright and the open source software components' notices.

The About dialog's text: `version` (the build), `copyright`, `occt` (Open CASCADE Technology's LGPL notice) and `notices_file`, the third-party notices shipped with noshape (OCCT's LGPL 2.1 with its exception, the fonts' and every Rust package's licence) written where the system can open them, as the dialog's "Open source software components" link does. `notices` true adds their whole text (`notices_text`).

Examples:

```json
{}
{"notices": true}
```

| field | type | | description |
|---|---|---|---|
| `notices` | boolean |  | Include the notices' whole text (about 1.2 MB). Default false. |
<!-- END GENERATED REFERENCE -->
