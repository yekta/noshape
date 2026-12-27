# design: current state (2026-12-27 22:58 UTC)

## 12-27 22:58 (newest)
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

## 12-27 20:24 (older)
- Tip `b51f6b9db9` (design-next): a modal's title and the names in five lists cut with … (`noshape_ui::long_name`, new look only: a long document
  name pushed the title's cross out), a selected configuration row of a Variable Studio framed by `cell_frame` (its text moved 2 px). Syntax and guard
  green, NOT compiled. Synced to spark and ymini2. ymini holds `79a03d61fc` on purpose: its box tests began to compile at about 20:18. My sync reached
  it for about a minute (20:20): an error naming `long_name` in ty6-mac.log comes from that, then start that half again after a sync.
  Next sync: `syncn.sh 79a03d61fc ymini`.
- Every screen against the pictures: the app has 119 views and about 236 places that open a dialog, panel or empty page (`scr_titles.py`, `sites.py`,
  lists `views.txt`, `sites.txt`). 123 scenes had pictures. Most of the rest have a scene in tests/ui-parity but no picture: 152 chosen, in seven
  batches A to G, `/root/design-scratch/batch.txt` (documents' menus and files; Documents page; preferences; versions, merge, release; Variable and
  Feature Studios, configurations; assembly, properties, appearance; export, sketch, sheet metal, drawing). 17 new ones for what had no scene:
  `own3.py` -> `own3/` (release override, watermarks, revision tools, material library update and its error, a broken import, empty studio, empty
  assembly, search without a result, start page's views, long names everywhere, Tab through five screens for the focus ring).
  All 169 are on spark in `sv200`. After the build, one batch at a time: `nx6.sh a1 "$(sed -n 's/^A //p' /root/design-scratch/batch.txt)"`.
- Without a scene, can't be shot by one yet: Updates and What's new, FeatureScript library's error, an imported variable's dialog, Reject and Discard
  of a candidate (need an approver), Reset part number type's question, drag and drop.
- `ow3` = the 17 own3 scenes with the old app, running at 20:22 (stops after 28 min; may lack the last ones). Look at long-names and focus-* first.
- Code read for what pictures can't show: focus rings go through `focus_ring` (left: two Classic-only borders), no typed-in look outside the
  theme except look's 30. Names without an ellipsis: `names.py` lists 283 places, nearly all fixed words. Not read yet: pressed and disabled states.

## 12-27 20:09 (older)
- Branch `agent/design-typed`, worktree design-next, tip `79a03d61fc`, on main's 9dbeab79b9 (look's 5baae8555f is in). Synced to spark, ymini, ymini2. Syntax and the guard are green; **not compiled since f9981b51a7**.
- Spark's build is still process 1390410 (waiting behind two others). It builds the synced source, so the newest tip: nothing to replace.
- The lead's nine points: 1, 2, 3, 4, 7, 8, 9 in code; 5 needs no change (live marks the picked plane bold); 6 open until the Classic comparison has run. No pictures yet.
- RELEASE-NAME-BORDER-CLASSIC (qa): fixed in 40661ad238 with a test (`border_field`, #cccccc). `colpair.py v0.4.118` compares each typed-in colour replaced since 0.4.118 with its role's Classic value: no other one differs (only where a commit replaced as many lines as it removed; constants aren't covered). Tick the ticket when landed.
- Photographed with the old app (ringnx of 18:01) nine screens without a scene (`own2/`, on spark in sv200; pictures in `nx16/`). Fixed from them: the two Reference managers draw the same lines, Model definitions' line ends 12 px short of its card, the agents dialog's text stands 16 px in. Graphics preferences ends above the tab bar in a small window (`page_dialog_height`).
  Not looked at yet: nx16 fs-docs, help, notices, shortcuts, and the upper halves of agent-setup and about.
- Running units: design-nxagain (spark app), design-ty6-mac2 (ymini2, box tests, second half), design-ty6-mac (ymini, first half), design-cnrun (Classic comparison on spark). None has results. Its base app `ringmain` (06a6b5d602) already has qa's border fault, so faults that were on main before are only seen by qa's release comparison.

### Next
1. Read the box tests and the app build, fix what's red (never widen a rule), sync.
2. Pictures with the new app (`nx6.sh <new folder> '<scenes>'`): drw-aligned-section-edit/08 (badge), docs-notes-panel/02 (icon line), r-export/02; then the nine points: drawing-properties, exploded-views, r-cons/10, section-view, version-properties, feature-studio, release-required-fields; then own2-refs, own2-drawing-refs, own2-inspection, own2-agent-setup again. Crop once, gaps by script, to next-13 with `give.py`.
3. Clippy, ops tests, Classic comparison, then queue for the release after 05:00 (`chkland.sh`, path fixed). Tell look the final sha.

## 12-27 19:45 (older)
- **Tip 1ba2163931** of `agent/design-typed` (design-next), rebased on 9dbeab79b9, synced to spark, ymini, ymini2. look has the older sha
  82e1f2287b; tell it the final one.
- **Compile**: ui, theme, app-core, assembly-ui, drawing-ui, variable-studio-ui and render build on ymini2 at f9981b51a7 (two missing imports fixed);
  no error known. 1ba2163931 itself, part-studio-ui, feature-studio-ui, release-ui, history-ui and the app are **not** built yet
  (nxapp.log on spark waits since 18:09; ty6-mac on ymini set aside).
- **Tests on ymini2 at f9981b51a7**: theme 24, render 2, ui 63 green; four red, changed in 1ba2163931, **not confirmed**; the half is queued again
  (unit design-ty6-mac2, log ty6-mac2.log):
  a drawing field with its text 10 px in at 28,185 (guess from the code: Insert view's search, now `kit_field`; if still red, find the field first);
  ui's classic_tests expected 28 px high fields, they are 32 on purpose; assembly's list filter ends 36 px early because of its button (the ruler now
  checks that field and button end with the list, `list_tool`); a_mate_dialog_ends_above_the_tab_bar looked before the dialog was there (now waits).
- **The lead's nine points**: 1, 2, 3, 4, 7, 8, 9 done in code; 5 no change (live sets the active plane bold); 6 (Classic the same) not proven, the comparison
  (cnrun) hasn't run. No pictures of any of them yet.

## 12-27 19:35 (older)
- **design-next is rebased**: `agent/design-typed` in `/root/projects/noshape-wt/design-next`, tip **82e1f2287b** on 9dbeab79b9 (look's
  5baae8555f in it): the 30 commits squashed into one (b50e90dc24; the old ones under tag `design-next-30`) and two for the lead's review.
  Synced to spark, ymini, ymini2. Guard, theme tests, dups and roleck green. **Not compiled yet**: nothing after d83130752a has been through a build.
- **The lead's review (relay/design-1930.md), all in code, no picture yet**: panel strip 12 px off the drawing's side panel and the Sheets button 12 px
  off the left bar (`edge_strip`, `edge_handle`); tooltips of items up to 200 x 48 centred 4 px under them, above where the window ends
  (`TooltipPlace` in vendor/gpui-pre, token `tooltip.owner`; wider items' tooltips stay by the pointer); every side panel's name as a dialog's title
  (`panel_name` in pane.rs); 8 px between footer buttons (`foot_gap(own)`); Monitor's icon the same on button and menu; the code editor fills its card
  (`code_sheet`, `code_side`), the current line's band is cut by the card's corners (`band_corner` in vendor/gpui-base); the Release dialog's part
  picture has the field's mark (`picture_mark`). Point 5: live sets the active plane bold (os-active, 700), so the bold chip stays.
  Known: a tooltip 4 px under a Mode button of the Constraint manager still reaches over the heading "Status" (20 px below it); it no longer covers a button.
- **Next**: 1) nxapp.log (app build on spark, waiting since 18:09, takes the synced copy): fix what doesn't compile; 2) pictures with nx6.sh:
  drawing-view-menu (drw-aligned-section-edit/08), document-notes (docs-notes-panel/02), export (r-export/02), then drawing-properties, exploded-views,
  constraint-manager with the tooltip, version-properties, feature-studio, release-required-fields again; 3) ty6-mac/ty6-mac2 logs, cnrun.log;
  4) queue after the 05:00 cut when all is green. look's look-last goes on top of this tip.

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
