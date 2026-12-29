# design: current state (2026-12-29 10:58 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. qa still plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack, on origin/main 0a227ce99c. Main is open; queue it once the size test and UI tests are green AND the lead has seen the pictures
In this order, one branch after the other (`git rebase origin/main <top> --update-refs` first):
- agent/design-names: SWITCH-NAMES-CUT. agent/design-mass (worktree design-noclassic): PS-MASS-OVER-LIST, ASM-MEASURE-CUTS-RAIL, MEASURE-SWITCH-END,
  PS-MEASURE-CUTS-STRIP. agent/design-small. agent/design-help: every "?" opens our own guide, Labs is gone.
- agent/design-tall 199c4cd232: Views tab's three faults; the size test sees every row of a long tab, and what it found is fixed (number fields of the
  analysis tools, list box in a feature dialog, value boxes beside a 3D handle (`handle_width`), a part's name while renaming).
- agent/design-helpcards 3a07c06613, its own change: the drawing's help cards in all nine languages, with a guard test.
- agent/design-sketchvals 012bec0575: SKETCH-VALUES-8-NOT-12 (`value_width`). Not compiled or tested yet, no picture yet.
- agent/design-i18nprune 862194ee50 (checked out in design-next): I18N-TABLES-UNUSED-ONSHAPE-TEXTS, 788 rows out of each table; crates/app/tests/i18n_in_use.rs
  is new and meant, and passed when compiled alone. Needs: i18n tests of app-core, clippy.
- UI crates and app tests up to helpcards: 2,718 green, 0 failed (10:56). The style guard then found a typed-in width in design-tall: fixed. The whole stack is
  tested again now. Proof of the size test is good (10:29):
  the last switch of Dimensions moved 12 px in was named (`dp-radlines`). The first proof (mut3) was void, it moved nothing.
- Going on without a session, only read the files. spark ~/tmp/design: uistack4.out ("UISTACK4 exit", log uistack4.log; until then never sync
  ~/agents/design-next/src), nib/picsall.log ("PICS-ALL-DONE": shots29, shots30; the app is b4e2feb118's). Clippy of 3bc2b610f0 on ymini2: a session's
  task, /tmp/design-clip.txt ("CLIPPY-EXIT 0"); start again if the session is gone.
- Then: clippy and UI tests of the two new branches, pictures light and dark at 200 % to the lead, at most 8: Drawing properties, the mass panel over the
  list, Measure, the Views fixes; tick with one/tick.py, also DEAD-HELP and LONG-HELP-OUR-OWN-WORDS; look at DRW-PROPS-LOCK-INSET in the picture (745c735ffa
  should have fixed it); tell look when agent/design-tall has landed (look waits with `measure_low`).
- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- The guide window is English in every language (ticket GUIDE-WINDOW-ENGLISH, P3).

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

