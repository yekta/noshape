# design: current state (2026-12-30 17:57 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below)
The lead wants messages only for blockers, pictures where something visible changed, and "queued". No reply needed otherwise.
- **Click targets, first: must be on main before the 05:00 UTC release of 31 Dec.** Worktree design-next, branch agent/design-lit-3, thirteen commits up
  to 3663d65f55 on 34343a9f34 (tag before the squash: design-pfin-pre-squash). The lead's five corrections are in.
  1. All UI crates green on the Mac but one Preferences test (it took a fading scroll bar for a change; it now waits 2.5 s of stillness). Its rerun runs
     first inside unit design-gap0 -> /root/design-scratch/one/gap/gap0.log, "PREFY-DONE".
  2. Green: spark ticket ~/tmp/design/pfin/pfin.sh (all tests, app, 36 scenes light and dark -> pfin/shots). 3663d65f55 and its commit.sums are on
     spark; sync both again after any fix. Its pid to the lead in one line; the lead puts it first.
  3. Pictures at 200 % against the lead's list; both runs green on the final code: rebase, guard, land.sh; sha and pictures to the lead at the same
     time, with: no hidden button in the Features row, so its icons are at the end; live's Configurations box is 80 px high in assemblies too (ticket
     ASM-CONFIG-BOX-GROWS, psui); live2 has answered on the Height box, ours matches.
  After landing: tell look (fold_title, word_button, link_words; files of theirs that changed). qa knows its two new names already.
- **Names beside fields, right after it** (user: "Text is too close to the dropdown button. Have proper gaps"; lead: at least 12 px, one token, both
  Configurations panels and every other place, a check in the size tests, own commit). Worktree design-gap, branch agent/design-labelgap, one commit on top
  of the click targets: token form.name-gap, name_beside / setting_name / setting_field / config_box_row in crates/ui, the ruler's `measure_names`, a
  test for each of the three boxes, the rule in DESIGN.md. Not type-checked yet.
  1. unit design-gap0 (after the Preferences test): the check on the code before the fix, the proof that it fails -> gap/gap0.log, "GAP0-DONE".
  2. unit design-prefy1: clippy and tests of the new code -> one/cfg5/prefy.log, "GAP1-DONE" (its script was swapped for gap1.tmp.sh on the Mac).
  3. Then a spark ticket like pfin.sh with the scenes in one/gap/scenes (sw-cfg and sw-acfg have long names); pictures of the whole window, light and
     dark, both Configurations panels, one with a long label, at 200 % by me first, then to the lead; land right after the click targets.
- **Tickets to tick when landed**: ASM-CONFIG-VARIABLE-NOT-TYPED, DEFAULT-TOLERANCES-SEARCH-LIST, IMPORT-DIALOG-CHECKBOXES-HIGH,
  ADJUST-LINESTYLE-HINT-OVER-EDGE, INSERT-IMAGE-DONE-ON-PICTURE (check at 900x560).
- **DEFAULT-TOLERANCES-TABS-EMPTY** (P3), apart from the click targets and after them: worktree design-dialogs, branch agent/design-dtoltabs, 80a659b05e:
  data, ops, picker tabs, the editor (part_studio/tolerance_editor.rs), its behaviour test, size-test screens, texts in all languages. NOT type-checked
  yet. Next: clippy and tests of model-data, ops, part-studio-ui on ymini2, then `UPDATE_DOCS=1 ... coverage::`. Open questions to live2:
  REQUESTS.md "12-30 16:47 design" (custom class, chamfers, range order); until answered: chamfers by Linear, ranges in the given order.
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
