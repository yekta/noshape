# design: current state (2026-12-31 06:45 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
What the lead wants from me: any fault that only the New look has; everything else goes here.
- **Default tolerances** are on main (cf6a2863, 31 Dec 06:10); tickets DEFAULT-TOLERANCES-TABS-EMPTY, ASM-ADD-INPUT-ARROW-NO-NAME and
  NEW-DEFAULT-QA-TWO-LINES ticked, qa and live2 told. HOLE-TABLE-PRECISION-GERMAN stays open until five.sh's German and French pictures are looked at.
- **Eight small New look fixes** (two from the lead, six of mine): worktree and branch design-fivefix, rebased on cf6a2863, head c80adc0642, queued 06:21 as c80adc06 on the land queue, a commit and
  a test each: a right panel's name over its texts; the tolerance editor's Preview heading in line; Where used's "Results:"; Publish dialog's texts;
  View properties' Reference badge; a sixth: the Appearance panel's tabs and rows stood 8 px further in than another panel's tables.
  Seventh and eighth, seen in the pictures of base41: Print setup's "?" stands in the card's corner; a sketch dimension's value and the search text of
  three lists stand in the middle of their boxes.
  Tests: unit design-sfc on ymini2, one/sfc.log: all green.
  Pictures: one/five/five.sh is on spark (~/tmp/design/five, source ~/agents/design-rows/src-five): queued, pid 549232, five.out; hole table in English, German, French and the five places, light and dark.
- **Feature Studio search tests** landed (805e3e197c); worktrees design-fst and design-gap are gone.
- **qa's New-look-only list** (/root/qa-scratch/newlook/whole/maine6575cd4b-light/results.txt, 36 lines): 34 settled, 2 fixed on main and waiting for qa's own replay (after 0.4.125).
  Fixed on main since: ver-merge-version, doc-copy-version, ver-open-version-tab-missing, ver-view-version-properties (5e49f679bd), ver-filter-reset
  (3123360850). No fault of New: camera-menu-tangent-edges-removed, variable-table-row-filter. The rest: a fixed point meets another row, the resting
  pointer, or the look on purpose.
  The two: mass-properties-face-tab (09ee3bf216, test 46bbf5d345) and asm-hover-hidden-instance-row (test 4f6d97e098), green in Classic, light and dark.
- **qa's four new differences of 30 Dec 23:37**: none is a fault to fix.
  overlap-two-parts-menu-rows and appearance-two-parts-blue s3: New's menu rows are higher, so the menu is pushed over the pointer and lights that row, live's
  rule (os_menu.rs `hover_at`). appearance-two-parts-blue s4-5: Edit appearance shows the theme's own part colour, on purpose (look, 815ff886e4).
  drw-gtol-type-list: a fixed point meets another row. asm418-fixed-row-menu-unfix: the fixed mark lies under the pointer, its tooltip is right.
  For look: with the theme's part colours, changing only the transparency stores that colour in the document (appearance.rs:282, 306, `apply_appearance`),
  so the file depends on the look; `ConfiguredCell` (:297) shows the raw colour instead of `part_color`.
- **Step list 10 and 11, colours and sizes typed into the code**: worktree design-roles, branch agent/design-roles, five commits on d5be4fc7b8, not landed.
  84d1f38a20: `Palette`, `p()` and `[bridge]` are gone, every screen uses roles (`noshape_ui::role`). 55 colours x 6 themes compared: equal, but
  accent_hover, which only Classic paints. Made by two scripts: on a newer main `git checkout -q -- crates docs`, one/br/tokens.py, one/br/swap.py, then
  DESIGN.md's Bridge line. 046f8d6045: a wrong colour in a user's theme is reported once. 1baeafa7aa (app-core) and f4a0bd355d (part-studio-ui): the last
  typed-in looks are tokens (`[analysis]`, `view3d.axis.x-letter`...), with the values `[bridge-hex]` gave them in each theme; the guard has no allowance left.
  e85169ef1d: Dihedral's cross at full strength in New.
  dbrd (Mac, 31 Dec): all green, head fa74722960; the 4 take_player failures are recordings a sparse worktree lacks. Older: dbra: clippy of 14 crates and the small crates' tests green. dbrb 03:12: all green but 4 take_player tests, whose recordings a sparse worktree lacks. dbrc built stale sources; dbrd (one/dbrd.log, ymini)
  runs next (the same 4 will fail): theme with UPDATE_DOCS (copy ymini:~/noshape-host/agents/design-roles/THEMES.new.md to docs/THEMES.md, commit), clippy, app-core, part-studio-ui.
  br2 on spark (pid 3448199, br2.out): 30 scenes before and after (six of them the analysis tools), compared by same.py; then New at 100 %,
  125 % and 1280 x 720, then 11 print, file and Compare scenes. It takes the branch's head (src-br2) once spark ~/tmp/design/brp/after2.sums exists: when dbrd is
  green, `mv after2.sums.wait after2.sums` there; else it takes 84d1f38a20. Only Dihedral's cross may differ, in light and dark.
  Rebased on the newest code: branch agent/design-roles-next, head e7e5254855, on fivefix c80adc0642 (five conflicts, solved by one/br/swap.py); the old head is tag
  design-roles-prerebase. Check runs: unit design-dbre on ymini (dbre.tmp.sh, one/dbre.log). Lands after fivefix, dbre and br2.
  look's unlanded stack changes viewport.rs and analysis_tools.rs too: look rebases on ours and keeps our lines.
- **Step list's other lines**: 12 (Classic's own numbers) moved to "after the switch" (lead, 31 Dec): Classic stays until the user or the lead says otherwise; 13 = base42; 14 = aud40.
- **Two more tests of the switch** (qa's part F): branch agent/design-switchtests in worktree design-fivefix, on c80adc0642, not committed: "Same as system" turns with the
  computer (vendor/gpui-pre: `simulate_system_appearance`), an open menu turns with the look. Unit design-sgb runs them on ymini2 after defd (sga.tmp.sh, one/sgb.log). Green: commit, land after fivefix.
- **New as the default**: branch agent/design-default (worktree design-dialogs, on cbb4cf0ba1, not committed yet): one constant, `noshape_theme::NEW_BY_DEFAULT`
  (false), decides the default everywhere. base41 ran the UI tests with NOSHAPE_THEME=light for the whole process: 214 failures, mostly not real (the
  variable makes `run_in_each_theme` tests take themselves for child runs; 144 of the 214 only met the poisoned PAINTED lock). Never repeat it that way.
  Tests of Classic's own looks ask for it with `in_classic(module, test, set_dark)` (before `gpu_pointer()`), so they pass with either default; edited, not compiled yet.
  One real fault of New came out: the tip of a version's cut name, unfolded over the name, stood 3 px too low (app-core ui.rs PlacedTooltip); fixed there.
  defa (06:01): every touched crate green in Classic. With New: history, Feature Studio and app green; the other failures are looked at one by one:
  Classic's own literals (31 of the scene crate's, some of the drawing and assembly ones), now asked for in Classic, and one real fault of New: the Note panel
  counted one row for the flag, New has two, so it opened half under the toolbar (drawing_ui.rs `flag_rows`, its test runs in both looks now). A
  reference's card touched the row's fill: 4 px between them in New. New's low Measure panel does scroll; the test measured the wrong thing.
  A Classic saved without `lookPicked` counts as never picked, in the app and in ops (tests in theming_tests.rs).
  defc (06:30) stopped on one compile error of mine (a second `switch_row`, now `switch_row_height`); no test ran.
  Running: unit design-defd on ymini2 (defd.tmp.sh, one/defd.log): clippy, then with the constant true, then false. Green: commit (never with it true),
  one/base42/send.sh, then one/base42/base42.sh 1 and 2 on spark, a ticket each.
  base41's pictures (light and dark) are looked at: only the seventh and eighth fix above came out of them.
- **aud40** done (31 Dec 06:12, 7 rounds, slot held alone, load 0.7 to 2.2 of 10 cores with its own app): no action slower beyond the spread. CPU of the whole run:
  Part Studio 472 ms Classic, 481 New; assembly 245 and 238. Step 65 failed in New only because the row was scrolled out of view: UI-AUDIT-ROLLBACK-DRAG-MISSES (psui).

## 0b. What still blocks New as the default (against main, 31 Dec)
Every line has a ticket in docs/TICKETS.md (section "design 12-31").
| # | What | Who | Ticket | Proves it done |
|---|---|---|---|---|
| 1 | P2: the BOM's top row is cut at the panel's narrowest | psui | ASM-BOM-TOP-ROW-CUT-NEW-LOOK | the ticket ticked, with a picture at the narrowest width (coded in psui-dragpanels, psui's next landing) |
| 2 | Edit appearance: changing only the transparency stores the theme's part colour in the document, so the file depends on the look (appearance.rs:282, 306, `ConfiguredCell` :297) | look | NEW-DEFAULT-APPEARANCE-STORES-THEME | a test: only the transparency changed in New, light and dark, stores the same as in Classic (asked look 31 Dec 06:45, with a way to do it; I take it if look has no room) |
| 3 | qa's last two lines: the Face tab of Mass properties, the tooltip of a hidden part's row | done (cf6a2863) | NEW-DEFAULT-QA-TWO-LINES (ticked) | qa's own replay in the three looks, after 0.4.125 |
| 4 | Step line 10, the old colour table | design | NEW-DEFAULT-OLD-COLOURS | dbrb and dbrc green; br2: before and after the same pixel for pixel in Classic, light and dark; on main |
| 5 | Step line 11, looks typed into the code | design | NEW-DEFAULT-STYLE-GUARD-EMPTY | style_guard.txt has no allowance left (done in agent/design-roles, dbrc checks it); on main |
| 6 | Step line 13, every UI test with New as the default | design | NEW-DEFAULT-UI-TESTS | base42 (base41's way of asking for New was wrong): no failure without a reason; each fault joins this table (edited tests: run defd on ymini2 first, then base42) |
| 7 | Step line 14, New no slower than Classic | done | NEW-DEFAULT-SPEED (ticked) | aud40, 7 rounds: no action slower beyond the spread |
| 8 | Whole windows at 100 %, 125 % and 1280 x 720 | design | NEW-DEFAULT-WINDOW-SIZES | br2's pictures read at 200 %, no cut or overlapping text |
| 9 | Compare's result, print and the file previews: never looked at in New (there are no publications in the app) | design | NEW-DEFAULT-UNSEEN-SCREENS | 11 scenes, light and dark, at the end of run br2 (queued on spark), read at 200 % |
| 10 | The hole callout and a drawing's two panels side by side | psui | NEW-DEFAULT-HOLE-CALLOUT-STACK | a picture of each in New, light and dark (coded in psui-callfont, psui's second landing) |
| 11 | qa's whole-app check, parts B to I (docs/handoff/qa.md "Before New becomes the default") | qa | NEW-DEFAULT-WHOLE-APP-CHECK | qa's line per part: no difference left that only New has (qa 31 Dec: A runs, its 36 lines are the ones settled above; B to E and I not started; F partly, G partly; H lacks opening and orbit, qa runs them on ymini2) |
| 12 | The default itself: one constant, `noshape_theme::NEW_BY_DEFAULT` (agent/design-default), with a test that an old settings file keeps Classic if it was picked | design | NEW-DEFAULT-SWITCH | the lead or the user says when (its tests are written: fresh profile, Classic picked, Classic without its mark, New without it, picked on the page or by an agent) |
Doesn't block: the panels' widths by hand (VARIABLE-STUDIO-PANEL-RESIZE and its neighbours, psui) and DEFAULT-TOLERANCES-TABS-EMPTY (design) are in both looks.
The step list (/root/lead-scratch/design/step5-list.md) was read line by line against main on 31 Dec: 1 to 9, 8a to 8d and 15 are done, with commits.

## 1. Landed 29 and 30 Dec
3f02304313, b4eec71682 (scratch-file guard), 41888bdf3b, 7e1e1bc5, e6a67c8e, 78719eb8, 542eb0bd16; the third change too.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.
- Three Classic takes hit the script's own time limit on main too: tc114-helix-help, rel-obsolete, sketch-used-box-select-crossing.

## 6. The next branch: agent/design-lit-2 (worktree design-next), HEAD of the branch, on design-third-2, lands after the third change as its own change
- What takes a click lights up as a whole in New (`answering`, `answering_with`, `check_button`, `swatch_button`, `pane_toggle`, `underlined_words` in
  crates/ui); the size tests' ruler refuses a clickable row or word that doesn't (`note_unlit`; `standing` = what is chosen already). Classic unchanged.
- When it lands tell look (79032dce): look then lights its own rows and links with `fold_title`, `word_button`, `link_words`.
- IMPORT-DIALOG-CHECKBOXES-HIGH: check boxes centred on their first line (`check_lines`), every dialog with such rows; tick when landed.
- From reading compare, hole callout, print and PDF: compare's names, fields and lit rows on the list's lines (`compare_side`, `lined_row`), the PDF
  list's page frame rounded (`viewer_page`). Look at them once in New on this branch's app (pics38 shows the state before).
- Click targets under 20 px (lead's ruling 21:09, points 1-6): done in dd403ecdc3, New only: a reference's whole row ticks it (Reference manager, rows
  48 high), split arrows 20 wide (split tools 2 px wider), thin scroll bar in Sheet metal and Standard content, the red error sign 20 px; `quiet_arrow`,
  `quiet_sign`, `picture_row` in crates/ui. The size test refuses a drawn click target under 20 px, exceptions by name (`MAY_BE_TINY` in ruler.rs).
- Pictures: 2945982 also builds nib/noshape-lit now; then queue pics37.sh (mk37.py, nib/shots37: lit-*, tiny-*, std-x, std-low).
- Mac clippy of its 12 crates is clean. Tests on ymini2, one ticket at a time: m2t.sh (nine small crates, then part-studio-ui, drawing-ui + assembly-ui, the app). Spark 2945982 (lit36.sh, ~/tmp/design/lit36.out). Every row the tests name gets fixed, no exceptions.
- Also in it (lead 23:19): a failed export says why in our words (export_store.rs `reason` and `cause`, nine languages, test in export_feel_tests.rs). Release notes: /root/design-scratch/one/notes-lit.txt.
- Pictures from now on fill the 3840 screen: wide.py (called by pic2.sh and pics46.sh) sets the window to 1920.

- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot --status` shows the queue; any other option (`--help`) takes a place in it as a job.

## To tell the lead with the next report
- Some translations differ between tables as they do in Onshape itself (zh-TW Boolean, de Revolute, ja Pierce); left alone.

## To prove, then tick in docs/TICKETS.md
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Later
- Classic stays for whoever picked it, until the user or the lead says otherwise. Only then: the Classic branches go by script, per crate, with New compared pixel for pixel; `[bridge-hex]` goes with them.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.

## 30 Dec 03:12, section 6 now
- The size test has a rule for icon buttons with square corners (`measure_square`), not compiled yet. src-a on spark is 3ce99dca1c (a compile error in drawing_export.rs fixed 03:42);
  the Mac checks every crate, then runs the small ones' tests (lit-check.log, lit-crates.log).
- Also in it: the sample revision list's banner, an export rule's message in red, export errors' texts with tests in every language (export_store.rs),
  printing and the themes folder (Preferences > Theming; look told) say why in our words, the Theming page's texts in every language,
  the test nothing_beside_an_open_dialog_answers_the_pointer (fails: ticket, check v0.4.122, tell the lead at once if a click gets through too).
- ymini2: 15 crates type-checked, ui 79 and ui-test-support 19 tests green (02:51, before the last three commits). Now seven small crates
  (../lit-crates.log), then part-studio-ui new_look_tests, drawing-ui + assembly-ui, the app, dialogs_feel_tests ap-own-*, the mixer.
- Its "WIP design:" commits need proper messages before landing; drop the commits it shares with the third change when rebasing.
- Theme export: there is none anywhere in the app. DRAWING-DIALOGS-ENGLISH (P2) filed: about 800 drawing texts have no translation.
- /root/design-scratch cleaned (list: one/clean-1230.sh); kept one/ico, scripts and notes; 31 Dec: 19 more picture sets gone, 363 MB left.
