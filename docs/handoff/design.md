# design: current state (2026-12-29 17:35 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: LANDED as 7e1e1bc5 and e6a67c8e, tickets ticked, look and qa told

## 4. The second change: LANDED 15:59 as 78719eb8, its six tickets ticked, qa told
- Classic compared pixel by pixel with main: 1,777 pictures, 119 differ, 78 of them only against ours; all 78 looked at, all timing (text cursors, clock,
  unsmoothed 3D lines). No Classic fault, no ticket. Kept on spark until the third change has landed: ~/tmp/one/cls33-keep (only33.txt is the list).
- Three takes hit the script's own 90 s limit, on main too (tc114-helix-help, rel-obsolete, sketch-used-box-select-crossing): last3.sh plays them whole on
  the third change's app, 300 s each; last3q.sh queues it after the pictures; ~/tmp/one/last3.out ("LAST3 exit"). Then look at their last steps.

## 5. The third change: agent/design-third (worktree design-even), last commit 114751f998, on main 34e47150c4; merges cleanly with main of 17:35
- Holds HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT (Classic too), DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW,
  HISTORY-FILTER-ARROW-TAKES-FOCUS, INSERT-STANDARD-BUTTON-OUT-OF-SIGHT, HISTORY-ROW-MIDDLE-IS-LINK, and qa's ASM-IMAGE-SEARCH-TALL (`stiff_field`) and
  DRW-FILE-PICKER-UNDER-TABS (`page_dialog_height` in file_tab_view.rs): tick all eleven in docs/TICKETS.md when it has landed. The lead's eight points
  on the second change's pictures are in it too (list boxes 12 = 8 + 4 round and in the size test, fields to the row's end, Weld's columns, Callout's gaps,
  the image pickers' arrows, "Generate preview", German texts, "Noshape frame profiles" with the old name still found).
- Mac clippy clean 17:26 (all changed crates and the app). Style guard green.
- 1. Spark ticket 1593390 (three1.sh src-b t1, ~/tmp/design/three1.out): clippy, coverage docs, tests, the app, then the new tests on the old files, which
  have to fail ("BEFORE-t1 exit 101"; the log must name Standard content's button, the history row, Frame's picker, Hatch, Insert DXF's list, Select CSV).
  A real fault found: fix it, never loosen the rule. Requeued: send the lead the new number, start pics34q.sh and last3q.sh again.
- 2. Green: copy docs/AGENT_API.md back if it changed, rebase, land at once (the lead: "queue the landing yourself. The pictures can follow after that.").
- 3. Pictures: pics34q.sh queues them by itself (~/tmp/design/pics34.out, ~/tmp/design/nib/shots34). Measure corners, edges and columns by script, look at
  200 %, then one set to the lead: the eight, thread previews, Hatch, Insert DXF, Standard content, light and dark. The user sees none before that.
- 4. The speed audit New against Classic (/root/design-scratch/audlook.sh).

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
