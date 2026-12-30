# design: current state (2026-12-30 07:13 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
Order: the gap above the tabs, then the six points (both queued by 13:00 UTC for 0.4.124), then the click targets.
- **Gap above the tabs** (lead's brief /root/lead-scratch/relay/bottom-gap-1230, private picture): worktree design-foot, branch agent/design-foot,
  d4092c6900. Clean merge with main and psui's strip. Pictures sent to the lead (one/pfoot), waits for the lead's yes. Open: Classic comparison in
  spark 1338521 (~/tmp/one/cls-{1,2}-foot.log), last tests + file tab + Feature Studio pictures in 2321384 (footlast.out), red proof on ymini2
  (chk-red.tmp.sh). Then land.sh alone; tell psui the sha and the name `above_tabs`.
- **Six points**: worktree design-even, branch agent/design-rows, d7916287f6. Classic proven unchanged (1120820). Last tests + pictures in 1581192
  (pics65.out, nib/shots65). Green: land.sh without asking, send the count (59 through shared parts, 103 with a change in their screen, 65 on purpose),
  then the pictures at 200 %.
- **Click targets, the ten look faults, qa's three additions**: worktree design-next, branch agent/design-lit-3, 845ac2dcb1; written, nothing compiled
  yet. Ticket 2945982 set aside by the lead; 3173471, 3173489, 3173515 wait too. Any new ticket: pid to the lead.
- Asked the lead: DRAWING-DIALOGS-ENGLISH after the click targets, or later?

## 1. Landed 29 and 30 Dec
3f02304313, b4eec71682 (scratch-file guard), 41888bdf3b, 7e1e1bc5, e6a67c8e, 78719eb8, 542eb0bd16; the third change (section 5) too.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.
- Three Classic takes hit the script's own time limit on main too: tc114-helix-help, rel-obsolete, sketch-used-box-select-crossing.

## 5. The third change: agent/design-third-2 (worktree design-even), e1b036236f, 26 commits, land.sh running since 03:42
- Holds HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT (Classic too), DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW,
  HISTORY-FILTER-ARROW-TAKES-FOCUS, INSERT-STANDARD-BUTTON-OUT-OF-SIGHT, HISTORY-ROW-MIDDLE-IS-LINK, ASM-IMAGE-SEARCH-TALL and
  DRW-FILE-PICKER-UNDER-TABS, the lead's eight points, 15 buttons beside fields as high as the field (`measure_beside_fields` in ruler.rs), and ten
  small buttons that had square corners (found by one/square2.py: pane_push rounds only what has a radius already).
- Spark 3831579 green (03:39): clippy 0, app, tests of 4 crates (309, 35, 1615, 18), both proofs fail as they should; its pictures (one/p49) and the
  last steps of the three long Classic takes (one/last49) looked at, all right. Rebased cleanly onto main (e1b036236f, 26 commits), land.sh 03:42.
- Pictures of the five buttons rounded last come from 3173489 (scenes one/mk50.py, spark nib/shots50), new scenes, not tried yet.
Landed: `bash one/tick11.sh <sha>`, ASM-IMAGE-SEARCH-TALL with one/tick.py, `bash one/tland.sh "<msg>"`.
- Queued on spark by the lead's order, after qa's release recordings, each at most 40 minutes (in ~/tmp/design/nib, sources in
  /root/design-scratch/one): 3173471 base39.sh, the app's tests with New as the base (step 5, 13; base39.out, base39.log): two lists for the lead, real
  faults in New and tests that only expect Classic's sizes or colours, change nothing yet. 3173489 pics38.sh, compare, hole callout, print, PDF
  (shots38), then the optimised app. 3173515 aud38.sh, New against Classic by turns, five rounds or more, processor time (step 5, 14; aud38.out).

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

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- Some translations differ between tables as they do in Onshape itself (zh-TW Boolean, de Revolute, ja Pierce); left alone.

## To prove, then tick in docs/TICKETS.md
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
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
- /root/design-scratch cleaned (list: one/clean-1230.sh); kept one/nib28, one/ico, one/p34, one/p43, scripts and notes.
