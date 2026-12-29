# design: current state (2026-12-29 15:48 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: LANDED as 7e1e1bc5 and e6a67c8e, tickets ticked, look and qa told

## 4. The second change for 0.4.123: agent/design-after123 (worktree design-next), 4a41d7d0, in the land check since 15:00
- Once landed, tick WELD-ALL-AROUND-OUTSIDE, HOLE-TABLE-PRECISION-TOUCHES, INSERT-VIEW-EMPTY-CHECKBOX, DATUM-LABEL-HIGH, SECTION-ROWS-OVERLAP,
  GUIDE-WINDOW-ENGLISH, CLI-DIALOG-ENGLISH; tell qa and look.
- Classic compared pixel by pixel with main (about 250 recordings): cls33b.sh waits for spark's slot, results ~/tmp/one/cls-1-33.log and cls-2-33.log
  (DIFF lines). List every difference with its ticket for the lead; one without a ticket is fixed in the third change.

## 5. The third change: agent/design-third (worktree design-even), dbe1e5c65a, on the second one's tip
- HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT (Classic too), DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW,
  HISTORY-FILTER-ARROW-TAKES-FOCUS; Reflection's image lists scroll; library forms; own frame profile names; long switch names wrap; 33 texts per
  language; the size test opens dialogs in a 560 px high window too. Guard passed; nothing compiled yet.
- 1. Proof (waits on spark, ~/tmp/design/three0.out, ends "THREE0 done"): the size tests green with the fixes, red without them on Hatch, Insert DXF, Tabs.
  Clippy waits on ymini2 (m2third.sh, ends "CLIPPY-EXIT N").
- 2. Then the one ticket: `setsid nohup ~/bin/slot bash ~/tmp/design/nib/three1.sh src-b t1 > ~/tmp/design/three1.out` (ends "THREE-t1 exit a b c");
  it regenerates docs/AGENT_API.md first: copy a changed file back and commit. Its number goes to the lead.
- 3. Pictures: `~/tmp/design/nib/app34.sh src-b` builds the app and runs pics34.sh into shots34/{light,dark,de-light}. Checked at 200 % first, then the
  whole set at once to the lead: Drawing properties, Routing curve, the pointer on the x, Weld symbol, Select image, Callout, Insert image, a
  Libraries list, Hatch in dark, Insert DXF at 560 px.
- 4. Land after the second change, tick the tickets. Then the speed audit New against Classic (/root/design-scratch/audlook.sh).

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

