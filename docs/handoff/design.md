# design: current state (2026-12-28 05:48 UTC)



## 05:55 UTC 28 Dec: where things stand

- Tip to land: `agent/design-p1` `ece1f3350c` (four pieces, all together). One test import fixed since 05:48. Syntax and guard green.
- red17 (ymini2, tip before the two fixes): clippy whole branch, theme, ui, scene, app-core 0; Variable Studio red as expected (Select CSV file's foot line, fixed); assembly red with "Export opens" expected (fixed). Drawing and the rest still run, then clippy of pieces 3, 2, 1.
- red18 (unit design-red18, red18.log) starts by itself at RED17-DONE from the new tip: clippy whole branch, ui, app-core, variable, Part Studio, assembly, drawing, Feature Studio, release. Lines "EXIT n tip2 <crate>", ends RED18-DONE.
- FIRST to look at: red17's drawing test `every_box_of_the_drawing_stands_on_the_scale` is red (05:55, red17.log line 65398): "rows to right-click", i.e. `measure_menus` (ruler.rs 341) found no box 17 to 58 high and over 100 wide in the drawing's window after its tools were tried. Green in red15 (about 05:09), so new or timing: read red18's drawing run, compare what changed after `d98bfc90d7`; assembly's one red is "Export opens", fixed. All other drawing tests pass (275).
- spark's hold is gone since 05:53; gal2's picture ticket was second in the queue there. apps3 (ring3B) builds from the worktree, so from the new tip; then cr.sh compares Classic.
- Before landing: red18 green, Classic comparison green, qa's verdict; then rebase, land the four pieces.
- After it, in this order, each alone: `agent/design-switch` (`049c6ac803`, on the old tip), `agent/design-even` (`489ac3d106`, worktree design-even, on `ece1f3350c`): right panels' names at the left, Variable Studio's toolbar over the rail and its button on a card, FeatureScript's colours from the theme with a contrast check, Custom tables' heads, Drawing's fold tab. Not compiled; needs theme, ui, app, Part Studio, assembly, variable, drawing tests, Classic comparison and pictures.
- Step 5 list `/root/lead-scratch/design/step5-list.md`: second pass written; design's points are in design-even, look's are marked.

## 05:48 UTC 28 Dec (newest)

- Branch `agent/design-p1` tip `74201b2050`, four pieces, base `eb18df7234`; refit done, tree clean. All four land together after red17 and the Classic comparison.
- red17 (ymini2, red17.log) runs on the tip BEFORE this refit: clippy whole branch 0, theme 0, ui 0; then every UI crate's tests, then clippy pieces 3, 2, 1.
  Expected red there, fixed since: Variable Studio (Select CSV file's foot line), assembly ("Export opens"). After it: rerun app-core, variable, assembly,
  part-studio (new_look_tests) and clippy on the new tip. Leave `proof.tmp.patch` out (proof only).
- Proof 1, Import variable: the test was wrong. The dialog ends at y 726, the names lie at 730 (scrolled out, 4 px below its end) and were paired with the
  page's box at 202,760, which begins left of the dialog (316). The new check leaves out names cut off by the clip.
- Proof 2, "Named position's mates": it opens (np-add, banner-done, asm-left-dialogs; 41 new areas) but hides the toolbar, so fewer areas in all (112 to 80).
  The check now asks for a clickable area that wasn't there before; the part is selected and drawn first.
- Found by it: Export and Export all open nothing in the assembly's test (a stub hook), so the old check passed them unmeasured. Taken out there; Part Studio's
  Export test now measures the assembly's Export too.
- Dialog fault found by the new size test: the file picker's foot line ended 8 px inside the switch. Its Import… row now has no line in New, as the other pickers.
- `agent/design-switch` (worktree design-switch, `049c6ac803`, on `acd5d6e27b`): Move to document and the Release dialog's Add items with the shared switch, a size
  test each. Not compiled. Rebase onto main after the landing, land alone.
- Step 5 list, first pass: `/root/lead-scratch/design/step5-list.md`.
- Waiting on spark: design-gal2 (gallery pictures), design-apps3 (ring3B, ring3P1, ring3A), design-back; then `cr.sh`. ring3B must be built from the new tip.

## 04:38 UTC 28 Dec 

- Tip `cbe6e855a9`: the ruler leaves out what lies behind a dialog (red13's one red test, Variable Studio's `stands_on_the_scale`, measured the page's
  rows behind Import variable); drawn icons for the last typed signs (mass axes, Customize's sled, Import's "?", Appearance's "+"). In the pictures' tree too.
- red13: assembly 357 green, Variable Studio 17 of 18 (fixed above); red15 (syncs by itself when it starts) now begins with Variable Studio and mass properties again.
- Every "?" and every bare icon button is done. Still typed: where_used.rs, release_workflow.rs (look), Drawing's "+", "≡", "↙" (psui).
- `deadbtn.py` lists controls without a click. One real: "Custom colors +" in the Part Studio's Appearance does nothing, in Classic too (a drawing's saves the colour);
  what live does there isn't recorded. Inspection's "⋯" opens an empty box in live, so it stays.

## 04:26 UTC 28 Dec

- Tip `b87d44993d` (branch `agent/design-typed`), not compiled yet; syntax and guard pass. Pictures' tree merged and synced to spark, code synced to ymini2.
- **App build** (unit design-app, `nxapp.log`): first in spark's build queue (ticket 147359), starts after psui's replays, about 05:00. Its
  `timeout` was taken off on purpose, so its own log ends with APP-RED even when it is good; unit `design-appok` then stages `ringnx` and writes
  APP-OK, then STAGE-DONE. Red: fix, commit, `mrgsync.sh`, `systemd-run ... nxappm.sh` and appok.sh again (nxapp-host.sh is right again:
  no timer, only errors in the log). Stop a build that compiles for more than 12 minutes.
- **`back2.sh`** (unit design-back, `back.log`) waits for STAGE-DONE: app tests (red14.log), small pictures (nx25-03/04), big ticket (nx27-01 the
  five new scenes first, then nx23-1/2/3-c), Classic comparison, third and fourth list. After a red build it has ended: start it again.
- **ymini2**: red13, then design-gal (pictures in gal/), then design-red15 (theme, ui, app-core, drawing-ui, feature-studio-ui, release-ui); all wait for its slot.
- Done since: every "?" is one mark (`one_help_mark`), one cross empties every search field (`os_ui::query_x`), hovers on the last bare icon
  buttons, `noshape_ui::cell_icon` for a pencil in a table's cell, sliders on the gallery's Details page.
- To the lead: at most 8 finished pictures at a time, checked at 200 %, light and dark: tab manager, Weld, Variable Studio, the five new scenes. If
  spark goes away again: no fallback to vibe2, go on writing.

## Now (04:15 UTC 28 Dec), read this first
- Spark is off until the lead says so; then start design-back. red13 and design-gal still wait for ymini2's slot (they sync the tree when they start).
- New commits, only syntax and guard checked: the gallery's page count (7 stood for 8 pages: its build would have failed), its new page "Details"; no dead space in agent setup, Where used, PDF pages, GD&T signs, Variable Studio versions; tab manager's and side panels' header buttons (`bare_toggle`, `toggle_gap`, `quiet_icon`, `close_box` + `header_end`).
- Next: the same for the other bare icon buttons. `/root/design-scratch/hovless.py` lists 404 clickable things without a hover; most are links or fields. Sure ones: ivs-drill-back, ivs-help, vs-edit, fsimp-back, fss-expand, fss-collapse, dtf-calendar-button, repair-new-tab, panel-help, mat-search-clear, dr-ch-cat-back, add-other-back, rel-props-back. The "?" marks help-faint, help-filled and help-gray should be drawn as help-dot is (one size, one grey: `one_help_mark` in app-core/src/ui.rs, used by assets::icon).
- `unjoined.py` and `unjoined2.py` list groups with dead space; what they still list is fine or not a group.
- The tab manager's pictures must be made with this commit in them.

## 28 Dec 04:00 UTC, newest of all
- Tip `60faf405b1` (agent/design-typed), all committed; syntax + 2 guard tests pass. Since `26e4b0fad9`: `4f5ec89eb5` ten fields 32 high; `8f89e34e1f` `ui::field_arrow` (one pair of arrows for number fields: drawing_styles, drawing_drawprops), Default tolerances' button; `2add2dc10e` mate dialog's Solve md; `60faf405b1` gallery page "Dialogs".
- GREEN on `c72ca71229` (red12, ymini2): Part Studio 808, assembly 357, drawing 274. Skipped for space: feature-studio-ui, app-core.
- red13 (unit design-red13, red13.log, RED13-DONE) waits for ymini2's slot: cargo check of part-studio/assembly/variable-studio-ui, then their tests on the tree as it was when it started. Then design-gal (gal.log, GAL-DONE): builds the gallery, pictures to /root/design-scratch/gal/*.png (look at dialogs.png, light and dark). If check is red: fix, commit, mrgsync.sh.
- spark went down 03:58 (UPS installation, announced on its console). All my spark tickets are gone: app build 3733078, small 2335135, big 2463019, app tests; new numbers when queued again (tell the lead).
- STOPPED on the lead's word (they say when spark is back; nothing on vibe2 before ~05:20): start it only then: `systemd-run -q --unit=design-back -E HOME=/root -E PATH=$PATH bash /root/design-scratch/back.sh` (back.log, BACK-DONE). It runs app build (nxappm.sh) + app's tab_manager tests (red14.log), then small, big, Classic comparison (cr), 3rd, 4th, one ticket at a time. It builds the merge tree mrg/design-next: run mrgsync.sh after every commit before that (its sync part fails while spark is down; the merge is what counts).
- origin/main (94 commits on) merges without conflicts; it added no new UI in assembly-ui/drawing-ui.
- HUD of a mate (assembly_view 6716) stays 28 on purpose: its whole line is 28.
- Delete later by exact name in the worktree: ps-rest.tmp.txt, red12-host.tmp.sh, red13-host.tmp.sh, gal-host.tmp.sh, dbg-start.tmp.sh, ty6-first.tmp.sh.
- Next: red13's result, gallery pictures, icons page of the gallery (icons/flat, inked by app-core's icon_roles: look's), then pictures at 200 %.

## 28 Dec 03:52 UTC, newest of all
- Tip `26e4b0fad9` (agent/design-typed, worktree noshape-wt/design-next), all committed, merged and synced under spark's waiting app build (unit design-nxapp6, ticket 3733078). Passed syntax + 2 guard tests only.
- Commits since Standard content (`c37219e7dc`, `c72ca71229`): `41e05ff879` variable_import.rs (CSV variable's dialog as a feature dialog, settings scroll; pencil marked "button:Edit import"); `80e9e34629` feature_dialog.rs Create variable popup (setting_row + setting_box, input_popup); `7c21e37f02` Dynamic suppression field (behaviors.rs, assembly_props.rs); `26e4b0fad9` Replace's component, Mirror's assembly, fs_reference.rs source field: md() instead of item_height().
- NOT compiled: these four. First compile = spark's app build. If APP-RED: fix, merge (mrgsync.sh), nxappm.sh at once, tell the lead the new ticket number.
- red12 (ymini2, design-red12, red12.log, ends RED12-DONE) runs the 809 Part Studio tests on `c72ca71229`, before the four: 715 ok, no failure at this time; then --lib of assembly-ui, drawing-ui, feature-studio-ui, app-core. Waiter bv6x04jxe. After it: tests again for part-studio-ui, assembly-ui, variable-studio-ui on the new tip (variable_feel_tests "Import variable", fields_feel_tests create_variable*, var popups).
- Pictures: five scenes in nx27-01 (third ticket). Added to nx28-04 (fourth): own5-vs-import (new, nq7 + spark sv200), var45-create-from-field. Every listed scene exists in sv200.
- Read and fine: fs_import, fs_search, fs_notices, feature_studio bars, version_properties, variable_config, variable_studio, rename boxes, calendar arrows. Left at 28 px on purpose (rows of 32): variable_insert 400, select_item 1449, where_used 141, default_tolerances 363, cp-add-property, mate HUD; annotations_ui 381 (datum) has no height of its own, look at its picture.
- Next: remaining dialogs of step 4 (docs/DESIGN.md order), then the pictures at 200 % once the app is built: small ticket 2335135 (nx25-03/04), big 2463019, then nx3rd, nx4th; Classic comparison design-cr.
- No ticket cancelled or queued again. Delete later by exact name: ps-rest.tmp.txt, red12-host.tmp.sh (after red12), dbg-start.tmp.sh, ty6-first.tmp.sh, design-scratch/h_new.txt.

## 03:12 UTC, newest of all
- Tip `a2577114be` (agent/design-typed), syntax + guard only; NOT compiled: the five commits before, `5d464bfac9` (tooltip fix), `cf9a263e8a` (BOM column names named for the UI scripts: `{"button": "BOM Name"}`), `a2577114be` (last typed signs are icons: `ui::written_sign` takes `impl Into<Hsla>` and knows × ↗ ↻ ▲; release_dialog `back_mark`).
- Synced with the tip: spark's waiting app build 3733078 (03:07) and ymini2's ticket 74656 (03:11, before it started). Ticket numbers unchanged. ymini2's run (red11) therefore also tests the two newest commits.
- Five missing scenes written (`nq7/own5-*.json`, on spark in sv200): own5-pdf, own5-bom-sorted, own5-select-image, own5-import-steps, own5-hide-show = folder nx27-01, first line of nxq3.list (unit design-nx3rd). Not run yet: own5-select-image clicks at px [434,189] (at-env), check that its panel opened.
- New unit `design-nx4th` (after nx3rd; one ticket; nx4th.log, NX4-DONE; list nq7/nxq5.list): 40 scenes of step 4 never pictured: nx28-01/02 assemblies, 03 releases, 04 Variable Studio, 05 Feature Studio, 06 start page and drawing dialogs.
- Left as characters: where_used.rs:226 "↳" (no icon of it; look), release_workflow.rs:466 "✕" (look), drawing's "+" "≡" "↙" (psui).
- Typed-in values in step 4's crates: only zeros, tests and benches are left.
- Next: read assembly_positions.rs, assembly_standard.rs (not begun) against the user's rules, or wait for nx28's pictures and fix what they show.

## 28 Dec 02:56: the red tooltip test
- `a_pick_or_a_row_click_leaves_no_tooltip` failed every time on my branch (spark, old test binary run alone; psui-handoff's from main passes). Cause: after a pick in a
  dialog field's list (`OsSelect`), Mirror plane's field moves under the still pointer, and GPUI's patch 665f3ac49b (an element that comes under a resting pointer shows its
  tooltip) schedules its tooltip. Live shows none. Main's passes as its field's place in the test already held the pointer (why it differs: not measured; likely my
  `room(…)` sizes, made for a 14 px rem, tests have 16).
- Fix `5d464bfac9`: `Window::wait_for_pointer_move` (vendor/gpui-pre), called in `OsSelect::pick`. Not compiled or run yet: it's in the waiting app build and red11's copy must be synced again.
- One test can be run from a built binary in seconds, with gdb breakpoints by address: `tip4.sh`.
- Checked: both picture tickets use `ringnx`, which build 3733078 replaces; spark's source is current.

## 28 Dec 02:43 UTC, newest: branch `agent/design-typed` tip `c55f27333d`
- Four commits not compiled yet (syntax and guard passed): `3de498496a` one fold arrow, `b1af29ed79` PDF bar + drag label, `0260486c2e` one search field (`os_ui::search_field`, `search_field_cleared`, `filter_field`), one filter row in the three Configurations panels and Hide/show (`noshape_ui::filter_line`, `filter_toggle`), one `ui::sort_mark`; `c55f27333d` notifications' signs as icons.
- Pictures' tree `/root/design-scratch/mrg/design-next` at `15fceca085` (look fc8dd491b1 + all of these). Its app build waits on spark in `~/.build-q-aside` (lead lets it go about 03:50): unit `design-nxapp6`, log `nxapp.log` (APP-OK / APP-RED). It replaces `ringnx`, which all waiting picture tickets and the Classic comparison (`design-cr` copies it to ringnx-cr) use. To change the tree while it waits: `bash /root/design-scratch/mrgsync.sh`. If APP-RED: fix, merge, start nxappm.sh again at once.
- Also there: red10's second part (app's tab_manager + stands_on_the_scale, before my build in the queue).
- Changed since next-14 and their scenes. Small ticket (nxqs.list): tab-manager, weld-stagger, units, vs-configurations, vs-insert. Third ticket (nxq3.list) starts with nx26-01: config-input-more-menu, n-reflect, fs-tables-panel, q-insert-view, own4-regen, n-matlib; BOM nx24-11; Assembly configurations nx24-02; q-chooser nx23-2; notices, explode bar nx23-1. (nx3rd.sh fetches by the LOCAL nq7/nxq3.list: add the nx26-01 line there too, done.) No scene yet: PDF viewer, a sorted bill of materials, Reflection's Select image, a notification with steps, Hide/show context instances.
- Left for others: history/start version history search, release_workflow's ✕ (note to look). Dead button seen: "Show search results as list" in Hide/show context instances (in_context.rs ~779) has no click handler, in Classic too.
- Next: PDF/BOM scenes; DESIGN.md step 4's remaining screens; the red tooltip test (red11 on ymini2, not started).

## 02:36 UTC, newest of all
- Tip `b1af29ed79` (agent/design-typed), syntax + guard passed, NOT compiled: `3de498496a` every group and section folds with the one arrow and grey (`crate::ui::fold_arrow`; `fold_ink` where it also shows an error or off; `os_ui::glyph` maps GLYPH_EXPANDED/COLLAPSED too); `b1af29ed79` PDF viewer's bar has icons (`written_sign`) and radius.control, Explode's dragged rollback bar uses `drag_pill`. The app built 01:39 lacks both: the pictures' tree needs a merge and a build for them.
- Variable Studio's breaking "Configuration" label is fixed since `f089edc988` (`setting_name`: one line, cut short); proof comes with the small ticket (own3-vs-configurations).
- Red tooltip test: `ui_script::shown_tooltip` is per thread, so no other test disturbs it; cause still open, wait for red11.log.
- Next in code, found by search, not begun:
  1. Search fields not yet `os_ui::search_field`: reflection.rs:182, assembly_reflection.rs:262, custom_tables.rs:737, variable_insert.rs:~901, drawing_chooser.rs:345, fs_notices.rs:459.
  2. "Filter inputs" rows differ in three Configurations panels (config_panel.rs:1505, assembly_config.rs:1088, variable_config.rs:722: a kit field of 26 px, own toggles); in_context.rs:778 the same. One row: the assembly list's `search_line` + `search_box` with the funnel inside + `search_toggle`.
  3. Sorted columns are marked three ways: sort-asc/desc icon (behaviors.rs:3113, doc_panels.rs:367), an up/down pair (start_window.rs:3839), a caret (material_library_view.rs:200). Plan: one `ui::sort_mark(sorted, own)`, the sort-asc/desc icon at icon_small, secondary when sorted, faint when it only can be.

## 02:03 UTC, newest of all
- red10 on spark was stopped by the lead at 02:00: app-core 140, assembly 357, drawing 274 passed, 0 failed; Part Studio 809 of 1526 done, one red: `dialogs::a_pick_or_a_row_click_leaves_no_tooltip` (dialogs_feel_tests.rs:5148; green in earlier runs; its message was lost with the stop).
- `design-red11` on ymini2 (red11.log, RED11-DONE; behind qa): first that test alone, then the 717 Part Studio tests left (ps-rest.txt), then theme, ui, release-ui, variable-studio-ui. *.tmp.* files in the worktree belong to it.
- Still waiting on spark in red10: the app's tab_manager + stands_on_the_scale. Spark's next build gap is about 03:45, then small ticket 2335135, then 2463019. Builds there at most 12 minutes each.
- Then: clippy, full ops tests, Classic comparison (design-cr queues itself).

## 01:40 UTC, newest of all
- ymini is OFF LIMITS until 17:40 UTC 28 Dec (user): no ssh, builds, runs, copies. Always NOSHAPE_RB_ONLY=1 with NOSHAPE_RB_HOST=spark or ymini2.
- App built 01:39 (nxapp.log APP-OK, c8ecb76601). red10 runs on spark; small ticket 2335135 (nxqs.list) waits in the slot; big ticket 2463019 about 04:00, after qa's four and psui's. red9 ended without crate results (EXIT 255): red10 counts.
- Next: red10.log, then nx25-03/nx25-04 at 200 % light + dark -> next-14, one line per screen; then clippy + full ops tests.

## State 28 Dec 01:25 UTC (newest)

- Branch `agent/design-typed` is REBASED onto main `333231d662`: tip `dbf8c9ae79` (old tip kept as local branch `design-typed-old`). One conflict (folder row in assembly_behaviors.rs: main's "row keeps its fill while its menu is open" + our arrow). Main's new menu_on fills use the same colour as our hover: nothing to change. Syntax + guard passed; NOT compiled yet.
- New commit `dbf8c9ae79`: arrows Classic writes as characters (Dependencies, BOM's fold, calendar, version picker, file tab picker, dimension gap steppers) go through `crate::ui::written_arrow` (app-core/ui.rs). Released mark and ruler markers stay as they are.
- Pictures' tree: /root/design-scratch/mrg/design-next `c8ecb76601` = tip + look's `agent/look-marks` `fc8dd491b1`. It was synced to spark UNDER the waiting build (syncwait.sh; only works while the build waits), so the app built by `design-nxapp5` holds everything; no design-nxapp6 needed before the big ticket.
- Waiting on spark's build queue: `design-nxapp5` (nxapp.log, APP-OK), then `design-red10` (red10.log, RED10-DONE: box tests of seven crates + app's tab_manager and stands_on_the_scale, same tree). Then by themselves: `design-nxsmall2` (nxqs.list -> nx25-03, nx25-04), `design-cr` (cr.log, CR-DONE: Classic comparison, six slot tickets, cmpr.sh, results in spark ~/tmp/design/px-cr1..6), parked `design-nx2nd`, `design-nx3rd`.
- Classic comparison: base app is main's green `d02d5cbf53` (spark ~/tmp/design/ringmain-d02d), three commits OLDER than our base: only the Explode step dialog's click-away and a drawing's dimension of the sheet frame may differ for that. Our side is ringnx, copied to ringnx-cr, so it holds look's changes too.
- `design-red9` (ymini, set aside by the lead) tests the OLD tree: stop the unit once red10 is read.
- Not run yet: clippy, full ops tests on the rebased tip. BOM's fold, the calendar and the steppers need a look in the pictures.

## State 28 Dec 01:08 UTC (newest)
Branch agent/design-typed tip 8fff9ac4f7. Tests NOT seen yet for e277004ce7, bf92d998b8, 8fff9ac4f7.
- bf92d998b8: one arrow for every dropdown and fold (ui/icon.rs ARROW_*, app-core ui.rs one_arrow, os_ui glyph; arrow_size; DESIGN.md says so); Variable Studio: left list's names as wide as their text and cut short (setting_name, form.rs), no sharp outline round an input, table_title head as in a Part Studio.
- 8fff9ac4f7: folder prompt's field is an input_box; thickness / radius values in the 3D view are pointer_note. NOT in the app being built.
- red7/red8 stopped by me, replaced by red9 (ymini, unit design-red9, red9.log, RED9-DONE): lib tests of ui, app-core, drawing, release, variable-studio, assembly, part-studio, then the app's tab_manager + box tests. It synced bf92d998b8.
- design-nxapp5: app on spark from merge c2ef322088 (bf92d998b8 + look's 18e89a96ea) -> ringnx, nxapp.log APP-OK. design-nxsmall2 waits for it, then queues nxqs.list by itself: nx25-03 (own3-tab-manager own3-weld-stagger doc-menu-units), nx25-04 (own3-vs-configurations own3-vs-insert); nxsmall2.log NXS-DONE, fetched to /root/design-scratch/nx25-0*.
- Then: check at 200 % light + dark (n13/lk.sh), give with give.py (writes next-14 and cuts the black strip at the right edge; workspace-units' two are cut already). doc-menu-units again for the new arrow. Insert Variable Studio panel (nx24-04 own3-vs-insert/10) looked fine at 200 %.
- sharp.py lists outlines without rounding: read through; what is left is on the sheet, in Classic or a drop mark.
- nx2nd, nx3rd: the big tickets, parked by the lead until about 04:00; both use ringnx as it is then.

## State 28 Dec 00:58 UTC 
Branch agent/design-typed tip e277004ce7 (tests NOT seen yet: red7 = drawing-ui, release-ui, ui lib tests; red8 = app tab_manager + box tests; both wait in spark's build queue; logs /root/design-scratch/red7.log, red8.log).
In it: noshape_ui::needed_name (modal.rs; release dialog's fields and Comment, Preferences' scheme Name), under_line (pane.rs), tab manager's strip (left/right at row_side, gap 2, rows 4 px under the line), Weld (row_height, first_width, PICKER column 256, Reference at the check boxes' left, Symmetric level, Right beside Left, picker's arrow no longer cut), box test measures Drawing's tools alone (measure_tools_alone).
Pictures nx24-03/nx24-04 (app 00:22, WITHOUT these fixes): workspace-units good, light + dark given to next-14. tab-manager and Weld must be shot again. Variable Studio (own3-vs-configurations/08): fault open: "Configuration" breaks mid-word in the narrow Configurations panel at the left; rest looked at small only, 200 % check still to do (own3-vs-insert/10, own3-vs-configurations/08, light + dark).
Next: fix that label; read red7/red8; build the app again (merge tip into /root/design-scratch/mrg/design-next, unit design-nxapp5 with nxappm.sh, after red7/red8 end), before the big ticket (~04:00, nx3rd.sh/nxq3.list); add own3-tab-manager + own3-weld-stagger + the vs scenes there under new folder names. Lead wants next-14, one line per screen; four checks: lines at card edges, text in line, gaps between rows, rounding.
DRW-PANELS-STACK is psui's.

## 28 Dec, 00:15 (newest)
- Pictures' app is new (ringnx, APP-OK 00:06; without `865db9fa76`). Pictures (nx2nd, nx3rd) still wait for spark's slot (psui's ticket before them).
- red4 on `865db9fa76`: start-ui and preferences-ui green; drawing: NO line touches a card. Only the 10 px field is left.
- The probe named it: the HATCH panel and the INSPECTION ITEM panel are open at the same time, one over the other (probe2.log). The text (28,185, 50 wide) is most
  likely Inspection's Text height, the box (18,189, 80.5 x 28) one of Hatch's buttons over it: then the field itself is right and the ruler pairs it wrongly.
  Not a spacing fault. First: does the app leave Hatch open when Inspection item is clicked (drawing_hatch.rs:93, drawing_inspection.rs:120-150; Escape: drawing_tools.rs:261),
  and what does live do? If live closes the first panel, that is a behaviour bug for psui/live2 and fixes the test. Never widen the rule.
- Probe test removed from the tree. red6.log (unit design-red6): tab manager's tests; red4/red5 had the wrong package or target (`-p noshape --bins` is right).

## 27 Dec, 23:55 (newest)
- Tip `865db9fa76`: second run (red3.log) had two reds, both real: lines that reach their card in "Add material library" (foot, side list) and on the Documents page (rail, Versions panel's head; the folder chooser's head by reading). Now drawn by the shared short lines. The ruler reports every kind of fault at once, lines first.
- red4.log (unit design-red4, after nxapp3 and probe1): start, preferences, drawing box tests, the probe, tab manager. Then remove the probe test from drawing_ui_tests.rs (uncommitted, never commit).
- Read by code, clean: raw lines in dialogs of app-core, app, drawing, assembly, history, release (rawlines.py lists them); Feature Studio's bar and Monitor button.

## 12-27 23:37 (newest; the section below still holds for the rest)
- Tip `f0e201a177`. red2 (spark, on `624b3d07bc`) DONE: app, drawing-ui, release-ui and variable-studio-ui's callers compile; all green but two:
  - tab manager's search test: the TEST measured with the filter strip open between field and rows; now off. The strip is 40 px (was 41). `f0e201a177`, not rerun.
  - drawing's box test: a field's text 10 px in instead of 13 (box 80 x 28, text at 28,185; seen from the tool at x 763 on, stays open). Not the callout's
    height field as thought before. By reading not found (ruled out by sums: note, cell panel, callout, edge condition, detail).
    `design-probe1` (waits for red3 + the app) prints the open panel and every field: `probe1.log`, lines PROBE, ends PROBE-DONE; look for frame 80 wide.
    Its test `zz_probe_every_box` at the end of drawing_ui_tests.rs is UNCOMMITTED: remove it after reading (git checkout of that file), never commit it.
  - No "lines that touch their card" in red2's list.
- `624b3d07bc`: the CSV variable's dialog has our tabs; an Assembly folder under a dragged instance is marked as every other list's.
- `design-nxapp3` (nxapp4.sh) waits for red3, then builds the pictures' app from the throwaway merge `39ed5fcc2b` = `624b3d07bc` + look's `640cb8b618` -> ringnx;
  nx3rd waits for it. nxq3.list has a new line nx24-02: own3-weld-stagger, own3-vs-configurations, own3-vs-insert, vs-cfg-edit-internal-ids, asm-config-add-input.
  Look's fixes in it are not proven until look's sp5 and mk5 are green.
- Next: red3.log, probe1.log (fix the field), rerun the two reds + variable-studio, then nx24-01 / nx24-02 at 200 %.

## 12-27 23:23 
- Tip `6b65ddbbc2`, NOT COMPILED: it was synced into spark's waiting copy, so red2 (app, drawing-ui, release-ui) and red3 (the other
  screens' box tests) compile it. A compile error shows first in red2.log. Pictures' app (`ringnx`) does NOT hold these commits.
- `2a5f41695a` Weld's Stagger Left / Right: page_radio before the name in the new look; Classic keeps the library's Radio.
- `48b98dba36` Variable Studio: Configurations title as the other panels' (was blue with a thick line), the line between table and panel
  ends short of the card (`noshape_ui::line_beside`), Edit internal IDs' headings and typed text as the Part Studio's twin; the menu of
  a split button (Variable Studio, Assembly) opens in line with the whole button (`os_menu::open_by_split` + `split_place`).
- `6b65ddbbc2` Insert Variable Studio's list: 32 px rows, round fills, tree columns (was 40 px, square fill, wide gaps). Not seen in a picture yet.
- Looked at, light, 60 % only (old app, not for the user): nx21-09 and nx21-10 except pk2-1.png (fs-tables-panel). Left: nx21-04..08 (04-06 are look's screens;
  mine: rel-*, ver-* in 06-08).
- Hatch region under Callout: live2 checks Onshape, psui fixes. Not mine.
- Order after waking: red2.log, red3.log (with "lines that touch their card"), then nx2nd / nx3rd pictures (tab-manager, workspace-units first, at 200 %).

## 12-27 23:18 
- Tip of `agent/design-typed`: `7c5dabf1b7` (small fields' text side in callout, note, cell and Release panels; tab manager's test measures the first row) and on top of it the ruler's line rule (`git log -1`).
- Retest of `6916ef9118` on spark (red.log): all green, New document's typed-over name too, except the tab manager's search field test: the TEST was wrong (all rows had one name, it measured the last). Drawing's 10 px field = the callout panel's text height (`drawing_callout.rs` HEIGHT); fixed, proof in red2.log.
- **Running**: `design-red2` (red2.log, ends RED2-DONE: app, drawing-ui, release-ui in full, with the line rule), then `design-red3` (red3.log, RED3-DONE: the other screens' box tests). Both wait behind qa's parts on spark. `design-nx2nd` (nx23-*), then `design-nx3rd` (nx24-*) with the new app: `ringnx` = 12-27 23:12, merge `221d1a65ef` with look's outline fixes, so nx23's scenes get it as well. `design-dbg-ymini` still waits on ymini.
- **New rule in the ruler** (`crates/ui-test-support/src/ruler.rs` `measure_lines`): a line (filled quad up to 2 px, or a quad with one border) whose end is under 4 px from the edge of the smallest card round it (rounding over 11, at least 160 x 60) is a fault: "lines that touch their card". Not yet compiled. Read its findings in red2/red3; a table's own grid that touches its card counts too: decide each.
- Pass over my screens' code for the user's rules (aud.py line|click, one.py, xs.py): heights and rounding of everything clickable go through a step; no typed-in cross, arrow, checkbox or tab outside Classic's branches. Left: Weld's two Stagger radios are the library's own, unpatched `Radio` (`drawing_weld.rs:443`): compare with the other radios, one component.
- Question of behaviour (Classic too, for live): with Hatch region open, a click on another tool that isn't a sketch tool (Callout) leaves the hatch panel open under the new panel. What does Onshape do? Nothing changed.

## 12-27 23:02
- Tip `6916ef9118` (agent/design-typed). Not compiled; chk.sh (syntax, guard) green on `a72b3b74f7`, before the last one-line change.
- New document's missing keyboard line was the TEST, by reading: a box's fill and its line are two quads with the same bounds, `ruler::fields` read the line's colour from the fill (always alpha 0). `TypedField.line` now comes from the line's quad. The test also types "Gear" over the selected "Untitled document" (through `WindowExt::focused_input`), so it proves focus + selection as live. To be proven by red.log.
- Dimension palette's prefix, suffix and tolerance fields had no `typed_side(4.)` (text began about 9 in): fixed (`6916ef9118`). Prefix is 80 wide, so it may be the 10 px field, but no tool click is known to open the palette: near.log decides. Not it, by the sums: surface finish and weld (`kit_field` = 12), sketch dimension (12), GD&T (69 wide).
- Chain on spark, each starts the next, nothing to start by hand:
  1. `design-red` (red.log, RED-DONE): the seven reds again, waits behind qa's part, synced to `6916ef9118`.
  2. `design-nxapp3` (appafter.sh): near.log (drawing's box test + palette tests; "NEAR tool at 763" names all areas and fields round it; NEAR-DONE), then the pictures' app of merge `221d1a65ef` (my tip + agent/look-last `8bed9fd1c2`, with look's outline fixes) -> `ringnx`, nxapp.log.
  3. `design-nx3rd` (nx3rd.log, NX3-DONE): after the app and after `design-nx2nd`; one slot ticket, list nq7/nxq3.list: nx24-01 tab-manager (`own3-tab-manager`, pointer off the buttons), workspace units, New document, New folder, workspace properties, CAD import; nx24-11…16 the six groups not yet shot; nx24-21 the other scenes to be shot again. A line not begun after 32 minutes is left ("LEFT" in spark's ~/tmp/design/nxq3.log).
- `design-nx2nd` (nx23-*) still waits with its ticket; it uses whatever `ringnx` is there when it starts (print of the app's time is the first line of its log).
- `design-two` on ymini2 stopped by me: its ticket 1798411813.18449 had been set aside and near.log does the same on spark. The ticket file is still in slotq.aside with no process behind it.
- Next: red.log, near.log, fix what they say, look at nx24-01, then nx24-11…16 cropped at 200 %.

## 12-27 22:55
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

