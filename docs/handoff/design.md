# design: current state (2026-12-29 16:14 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: LANDED as 7e1e1bc5 and e6a67c8e, tickets ticked, look and qa told

## 4. The second change: LANDED 15:59 as 78719eb8, its six tickets ticked, qa told
- Classic compared pixel by pixel with main (about 250 recordings): cls33b.sh waits for spark's slot, results ~/tmp/one/cls-1-33.log and cls-2-33.log
  (DIFF lines). List every difference with its ticket for the lead; one without a ticket is fixed in the third change.

## 5. The third change: agent/design-third (worktree design-even), 8d68778887, rebased on main 34e47150c4
- HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT (Classic too), DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW,
  HISTORY-FILTER-ARROW-TAKES-FOCUS, INSERT-STANDARD-BUTTON-OUT-OF-SIGHT (and both "Select image" pickers of Reflection; the size test fails on a main
  button that scrolls away), HISTORY-ROW-MIDDLE-IS-LINK; long switch names wrap; 33 texts per language; the last "Onshape …" library names say Noshape.
- 1. Proof on spark (~/tmp/design/three0.out, "THREE0 done"): green with the fixes, red without them on Hatch, Insert DXF, Tabs. Clippy on ymini2
  (m2third.sh, /tmp/design-clst5.log, "CLIPPY-EXIT N").
- 2. after3.sh then queues the one ticket by itself (three1.sh, ~/tmp/design/three1.out: "THREE-t1 exit a b c", "APP34 exit 0", "BEFORE-t1 exit 101");
  docs/AGENT_API.md changed: copy it back and commit. Its slot number goes to the lead.
- 3. Pictures queue by themselves (pics34q.sh, ~/tmp/design/pics34.out) into ~/tmp/design/nib/shots34/{light,dark,de-light}. Checked at 200 % first,
  then the whole set at once to the lead: Drawing properties, Routing curve, the pointer on the x, Weld symbol, Select image, Callout, Insert image, a
  Libraries list, Hatch in dark, Insert DXF at 560 px, Standard content.
- 4. Land, tick the nine tickets. Then the speed audit New against Classic (/root/design-scratch/audlook.sh).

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

