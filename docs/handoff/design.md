# design: current state (2026-12-30 14:54 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
The lead wants messages only for blockers, pictures where something visible changed, and "queued". No reply needed otherwise.
- **Switches at their rows' ends** (own change): queued to land as 698e3bea8a (0.4.125); the lead watches. A red land comes first.
- **Click targets**: worktree design-next, branch agent/design-lit-3, 0319ec3db5: one squashed commit on the switches,
  with the lead's assembly panel points. The type check over all crates passed (14:51). Queued on spark, in this order:
  2503237 (lit6.sh, restarted by the lead behind qa's timing -> ~/tmp/design/lit6.out, "DONE-LIT6"; type check, tests, clippy, app), then 2243078 (litp/litp.sh -> litp.out, "DONE-LITP";
  pictures in litp/shots; it refuses an app of another source: litp/commit.sums). Then 2513431 (one/litq/litq.sh -> litq.out,
  "DONE-LITQ"; pictures of 36 changed places litp has no scene for, litq/shots). Source folder: agents/design-rows/src-lit, read when lit6 starts.
  No scene at all: notifications, updates, input propagation in a Variable Studio, note colour list, material library's own tab with rows, failed export text.
  On top in the same branch: b64a5169ab (Feature Studio's size tests), dbd1c8066d (Height typed in), e68aeeac2b (tolerance search list).
  ymini2, unit design-fsn-142710, log one/fsn.run.log: clippy of the whole workspace and the tests of the first two; the third needs its own run
  after it (dtol.tmp.sh in design-next: part-studio-ui `default_tolerances`, the panels' size test); the first run's clippy also holds e68aeeac2b's files. Then: faults fixed (the `UNLIT` eprintln! in ui-test-support/src/ruler.rs goes), every picture looked at at 200 %,
  sent to the lead (assembly panel light and dark, each changed place, a list of changed places without a scene) and only after that land.sh.
  Tell look and qa (names "Edges", "Select a DWT").
- **Height in the assembly's Configurations box** (ASM-CONFIG-VARIABLE-NOT-TYPED): coded (dbd1c8066d); live says it is typed, right-aligned, in the
  panel's order. Not landed before live's second answer (Enter, Tab, Escape, no number, out of range, Undo).
- **Select default tolerances**: search list coded (e68aeeac2b, DEFAULT-TOLERANCES-SEARCH-LIST). The tabs (DEFAULT-TOLERANCES-TABS-EMPTY) wait for
  live: what a picked Variable Studio does (REQUESTS.md 12-30).
- **DRAWING-DIALOGS-ENGLISH**: landed (b3a1f09508), qa told.
- **After the click targets are on main**: rsync main to spark ~/agents/design-next/src-main, then two tickets, both pids to the lead:
  one/main/base41.sh (all UI tests with New as the default, pics38's and scenes50's screens) and one/main/aud40.sh (New against Classic for speed).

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
