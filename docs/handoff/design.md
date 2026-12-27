# design: current state (2026-12-27 22:55 UTC)

## 12-27 22:55 (newest)
- Tip `24c06e752f` (agent/design-typed). chk.sh: syntax ok, guard 2 passed. Its reds' tests wait on spark behind qa's run: unit `design-red`, `/root/design-scratch/red.log`, ends "EXIT reds" / RED-DONE (it was synced with the Classic list's room written in app-core instead of `ui::choice_room`: same drawing, don't rerun for that).
- one.log (tip `0692efa0f0`) DONE 22:50: theme + ui all green; screens red in five crates, everything else that was filtered in is green (history, preferences, feature-studio, assembly, variable-studio, app-core):
  - `classic_menu_tests::a_list_of_choices_is_drawn_as_the_librarys`: REAL fault in Classic from `b50e90dc24` (the list's room was fixed px instead of the library's rem): fixed with `ui::choice_room`.
  - Documents page's box test: the page's search text began 13 in, now `field_side(12.)` = 12.
  - Review's comment row: "(comment history)" ran 56 px past the field with the test's font; the row now wraps in the new look. Look at it in the picture (own3-release-reject/20).
  - Test wrong, changed: tab manager's search field (compares with the rows' fills, which stand `row.side` inside the row), Workspace units (measures the two dropdowns, selectors `wu-Length default unit` / `wu-Length display decimals`), Properties (only fields within 16 px of the label's left; the list's filter field was counted).
  - STILL OPEN: `in_the_new_look_new_documents_name_shows_the_keyboard`: prompt-name's line is transparent although `prompt_name` focuses the field in a `window.defer`. `focused` is false when the dialog is drawn: either the dialog takes the keyboard after it, or the test's frame is older. First print `is_focused` in the test after the two draws; look at start_window.rs 5458 to 5525. The screen may be wrong too.
- The drawing's 10 px field: a box 80 by 28 at 18,~181, nothing named round it but root-layers (so NOT Prefix/Suffix of the dimension palette by its name, not Edge condition 74, not Note's height 75). Text sides: select.left is 11, so a field's text must begin 12 in; a bare `.xsmall()` input gives 4, `.small()` 8, `typed_side(0.)` 7. Unit `design-two` (ymini2, waits behind look's run) prints lines "NEAR tool at 763 …" with every named area near the field: read `/root/design-scratch/two.log`; its ruler.rs has that print only on ymini2, the branch doesn't.
- The two part-studio reds of the merged copy (dimension arrow, rim head) are not in my branch's run: they come with look's part, and look was running exactly those two at 22:47.
- `design-nx2nd` (spark pictures, waits), `design-dbg-ymini` (ymini, waits). `drw1.sh` / `cls1.sh`: run one test from the binary already built on spark, no cargo.
- Next: red.log, two.log, New document's focus, then the pictures' app of the new tip (tab-manager, workspace-units), then the six groups.

## 12-27 22:47 (newest; the clock of the sections below ran ahead)
- Tip `0692efa0f0` (agent/design-typed, worktree /root/projects/noshape-wt/design-next). NOT compiled when written: unit `design-one` builds and tests it on spark (`/root/design-scratch/one.log`, ends ONE-DONE): theme + ui in full, then all screens' crates + the app with the filters in `one.sh`. Read it first. Don't sync to spark while it runs.
- New in it: the Documents page's Description box 48 px (was 52, red in spark's box test); `ruler::fields()` / `TypedField` in ui-test-support (a typed field's text, box and line colour); the box test names what an off field stands in; six tests: new document's name lit and both texts 12 px in (start-ui), search field = rows (tab manager), units' line = settings (workspace_tests), Properties' fields = labels (part-studio list_feel_tests), `cut_out` (tab_thumbnail).
- The drawing's 10 px field: still open; one.log names its box and place ("a box W by H in NAME", at 28,185, after the tools at 763 and 801). By the sums it is a box whose own side is 4 px or more (so `input_box` leaves it) with an `.xsmall()` input (4): 1 + 5 + 4. Edge condition is 12, not the fault. By the 38 px pitch the two tools may be Surface finish and Weld, or Edge condition and Note.
- design-sptest is DONE (merge with look's, spark): red were the drawing's field, the 52 px Description (fixed), and two part-studio tests: `a_dimensions_arrow_ends_on_an_unbroken_curve` (a dimension cuts the circle, arc and lines) and `a_values_number_has_its_rim_head_on_tilted_and_in_a_closed_sketch` (300 s, never came; spark draws without a graphics card). Whose they are isn't known: see if one.log has them red without look's part; if only the merge has, tell look. All other box tests green.
- `design-two` (ymini2, ticket 92105) still waits, with an OLDER source: when one.log is read, sync the tip there (`syncn.sh <old sha> ymini2`; old sha is what it was started with: see two.sh's time, else 8014ce6b96) or let it be; its tests are all in design-one.
- Waiting: `design-nx2nd` (spark's picture ticket), `design-dbg-ymini`.
- Next: one.log's reds and the drawing's field, rerun drawing-ui only; new pictures of tab-manager (pointer moved off Filter in nq7/nxq.list; the lead accepted its fill as hover) and workspace-units with an app of this tip; then the six groups not yet shot (nx21-11…16, E, F, G of batch.txt).


## 12-27 22:58
- Commit `ffdb7fd969` (nothing compiled or run, only chk.sh): New document/New folder name and labels fields through new `ui::typing_box` (keyboard's line, text 12 px in, selectors prompt-name, prompt-labels); Properties' group padding (`px(inset(1.))`); tab manager: field at the rows' fills (`row_side`), 8 px under it (`above_rows`), selectors tm-search-field, tm-row; big preview drawn 8x then cut out and averaged (`tab_thumbnail::cut_out`, 512x384, was 256x192 enlarged with the white ground cut hard: our code, look isn't needed); Workspace units' line through `ui::line_over_fields`.
- Lead's review /root/lead-scratch/relay/design-2240.md: 1, 2, 4 in that commit. 3 (Filter button's fill at rest) is the hover fill: the scene had just clicked Filter and its pointer stood there; the button also stays lit while the filter row is open. In the scene (nq7/nxq.list) move the pointer away before the picture.
- TO DO NOW, in this order: tests for ffdb7fd969 (start-ui prompt-name lit and both texts level, tab manager edges + 8 px, Workspace units line, Properties field = label, `cut_out` on a small image: edge pixels half clear, none light); then ONE run: these + drawing-ui every_box + release-ui in_the_new_look + app imports_tiles, reference_managers + assembly a_mate_dialog + part-studio inspection. A new source: design-two (ticket 1798410590.92105, waits its turn on ymini2, isn't lost) has the old one.
- The drawing's 10 px field is NOT found: not Edge condition (would read 8), GDT, Table's Rows (x 85). Text at 28,185, box left 18, opened by the tools at 763/801 and it stays open through the right-clicks. The message in ruler.rs now names the box: read it in that run.
- Then the six groups not shot (nx21-11…16) and the pictures of §nx23.

## 12-27 22:36
- 76302 (ymini2, box tests, second half of the crates) ended: 2 red. `a_mate_dialog_ends_above_the_tab_bar`: the test never drew the front layer (now `open_assembly_with_front`). `every_box_of_the_drawing_stands_on_the_scale`: typed text 10 px in instead of 12 at 28,185, first seen after the tools at 763 and 801 of the bar (Note/Callout end); not found yet, the ruler now names the box's size.
- Unit `design-two` (two.sh, two-host.sh, two.log, ends ALL-DONE) runs both and the tests of the Reference manager and Inspection on ymini2. Its ticket 1798410590.92105 was put in slotq.aside by somebody else at 22:29, so it waits; its source is from BEFORE the newest commit: run release-ui (`in_the_new_look`) and the app's `imports_tiles` test in the next ticket.
- App build on spark is good (`ringnx`, APP-OK 22:28:49). `design-sptest` compiles, `design-nx2nd` waits for spark's slot, both behind look's test.
- Newest commit (nothing compiled): revision template dialog, Import dialog (tiles, plain check names), Review release's "(comment history)", three new tests.
- look (22:40): the outline is good in light; in dark a 1 px darker line shows between a picked face and its outline, fixed in `2413fcd1af` (agent/look-last, not built yet). `ringnx` has an older look-last: give out NO dark picture with a picked part or face from it (nx23-*), shoot those again once look says the fix is good. Known and open in both themes: the outline runs across the white move arrows.
- `pack.py <out> <theme> <scale %> folder/scene[/NN] …` cuts each scene's dialog by itself and packs sheets (prints boxes; menus that all steps show are not found, give /NN).
- 514539 ended 22:25, all fetched (nx21-01…10); LEFT: nx21-11…16 need another ticket (some of E, F, G in batch.txt).
- Seen, still to do: New document / New folder (start_window.rs NamePrompt): the name field shows no blue outline while it has the keyboard, its text starts 3 px further in than the labels field's; Properties' fields are 1 px inside their labels and the lines (properties_dialog.rs 775-786, 1080, 1222); Folder tab's icon is outlined (fixed in look's newest).
- Looked at from nx21-01…03 except: performance panel, workspace properties (above), CSV/image viewer, folder open, docs-doc-menu-details/labels/move-to, docs-row-menu, docs-columns-panel, docs-create-menu, notes preview. Then nx21-04…10.

## 12-27 22:22 (newest)
- Tip `ea1ab58324` on `8014ce6b96` (Macs hold 8014ce6b96; syntax + guard ok, nothing compiled yet): Reference manager (document and drawing) line as wide as the
  tabs and room under it; Inspection's ⋯ is the small quiet button; Properties' item name in line with the settings. Tests:
  `in_the_new_look_the_reference_managers_documents_stand_clear_of_its_line` (app), `the_empty_inspection_panels_more_is_a_small_button` (part-studio-ui).
- From 514539 (OLD app e84af0ca27) looked at light + dark, good: Section view, Constraint manager, Install command line tool, material library page + its Update dialog,
  Create version, tab / part rename and menus with long names. Not given to next-13 yet: `own3-cli-tool/03`, `own3-matlib-update/10`, `own3-long-tab/15`.
  Still to look at: own3-focus-properties/15, own3-focus-version/10, own3-empty-assembly/12, own3-env-profile, own3-revision-template, own3-publish-fs,
  own3-release-reject (sheets p1..p4.png in design-scratch), nx21-01 and on (batch.txt).
- look's app for Mac pictures: ymini2 `~/noshape-host/agents/look-sketch/target/debug/noshape` = `87940d0b42` + look-last `13a28e06fa` (closed outline, title bar and tab
  folder fixes, Mac picture patch). look shoots from it until ~22:55: leave the file, copy it to use it. Not tested or clippy-checked yet. My merge holds the older c475d4d90a.
- 514539 was at nx21-07 at 22:19; the app build (design-nxapp) waits behind it, then sptest, then nx2nd.
- ymini2 76302 RUNS since ~22:16 (ty6-mac2.log: read it when it ends); ymini 6311 waits. Dead ticket 21591 was mine: removed; 23525 and 44138 are not mine, left.

## 12-27 21:58
- Tip `8014ce6b96` (ymini, ymini2 hold it). New: `87940d0b42` Documents page: both groups' tiles as close under their headings; Drawing properties' "?" under
  the middle of the template's button (one box test each, named in_the_new_look_…); `8014ce6b96` What's new's text on the modal's margin, its button marked for scenes.
- Lead looked at next-13: drawing-view-menu and document-notes good. To shoot again: explode-steps with look's outline fix, drawing-properties, Help window alone.
- **Pictures' app** (unit `design-nxapp`, log nxapp.log, ends APP-OK / APP-RED): a throwaway merge `9dfdda4470` of `87940d0b42` and look-last `c475d4d90a`, worktree
  `/root/design-scratch/mrg/design-next` (never land it; remove it with `git worktree remove` when the pictures are done). Result: spark `~/tmp/design/ringnx`.
- **Box tests on spark** (unit `design-sptest`, log sptest.log, ends SPTEST-DONE): start by themselves after the app; cargo needs no slot ticket on spark. They test the merge.
- **Ticket 514539** (set aside in `.slot-aside-first`, comes back by itself) reads its new list: nx21-22 (Export, explode bar, drawing properties, Help, start page, shortcuts,
  fs-docs, about, agent-setup, notices), nx21-23 (view chooser, version list, merge dialog, Sheets button, Release review, Isolate), nx21-24-c (version list and merge
  dialog in Classic), then nx21a and on. A second window (Help) is also shot alone as `NN-window.png` (`shim/import`). nxfetch fetches each folder.
- **Second ticket** (unit `design-nx2nd`, log nx2nd.log, ends NX2-DONE): the first list started with the OLD app, so the changed scenes run again with the new one: folders nx23-1, nx23-2, nx23-3-c. nx21-22 is old except Help, which is given (`next-13/help-*`, the window alone).
- `own3-whats-new` (own local update feed in nx7-do.sh) is ready on spark, in no list yet: it needs an app with `8014ce6b96`.
- Both Mac tickets (6311 on ymini, 76302 on ymini2) are set aside in their queues; they come back by themselves.
- Still without a scene: imported variable's dialog, Reset part number type's question, FeatureScript library's error, drag and drop.

## 12-27 21:20
- Tip `d250ebde26` (ymini and ymini2 hold it, spark still `7acea0b441`; next `syncn.sh`: spark from 7acea0b441, the Macs from d250ebde26). Nothing
  compiled or tested since e84af0ca27: read `dbg-start.log` (ymini, unit design-dbg-ymini) and `ty6-mac2.log` (ymini2) first.
- `324c5746ee`: a branch's name on its cream chip is #333 in Classic dark, as live (dark/dk-9a0): version list with its lock, merge dialog,
  Workspace protection; token `modal.branch-text`; the new look never had it (contrast of all six lanes now checked in theme's `shortfalls`).
  Live's Main chip in dark is #d0dbe5 with #333 too, ours #4b5761 with white: readable, left as it is; our cream #fff4d6, live's #fff8e6.
- `d250ebde26`: shortcuts: line under the tabs whole, title as other dialogs', legend's line short of the edges; std's view-only bar in the
  toolbar's slot; the open tab is shown again when the tab bar's arrows appear (both looks); About's logo and cross on the text's edges.
- Expected differences in the Classic comparison: dark pictures with a branch's name, pictures whose tabs overflow.
- Needs new pictures after the next app: Export, drawing-properties, shortcuts, fs-docs, about, agent-setup, notices, dark version list and merge
  dialog in Classic and new. Good: `next-13/help-*`.

## 12-27 20:55
- Tip `7acea0b441` of agent/design-typed (not pushed to the queue). spark, ymini and ymini2 hold it in `design-next/src`. The picture app `ringnx` on spark is still e84af0ca27.
- New since e84af0ca27: `input_box` (ui/form.rs) raises a side of 1-3 px to 4, so typed text starts where a dropdown's value does (Export stood at 9 px); `os_ui::label_help` (Export's ? level with its name); `pane_tool`, `edge_handle`, `tools_side` (ui/pane.rs): the drawing panel's tabs, the view chooser's filters and the Sheets button are 32 px squares; the Release review's person chip 4 px in. Tests: `what_is_typed_starts_where_a_dropdowns_value_does`, `an_icon_that_is_a_switch_stands_on_a_square` (ui), `every_box_of_export_stands_on_the_scale` (part-studio-ui). Only chk.sh has run: nothing compiled, no tests.
- Pictures in next-13 (light, dark): drawing-view-menu, document-notes, explode-steps, drawing-properties (its tabs still 30 px wide there). Export: new picture with the next app.
- ow4 (old app) looked at: cli-tool (its text is right in the new code), revision-template (look's, in the note), publish-fs fine, release-pending (chip fixed). Not shot: own3-env-profile.
- Waiting: spark ticket 514539 in `.slot-aside-first`; unit design-nxfetch (nxfetch.log); ymini and ymini2 tickets set aside (dbg-start.log, ty6-mac2.log).
- Next: look at nx21a and on as they arrive; not yet seen from nx16: own2-fs-docs, help, notices, shortcuts, tops of agent-setup and about; then compile and test the new commits.

## 12-27 20:42 (second newest)
- Tip `e84af0ca27` (5ae24188a3 + the start page test). Copied to spark, ymini and ymini2 before their runs started; all three waiting runs test or build THIS tip.
- **Start page picture**: the test was at fault by its numbers, not proven by a run yet. It clicked 500 px into the row, but with a panel open the list is
  1100 - 220 - 340 - 40 = 500 px wide, so the click fell on the panel. It now clicks at 300 px and checks that A is selected. (The older note
  "start-ui unchanged since b50e, which landed" was wrong: b50e90dc24 is NOT on main; the picture part of the test is this branch's own.)
  Now that A really is picked, the four panels are measured with content for the first time: new red there is possible.
- ymini's ticket (`b5sb5a29w`, log `dbg-start.log`) no longer prints DBG lines: it runs ui, theme and start-ui whole, then the first half of the
  box tests (40 min at most, ends "DBG-DONE"). It is set aside in ymini's queue: leave it.
- **The new app is built** (20:42, spark `ringnx` = e84af0ca27). **Pictures run on spark ONLY through the slot** (lead 20:47; not beside it).
  Looked at NOT YET: `nx20a/` (fetched, whole): drw-aligned-section-edit, docs-notes-panel, r-export, drw-drawing-properties-panel, f-explode-bar. Look first, paths to the lead.
  Ticket pid **514539** on spark (40 min at most): `nxq.sh nxq.list` shoots nx21a (r-cons, q-section), nx21b (own2/own3), nx21c (six new scenes), nx21-01..16 (the 152 scenes);
  no new folder after 32 min, what's left prints "LEFT": those go into another ticket. Unit `design-nxfetch` (log `nxfetch.log`) fetches each finished folder at once.
  Send the lead each batch as it ends, don't wait for all.
- **Classic comparison withdrawn** (2810730; its app was replaced): needs new tickets, cmpn.sh 1 to 6, one at a time, before the branch can land. cnrun.sh is stopped; don't start it as it is.
- vibe2: my ~/agents/design-typed copy is deleted by the lead (off the cleanup list).
- Not in the ticket, scene names not found: the Release dialog's required fields, version properties; feature-studio left out.
- ymini2 (mac2 half) waits, set aside too.
- **Screens without a scene**: `titles.py` compares the dialogs' titles in the code with every scene (`sceneblob.txt`). New scenes in `own3/` and on spark
  in sv200: own3-cli-tool, own3-env-profile, own3-revision-template, own3-publish-fs, own3-release-pending, own3-release-reject (reject, then discard).
  Tried with the OLD app in `ow4/`: cli-tool, revision-template, publish-fs gave pictures (not looked at); env-profile gave none (see its log);
  release-pending was still running; release-reject never run. Still none: What's new/Updates, imported variable's dialog, Reset part number type's question,
  FeatureScript library's error, drag and drop, Isolate's sliders.

## 12-27 20:36 (read first; the sections below are older and hold where this one doesn't say otherwise)
- **Tip `5ae24188a3`** (`agent/design-typed`, worktree design-next). Syntax and guard green, NOT compiled, on no host yet. Three `*.tmp.sh`
  files there belong to running jobs: don't add, don't delete before the jobs end.
- **Start page picture (red test, cause not known)**: `every_box_of_the_documents_page_stands_on_the_scale` (start-ui, start_feel_tests.rs:724)
  failed on ymini at 79a03d61fc in its first theme with "details-picture not drawn" (selector start_window.rs:2317). The Details panel draws it
  only when `selected_entry()` and `details_of()` (reads the .noshape file the test writes) both give something and at most one row is selected.
  start-ui is unchanged since b50e90dc24, which landed, so perhaps only on the Mac: not proven. A run with a DBG line (selected path, panel, number
  selected, paths, the file's read error, three times, light) waits on ymini: `dbg-start.tmp.sh`, output `/root/design-scratch/dbg-start.log`.
  To check: selected None = the click missed the row (left + 500 px); a read error = the file; else the drawing. The script puts the test file back.
- **Builds**: design-nxagain (spark, the app), design-ty6-mac2 (ymini2, second half of the box tests) and design-cnrun (Classic comparison,
  ticket 2810730) are waiting, no result; spark and ymini2 hold `b51f6b9db9`, so `5ae24188a3` needs its own compile and tests. ymini's half at
  79a03d61fc: app, preferences, history, release, feature-studio, part-studio green, start-ui red. Sync only when a host's run has ended:
  `syncn.sh b51f6b9db9 <host>`.
- In 5ae24188a3, both looks: `noshape_ui::tab_leaves` (Tab leaves a field of several lines instead of typing spaces: Create version, version properties,
  release notes and comments, document details and notes, weld, drawing properties, dimension palette); `noshape_ui::FocusScroll` (Properties scrolls
  to the field Tab goes to), test `a_form_shows_the_field_tab_goes_to` in ui/src/focus_tests.rs, not run. New look only: Display states' name fields
  and side room, tolerance fields (feature dialog, sketch), Bézier degree via `kit_field`/`kit_number`; the material Update table starts under its title.
- **Screens without pictures**: 152 suite scenes in `batch.txt` (A to G) wait for the new app. The 17 own3 scenes are shot with the old app (`ow3/`).
  Looked at larger: long-names, focus-extrude, -toolbar, -properties, -version, matlib-update, matlib-error, release-override, release-close,
  empty-assembly, empty-studio. Only small, last step: empty-search, import-error, revision-tools, start-views, watermarks. long-names stopped
  halfway (its second right click hit the feature of the same name): `own3-long-part` and `own3-long-tab` replace it, on spark in sv200, not shot.
- Pressed and disabled: only searched. Shared buttons have pressed fills and disabled fading; hover-only divs outside them not read one by one.
- Seen, not fixed: Tab shows no focus on the Preferences page (look's; look not told). Redo while disabled takes the focus, with a pale ring;
  live's behaviour not checked.
- `sheet.py <folder> <scene> <theme> <out> <width>` (n13/): every step of a scene in one sheet.

### Next
1. dbg-start.log, then the start page test. 2. Sync, compile and test 5ae24188a3 (ui, app-core, assembly, drawing, history, release, part-studio, app).
3. New app: the missing pictures (list under 20:09 Next, 2), the fixed screens, own3-long-part/-tab, then batches A to G; paths to the lead.
4. Clippy, ops tests, Classic comparison green, then queue after the 05:00 cut; the final sha to look, with the Preferences finding.

