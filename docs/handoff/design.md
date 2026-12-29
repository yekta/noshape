# design: current state (2026-12-29 04:29 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. qa still plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: QUEUED as 1f73cfa9 at 04:26 UTC (branch agent/design-icons3, worktree design-even, 28 commits), behind the land queue's hold
- Tests green on 4f5c639b1c (only handoffs before 1f73cfa9): app-core 146, assembly-ui 388, drawing-ui 298. land.sh skipped clippy because of the
  hold: clippy of drawing-ui, app-core and assembly-ui runs on ymini (cl6.tmp.sh, CL6-DONE). A finding: tell the lead at once, fix only that, land.sh again from this worktree.
- Still to look at: spark pid 943363 (~/tmp/one/dpr3.log, PICS-DONE, DPR3-DONE): Drawing properties' 8 tabs, light and dark, 200 % (design-scratch/one/nib26),
  and 7 drawing recordings in Classic (~/tmp/one/cls-line2). That app lacks only the last commit (a long name wraps).
- By 05:15 UTC the lead needs a clear "pictures and recordings are fine", else it is taken out and goes into 0.4.123. No more commits on this branch.
- Classic is accepted by the lead: design-scratch/one/classic-list.md.
- When landed: tell look (also the rows of the analysis panels), rebase small, help and mass (below).

## 3. Mass and Measure (branch agent/design-mass 5f7151e265 + one uncommitted test edit, worktree design-noclassic; 0.4.123, after the cut)
- PS-MASS-OVER-LIST (New: beside the list; Classic: live's place), ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END (kept, a sentence in docs/DESIGN.md), PS-MEASURE-CUTS-STRIP.
- Clippy clean; ui and part-studio-ui green. Two assembly-ui tests start in a window 2000 px high now (the edit): rerun masst2.tmp.sh on ymini, then commit.
- After the cut: rebase --onto agent/design-icons3 4c22c7a5aa, pictures with one/mass-pics.sh on spark, tick the four with one/tick.py.
- agent/design-help and this one conflict only in docs/DESIGN.md.

## 4. Small tickets and help (0.4.123; worktree design-next: agent/design-small c731529a7f, on it agent/design-help 91b0994b98 + an uncommitted edit)
- The edit: Graphics preferences' Reset as high as its "?", a gap between Interference's results and its "?", the Feature Studio toolbar test in a 1900 px
  window (without Co-complete everything fits in 1600). h3.tmp.sh runs on ymini (H3-DONE); green: commit.
- Then rebase small --onto agent/design-icons3 4c22c7a5aa, help --onto agent/design-small c731529a7f. DEAD-HELP still needs its pictures.
- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- The drawing's help texts (`drawing_help.rs`) aren't translated.

## To prove, then tick in docs/TICKETS.md
- NEW-LOOK-REPAIR-MENU-LIT: `~/bin/slot bash ~/tmp/design/nib/run4.sh` on spark; the one-row menu opens unlit in the last shot of wo, wa, wb.
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- Insert shows a configuration's number but can't take a typed one (assembly_behaviors.rs `render_insert_config`); Change configuration can.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.

