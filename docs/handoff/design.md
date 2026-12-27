# design: current state (2026-12-27 17:28 UTC)

Rewritten 12-27; the history is in git (this file at `8d0499ae99`). Briefs: `/root/lead-scratch/design/prompt-common.txt`, `prompt-design.txt`; the plan is docs/DESIGN.md.
I own `crates/theme`, `crates/ui`, `crates/gallery`, the guard, app-core's widgets, the screens' migration. look owns icons, view cube, the 3D view's look, empty pages, `preferences-ui` (I have it for the typed-in values), `ui/src/page.rs`, analysis panels, section, Isolate, title bar.

## 12-27 17:28 (read first; wins over everything below)
Tip of `agent/design-typed` (worktree `design-next`): `ee85388245`, local only; spark, ymini, vibe2 copies synced. Syntax, guard, theme tests green;
no compile, clippy, box tests or Classic comparison of it yet.
- `6416739093` (lead's two points): Exploded views' rows 8 px inside the card (`pane_list` = `shell.list-side`); `flat/mbd-status.svg` was the same
  drawing as `inspection-table`, now its own; Part Studio's Inspection table button takes `inspection-table` in New. look asked for the second review
  (note-design-to-look.txt; sheet `next-13/icon-mbd-status.png`): not for the user before that.
- `ee85388245`: Versions' rows 8 px too (`side_line`), Customize's and Notifications' texts at the card's 12 (`card_side_room`, `bar_text_room`).
- `r-drawing` looked at, good. `own-*` scenes (`nvown`) looked at: company, numbering, release settings, branch filter good. `own-references` opens
  nothing (the button isn't "Reference manager" at that place: take ver-linked-* for it). Tell look: Release management's first line stands lower
  under its card's top than Numbering schemes'.
**Running**: spark app build (`nxapp.log`, waits for its turn since 17:03; nothing compiled by 17:25, so it takes the tip); then unit `design-nx15`
(`nx15chain.log`, `nx15b.sh`): the dialogs again plus f-explode-bar, r-drawing, r-part, drw-drawing-properties-panel into `nx15`. Unit `design-un2`
(`unchain.log`): the unseen screens with the app of 16:50 into `nv1..nv3` (FETCHED per part), displays :594/:595. `803175ca` is being checked on
vibe2 (batch 1227-170800). `design-ty6-linux`, `design-ty6-mac`, `design-cnrun` wait for their slots.
**Next**: `803175ca`'s result; look at `nv1`; when `nx15` is there measure (dialog top 192 as the panel, gaps 16 real px), replace in `next-13/`; Interference by hand.

## 12-27 17:05 (older)
Next cut: worktree `design-next`, branch `agent/design-typed`, tip `8f0b509485`, local only (ymini, spark synced; vibe2 gets it at 17:09).
Theme tests, syntax and guard green; no clippy, box tests or Classic comparison of it yet.
**The lead's edge (constraint-manager-dark)**: in dark, dialogs and drawing dialogs drew a 1 px ring around themselves (`spread = 1` in
`form.shadow`, `drawing-dialog.shadow`), panels none. The ring is gone (light never had it); theme test `no_shadow_draws_a_ring`.
**Also in `8f0b509485`**, found in `nx14b`: Table dialog's numbers stood low (`input_box` now centres text that stood on an underline; also
Aligned section, Section); a card beside a drawing dialog stood 4 px off (`card_gap`, = shell.gap 8); checkbox to label 8 everywhere (`check_gap`).
**Pictures**: good and in `next-13/` since 17:03: list-instances, exploded-views, drawing-properties (r-asm/01, f-explode-bar/20, panel/02).
**Next, in this order:**
1. `803175ca` (text room) is first in vibe2's land queue from 17:08: its result comes first; a failure is the first task.
2. `design-nx15` (unit; log `nx15chain.log`) waits for the app build (`nxapp.log`, started 17:02:59), then plays `nx15`: r-table, q-chooser,
drw-datum-target-panel, t-linestyle, drw-sheet-properties, r-bom-props, r-dr-custom and, for the ring in dark, all dialogs already in `next-13/`
(r-hole/01, r-asm-pattern/01, r-export/02, r-extrude/01, q-section/02, r-cons/10, r-vars/02, f-select-other/03; interference by hand).
Measure: dialog top at 192 like the panel, gaps 16 real px, both themes; then look at crops, replace the files in `next-13/`, send the paths.
r-table/03 and r-dr-custom/02 have a tooltip over the dialog: use r-table/01; for the custom table find a later step or another scene.
3. The same unit then plays the unseen screens into `nu1`, `nu2`, `nu3`, `nuown` (`nx15.done` lists what is fetched): look at each, light and
dark. `design-cnrun` would play them once more after its Classic parts: stop that unit once it has printed PART 6's result.
4. `design-ty6-mac` (ymini's slot), `design-ty6-linux` (17:09, vibe2): fix red ones, never widen a rule; SIZE under 5 GB.
5. `design-cnrun` (Classic comparison): ticket back by 19:00 at the latest; it then uses the app of 17:03 or later: right, that is the tip.
6. look's `774be07555` gets a new sha on main (look tells): then `git rebase --onto origin/main d73bbeaafc`, compare, land. For 05:00 only when
all is green; later than 22:00 it waits.
7. Still not seen in New: the other tables of `8e8b92b39e` (configurations, configured properties, ids, propagation, custom tables, usages).
**Never `mv` a file to /dev/null**; delete by exact name with rm.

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
- Classic light and dark are exempt from the contrast rule only for the pairs listed in the test.
- `NOSHAPE_THEME=light|dark` (on agent/design-ui) shows the new look; without it the app is Classic.
- `[button]`, `[tool]`, `[row]`, `[keys]`, `[tooltip]` (on agent/design-ui) hold what Classic and the new look draw differently.
