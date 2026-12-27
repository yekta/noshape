# design: current state (2026-12-27 19:25 UTC)

Rewritten 12-27; the history is in git (this file at `8d0499ae99`). Briefs: `/root/lead-scratch/design/prompt-common.txt`, `prompt-design.txt`; the plan is docs/DESIGN.md.
I own `crates/theme`, `crates/ui`, `crates/gallery`, the guard, app-core's widgets, the screens' migration. look owns icons, view cube, the 3D view's look, empty pages, `preferences-ui` (I have it for the typed-in values), `ui/src/page.rs`, analysis panels, section, Isolate, title bar.

## 12-27 19:26 (read first; the 19:25 section below still holds)
- Lead: look at each scene ONCE, cropped to what changed; edges and gaps by script; no full-size sheets (they cost 100k tokens in one turn). Commands at most 40 lines of 160 characters, end the turn at 180k.
- First job: rebase design-next (tip as below, tag `design-next-before-5baa`) onto main: look's `62110501` is `5baae8555f`, with look-fields in it. `git rebase --onto origin/main d73bbeaafc` (30 commits). Tried and aborted; nothing is rebased. The first commit (`f7e219d8c2`) conflicts in three files of assembly-ui:
  assembly_panels.rs and assembly_view.rs: take main's side (psui replaced the local `toggle` by `type_filter`; check that `type_filter` still has `.map(|d| noshape_ui::page_toggle(d, on))`); assembly_ui_tests.rs: keep my test `a_mate_dialog_ends_above_the_tab_bar`. The other 29 commits haven't been tried.
  Then dups, roleck, `cv/table.py`, chk.sh, sync to spark, ymini, ymini2 (`syncn.sh`), and send look the sha: `look-last` goes on top of it.
- Pictures: sixteen scenes done in next-13 (named below), reported. Of the first ten for the user only drawing-view-menu and document-notes are missing; both, and `export`, need the new app.
- Spark: `agents/design-ui` and `agents/design-typed` are removed (41 GB). The worktree design-typed is gone (lead). Old scripts that named them (`un-host.sh`, `un2-host.sh`, `pn-do*.sh`) must use `agents/design-next/src` before they run again; `cmpn.sh` and `nx6-do.sh` already do. The Macs' `agents/design-typed/target` is still used by my two test tickets.

## 12-27 19:25 (older)
- design-next's tip is `da112c6c23` (local; synced to spark, ymini, ymini2). Still NOTHING after `d83130752a` compiled or tested; syntax and guard green. The four waiting units are the same as under 19:16 (app build, two Mac test tickets, Classic comparison): don't start them again.
- New since `07ae8ad8d8`, all found in pictures at 200 %: `pane_picks` at least 32 high (pick boxes in the drawing dialogs were 28); Create Drawing: both tab bars 32 high, rows' fills in line with the tabs and Cancel, texts 12 inside; Release dialog's draft menu has the common arrow (`os_ui::arrow_button`); Import panel's document name and Module outline's texts at 12 (`beside_search`); the release workflow's state names at 12 px; Export and Export as DXF/DWG: every field 4 px under its name (`under_label`), last ticks without extra room.
- next-13, seen at 200 % in light and dark, the lead has them by my report of 19:25: hole, assembly-pattern, extrude, section-view, constraint-manager, variable-studio, select-other, drawing-properties, exploded-views, part-studio, release-required-fields, version-properties, assembly-filter, drawing-styles, finish-sheet-metal, feature-studio. `export` was taken out again (fault above).
- Retake with the new app, besides the list under 19:16: r-export/02 (export), face-rclick-export-dxf/03, drw-create-drawing-custom-template/02 and /04, rel-drafts-panel/14, rel-revtable-template/03, fs-import-panel/02, fs-module-outline-search/02, drw-hole-table-cell-panel/04; and look at rows that hold a pick box (Section, Edit section, Aux, Crop, Detail, Aligned, Painter): they may have grown.
- To look (in the note): Measure's bar text 2 px from its edge; Documents' versions panel: column names 12 px off, line to the card's edges.

## 12-27 19:16 (older)
- `803175ca` is on main as `ce35d0f62e`. design-next goes into the release AFTER 05:00 (lead). Its Classic comparison hasn't run (unit design-cnrun, spark ticket 2810730: leave it where it is; on a Mac if that's possible, one ticket on each at most).
- design-next's tip is `07ae8ad8d8` (local; synced to spark, ymini, ymini2). NOTHING after `d83130752a` is compiled; clippy, theme/ui/box tests not run; syntax and guard are green. Waiting: app build on spark (design-nxagain, `nxapp.log`, about 20:30 after bool's and skasm's), box tests on ymini2 (design-ty6-mac2) and ymini (design-ty6-mac, set aside). First compile errors to expect: `kit_field(field: Input)` in ui/src/form.rs and its `.map(...)` calls, repair_mode.rs.
- New since `2fa36a1333`:
  - Repair panel: in New its ground covered its own 3D view (painted under the window), so it was empty. Now one card with title and "Viewing V1", the 3D view under it without a ground (app-core/repair_mode.rs). Look at ver-repair-sync/04.
  - Dynamic suppression (both studios): field with its box, dialog as wide as a feature's (`feature_room`), the title whole. Graphics preferences: sliders end where the settings do (`knob_between`), "Reset to default" readable. Isolate in Part Studio 8 px beside the list (look has a note). Print setup's buttons 13 px. Edit FeatureScript IDs: tables as wide as their lines.
  - Sheet properties' link is a button like Format's; Adjust linestyle's colour fills its 32 px.
  - `noshape_ui::kit_field` / `kit_number`: 28 typed fields in the drawing dialogs were 18 to 21 px high beside 32 px dropdowns; now one height and one text column. Look at Break view, Section view (depth, offset), Edit section, Colour, Weld, Surface finish, Insert view's threshold, Title block, Rename: rows may have grown, RGB fields are narrow (40).
- Ruler test `51d07d3b5c` (tooltips left out of "fields not 4 px under their names") is a guess until part-studio-ui's box test has run; if it's red again the message names the box: fix the screen, never the rule.
- Pictures: nv3 is all judged (its faults are the fixes above). nx15 is all judged. Put into `/root/lead-scratch/design/next-13/` as a batch of eleven, checked, light and dark, app of `d83130752a`; the lead has NOT been told yet: hole, assembly-pattern, export, extrude, section-view, constraint-manager, variable-studio, select-other, drawing-properties, exploded-views, part-studio (new).
- Still to retake with the new app, first drawing-view-menu (drw-aligned-section-edit/08, badge) and document-notes (docs-notes-panel/02, icon line), then: chk21-isolate/04, camera-menu-graphics-preferences/02, config-input-menu-edit-ids/04, asm-menu-edit-dynamic-suppression/03, drw-break-edit/08, doc-menu-print/02, ver-repair-sync/04, drw-section-edit/07, drw-sheet-properties/04, t-linestyle/04, drw-mbd-status-panel/02, material-library-dropdown/04, part-menu-where-used/02, ver-merge-drawing-info/04, rel-obsolete/16, rel-rc-attention/04, fs-search-pane/03, analysis-curvature-color-map/03, asm-named-position-add/02.
- Next: read `nxapp.log` and the ty6 logs, fix errors, sync; take the pictures above in the background (`nx6.sh`); tests; send look the final sha (it rebases look-last on it); then the other tables of `8e8b92b39e` and the kit's fields in assembly/part-studio rows (renaming in a row was left alone).

## 12-27 18:27 (older)
Tip `f4ead53ddf` (local; spark, ymini, ymini2 synced). Syntax, guard, dups green; nothing after `d83130752a` is compiled yet (spark's app build waits in line).
- `46977d06af`: the lead's review: one `noshape_ui::badge` (20 high, corner 4, `badge_gap` 8) for "Main", "beta", "In progress" and menu states
  (`drawing_badge` is gone: `page_badge`); the notes panel's icon under its title (`start_panel_icon`; start-ui: tell look); `corner_title` over the
  table corners. "Insert custom table of ... ..." keeps its space before the dots: live has it (drawing_props.rs:343).
- `f4ead53ddf`: Workspace units and Reference manager beside the list, level with it (`page_dialog_place`, `page_dialog_room`), units' names and fields in
  one line; Drawing properties: one column of names per tab and one right edge (`names`, `ends` in drawing_drawprops.rs), swatches centred; Inspection
  item: height field whole ("0.0800" was cut), wider dialog; Geometric tolerance: texts 12 from the field's edge.
- next-13: all pictures cut to the window (`give.py <folder> scene/NN=name` copies and cuts). Added, seen at 200 %: insert-view, datum, table, drawing.
  Ten for the user = part-menu, custom-feature, linked-part-menu, system-check, insert-view, datum, table, drawing + drawing-view-menu and document-notes
  RETAKEN with the new app (drw-aligned-section-edit/08, docs-notes-panel/02).
- Retake also: doc-units-density/03, drw-dprops-centermark-mark-size/07 (and tabs 1 to 7 of Drawing properties), drw-inspection-edit/07,
  drw-gtol-type-list/03, r-bom-props/06, drw-detail-edit/06, a drawing's "In progress" badges, Releases menu's states.
- look's `agent/look-last` (`6ec670b228`) sits on `5bdad19d84`: the last 30 typed-in looks are tokens; it lands after mine. Its picture branch is
  `62110501`; look sends the sha it lands as.
- n13/scan.py over a whole folder takes over 2 minutes: name the scenes.

## 12-27 15:40 (older)
- `design-next` = branch `agent/design-typed`, tip `ff1a0592c5`, on look's `agent/look-fields` (`d73bbeaafc`, not on main; look sends the sha it
  lands as): then `git rebase --onto origin/main d73bbeaafc`. Syntax, guard, theme tests green; NOT compiled, no picture, no Classic comparison yet.
- Typed-in looks: 30 left, all look's (viewport.rs 10, analysis_tools.rs 20). Mine are at 0. look knows which of its files I touched.
- New: the ruler tests also measure where typed text begins in every field (12 px with the box's line; `Ruler::measure_typed`, `typed_sides()`,
  `Window::note_area` in vendor/gpui-pre). Table cells (square corners) and text behind a sign are left out. First results come from ymini.
- Waiting, each goes on by itself: `design-ty5` (ymini: clippy, ruler tests; its copy = tip), `design-nxnext` + `design-nxrest` (spark: app, then the
  18 scenes and six lists into nx13d/e/f; the copy there = `89a8cadeca`, so with look's fields and the Release dialog; it lacks only the ruler and
  the instance tooltip), `design-cnrun` (after them: Classic compared in six parts, then the 80 unseen scenes into un1..un3; log `cnrun.log`).
  If spark's app has not started by 16:35 UTC: build it on vibe2.
- Classic comparison: `~/tmp/design/cmpn.sh <1..6>` on spark, main's green app (`ringmain`, 06a6b5d602) against `ringnx`, 146 scenes, light and dark,
  every step's window pixel by pixel. What differs is played again: `cmpn.sh <k> <name> <scenes>`; what then still differs is a fault.
- To check in the pictures: Release dialog (Reject's line to its arrow, menu texts, picked rows, chips, bands), Scale's arrow in Sheet properties (2 px
  left of the others), Adjust linestyle's gaps and its Dashes text.

## Screens nobody has seen in the new look yet, light and dark (scenes in tests/ui-parity, played by `un-host.sh`)
| Area | Screen | Scenes |
|---|---|---|
| Release | Release dialog, its menus and warnings | rel-rc-dialog, rel-rc-attention, rel-rc-filter, rel-rc-generate-pn |
| Release | Obsoletion, drafts, revision history, workflow | rel-obsolete, rel-drafts-panel, rel-revision-history, rel-workflow-diagrams |
| Release | Revision table template | rel-revtable-template |
| History | Merge dialog, both sides edited | ver-merge-both-edited-dialog, ver-merge-drawing-info |
| History | Version properties | ver-create-version-edit-props |
| History | Workspace protection | ver-workspace-protection, ver-protected-tab-menu |
| History | Repair mode | ver-repair-sync |
| History | Linked document, other version or workspace | ver-linked-change-to-version, ver-other-workspace-click |
| Documents | About, System check | doc-help-menu-about, doc-help-menu-system-check |
| Documents | Move to document, Print | doc-tab-menu-move-to-document, doc-menu-print |
| Documents | Material library tab | doc-plus-create-material-library, material-library-dropdown |
| Documents | Versions panel, notes panel | docs-versions-panel, docs-notes-panel |
| Preferences | Units | doc-units-density |
| Preferences | Mouse | prefs-mouse-preset |
| Preferences | Part number rules | docs-adv-part-number, docs-adv-revision |
| Preferences | Graphics | camera-menu-graphics-preferences |
| Part Studio | Draft and curvature analysis | analysis-draft, analysis-curvature-color-map |
| Part Studio | Interference, connection, deviation | analysis-interference, analysis-connection, analysis-deviation-options |
| Part Studio | Edit input ids, Visibility, Input propagation | config-input-menu-edit-ids, config-input-menu-visibility-conditions, config-input-menu-input-propagation |
| Part Studio | Flatten, flat view | analysis-flatten, sm-finish-dialog |
| Part Studio | Where used | part-menu-where-used |
| Part Studio | Isolate and Make transparent | chk21-isolate, chk21-transparent |
| Part Studio | Export of a face or a sketch to DXF | face-rclick-export-dxf |
| Assembly | Named positions | asm-named-position-add, asm-named-position-apply |
| Assembly | Standard content | asm-insert-standard-content-tab |
| Assembly | Dynamic suppression | asm-menu-edit-dynamic-suppression |
| Assembly | Interference | asm-check-interference-two-rows |
| Assembly | Replicate | asm-replicate-match-features |
| Assembly | Instance filter, Insert search | asm-instance-filter, asm-insert-search |
| Assembly | Measure | asm-select-two-faces-measure |
| Drawing | Section, aligned section, detail, break, auxiliary view | drw-section-edit, drw-aligned-section-edit, drw-detail-edit, drw-break-edit, drw-aux-edit |
| Drawing | Weld, surface finish, edge condition, geometric tolerance | drw-weld-symbol-panel, drw-surface-finish, drw-edge-condition, drw-gtol-type-list |
| Drawing | Hole table, custom table, inspection table | drw-hole-table-cell-panel, drw-custom-table-cell, drw-inspection-edit |
| Drawing | Styles, image, centermark | drw-styles-panel, drw-image-properties, drw-dprops-centermark-mark-size |
| Drawing | Hide parts and edges, model annotations | drw-view-show-hide-parts, drw-view-show-hide-edges, drw-mbd-status-panel |
| Drawing | Create Drawing, custom template; export | drw-create-drawing-custom-template, drw-export-format-dxf |
| Drawing | Drawing's sketch tools | drw-sketch-spline |
| Feature Studio | Import panel, notices, search, outline | fs-import-panel, fs-notices-expand-stack, fs-search-pane, fs-module-outline-search |
| Feature Studio | Autocomplete list | fs-autocomplete-enum-members |
| Feature Studio | Compare | fs-compare |

Own scenes for screens without a recorded one (`/root/design-scratch/own200`, on spark `~/tmp/design/own200`, not tried yet; `un-host.sh <folder> own`,
last part of `design-cnrun`): Notifications, Company settings, Numbering schemes, Release management, Customize toolbar, Reference manager, Filter branches.
Still without a scene: agent setup, Isolate's sliders, the thickness scale (`r-thick`), Default tolerances, FeatureScript reference, Updates, drag-and-drop.

## 12-27 15:10 
Tip of design-next: `d610a1914c` (on `5a484e2efa`, `32ee47a19f`). Syntax and style guard green (SUM 207); NOT compiled, no unit test run, no picture seen.
- Lead's rulings done: a Derived feature's arrow stands before its icon (its name one level in); a folder shows only its arrow; no list draws guide lines (`list_guide`).
- Point 3: `Ruler` (ui-test-support) measures every setting's name (`form-label-N`) to its box, 4 px, inside each crate's `stands_on_the_scale` test.
- Point 4: the list's tab is 6 px wide (gap 8 less 2), so it stands whole beside a dialog; click area as before. To judge in the picture.
- Point 5: Section view's plane button level with the field (`beside_picks`). Look is NOT told yet.
- Point 6: open; pictures come in `nx13f` (r-config r-bom-props ver-branches-panel r-table r-dr-custom r-part).
- Exploded views: rows on the tree columns, inside the card (`pane_list`). Picks: one look (`pane_picks`, `pane_pick`, `pane_hint`, `pane_group`, `pick_line`).
- Every dropdown is one component (the flat one had 8 px beside its text); Change configuration's split button ends with the fields. Its thumbnail columns are still wide.
- Interference with both kinds of pair: fine, light and dark, in next-13/interference-{light,dark}.png.
Running: units `design-nxnext` (spark: app of the tip, then 7 scenes into `nx13d`; log nxnext.log, nxapp.log), `design-nxrest` (then 11 scenes into `nx13e`, 6 into `nx13f`; log nxrest.log), `design-ty5` (ymini: clippy and tests of the tip; ty5.log). Both hosts' waiting copies are at the tip.
Next: compile errors if any; look at nx13d/e/f at 200 %; Scale's arrow 2 px left (drawing_sheetprops.rs); values tooltip's room (assembly_flyout.rs); deliver all 18; tell look about section_dialog.rs and before the Release dialog; then release_dialog.rs (94).

## Since 15:00 (older)
Lead's order of 14:56: six faults in the next-13 pictures, then the eight screens not ready, all 18 again from one app, then the
207 typed-in looks (Release dialog first; look keeps the 3D viewport and Measure).
- **In `design-next` 32ee47a19f, checked for syntax and guard only, NOT COMPILED, no picture seen:**
  1. One set of columns, `tree_side/level/gap/sign/fold/line/title` in crates/ui/src/row.rs (New: icon cell 20 wide from 4, name at 28, title at 8,
     20 a level; Classic keeps its values). Used by both lists' rows. In New: a Part Studio folder has only its arrow (no folder icon), a
     Derived feature's arrow stands at the row's end, the mates' rows have no guide line (their arrows stand there).
  2. Filter field on the same columns: `[search] left` 4, `search_text`, `search_sign`; os_ui's `result_box` too.
  3. "Tip angle style": the 3 px of Classic's icon row no longer apply with labels above.
- **Still open of the six:** the ruler test label to field over all dialogs (3); the panel's collapse handle under an open feature
  dialog (4: whole beside it, or not drawn); Section view's plane button beside the field, not the label (5: section_dialog.rs:181-283,
  tell look); BOM, configurations and versions lists checked for columns, light and dark (6).
- To check in the first build: `let mut fold` in render_feature_row (borrow), classic_tests' `room`, dialogs with `query_box`.
- Unit `design-nxnext` still builds and plays 088d498921 into nx13d; `lost2/` and `link2/` are played, not looked at.
- c6ee981c2b is on main (cd8b067848); 803175ca waits in the queue for 16:31.

## From 14:12

- **Insert commits** (squashed, `c6ee981c2b` in `design-typed` on main): unit `design-land0` (log `land0.out`), at 14:20 still
  in land.sh's clippy, so not queued yet. Look for QUEUED or LAND-RED.
- **Text-room fix**: tag `design-room` (`643e7b7a61`, sits on the unsquashed Insert commits: cherry-pick it onto main once the
  Insert commit is there). `ty9.log` so far: the check fails without the fix; one real hit, start-ui's
  `the_menus_stay_in_the_smallest_window` drew at 760 px, under the app's least window of 900: the test now uses
  `least_window()` (in `design-room`, not run yet). Not explained yet, three red in part-studio-ui:
  `s_opens_the_shortcut_toolbar_over_the_lists_and_in_the_material_dialog`, `the_dialogs_matrix_matches_live`,
  `material_variable_field_lists_the_variables`: read their panics at the end of the log. Not to queue before they are.
- **design-next** (`agent/design-typed`, tip `99fe987fdc`) stands on `56a51bebf5` now, so it has psui's interference notes.
  Tag before: `design-next-before-cut2`. After the two lands: rebase onto main, own commits after `56a51bebf5` only.
  New: a failed pair's row goes on in a second line (`os_ui::result_note`), the sheet's name no longer peeks out behind a
  drawing dialog's corner, picks' text at 12 (Extrude's kind; drawing's `pane_pick` chips still differ), a variable's arrow
  centred. Syntax and guard fine, not compiled. ty5's waiting copy on ymini is up to date.
- **App for the pictures**: unit `design-nxapp` (log `nxapp.log`) builds on spark since 14:15 with a patch only in that copy:
  `NOSHAPE_PIC_LOST=1` makes the last part impossible to compute. Then unit `design-nxchain` (log `nxchain.log`) plays the 18
  scenes into `nx13c/` and the notes' scenes pn-lost-one (amber) and pn-lost-all (red) into `lost1/`.
- **Looked at in `nx13b/`** (older app), light and dark: r-hole/01, r-asm-pattern/01, r-export/02, r-extrude/02, r-asm/01,
  r-cons/10, view-cube-iso/02, q-chooser/06, sheet and drawing properties right. Check in `nx13c/`: the sheet's name behind
  Datum and Adjust linestyle, Datum's Label text (stood at the top of its field), Targets at 12, Select other, r-vars' arrow,
  which picture of f-explode-bar shows the bar. For look: Section view's plane button stands higher than its field.

## In flight

- **The cut for 17:00**: worktree `design-typed` (detached), tip **`948c13cc89`** = my 31 commits on psui's three (`df1683957e`) on `f253370f68`. In vibe2's check since 12:53, with psui's, skasm's and core's. All my own checks are green. Don't add to it unless the check fails; then the fix comes before all else, back in the queue by 14:00 (tag of the stack before the rebases: `design-cut-before-main3`).
- **psui's screens are looked at** (New and Classic, light and dark; pictures in `/root/design-scratch/pn/cut1/`). Classic
  differs from v0.4.118 only where psui meant it (values tooltip; nothing lit behind a right-click menu, `d4944241cb`);
  the rest also differs between two runs of the same app. Three faults of the new look, reported 13:20, fixed in
  **`0b2f5f463d`** (on `948c13cc`, worktree design-typed, not queued; the same in design-next as `d80ed3eab0`): Insert's
  search field showed no text (the kit's `Input::h` keeps the height to itself, so `input_box` makes a column: use
  `os_ui::input_h`), touching dropdowns in Change configuration, "Size" against its dropdown in Insert.
  - **Insert fix**: on the release branch (`9a3f2d5a75`). For main: `948c13cc` is inside the lead's stack `612f0a23db` (in check,
    ~14:20). Once `git merge-base --is-ancestor 612f0a23db origin/main` holds: rebase design-typed (HEAD **`067772e109`**) and
    queue only the three Insert commits after `948c13cc` (`0b2f5f463d`, `e3852209e2`, `067772e109`; one squashed commit is
    cleaner) with land.sh. In design-next: `d80ed3eab0`, `7684e67469`.
  - Proof: `/root/lead-scratch/design/insert-typed-{light,dark}.png`; the test fails without the fix (text 0 px wide).
    Not yet seen in a picture: the gap between Change configuration's dropdowns (scene pn-linked, app `ringnx`).
  - nx2's pictures may show a wrong app (display :490 shared 13:40-13:42): check, replay. Own scenes: `pn-do5.sh` (:590).
  - `pn/chain.py <tree>` lists every kit input passed through a look helper: no other field has the fault.
  - Values tooltip in the new look looked at: right; for the next cut: name 4 px in, rows 11, value lines end 5 px from the edge.
  - Picture of typed text with the fix (app `ringnx`): `pn/pn-typed1/cut-{light,dark}/pn-insert-typed/08.png`.
  - Asked the lead: may the "couldn't be computed" row wrap onto a second line (a commit of its own, after the release)?
  - Interference's red and yellow notes: no scene can reach them (needs a part whose shape is lost); needs a scratch build.
    By code: "... and ...: couldn't be computed" is one cut-off line in the dialog, its tooltip only the reason.
  - After the fix is in: one picture of Insert with text typed into it, light and dark, to the lead.
- **The next cut**: branch `agent/design-typed`, worktree `design-next`, tip `4955cc8f3f` (~111 commits). Clippy on spark is clean over 16 crates; tests not run (`design-ty5` waits on ymini: `ty5.log`). Guard count 207, nearly all in look's and reserved files. All of `review-1227.md`'s 13 points are written except 11 (look's).
- **design-next's app is built** (`ringnx`, 13:31, tip `d80ed3eab0`) and `nx13/` is played and fetched (13:39): look through it at
  200 % for `next-13/`. `nx2/` follows. ty5 (design-next's clippy and tests) waits on ymini again.

## Next, in this order

0. After the compaction: the `next-13` pictures (`nx13/` is played and fetched, app `ringnx`; look at 200 %, copy whole windows to
   `/root/lead-scratch/design/next-13/`, one line per picture to the lead); the Insert commits for main (above); Interference's
   notes in a picture (a scratch build that sets a failed pair; spark builds only when the lead allows); the 0 px fault in
   other fields: `pn/chain.py` found none by code, still to see in pictures: tab search, Search tools, Documents, Select other,
   Insert in drawings.

1. The cut's result; when landed: tag, remove landed copies on the hosts, tell look that `pane_switch` and `take_out` are on main.
2. psui's screens (above).
3. `next-13` for the lead: whole windows as `/root/lead-scratch/design/next-13/<screen>-{light,dark}.png`, one line per picture. Seen and right at `bfb7f36402`: r-hole/01, r-asm-pattern/01, r-export/02, feature list count, view-cube-iso/02, r-cons/10, q-section/02, r-vars/02. Still to see: drw-datum-target-panel/03, drw-drawing-properties-panel/02, drw-sheet-properties/04, t-linestyle/04, q-chooser/06, f-select-other/03, r-asm/01, t-bar, the rollback bar in f-explode-bar. Then the nx2 set.
4. Rebase design-next on main: only my own commits (base `82821bdc30`). In `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head` take look's side (its `ee388f11`).
5. look's `agent/look-fields` sets one `TextBoxLook` for every field and meets design-next in seven files (config_visibility, main.rs, config_ids, input_propagation, release_dialog, pane.rs, variable_config): whoever lands second rebases. Then every typed text starts 12 px from its field's outer edge (`select.left` 11 + 1); exceptions: editors in a table cell, canvas value boxes (7 + 1). Waiting for it: Adjust linestyle's Dashes, Sheet scale.
6. `tymeas.sh` on spark: the list of lines that touch a card, to the lead.
7. The retakes and first looks below, best 4 to 5 as `show-<screen>-{light,dark}.png` to the lead; groups 1 to 3 in one message once clean, then Create Drawing, group 4's dialogs in dark, group 5.
8. Later: step 5 of DESIGN.md (the switch-over), the byte-typed colours in `asm_scene.rs`/`builder.rs` with look, gallery live reload and picture test.

## Still to see in pictures (values changed in the new look, not only named)

- Insert-variables dialog and file flyout's place, dialog backdrop (32 %), text selection, squiggles, line numbers, JSON preview in dark, Properties' Close, date field, history filter, mixer's marks, About, import ticks, toolbar editor, custom colour squares (20), revision's anchor dots, config rule header, customize toolbar's head and foot, default tolerances (tabs, Types button), initials badges.
- Feature Studio, Compare, history graph/chips/badges, merge dialog, Documents page, feature list with a selected row, instance list with an exploded view, Details with labels, all Preferences pages, Add libraries, Edit shortcut, release settings, numbering's drawing, revision template while a column is dragged, version dots.
- Tab manager, Print setup, datum captions, drawing properties' head row, assembly dialogs' column, export, code compare, mate tooltip, drawing dialogs' gaps and pick fields at rest, Zoom to selection beside a dialog, Sheets panel, Reflection and Flatten dropdowns, blue notes, Create selection, Appearance's faces, hovers of filled and bare buttons, caret buttons of the cell and note bars, Mirror strategy.
- Retakes after the scale: ds-hole, d-appearance, asm-circular-pattern-open-escape, asm-explode-add-view, a-show-assembly, ds-fillet, n-asm-menu-update-linked-document, config-variable-input-dialog-fields, drw-insert-view-orientation-left, drw-chooser-sort, d-vs, n-config-panel-more-menu, d-perf, d-notes, d-where, d-tabs, d-mirror-strategy.
- To check in the app: Esc in an added feature's right-click menu closes both lists; the tools menu near the window's right edge; Tab manager's tooltip place; the tolerance card doesn't follow a dragged value box; Properties inside a page.

## Rules that are easy to forget

- Classic stays pixel for pixel; one code path: `noshape_ui::floating()` is the new look, helpers return the element unchanged in Classic. Size helpers come after the element's own `.h(..)`.
- Five item sizes 20/28/32/40/48, corners 4/6/8, never above 8 on an item; popup 12, panel 16; hovers 2 px apart; no line next to a card's edge (it ends 12 px short); a menu stands 4 px from its button.
- A kit Button `.small()`/`.xsmall()` gets no height of its own (`label_size` instead); gpui panics on two `.hover` on one element (`twoh.py`).
- New theme key: `///` doc, `python3 -I addk.py <spec>` from the tree's root, `tt.sh <tree>` (theme's tests, updates classic.txt and docs/THEMES.md). A role needs its row in `crates/theme/src/classic.txt`.
- Leave alone (reserved): release_dialog, version_properties, config_visibility, input_propagation, config_ids, `part_studio/config_panel.rs`, variable_config. hole_callout.rs is psui's.
- Deletes: every path in full, by exact name, scripts that delete written with the Write tool (NO-APPROVAL-PROMPTS). A new folder per run.

## Scripts (/root/design-scratch)

- Before every build: `chk.sh <tree>` (syntax, exports, guard), `roleck.py`, `dups.py`. `cm.sh "<msg>"` lowers the guard's counts and commits design-next; `syncn.sh <old sha> <host>…` brings waiting copies up to date; `hland.sh "<msg>"` lands `h.md` as this file; `probs.py <log>` lists a build's problems.
- `ty5.sh` (design-next's clippy and tests on ymini), `ty6.sh` (design-typed's); `cxp.sh`/`cxt.sh` (apps on spark), `chkland.sh` (land.sh, then a workspace check on vibe2).
- Pictures on spark `~/tmp/design`: `pics2.sh <app> <out> <scene>…` two apps, no slot; `pn-do.sh <cut|old> <new folder>`; `two.py <out> <scale> <light> <dark> x0,y0,x1,y1` crops, light beside dark; `runs.py` measures. v0.4.118's look: `~/keep/qa/apps/main1729fc2c` (differs from the release only in new-look values).
- No other build of mine on spark before 15:00 (lead).
## Classic's contrast shortfalls (listed in crates/theme/src/tests.rs, not to be fixed)

Light: faint text on the four surfaces, control outline, hovered button text, success text on its soft fill, warning fill. Dark:
faint text on the four surfaces, button text in three states, danger text on its soft fill, unshaded 3D edges.

## The token format, as decided

- TOML, tables nested as the types are; keys are the field names with dashes. `extends = "<theme>"` gives only what differs, and
  references see the values the extending theme changed. A theme that extends nothing must have every token.
- A colour is `"#rgb"`, `"#rrggbb"`, `"#rrggbbaa"`, a palette colour (`"gray.200"`, from `[palette]`) or another token
  (`"text.primary"`), with an optional opacity: `"… / 40%"`, `"… / 0.4"`, `"… / opacity.muted"`. A number may name another number.
- A shadow is a list of layers `{ x, y, blur, spread, color }`; a font is a list of families, first match wins.
- All problems of a file are reported at once, unknown keys with the nearest real one.
- To add a token: a field in `tokens.rs` and its value in the themes that extend nothing. look adds `[view3d]` values this way.
- `[icon]` has primary, secondary, accent, success, warning, danger, axis-x, axis-y, axis-z.
- `[bridge]` holds today's 58 `theme::p()` roles and `[bridge-hex]` the typed-in colours by their Classic light value. Both go at
  the switch-over.
