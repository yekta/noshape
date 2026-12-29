# design: current state (2026-12-29 13:04 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: QUEUED on vibe2 from worktree design-noclassic: 8639cafbc8, then 7793d0d991 on it (agent/design-i18nprune)
- If one fails: fix it in the same worktree and queue again from there.
- After landing: tick SWITCH-NAMES-CUT, PS-MASS-OVER-LIST, ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END, PS-MEASURE-CUTS-STRIP, DEAD-HELP,
  LONG-HELP-OUR-OWN-WORDS, SKETCH-VALUES-8-NOT-12, I18N-TABLES-UNUSED-ONSHAPE-TEXTS (one/tick.py). Tell look that design-tall landed (and the
  number fields in the analysis panels, the section's value box and Reflection's Environment row changed). Tell qa: it leaves out Drawing
  properties, Mass, Measure and help until then.

## 4. The second change for 0.4.123: agent/design-after123 (worktree design-next), on the stack's tip
- Written: the lead's nine faults of 11:29, qa's five drawing dialogs, Weld symbol scrolls in a small window, the guide window and the command line
  dialog in nine languages, and the size test that also measures scrolled lists, what lies under the pointer and letters at their real width.
- Added since: Hatch's switch, the tool search's foot and the Callout chip in a small window; the "Select image" and "Insert image" panels and the
  lists with a Libraries tab are 380 px wide with one-line tabs, or take the room left in a small window (tip 1c5745b128).
- Queued: the size tests on spark (ticket 67827; ~/tmp/design/nine-d7.log, end mark "NINE-d7 exit" in nine3-d7.out; includes the ruler's own tests that
  prove both corrections still catch real faults), clippy on ymini2 (ticket 63973; /tmp/design-clip3.txt, "CLIPPY-EXIT").
- Then: app tests (help_menu, agent_setup, doc_panels, `--test all`), Classic unchanged (~/tmp/one/cls-run-line.sh), rebase on main, reword the
  "WIP" commits, land. A size test that fails in a crate not touched: look at main first; fix a small one, a ticket for the others.
- The app from the landed commit, then `~/bin/slot bash ~/tmp/design/nib/pics33.sh` (scenes written; ends "PICS33-DONE", shots in shots33); to the
  lead, checked at 200 % first: Drawing properties' Views tab dark, Routing curve, the pointer on the x, Weld symbol, Select image, Insert image,
  Frame's "Select sketch" list and Callout, each light and dark, and one of these four in German (shots33/de-light).
- Tick WELD-ALL-AROUND-OUTSIDE, HOLE-TABLE-PRECISION-TOUCHES, INSERT-VIEW-EMPTY-CHECKBOX, DATUM-LABEL-HIGH, SECTION-ROWS-OVERLAP, GUIDE-WINDOW-ENGLISH,
  CLI-DIALOG-ENGLISH. After that the speed audit New against Classic (/root/design-scratch/audlook.sh).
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

