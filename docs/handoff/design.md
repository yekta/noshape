# design: current state (2026-12-28 18:30 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. This evening's one landing (branch agent/design-inset, worktree design-next, 05102ecb3f): on main by 02:30 UTC 12-29
Toolbar set + look pick + text inset + Measure (briefs relay/design-toolsearch-1228.md, design-text-inset-1228.md, design-measure-1228.md).
- Spark build 3286554 (source ~/agents/lead-toolsearch/src = this branch's tip, log ~/tmp/lead-ts/build2.log), then the test ticket 3388765
  (~/tmp/one/run-tests.sh, logs ~/tmp/one/tests/*.log, ends ALLTESTS-DONE; stops by itself after a bad build). ymini types the same tree first:
  /root/design-scratch/one/ymini-check.log. A fix goes into the worktree and is rsynced to that source.
- Then: docs/THEMES.md (and Cargo.lock) back from spark; `cp ~/agents/lead-toolsearch/target/debug/noshape ~/tmp/one/app`;
  `~/tmp/one/cmp.sh 1|2 <run>` (Classic, against 0.4.121); clippy by land.sh;
  `LAND_BIG_DELETE=1 NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` at once when green, no question to the lead.
- Then `~/tmp/one/pics.sh` (slot): whole windows, light and dark, to /root/lead-scratch/design/next-16, looked at at 200 % first; at most 8 to the lead.
  Tell look: Measure, section_dialog, isolate, analysis. qa plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Never run again: tsl/inset3-15.py, edge1.py, ts16-18.py, help1-5.py, labs1-2.py.

## 2. NO-TINY-ICON-BUTTONS and even sizes (branch agent/design-icons3, worktree design-even, on 1's tip; old tip: tag design-icons3-pre2)
All written, not compiled. After 1 lands: `git rebase --onto origin/main 05102ecb3f` (or 1's last tip before the landing). Spark's ticket 3143455
(~/tmp/design/icons3b.sh) reads ~/agents/design-even/src = the OLD tree: sync it first. Then tests, `coverage::`, clippy, Classic comparison,
pictures of each button at 200 %, land, tick.

## 3. Help and Labs, DEAD-HELP-AND-LABS (0.4.123; branch agent/design-help, worktree design-noclassic, on 2)
Every "?" opens our guide at its tool, Labs is gone, the guide compared with the code in full, LONG-HELP-OUR-OWN-WORDS done. Not compiled; Cargo.lock
changes at the first build. Touches preferences-ui, release-ui, history-ui (look's).
- agent/design-noclassic 08bd40622f: never before New is the default.
- audlook timing: spark ~/tmp/design/audlook.ST6j/{classic,new}: read the medians.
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

