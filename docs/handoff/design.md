# design: current state (2026-12-29 04:48 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. qa still plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: QUEUED as 1f73cfa9 (branch agent/design-icons3, worktree design-even)
- The lead accepted the pictures (04:38 UTC); it is for 0.4.122. No more commits on that branch. If the queue's check is red because of it: fix that first.
- When landed: tell look (also the rows of the analysis panels), tick NEW-LOOK-REPAIR-MENU-LIT (pictures one/nib24b: opens unlit, light and dark).

## 3. The 0.4.123 stack. Queue NOTHING of it until the lead says the 0.4.122 cut is made. Then one branch after the other, in this order:
- agent/design-names (worktree design-even, on 1f73cfa9): SWITCH-NAMES-CUT. A long switch name takes a second line (toggle.rs `name_lines`, `switch_row`);
  Tables' "2 Characters" fits; Indicator arrowhead has the other rows' gap.
- agent/design-mass (worktree design-noclassic): PS-MASS-OVER-LIST, ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END, PS-MEASURE-CUTS-STRIP.
- agent/design-small, then agent/design-help (worktree design-next, the top): the default tolerances' search; every "?" opens our own guide, Labs is gone.
- Tests on ymini: names.tmp.sh (design-even), then help2.tmp.sh (design-next: all crates of the stack); clippy cln.tmp.sh (design-even) on ymini2.
- Pictures on spark: ~/tmp/design/nib/build28.sh builds the top of the stack in ~/agents/design-even; then `~/bin/slot bash ~/tmp/design/nib/pics28.sh` into
  ~/tmp/design/nib/shots28 (PICS28-DONE). Look at every one, then tick with one/tick.py, also DEAD-HELP.
- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- The drawing's help texts (`drawing_help.rs`) aren't translated.

## To prove, then tick in docs/TICKETS.md
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- Insert shows a configuration's number but can't take a typed one (assembly_behaviors.rs `render_insert_config`); Change configuration can.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.

