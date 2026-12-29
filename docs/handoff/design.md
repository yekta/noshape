# design: current state (2026-12-29 00:06 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. One landing (branch agent/design-inset, worktree design-next, tip 16ca34812a): toolbar set, look pick, text inset, Measure
- Order (lead 23:47): queue it as one change as soon as the assembly and theme tests and clippy are green and Measure and Mass properties look right at 200 %; still open at 02:00 UTC: tell the lead what.
- Part Studio Measure and Mass properties are right (one/m4shots). An assembly's Measure ran over the tabs and left 1 px of the bar: fixed in 16ca34812a (`noshape_ui::measure_hung`), two tests.
- Runs of 16ca34812a: ymini hung.tmp.sh (one/hung.log, ends HUNG-DONE), ymini2 clippy clip4.tmp.sh (one/clip5.log, ends CLIP4-DONE), spark ~/tmp/one/m5.sh pid 2527983
  (~/tmp/one/m5-build.log, ends M5-DONE; shots ~/tmp/one/pic3/shots/{light,dark}/ins-measure-asm).
- Then `LAND_BIG_DELETE=1 NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`, at most 8 picture paths (/root/lead-scratch/design/next-16b) to the lead in the same message.
  Tell look: Measure, section_dialog, isolate, analysis. qa plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes (branch agent/design-icons3, worktree design-even, tip db2c368709 on 1's tip; before the rebase: tag design-icons3-pre8)
Tests of the older tip 12ea7086bb green on ymini. New since: the drawings' names stand further in, a ruler rule for names over fields (`measure_flush`), an assembly's Measure
scrolls in a low window (ASM-MEASURE-RUNS-OFF-LOW-WINDOW), Workspace units. Its run of 23:57 found names in line with their fields in a part's properties, the release settings, Documents' Details and Deviation: fixed in db2c368709; run even-flush.tmp.sh again on ymini (ends FLUSH-DONE), then even.tmp.sh. After 1 lands: `git rebase --onto origin/main 16ca34812a`.
Spark ~/agents/design-even/src is synced for job 3143442 (~/tmp/design/icons3b.sh, ends ICONS3-DONE).
Then `coverage::`, clippy, Classic comparison, pictures (~/tmp/design/nib/run.sh through slot), land, tick.
one/arity.py and one/byname.py <tree> find calls that pass a changed function wrongly without a compiler.

## 3. Small tickets and help (0.4.123; worktree design-noclassic: agent/design-small 8087d3004a, on it agent/design-help 9412a05181)
On 2's tip db2c368709 (when 2 moves: `git rebase --onto agent/design-icons3 db2c368709 agent/design-small`, then `git rebase --onto agent/design-small 8087d3004a agent/design-help`).
DEFAULT-TOLERANCES-SEARCH-DEAD and the Chinese Draft are done and ticked (new: DEFAULT-TOLERANCES-TABS-EMPTY); every "?" opens our guide at its tool, Labs is gone. Tests: small.tmp.sh on ymini, all green 22:13. Cargo.lock changes at the first build. Touches preferences-ui, release-ui, history-ui (look's).
- agent/design-noclassic 08bd40622f: never before New is the default.
- New against Classic, UI audit, 3 rounds: first frame median 14.4 / 14.5 ms, UI cpu 7.0 / 7.3 ms; only opening Hole costs over 5 ms more cpu (15.5 to 23.4, same first frame). (One step of the
  script finds "Boss 5" out of sight in New: its rows are taller.)
- Parked on spark (the lead's): 214724, 1348523.

## To tell the lead with the next report
- The drawing's help texts (`drawing_help.rs`) aren't translated.

## To prove, then tick in docs/TICKETS.md
- NEW-LOOK-REPAIR-MENU-LIT: fixed with a test on design-even; play it with the new app: `cd /root/design-scratch/clk; bash one.sh 184 light wo`
  (also `wa`, `wb`; `--app` in one.sh).
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Classic comparison
Complete on the old tip (parts 1 to 6), every difference explained: clock, carets, branch name on the cream chip, Release name's border, Tab
leaves Description, random ids in a configuration's settings, 3D scenes that differ from themselves (proven by three plays each).

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- Insert shows a configuration's number but can't take a typed one (assembly_behaviors.rs `render_insert_config`); Change configuration can.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.


Lead 23:50: 01:00 is no longer hard; land 1 as ONE change (never the version without the four fixes), once assembly + theme tests, clippy and the pictures are right. Open at 02:00: tell the lead.
