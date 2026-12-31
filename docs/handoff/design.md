# design: current state (2026-12-31 01:22 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
What the lead wants from me: the tolerance editor's pictures in light and dark, checked at 200 % (one with an empty class and Save greyed, one with rules
filled in), never of a build that fails its tests; and any fault only the New look has. The rest goes here.
- **Tolerance editor** (DEFAULT-TOLERANCES-TABS-EMPTY, P3): worktree design-dialogs, branch agent/design-dtoltabs, fourteen commits on 42ddfa4b, head
  718530b07f, not landed. Green on ymini2 (one/dtolj.log, 00:24): clippy of seven crates; ui 82, theme 25, release-ui 21, part-studio-ui's 15.
  The last commit: beside a wide right panel the editor was squeezed and its crosses lay under the panel (also on main): it keeps its width and stands
  over both; a range's cross in line with its type's; Add Items to Release: the list is 500 wide (was 400) with even tabs.
  Waits on spark: one/dts/dts2.sh (app built from ~/agents/design-rows/src-dts, output ~/tmp/design/dts2.out, pictures in dts/shots2; also Where used,
  View properties, Mass properties' Face tab, the camera menu, Release's Configuration and Revision history, Publish FeatureScript, Export Drawing).
  Then: failed steps first (shots2/out-<theme>-<scene>), look at 200 %, send the lead dt-new (empty class, Save greyed) and dt-full (rules) in light and
  dark, land, tick DEFAULT-TOLERANCES-TABS-EMPTY and ASM-ADD-INPUT-ARROW-NO-NAME, thank live2.
  Read against live2's facts (behaviours.md "Other documents"): both tabs list Variable Studios, another document's only those of its latest version; same.
  One gap, written, not committed: the field now names the version of another document's studio ("Shop rules V1"), as does op part_default_tolerances
  (`version`); test the_default_tolerances_picker_opens_where_its_studio_is. Run dtolm on ymini2 (one/dtolm.log), starts by itself after dtoll; copy
  docs/AGENT_API.md back from the Mac, commit.
- **Feature Studio search tests** landed (805e3e197c); worktrees design-fst and design-gap are gone.
- **qa's New-look-only list** (/root/qa-scratch/newlook/whole/maine6575cd4b-light/results.txt, 36 lines): 34 settled, 2 open.
  Fixed on main since: ver-merge-version, doc-copy-version, ver-open-version-tab-missing, ver-view-version-properties (5e49f679bd), ver-filter-reset
  (3123360850). No fault of New: camera-menu-tangent-edges-removed, variable-table-row-filter. The rest: a fixed point meets another row, the resting
  pointer, or the look on purpose.
  Open: mass-properties-face-tab (test a_mass_tab_click_enables_ok_till_the_next_pick now in every look; probably fixed by 09ee3bf216) and
  asm-hover-hidden-instance-row (new test a_row_hidden_through_its_menu_shows_its_tip_again). The first is green (dtolk), the second runs as dtoll on
  ymini2 (one/dtoll.log); both uncommitted in design-dialogs. Green: one commit each, land after dts2's pictures, close both lines in qa's list.
- **qa's four new differences of 30 Dec 23:37**: none is a fault to fix.
  overlap-two-parts-menu-rows and appearance-two-parts-blue s3: New's menu rows are higher, so the menu is pushed over the pointer and lights that row, live's
  rule (os_menu.rs `hover_at`). appearance-two-parts-blue s4-5: Edit appearance shows the theme's own part colour, on purpose (look, 815ff886e4).
  drw-gtol-type-list: a fixed point meets another row. asm418-fixed-row-menu-unfix: the fixed mark lies under the pointer, its tooltip is right.
  For look: with the theme's part colours, changing only the transparency stores that colour in the document (appearance.rs:282, 306, `apply_appearance`),
  so the file depends on the look; `ConfiguredCell` (:297) shows the raw colour instead of `part_color`.
- **Step list 10/10a, the old colour table**: worktree design-roles, branch agent/design-roles, 84d1f38a20 on d5be4fc7b8, not landed. `Palette`, `p()`
  and `[bridge]` are gone, 2,174 uses in 181 files are roles (`noshape_ui::role`). 55 colours x 6 themes compared: equal, but accent_hover, which only
  Classic paints. Made by two scripts: on a newer main `git checkout -q -- crates docs`, one/br/tokens.py, one/br/swap.py, then DESIGN.md's Bridge line.
  Check: dbra on ymini (one/dbra.log: clippy of all UI crates, tests of the small ones); docs/THEMES.md must be copied back from the Mac. Still to run
  after it: tests of part-studio-ui, assembly-ui, drawing-ui, variable-studio-ui, feature-studio-ui and the app.
  Then queue on spark (sources there, sums checked): `~/tmp/design/brp/br2.sh`, output br2.out: 24 scenes before and after in Classic, light, dark,
  compared by same.py; and New at 100 %, 125 % and 1280 x 720 (the step list's "Not looked at").
- **Step list's other lines**: 12 (Classic's own numbers) moved to "after the switch" (lead, 31 Dec): Classic stays until the user or the lead says otherwise; 13 = base41; 14 = aud40.
- **Two spark tickets wait** (pids told to the lead): base41 (1451943: all UI tests with New as the default, then pics38's and scenes50's screens;
  base41.out, main-pics.log, pictures in nib/shots-main; builds in ~/agents/design-next/src, nothing else may sync there) and aud40 (1452013: New
  against Classic for speed; aud40.out; counts only if nothing else ran on spark meanwhile, else repeat).

## 0b. What still blocks New as the default (read on main, 31 Dec 01:25)
Faults only New has:
- ASM-BOM-TOP-ROW-CUT-NEW-LOOK, P2: the BOM's top row is cut when the panel is at its narrowest (psui).
- Edit appearance: changing only the transparency stores the theme's part colour in the document (look; no ticket yet, told 31 Dec).
- qa's list: mass-properties-face-tab and asm-hover-hidden-instance-row, tests written, land after dts2's pictures (design).
Work that belongs to the switch:
- Step line 10, the old colour table: written (84d1f38a20), its checks and the before/after pictures still to run (design).
- Step line 13, all UI tests with New as the default: base41 waits on spark; what fails there joins this list (design).
- Step line 14, New against Classic for speed: aud40 waits on spark (design).
- Step line 11, the last looks typed into the code: the view cube's axis letters (viewport.rs:2902) and the analysis tools' colours; no fault to see (look).
Not looked at yet, so not known to be right:
- New at 100 % and 125 % and at 1280 x 720: prepared as br2, after line 10's checks (design).
- Compare's result, publications, print and PDF previews, the hole callout and a drawing's two panels side by side in New (design looks, faults to their owners).
- qa's whole-app check, docs/handoff/qa.md "Before New becomes the default": B dark, D small windows, E screens no recording opens, F the switch itself
  (New to Classic and back, an old settings file, a broken theme file), G Classic unchanged, H speed, I macOS and Windows (qa; which parts are done: ask qa).
Small, doesn't block: step line 8, the release workflow's connecting lines are pale in light (2.4 : 1) (look); step line 2, the picked row in the branches
panel and the grey one while comparing end at two distances: look at it in base41's pictures (look).
In both looks, so not New's: the panels' widths by hand (VARIABLE-STUDIO-PANEL-RESIZE and its three neighbours, psui), DEFAULT-TOLERANCES-TABS-EMPTY (design).
Done since the list was made: 1, 3, 4, 5, 6, 7, 8a-8d, 9 (Preferences no longer calls New unfinished), 15, DRW-PANELS-STACK, NEW-LOOK-SLOWER-ZOOMED-IN.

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
- /root/design-scratch cleaned (list: one/clean-1230.sh); kept one/nib28, one/ico, one/p34, one/p43, scripts and notes.
