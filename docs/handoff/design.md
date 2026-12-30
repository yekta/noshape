# design: current state (2026-12-30 10:36 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
0.4.124 is cut at 17:00 UTC; what goes in must be queued by 13:00 UTC. The lead wants messages only for decisions, blockers, pictures, finished work.
- **Queued, waiting to land**: 63b0b2d903 (list button's icon), cf93b5abbc (design-foot: the gap above the tabs, d85ef6e4c3, and on it clip B:
  ground and planes under the tabs, the model ends in line with the panels), 5906376abf (six points, design-even). Landed: sha to the lead.
  Red: fix that first. If cf93b5abbc isn't in the queue at 10:00, run land.sh again from design-foot.
- **Click targets, the ten look faults, qa's three additions, the lead's two follow-ups**: worktree design-next, branch agent/design-lit-3 (13 files not
  committed). First run's pictures looked at at 200 %, their faults fixed. Second run: spark ticket 3796822 (~/tmp/design/lit2.sh, output lit2.out),
  the source is in ~/agents/design-rows/src-lit. On ymini2: feature-studio-ui's tests and clippy again (34 of 35 passed before the last fix).
  Then: look at the new pictures, squash (one/msg-lit.txt), rebase, queue (0.4.124 if by 13:00 UTC, else the next), pictures to the lead.
- **DRAWING-DIALOGS-ENGLISH**: all 826 translations written; `one/tr/apply.py <worktree> -` puts them, `i18n::word` (words with a place of their own) and
  the test (every text the drawing's dialogs paint is translated) into a worktree. Next: its own commit after the click targets, compile, test, land.
- **Once today's changes are on main**: one/main/base40.sh (all UI tests with New as the default) and one/main/aud40.sh (New against Classic for
  speed, with pics38's screens) on spark with main's source in ~/agents/design-next/src-main; both pids to the lead.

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
