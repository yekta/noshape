# design: current state (2026-12-31 21:51 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below), 31 Dec 21:51
The lead, 31 Dec: the switch stays off until the full run on spark is green (both parts), every line of 0b is closed or crossed out with a reason, and qa's run
shows no fault that only New has. Not in 0.4.126; wanted in 0.4.127 if the list is empty. Rebase agent/design-switch-new on main regularly.
- **On main** (31 Dec): the dialogs' switches (e89a8b68), translated texts (3c28375b), default tolerances (cf6a2863), eight small New look fixes (f096b94c70), Feature Studio search tests (805e3e197c), 150 error messages (aedb2fd7), the charts' language test, the look constant NEW_BY_DEFAULT = false with the start screen's tests (0c5c5615f7: f914ad093b, 117bac9101 and two more), and the switch tests with Compare's, the previews' and the code sheet's fixes (dce96f44c1: 030bfecace, 9800aa7b4f, 4ece0dc1d2, 9f699cc304, 08eed7d9cd). Lines for users are in
  /root/lead-scratch/notes/v0.4.127.draft.md.
- **Coded, no green run yet** (each green: `touch -c`, land, tick, line for users; don't edit a worktree while its run waits):

| Branch | Worktree | Head | Run | Log | Machine |
|---|---|---|---|---|---|
| agent/design-roles-next: the old colour table goes, and the last looks typed into the code (0b 4, 5) | design-rnext | 1192d47eb4 on main ebeff11a70; style and spawn guards green | not compiled since the rebase: rnxc.tmp.sh first in line on ymini2 (design-rnxc) | one/rnxc.log | **lands as soon as rnxc is green** (lead) |
| agent/design-calloutprops, the Callout dialog's Part and BOM table property lists as live's (DRW-CALLOUT-PROPERTY-LISTS), and 159 more error messages translated (closes MODEL-ERRORS-ENGLISH) | none | e42eadfb | green (design-callp2: ops 73, clippy 0) | one/callp2.log | **queued** 21:02 |
| agent/design-listcure, a feature list made taller in one go (a maximised window) shows its last rows at once, in both looks | none | 2020adf0 | its test runs in the land queue, in both looks; design-pinsc shows it fails without the cure | one/land-lc.log | **queued** 21:17, on its own (lead) |
| agent/design-prefswitch, the settings pages' tick boxes are switches at the line's end in New (Preferences, Company settings, Workspace protection, agent setup; look's commit plus custom properties' three targets; PREFERENCES-PAGE-SWITCHES) | design-callout | 6f7545f4f4 on main fb2c1373a8; both guards green | not compiled: design-prefsw waits on ymini2 behind rnxc (clippy of ui, preferences-ui, release-ui, app; the first three's tests) | one/prefsw-mac.log | then land, tell look to rebase, pictures of every page (scenes dsw-*, ver-protection-enable) in light and dark, Classic unchanged |
| agent/design-switch-new, New on by default | none (one/swnew.py makes it) | 873c747f9c, on main aea661a189 | its old base green 16:39 (one/swa.log) | - | not landed before the lead's word |
| agent/design-pins, on top of design-roles-next: the Part Studio's tests, the hover matrix and the 16 click tests run in both looks; the 6 test faults mended; four small New look cures from the dialogs' pictures; one shared test makes each long list taller (features, parts, variables, history, documents, selected documents) | design-switch | 0436cdedce; both guards green | design-pinsc waits on ymini and holds this source: every changed test, clippy of the four crates, then each test once more with what it checks broken (`BREAK` lines: every one must read FAILED) | one/pinsc.log | lands after design-roles-next |
| base42, every UI test with New as the default | (sources d7cab1fa62) | - | done, **part 2 red** | one/b42p2/part2.log | part 1: 1228 pass, 3 fail, mended in 705c2bb072. Part 2 (Part Studio): 1381 pass, 269 fail: 196 of the hover matrix, 73 others |
| base43, the Part Studio crate on spark, now with design-pins' commit and New on | ~/agents/design-rows/src-44 | 483306bbfa | in spark's line (pid 1942463), behind qa's release runs. The failures again in New, in Classic and in New at Classic's view size; then ops' prefs. If the source doesn't compile it runs the old version | base43.out, one/base43/get.sh | answers line 6's Part Studio half |

- **The 269 failures (the lead's rule)**: only a test that checks Classic's own colours or sizes stays in Classic; what a click takes or what lights up runs in New too.
  Done on design-pins: 15 colour tests, 26 size tests, the chrome, dialogs, fields, list, measure and sketch tools matrices; the hover matrix reads its colours from
  the theme (`the_matrix_in_the_other_look`). One real fault found and mended there: a feature's rename field stood 5 px out of its row in New.
  The 16 behaviour tests (open.tmp.names in design-switch) run in both looks at Classic's view size. The proof the lead asked for is in the same run: break.tmp.py puts a
  switchable fault behind each changed test (breaks.tmp.list), and the test must then fail in both looks.
- **The switch**: agent/design-switch-new (873c747f9c), one line with its tests, on today's main; `python3 one/swnew.py <base commit>` makes it again on any base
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
- **Dialogs' switches** (landed e89a8b68): Import, Workspace protection, Export, Export drawing, the DXF export, Create selection and Properties drew a tick box before its
  name in New; now the shared switch at the row's end, a dash when the parts differ. Classic keeps its boxes. Every picture read at 200 % in light and dark; four small
  faults mended on design-pins: the Properties item touched the line above, the edited corner touched a switch's name, Create selection's line was short, the Export
  notes stood 8 px left of the names. Look at those four again with the next green app that holds them.
- **Landing order**: design-calloutprops and design-listcure on their own; design-roles-next; design-pins last (on top of it).
  After a rebase with conflicts: one/takebase.py, then one/br/swap.py.
- **Lists that build only the rows in view** (lead, 31 Dec): only the feature list kept the last frame's height without drawing again. Versions and history, the variable
  table, the start screen's documents and its selection panel measure as they are painted and draw again; assembly instances and Compare's code are GPUI's own lists, which measure
  in the same frame; the BOM and the parts list build every row. A smaller window builds too many rows for a frame, which shows nothing wrong. What makes the
  feature list taller sets it off: the window, the parts list below it closed or dragged down. All are cured by the one change.
- **Step list's other lines**: 12 (Classic's own numbers) waits until after the switch (lead, 31 Dec): Classic stays until the user or the lead says otherwise.

## 0b. What still blocks New as the default (against main, 31 Dec 21:51)
**Left: 4 and 5 (one branch), 6, 11, and the switch itself.** Seven of twelve are closed. Every line has a ticket in docs/TICKETS.md (section "design 12-31").

| # | What | State | What closes it |
|---|---|---|---|
| 1 | ~~The BOM's top row is cut at the panel's narrowest~~ | closed (psui): on two lines where it doesn't fit, as live | |
| 2 | ~~Edit appearance: changing only the transparency stores the theme's part colour~~ | closed: 4a95698ff7 on main | |
| 3 | ~~qa's two lines: Mass properties' Face tab, a hidden part's tooltip~~ | closed: cf6a2863 on main | |
| 4 | **The old colour table** (NEW-DEFAULT-OLD-COLOURS) | coded: gone on agent/design-roles-next, both guards green | rnxc (type check, ymini2) green, then landed |
| 5 | **Looks typed into the code** (NEW-DEFAULT-STYLE-GUARD-EMPTY) | coded: the style guard's list is empty on the same branch | with line 4 |
| 6 | **Every UI test with New as the default** (NEW-DEFAULT-UI-TESTS) | part 1 of 2: 1228 pass, its 3 failures mended on main. Part 2 (Part Studio): 1381 pass, 269 fail, no fault of New among those sorted but two, both mended (a rename field out of its row, the feature list above); 16 to be proven | pinsc green, design-pins landed, then one full run on spark green |
| 7 | ~~New no slower than Classic~~ | closed: measured (NEW-DEFAULT-SPEED) | |
| 8 | ~~Whole windows at 100 %, 125 % and 1280 x 720~~ | closed: pictures read | |
| 9 | ~~Compare's result, print and the file previews~~ | closed: dce96f44c1; five changed scenes read in light and dark with green c1c0d2260b | |
| 10 | ~~The hole callout and a drawing's two panels side by side~~ | closed (psui) | |
| 11 | **qa's whole-app check in New, parts B to I** (NEW-DEFAULT-WHOLE-APP-CHECK) | stays with qa, after the player's fix; part F queued after its 0.4.126 work | qa's line per part, no fault that only New has |
| 12 | **The switch** (NEW-DEFAULT-SWITCH) | ready: one constant, agent/design-switch-new, made again on any base by one/swnew.py | 4, 5, 6 and 11 closed, then the lead's word |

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
