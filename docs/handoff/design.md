# design: current state (2026-12-29 13:04 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: QUEUED on vibe2 29 Dec 13:02, from worktree design-noclassic
- Two jobs: 8639cafbc8 (agent/design-names … design-sketchvals, 25 commits) and 7793d0d991 on it (agent/design-i18nprune).
- Clippy ran on ymini2 before the rebase: green but for one line in crates/app/tests/i18n_in_use.rs, fixed (clippy-driver on that file alone is clean).
- Queue a fix from the same worktree. LAND_BIG_DELETE=1, `--no-precheck` (lead 12:42).
- After landing: tick SWITCH-NAMES-CUT, PS-MASS-OVER-LIST, ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END, PS-MEASURE-CUTS-STRIP, DEAD-HELP,
  LONG-HELP-OUR-OWN-WORDS, SKETCH-VALUES-8-NOT-12, I18N-TABLES-UNUSED-ONSHAPE-TEXTS, DRW-PROPS-LOCK-INSET (one/tick.py). Tell look that design-tall
  landed, and that the number fields in the analysis panels, the section's value box and Reflection's Environment row changed.

## 4. The second change for 0.4.123: agent/design-after123 (worktree design-next), on the stack's tip
- Tip c04eff026f, rebased onto 7793d0d991. Holds the lead's nine faults, qa's five drawing dialogs (WELD-ALL-AROUND-OUTSIDE,
  HOLE-TABLE-PRECISION-TOUCHES, INSERT-VIEW-EMPTY-CHECKBOX, DATUM-LABEL-HIGH, SECTION-ROWS-OVERLAP), Add point's gap, Import variables' rows,
  and a size test that also finds what lies over its neighbour or beyond its card. Reword the WIP commit before landing.
- Nothing after c7ccf717bb is compiled yet. Clippy waits on ymini2: /tmp/design-clip2.txt, "CLIPPY-EXIT".
- Size tests on spark, detached: ~/tmp/design/two.out "TWO-DONE" (a4: src-a with the old weld, hole table, section and drawprops files must fail),
  then three.out "THREE-DONE" (b2: everything, with DUMP lines; log nine-b2.log). To read there: Mass properties (lines 282, 286, 320),
  the drawing's tool at 536.
- Then: the app from the tip (~/tmp/design/nib/appde.sh), `~/bin/slot bash ~/tmp/design/nib/pics33.sh`, look at 200 %, four pictures to the lead:
  Drawing properties' Views tab in dark, Routing curve light and dark, the pointer on the x. App tests, Classic unchanged
  (~/tmp/one/cls-run-line.sh), land.
- Tickets to write and tick with it: GUIDE-WINDOW-ENGLISH, CLI-DIALOG-ENGLISH (P3).
- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- Some translations differ between tables as they do in Onshape itself (zh-TW Boolean, de Revolute, ja Pierce); left alone.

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

