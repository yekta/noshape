# design: current state (2026-12-29 16:29 UTC)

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

## 5. The third change: agent/design-third (worktree design-even), the commit "the size test opens Hatch region", rebased on main 34e47150c4
- HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT (Classic too), DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW,
  HISTORY-FILTER-ARROW-TAKES-FOCUS, INSERT-STANDARD-BUTTON-OUT-OF-SIGHT (and both "Select image" pickers of Reflection; the size test fails on a main
  button that scrolls away), HISTORY-ROW-MIDDLE-IS-LINK; long switch names wrap; 33 texts per language; the last "Onshape …" library names say Noshape.
- 1. Where it stands: the fixes pass the size test. The proof on the old code failed only for the Tabs list: the old Hatch and the old Insert DXF passed.
  Hatch was never opened by the test (now it is, committed, not run yet); why DXF's list passes is open. So three1's ticket and pics34q ended unqueued.
  probe35.sh on spark prints what the test sees (~/tmp/design/probe35.out "PROBE35 done", probe35-new.log, probe35-old.log, lines "PROBE").
  Next: read it, correct the rule for lists if it misses a real fault (never loosen), prove both on the old files (~/tmp/design/before).
- 2. THE LEAD'S EIGHT POINTS on the second change's pictures (~16:32), all for the third change, "Don't wait for me on anything above":
  1. Routing curve: the red Points box isn't concentric ("Add point" about 4 px from its edge, both corners 8): outer corner = inner + room, so 12. The same
     for every list box with a full-width button or field that close to its corner, red and normal. Add it to the size test.
  2. Routing curve, Point 1's x is filled in both pictures: fine if the pointer was on it; if that is how it looks at rest, no fill, as in Measure.
  3. Drawing properties: do NOT move the template button in (2445f0dc36 did: undo). Move the fields out to where the button and the line end, switches stay
     6 px in, as in Measure, Routing curve, Reflection. If the scroll bar is the reason for the gap, put it in the card's margin.
  4. Weld symbol: switches stand in two columns (Flip/Stagger against Reference), "Joint spacer" only 6 px from the switch before it. One switch column on
     the left, one label column, one control column on the right, the usual gap.
  5. Callout, bottom row: fields 2 px apart, 8 everywhere else in the dialog; the "O" (diameter sign) starts 5 px in, the others 12.
  6. Select image and Insert image: the arrows in the three fields don't line up either; fix with the text starts.
  7. Libraries list: "Generate preview" stands 2 px further in than the fields above it.
  8. German: "2 Characters", "Table: Item No.", "Environment maps" still English: check what live shows in German; translated there = translated here,
     English there = left.
  Also: "Noshape frame profiles", like "Noshape images", never "Onshape ..."; documents saved with the old name must still find it (test it).
- 3. Then the one ticket (after3b.sh's last lines: slot three1.sh src-b t1) and pics34q.sh with its pid. "Send me the spark number as soon as the test is
  queued, and I'll put it in the order."
- 3b. Pictures after it, one set, light and dark: the same eight of /root/lead-scratch/design/second-1229, plus the thread previews (points 1, 2, 4 of the
  nine), Hatch, Insert DXF at 560 px, Standard content. "Measure the corners and edges by script before you send them." The user sees none before that.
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

