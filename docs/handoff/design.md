# design: current state (2026-12-29 07:05 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. qa still plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b (all queue tests green), in 0.4.122

## 3. The 0.4.123 stack. Queue NOTHING of it until the lead says the 0.4.122 cut is made. Then one branch after the other, in this order:
- The stack still stands on 7c7849d99d (landed as 41888bdf3b): `git rebase --onto origin/main 7c7849d99d agent/design-tall --update-refs` first.
- agent/design-names (not checked out): SWITCH-NAMES-CUT. A long switch name takes a second line (toggle.rs `name_lines`, `switch_row`);
  Tables' "2 Characters" fits; Indicator arrowhead has the other rows' gap.
- agent/design-mass (worktree design-noclassic): PS-MASS-OVER-LIST, ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END, PS-MEASURE-CUTS-STRIP.
- agent/design-small, then agent/design-help (worktree design-next, the top): the default tolerances' search; every "?" opens our own guide, Labs is gone.
- All UI crates' tests of the stack up to help: green on spark 06:57 (2,630 tests).
- agent/design-tall (worktree design-next, on top): Views tab's three faults; the size test (`ruler.rs measure_whole`) sees every row of a long tab.
  Clippy green 07:01. First run on spark: ~/tmp/design/scale.sh -- on_the_scale (scale.log). Then fix what it finds, no exceptions; proof mut2.sh (last
  switch of Dimensions and last row of Tables moved: must be named); full tests of the changed crates.
- Pictures: all but Drawing properties, Hole table, Preferences are looked at (one/nib28). Those three: build the app, `~/bin/slot bash ~/tmp/design/nib/pics29.sh`. Look at every one, then tick with one/tick.py, also DEAD-HELP.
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

