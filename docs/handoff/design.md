# design: current state (2026-12-28 17:20 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. The user's own fixes (branch agent/design-toolsearch, worktree lead-toolsearch, tip 79605c2e06): first
Brief /root/lead-scratch/relay/design-toolsearch-1228.md. Must be queued to land for the 05:00 UTC cut on 12-29.
- Built on spark, green. `chain.sh` runs once there (log /root/lead-scratch/toolsearch/r/chain.log, then r/run.log): pictures (spark
  ~/tmp/lead-ts/shots/<theme>/<scene>) and tests (~/tmp/lead-ts/tests). Never start a second one. If red: fix, rsync, build.sh + chain.sh in the
  background, the new pid to the lead at once.
- The split is ready: tag design-ts-split `9bb56654d8` (seven commits, same tree as the tip; made by tsl/split.py). When the tests are green:
  `git reset --hard design-ts-split` in the worktree, then land.
- Then: pictures to /root/lead-scratch/design/next-16, looked at at 200 %, the lead told at once (the user waits for them);
  ops `coverage::`; `LAND_BIG_DELETE=1 NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`.

## 2. Text inset + the Measure panel (branch agent/design-inset, worktree design-next, on 1's tip)
Briefs relay/design-text-inset-1228.md and relay/design-measure-1228.md (Measure first; the user complained). All written, nothing compiled:
the shared parts (`text_inset`, `toggle`, `fold_row`, `measure_*`, `help_mark`/`help_square`/`help_foot`, `menu_side`), every screen's own rows,
DESIGN.md "Text and shapes", tests in crates/ui/src/inset_tests.rs, and `Ruler::measure_edges` (every screen's ruler test now notes what stands
closer to its card's side than 4 for a shape, 12 for a text; gpui got `Window::painted_in_order` for it).
- Next: compile (spark ticket or ymini2), read what `measure_edges` finds in each app crate's ruler test and fix the screens (the numbers stay),
  Classic comparison, pictures of both orders to next-16 (list in the briefs), land, tell look (section_dialog, isolate, analysis, Measure).
- Check at compile: `px` imported in assembly_bom/config/positions, unused imports, `.when` in scope.
- Still to ask live: how far a check box's label takes the click (behaviours.md:19501); tell the lead if it is narrower than the row.
- /root/design-scratch/tsl/inset3-15.py and edge1.py are applied: never run them again.

## 3. Icons and even sizes (branch agent/design-icons2, worktree design-even, fa6d95b41d on 1's old tip 427102fcc5)
Rebase on 1 after its split (`spaced` -> `between` clashes with 2 in the measure rows). Not compiled. ymini2's parked ticket 1798465397.8211 is
released by the lead at 17:40. Then clippy, tests, Classic comparison, pictures, land.
- agent/design-even 1af9bff902: spark's size run (evd-size2.log) waits for EVD2-DONE: nothing synced to spark's design-icons before.
- agent/design-noclassic 08bd40622f: never before New is the default.
- audlook timing: spark ~/tmp/design/audlook.ST6j/{classic,new}: read the medians.
- Parked on spark (the lead's): 214724, 1348523, 2508263: pictures for next-15.

## To tell the lead with the next report
- Preferences > Labs "FeatureScript Co-complete" (and the Feature Studio's button) does nothing: remove it or keep it?
- The "?" of most panels only shows a mark; it now lights up under the pointer: what should a click open?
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

