# design: current state (2026-12-28 06:32 UTC)

## 06:32 UTC 28 Dec: newest; it wins over the sections below
- **Order from the lead:** the four pieces of `agent/design-p1` land together once ymini2's run and the Classic comparison are clean, then
  `agent/design-switch`, then `agent/design-even`. New against Classic is timed on spark; a clear slowdown is fixed before New is the default.
- **design-p1** tip `0119f77aba` (base `eb18df7234`). The drawing size test was right: library buttons and fields 32 high kept the library's
  rounding of 6. `kit_field` rounds itself now and `noshape_ui::tall_button` is for the buttons (picker's sort, callout, colour, custom table,
  line style, the panels' OK and Cancel, sketch text's B / I / flips). New only, Classic untouched.
- **red20** (ymini2, `/root/design-scratch/red20.log`): waits for red18's end; drawing first, clippy, all crates (`EXIT n tip3 <crate>`,
  `TIP3-DONE`), each piece's clippy (`PIECES-DONE`), then design-even with `even.tmp.patch`, `RED20-DONE`. red18's drawing result is the old
  code's and red; its even part is held back on purpose (patch renamed on ymini2). red19 is stopped, red20 does its work.
- **design-switch** `7e71b68225`, **design-even** 8 commits on it: new `name_field` (every name typed in a list, table or title: 28 high, 6) with
  the test `every_name_field_stands_on_the_scale`. `/root/design-scratch/restack.sh <even's number of commits>` puts design-next's changes into
  the pieces and moves switch and even onto them.
- **evgo** (spark, design-even's folder): clippy `ev-a.log`, timed app `aud-build.log`, the timing itself `aud.log` (Classic and New by turns, 3
  rounds, `audlook.sh`; ends `AUD-END`), tests `ev-b.log`, tests with New as the look `ev-c.log` (the list for step 5 point 13).
- **cr3** (Classic comparison and nx31-00's pictures) waits in spark's queue since 06:18, nx6 / gal2 / back after it. No build or sync in
  spark's design-next until tickets 1883331 and 1866887 are through.

## 06:20 UTC 28 Dec
- design-even tip `d870326280` (5 commits on switch): new `1` size tests also open everything at 900 x 560 (`Ruler::measure_small`, heading
  "cut off in a window of 900 × 560" in a failure), `2` file viewers keep 12 px, an image's white ground ends with it
  (test `a_file_keeps_its_room_on_the_sheet`).
- red18 (waits behind look's Mac slot) got this tip as its even patch and four more crates (start, preferences, history, feature studio).
  A "cut off" fault there is a new find, not a fault of the older commits: fix the dialog.
- apps3: B OK 06:15:23, A building. Step 5: 10a and 8d added; bridge colours by script (`/root/design-scratch/bridge_eq.py`) when Classic goes.

## 06:12 UTC 28 Dec: newest; it wins over the section below

- Tip to land: `agent/design-p1` `16465612cf` (four pieces, base `eb18df7234`). `agent/design-switch` `c199b8dc4e`, `agent/design-even` `32c0d4063d` on it.
- red17 is done: history, release, preferences, start, app 0. Assembly's one red was "Export opens" (fixed). Two new test faults, both dialogs measured without
  the panel they belong to: Part Studio's document pickers (Custom tables and Reflection are opened first now), Feature Studio's Import (Esc leaves it open as in
  live, behaviours.md 1953, so the test's toggle closed it). Clippy of pieces 1 to 3 was red (`page_badge` not imported): fixed by `repiece.sh`, last tree
  the same. After any later `refit.sh` check that pieces 1 to 3 still say `crate::page_badge` in ui/src/drawing.rs.
- red18 (ymini2, synced with both test fixes, red18.log) runs: drawing proof (PROOF old true/false, PROOF-END), clippy, eight crates, TIP-DONE, then design-even
  (EVEN lines), RED18-DONE. red19 (red19.log) after it: clippy of pieces 3, 2, 1. Its lines must be 0 before the landing.
- spark: ring3B builds since 06:09; then ring3A, cr3 (comparison), nx6 (pictures), all by themselves.

## 06:02 UTC 28 Dec: where things stand

- Tip to land: `agent/design-p1` `3dc0d5744a`, four pieces, all together; base `eb18df7234`; merges into main (27 commits on, none in UI crates) without a
  conflict. qa's hold is over (0.4.120 is tagged).
- Drawing's size test ("rows to right-click", red17): psui's `leave_panels` (main, 05:11) closes a tool's panel when the next one starts, so the panel whose rows
  the test had right-clicked is gone. No screen fault. The test now opens the sheet list itself (`toggle_sheets_panel`), whose rows do have a menu.
  Proof (both ways, `PROOF old true/false` lines) comes first in red18.
- red17 (ymini2) ends first: Part Studio and the rest, then clippy pieces 3, 2, 1. red18 starts by itself: proof, clippy, eight crates; ends RED18-DONE.
- spark: old app tests withdrawn. `design-apps3` waits for look's parked build (pid 2032596), then builds ring3B (tip) and ring3A (main eb18df7234), and replaces
  ringnx by ring3B; ends APP3-DONE. `design-cr3` (cr3.log) then compares Classic, six tickets, ends CR-DONE. `design-nx6` (nx6.log) after it: retakes
  nx31-01, small windows nx31-02-s, callouts and compare nx31-03, 125 % nx31-04-q, 100 % nx31-05-o. design-back: nx2nd, nx3rd, nx4th.
- (06:05) red18 goes on after TIP-DONE with agent/design-even as a patch: clippy and tests, lines "EXIT n even <crate>". The comparison is four tickets (cr3.sh);
  the first begins with nx31-00 (Insert Variable Studio, VS Configurations, tab manager, new app): check at 200 %, send to the lead.
- Lead: NO build or sync in `design-next` on spark after apps3 until both waiting picture tickets (1883331 gallery, 1866887 nxq2) are through.
  Land the four pieces as soon as red18's tip part and the comparison are clean; then design-switch, then design-even.
- Expected Classic differences only: Explode step's click-away, a drawing's sheet frame dimension, tabs overflowing the bar, the Release name's border
  (#cccccc again, ticket RELEASE-NAME-BORDER-CLASSIC: tick it after the landing). CLASSIC-BRANCH-NAME-CREAM stays open: Classic isn't changed.
- After the landing, stacked, each landed alone: `agent/design-switch` `2077b14402`, then `agent/design-even` `397320b30d` (step 5's points, Import's cards).
  Neither compiled yet.

## 05:48 UTC 28 Dec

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
