# design: current state (2026-12-31 07:28 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
What the lead wants from me: any fault that only the New look has; everything else goes here.
- **On main**: default tolerances (cf6a2863); eight small New look fixes (f096b94c70); Feature Studio search tests (805e3e197c). Lines for users are in
  /root/lead-scratch/notes/v0.4.126.draft.md.
- **Branch agent/design-switchtests** (worktree design-fivefix, on f096b94c70, not landed), a commit and tests each: "Same as system" follows the computer and
  an open menu follows the look (qa's part F: tell qa when on main); then what the 11 unseen screens showed, all New only: a Feature Studio's code sheet
  had square corners; Only show differences in Compare is a switch at the row's end; a compared checkbox too; a table file's texts keep their inset, a
  JSON file's lines their room and the number colour. Run: unit design-sgd on ymini2 (sga.tmp.sh, one/sgd.log). Green: land.
  All 11 screens were looked at in light and dark at 200 % with the green app (one/uns/shots); nothing else came out.
- **New as the default**: branch agent/design-default (worktree design-dialogs, on cbb4cf0ba1, not committed yet): one constant, `noshape_theme::NEW_BY_DEFAULT`
  (false). Tests of Classic's own looks ask for it with `in_classic(module, test, set_dark)`. Two real faults of New fixed there: a cut name's unfolded tip
  stood 3 px low; the Note panel opened half under the toolbar. defd (one/defd.log), with the constant true: five tests failed, four of Classic's own sizes
  and one that read a cached view, all fixed; defe left one (the Measure panel's scrolling test read a cached view), fixed; unit design-deff (one/deff.log) reruns it.
  Green: one/cm42.sh (four commits, never with it true), one/swnew.py agent/design-default (makes branch agent/design-switch-new, the one-line switch with its
  tests; never landed before the lead's word), one/base42/send.sh, base42.sh 1 and 2 on spark, a ticket each. Never run the UI tests with NOSHAPE_THEME=light
  for the whole process (base41: 214 false failures). The switch's line for users: /root/lead-scratch/notes/new-default.draft.md.
- **Step list 10 and 11, colours and sizes typed into the code**: branch agent/design-roles-next (worktree design-rnext), head 593cc3bb20, six commits on
  e4a4601eca. The old colour table is gone, every screen uses roles, the guard has no allowance left; Dihedral's cross is at full strength in New.
  br2 (spark, 472 pictures before and after) showed one mistake: four gaps in the analysis panels were 1 px too wide in Classic, because gap_1 and gap_2 follow
  the text size (3.5 and 7 px, not 4 and 8); fixed with `room(3.5)` and `room(7.)`. Everything else only differs where it should.
  Run on the rebased branch: unit design-rnx on ymini (rnx.tmp.sh, one/rnx.log), after task A. Green: land.
  look's unlanded stack changes viewport.rs and analysis_tools.rs too: look rebases on ours and keeps our lines.
- **Translations**: branch agent/design-words (worktree design-words): the sheet size names' words, 1040 texts of all windows with none missing, and the test
  crates/app/tests/i18n_literals.rs that fails for a visible text without a translation. Run: unit design-words on ymini2 (one/words.log). Then qa's
  gochk/words.sh and words.py once on spark.
- **A colour a configuration sets** (NEW-DEFAULT-APPEARANCE-STORES-THEME): agent/design-owncolour (worktree design-roles), unit design-owna on ymini. Limit: exactly
  one of the eight automatic colours picked in a configured cell shows as the theme's in New.
- **five.sh** on spark (pid 549232, five.out): the hole table in English, German, French (then tick HOLE-TABLE-PRECISION-GERMAN) and the eight fixes, light and dark.
- **qa's New-look-only list**: 36 lines, all settled; seven replays after 0.4.125, then its other parts.
- **Step list's other lines**: 12 (Classic's own numbers) waits until after the switch (lead, 31 Dec): Classic stays until the user or the lead says otherwise.

## 0b. What still blocks New as the default (against main, 31 Dec)
Every line has a ticket in docs/TICKETS.md (section "design 12-31").
| # | What | Who | Ticket | Proves it done |
|---|---|---|---|---|
| 1 | P2: the BOM's top row is cut at the panel's narrowest | psui | ASM-BOM-TOP-ROW-CUT-NEW-LOOK | the ticket ticked, with a picture at the narrowest width (coded in psui-dragpanels, psui's next landing) |
| 2 | Edit appearance: changing only the transparency stores the theme's part colour in the document, so the file depends on the look (appearance.rs:282, 306, `ConfiguredCell` :297) | design | NEW-DEFAULT-APPEARANCE-STORES-THEME | a test: only the transparency changed in New, light and dark, stores the same as in Classic (asked look 31 Dec 06:45, with a way to do it; I take it if look has no room) |
| 3 | qa's last two lines: the Face tab of Mass properties, the tooltip of a hidden part's row | done (cf6a2863) | NEW-DEFAULT-QA-TWO-LINES (ticked) | qa's own replay in the three looks, after 0.4.125 |
| 4 | Step line 10, the old colour table | design | NEW-DEFAULT-OLD-COLOURS | dbre green; br2: before and after the same pixel for pixel in Classic, light and dark; on main |
| 5 | Step line 11, looks typed into the code | design | NEW-DEFAULT-STYLE-GUARD-EMPTY | style_guard.txt has no allowance left (done in agent/design-roles-next, dbre green); on main |
| 6 | Step line 13, every UI test with New as the default | design | NEW-DEFAULT-UI-TESTS | base42 (base41's way of asking for New was wrong): no failure without a reason; each fault joins this table (edited tests: run defd on ymini2 first, then base42) |
| 7 | Step line 14, New no slower than Classic | done | NEW-DEFAULT-SPEED (ticked) | aud40, 7 rounds: no action slower beyond the spread |
| 8 | Whole windows at 100 %, 125 % and 1280 x 720 | done | NEW-DEFAULT-WINDOW-SIZES (ticked) | drawing, Release and Configurations read at 200 % on 31 Dec: nothing cut, nothing overlaps |
| 9 | Compare's result, print and the file previews: never looked at in New (there are no publications in the app) | design | NEW-DEFAULT-UNSEEN-SCREENS | read at 200 % in light and dark on 31 Dec, five faults, all fixed in agent/design-switchtests; on main, then a look at the same scenes |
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
