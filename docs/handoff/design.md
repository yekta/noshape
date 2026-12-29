# design: current state (2026-12-29 14:55 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: LANDED as 7e1e1bc5 and e6a67c8e, tickets ticked, look and qa told

## 4. The second change for 0.4.123: agent/design-after123 (worktree design-next), rebased on main e6a67c8e, tip af2f305199
- Written: the lead's nine faults of 11:29, qa's five drawing dialogs, Weld symbol scrolls in a small window, the guide window and the command line
  dialog in nine languages, one-line source tabs in "Select image" / "Insert image" / the lists with a Libraries tab (380 px, or the room left in a
  small window), and the size test that also measures scrolled lists, what lies under the pointer and letters at their real width.
- Clippy green at 14:31 (ymini2, all UI crates, ops, app). Size run d7: Part Studio 8/8; three faults (Hatch's field ends, a Callout chip's corner,
  a ruler test's own expectation) fixed in the tip.
- Run d8 at 14:46: ui, the ruler, app-core, drawing-ui and the app's tests all pass; one fault in assembly-ui ("Environment's image"), fixed in the
  tip. Its rerun: ticket 468200, ~/tmp/design/asm-a6.log, asm6-a6.out ends "ASM-a6 exit N". Green: queue it with land.sh (lead's order: nothing
  else goes into it). Classic unchanged: ~/tmp/one/cls-run-line.sh with fresh app-main and app-line.
- The app from the landed commit, then `~/bin/slot bash ~/tmp/design/nib/pics33.sh` (scenes written; ends "PICS33-DONE", shots in shots33); to the
  lead, checked at 200 % first: Drawing properties' Views tab dark, Routing curve, the pointer on the x, Weld symbol, Select image, Insert image,
  Frame's "Select sketch" list and Callout, each light and dark, and one of these four in German (shots33/de-light).
- Tick WELD-ALL-AROUND-OUTSIDE, HOLE-TABLE-PRECISION-TOUCHES, INSERT-VIEW-EMPTY-CHECKBOX, DATUM-LABEL-HIGH, SECTION-ROWS-OVERLAP, GUIDE-WINDOW-ENGLISH,
  CLI-DIALOG-ENGLISH. After that the speed audit New against Classic (/root/design-scratch/audlook.sh).

## 5. The third change: agent/design-third (worktree design-even), on the second one's tip
- qa's six faults in dark and in the smallest window: HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT,
  DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW; and the image lists of Reflection scroll in a low window. Each has a size test; Classic unchanged by `floating()`.
- HISTORY-FILTER-ARROW-TAKES-FOCUS (a3fa0d7865): the arrow stands beside the frame that takes the keyboard (`os_ui::search_field_more`), with a test
  in Classic and New. The cross in Insert's search field acts as Classic's: nothing to fix there.
- To run: clippy first on ymini2 (/root/design-scratch/m2third.sh), then one ticket on spark, tests and clippy:
  `~/bin/slot bash ~/tmp/design/nib/three1.sh src-b t1` (ends "THREE-t1 exit a b c"). It lands after the second change.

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

