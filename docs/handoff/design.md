# design: current state (2026-12-28 21:40 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. This evening's one landing (branch agent/design-inset, worktree design-next, tip 7087ae8a90): on main by 02:30 UTC 12-29
Toolbar set + look pick + text inset + Measure (briefs relay/design-toolsearch-1228.md, design-text-inset-1228.md, design-measure-1228.md).
- dee9dca5c3 = every fix from the first box-test run (one/scale.txt); rerun on ymini: one/scale3.log (ends SCALE-DONE; scale2 broke off when both Macs restarted at 19:50). A field's cross stood 26 px
  outside: a stiff item with a negative margin counts 0 wide in a shrink-to-fit box (taffy 0.13), so `end_cell` may shrink and has a least width.
- Spark ticket 3599215 (about 20:20 UTC): ~/tmp/one/land-ticket.sh = build of all tests + app (log ~/tmp/lead-ts/build2.log), then all tests
  (~/tmp/one/run-tests.log, ~/tmp/one/tests/*.log; ends ALLTESTS-DONE or NO-GOOD-BUILD). Source ~/agents/lead-toolsearch/src = the tip: a fix is
  rsynced there before the ticket starts, never while it runs. A red build: new ticket, its pid to the lead.
- Then: docs/THEMES.md (and Cargo.lock) back from spark; `cp ~/agents/lead-toolsearch/target/debug/noshape ~/tmp/one/app`;
  `~/tmp/one/cmp.sh 1|2 <run>` (Classic, against 0.4.121); clippy by land.sh;
  `LAND_BIG_DELETE=1 NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` at once when green, no question to the lead.
- Then `~/tmp/one/pics.sh` (slot): whole windows, light and dark, to /root/lead-scratch/design/next-16, looked at at 200 % first; at most 8 to the lead.
  Tell look: Measure, section_dialog, isolate, analysis. qa plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Never run again: tsl/inset3-15.py, edge1.py, ts16-18.py, help1-5.py, labs1-2.py.

## 2. NO-TINY-ICON-BUTTONS and even sizes (branch agent/design-icons3, worktree design-even, on 1's tip; old tip: tag design-icons3-pre3)
Tip 12e2c6f531: every fault of the box run of 21:20 fixed (one/box.log, one/faults.sh; edits one/box-fix9.py, -10.py), not run again yet. On ymini after small.tmp.sh ends:
`bash box.tmp.sh variable-studio-ui part-studio-ui assembly-ui drawing-ui release-ui` (log one/box.log, ends BOX-DONE), then even.tmp.sh. (The
message now says the sizes). After 1 lands: `git rebase --onto origin/main 7087ae8a90`. Sync to spark ~/agents/design-even/src before job 3143455 (~/tmp/design/icons3b.sh) starts.
Then `coverage::`, clippy, Classic comparison, pictures (~/tmp/design/nib/run.sh through slot), land, tick.
one/arity.py and one/byname.py <tree> find calls that pass a changed function wrongly without a compiler.

## 3. Small tickets and help (0.4.123; worktree design-noclassic: agent/design-small 8302c3ec99, on it agent/design-help 0c5e956872)
On 2's tip 12e2c6f531 (when 2 moves: `git rebase --onto agent/design-icons3 12e2c6f531 agent/design-small`, then `git rebase --onto agent/design-small 8302c3ec99 agent/design-help`).
DEFAULT-TOLERANCES-SEARCH-DEAD and the Chinese Draft are done and ticked (new: DEFAULT-TOLERANCES-TABS-EMPTY); every "?" opens our guide at its tool, Labs is gone. Tests: small.tmp.sh on ymini
(log one/small.log, ends SMALL-DONE). Cargo.lock changes at the first build. Touches preferences-ui, release-ui, history-ui (look's).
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

