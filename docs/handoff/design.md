# design: current state (2026-12-29 12:03 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. qa still plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: APPROVED by the lead 11:29, no more pictures needed. Nothing queued yet: waits only for clippy on its tip
- In this order, one branch after the other, from worktree design-noclassic (`LAND_BIG_DELETE=1 NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`):
  agent/design-names, design-small, design-help, design-tall, design-helpcards, design-sketchvals, design-i18nprune (tip ae402c7654).
  (agent/design-mass is stale. The one new file is crates/app/tests/i18n_in_use.rs.)
- Green: UI crates' libs, the app's `--test all`, style guard, size test with its proof. Clippy waits in ymini2's queue: /tmp/design-clip.txt,
  "CLIPPY-EXIT 0"; a new session has to start it again.
- After landing: tick SWITCH-NAMES-CUT, PS-MASS-OVER-LIST, ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END, PS-MEASURE-CUTS-STRIP, DEAD-HELP,
  LONG-HELP-OUR-OWN-WORDS, SKETCH-VALUES-8-NOT-12, I18N-TABLES-UNUSED-ONSHAPE-TEXTS, DRW-PROPS-LOCK-INSET (one/tick.py). Tell look that design-tall
  landed, and that the number fields in the analysis panels, the section's value box and Reflection's Environment row changed.

## 4. The second change for 0.4.123: agent/design-after123 (worktree design-next), on the stack's tip
- All nine faults of the lead's 11:29 list are written: dark previews, room at a scrolled list's end, field ends, the preview pair, an error box's fields,
  gaps and lit rows, the small x; also Reflection's Environment, the guide window and the command line dialog in nine languages.
  The last commit db45e5bb26 is NOT compiled yet: names keep 8 px under the field before them (Interference, Create selection, an exploded view's step,
  Insert's configuration), Import's header, and a size test that also measures scrolled lists and what lies under the pointer.
- On spark, detached: the app's build (~/tmp/design/nine-bapp.log, end mark "NINE-BAPP exit" in nine-b.out), then chainc.sh (chainc.out):
  "NINE-c exit" all UI crates' size tests on agents/design-next/src-b, "NINE-a2 exit" the proof (src-a: today's version must fail for scrolled ends,
  field ends and the lit row). Sync to src-b only with `rsync -rlpcR` (never -a: old times give a stale build).
- Still to read there: Mass properties (lines 282, 286, 320), Configurations (880), the drawing's tool at 536, frameTrim with items, Start's Details.
- Then: app tests, clippy on ymini2, Classic unchanged (~/tmp/one/cls-run-line.sh), the app from the tip, `~/bin/slot bash ~/tmp/design/nib/pics32.sh`.
  Pictures to the lead: Drawing properties' Views tab in dark, Routing curve light and dark, the pointer on the x. Then land.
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

