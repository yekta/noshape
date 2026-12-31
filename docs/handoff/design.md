# design: current state (2026-12-31 18:57 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below), 31 Dec 18:57
The lead, 31 Dec: the switch stays off until the full run on spark is green (both parts), every line of 0b is closed or crossed out with a reason, and qa's run
shows no fault that only New has. Not in 0.4.126; wanted in 0.4.127 if the list is empty. Rebase agent/design-switch-new on main regularly.
- **On main**: translated texts (3c28375b); default tolerances (cf6a2863); eight small New look fixes (f096b94c70); Feature Studio search tests (805e3e197c). Lines for users are in
  /root/lead-scratch/notes/v0.4.126.draft.md.
- **Coded, no green run yet** (each green: `touch -c`, land, tick, line for users; don't edit a worktree while its run waits):

| Branch | Worktree | Head | Run | Log | Machine |
|---|---|---|---|---|---|
| agent/design-switchtests, six commits | design-fivefix | 87b8eb8857 | design-sgj green | one/land-switchtests.log | queued to land 16:19 (vibe2) |
| agent/design-charttest, the workflow charts' language test in a process of its own | design-charttest | 1fc4489936 | design-charta green | one/land-charttest.log | land.sh running; the sha it queues is in the log. A fault of the test, not of the app |
| agent/design-default, the look constant (false) | design-dialogs | 705c2bb072 | not run since the last mend | - | 814c73c5 was taken out of the queue (spawn_guard); this one stands on psui's 3ed1cca4 and is queued only when the lead says that has landed; holds the three start-ui tests base42 part 1 failed |
| agent/design-roles-next, the old colour table goes | design-rnext | 11ba924852 | design-rnxb green (the six take_player tests need tests/ui-parity, which that worktree leaves out) | one/rnx.log | lands last: rebase with one/takebase.py + one/br/swap.py, type-check again |
| agent/design-boxes, the dialogs' tick boxes as switches | design-boxes | 5140085af8 | boxes2 green | one/land-boxes.log | queued to land as 5140085a (vibe2; new checks wait for qa's build) |
| agent/design-words3, half-English texts in the other languages | design-words3 | 4bbffc6849 | design-words3b green | one/words3.log | queued right after design-charttest is (its own test reads the app's language too) |
| agent/design-errwords, 150 error messages, and the Callout dialog in live's German and Japanese (live2 hm1231-drw-look-deja) | design-errwords | 806061e38c | green | one/errw.log | queued to land (vibe2); holds design-words3 |
| agent/design-calloutprops, the Callout dialog's Part and BOM table property lists as live's, each with the callout's own part (DRW-CALLOUT-PROPERTY-LISTS) (two commits), and 159 more error messages translated (103, then 56 with names and numbers in them; closes MODEL-ERRORS-ENGLISH: what is left are internal codes and the sketch solver's own messages) | design-callout | 3a4de5e474 | design-callp | one/callp.log | ymini2, starts by itself after design-errw; stands on design-errwords, queued after it. Its docs/AGENT_API.md is made by the run: copy it back from the Mac and commit. Open: live's Appearance row (live2 hm1231-drw-calloutprops) |
| agent/design-switch-new, the tests with New on | design-switch | 38edc3b184 | design-swa green 16:39 (start-ui 44, scene 797, app-core 162, Preferences 21, theme 25, ui 82, clippy 0) | one/swa.log | done; line 6 of 0b now waits for base42 part 2 only |
| agent/design-pins, on design-default: the Part Studio's colour, size and behaviour tests and the hover matrix run in both looks | design-switch | see the branch | design-pinsa | one/pinsa.log | ymini (names in pins.tmp.names: 53 filters). Then hover_matrix on ymini in a ticket of its own, clippy (pins.tmp.sh) on ymini2 after design-callp |
| base42, every UI test with New as the default | (sources d7cab1fa62) | - | done, **part 2 red** | one/b42p2/part2.log | part 1: 1228 pass, 3 fail, mended in 705c2bb072. Part 2 (Part Studio): 1381 pass, 269 fail: 196 of the hover matrix, 73 others |
| base43, the 269 once more | the same | - | in spark's line (pid 1942463) | base43.out, one/base43/get.sh | a: all in Classic (the control); b: all in New at Classic's view size; c: 80 of them in New; d: ops' prefs |

- **The 269 failures (the lead's rule)**: only a test that checks Classic's own colours or sizes stays in Classic; what a click takes or what lights up runs in New too.
  Done on design-pins: 15 colour tests, 26 size tests, the chrome, dialogs, fields, list, measure and sketch tools matrices; the hover matrix reads its colours from
  the theme (`the_matrix_in_the_other_look`). One real fault found and mended there: a feature's rename field stood 5 px out of its row in New.
  Open until base43: about 20 behaviour tests (names: one/base43/some.txt) and the snaps row reach/arc-end/straight. One that passes at Classic's view size: make its
  click places follow the view. One that still fails: a ticket and a cure, or to psui (picks, panels) or skasm (sketch).
- **Switch tests**: when on main, tell qa (part F: "Same as system" follows the computer; an open menu follows the look).
- **The switch**: agent/design-switch-new (b568a12246), one line with its tests, on the old base; `python3 one/swnew.py <base commit>` makes it again on any base
  that holds the look constant. Never landed before the lead's word. Its line for users: /root/lead-scratch/notes/new-default.draft.md.
- **Colour table**: look's unlanded stack changes viewport.rs and analysis_tools.rs too: look rebases on ours. Whichever of this and the translations lands second has
  conflicts: take the other side, then one/br/swap.py. Later: reshoot four Classic scenes (drw-hole-callout-palette, rel-revision-history, analysis-curve-surface, analysis-reflection).
- **Own colour's limit**: exactly one of the eight automatic colours picked in a configured cell shows as the theme's in New.
- **Translations** landed: qa's gochk/words.sh and words.py once on spark with an app that holds 3c28375b (the green one is older), with the workflow charts in German and Japanese.
- **five.sh done** (spark, 10:47), every picture read at 200 % in light and dark, no fault: hole table in English, German, French, View properties, Where used, Publish
  custom features, Tabs, Import, Print setup, Edit default tolerances, Add custom tables, Variable Studio's configurations, a drawing dimension's field.
  The Appearance panel, shot here from a Part Studio with the green app 52a77f9601 (one/uns/apshots): no fault either.
- **psui's check on size tests** (parked/psui-ruler): read against main and my five branches (one/askless.py): no test of mine uses the ruler without asking for a look. Three
  use `run_alone` with sizes and no ruler, so they stay green: a_notes_custom_colours_are_the_users, nothing_covers_an_open_documents_view_after_a_switch,
  an_open_menu_turns_with_the_look (the last two switch the look themselves). To change when both are on main: `run_in_both_looks` and `in_classic` say
  `Some(OnlyTheVariable("classic"))`.
- **Dialogs' switches** (agent/design-boxes): Import, Workspace protection, Export, Export drawing, the DXF export, Create selection and Properties drew a tick box before its
  name in New; now the shared switch at the row's end, a dash when the parts differ. Classic keeps its boxes. To do after the run: pictures at 200 % (the orange edited corner in Properties).
  Preferences' pages still have boxes before the names: PREFERENCES-PAGE-SWITCHES (look).
- **Landing order**: all five fit today's main. Between them agent/design-roles-next has conflicts with design-words (4 files), design-switchtests (2) and
  design-default (3): it lands last, or is rebased with one/takebase.py + one/br/swap.py. The translated-text test runs here without a build: one/i18chk/run.sh <worktree>.
- **Step list's other lines**: 12 (Classic's own numbers) waits until after the switch (lead, 31 Dec): Classic stays until the user or the lead says otherwise.

## 0b. What still blocks New as the default (against main, 31 Dec)
Open: 2, 4, 5, 6, 9, 11, 12. Crossed out: done. Every line has a ticket in docs/TICKETS.md (section "design 12-31").
| # | What | Who | Ticket | Proves it done |
|---|---|---|---|---|
| 1 | ~~The BOM's top row is cut at the panel's narrowest~~ | done (psui) | ASM-BOM-TOP-ROW-CUT-NEW-LOOK (ticked) | on two lines where it doesn't fit, as live |
| 2 | ~~Edit appearance: changing only the transparency stores the theme's part colour in the document~~ | done (4a95698ff7) | NEW-DEFAULT-APPEARANCE-STORES-THEME (ticked) | |
| 3 | ~~qa's last two lines: the Face tab of Mass properties, a hidden part's tooltip~~ | done (cf6a2863) | NEW-DEFAULT-QA-TWO-LINES (ticked) | |
| 4 | Step line 10, the old colour table | design | NEW-DEFAULT-OLD-COLOURS | rnxb green; **landed**; the pictures before and after are compared |
| 5 | Step line 11, looks typed into the code | design | NEW-DEFAULT-STYLE-GUARD-EMPTY | the same branch as line 4; on main |
| 6 | Step line 13, every UI test with New as the default | design | NEW-DEFAULT-UI-TESTS | part 1 done; part 2 red (269), sorted in section 0; done when design-pins is on main and a full spark run is green |
| 7 | ~~Step line 14, New no slower than Classic~~ | done | NEW-DEFAULT-SPEED (ticked) | |
| 8 | ~~Whole windows at 100 %, 125 % and 1280 x 720~~ | done | NEW-DEFAULT-WINDOW-SIZES (ticked) | |
| 9 | Compare's result, print and the file previews | design | NEW-DEFAULT-UNSEEN-SCREENS | tests green; **87b8eb88 landed**, then the five changed scenes looked at once more with the next green app (needs no ticket) |
| 10 | ~~The hole callout and a drawing's two panels side by side~~ | done (psui) | NEW-DEFAULT-HOLE-CALLOUT-STACK (ticked) | |
| 11 | qa's whole-app check, parts B to I (docs/handoff/qa.md) | qa | NEW-DEFAULT-WHOLE-APP-CHECK | **qa's light and dark runs on spark**; 8 new differences from the light run are with qa for sorting, those that are looks come to me; then qa's line per part |
| 12 | The default itself: one constant, `noshape_theme::NEW_BY_DEFAULT` | design | NEW-DEFAULT-SWITCH | **705c2bb072 landed**, agent/design-switch-new made again on that main, lines 2, 4, 5, 6, 9, 11 closed, the lead's word |
Doesn't block: the panels' widths by hand (VARIABLE-STUDIO-PANEL-RESIZE and its neighbours, psui) are in both looks.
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
