# design: current state (2026-12-29 09:07 UTC)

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
- agent/design-tall 157af69910: Views tab's three faults; the size test (`ruler.rs measure_whole`) sees every row of a long tab; four guide sentences;
  a loaded template's name box at Drawing properties' foot (no picture of it yet). 07:45: the part studio's two faults of the size test fixed: number
  fields of the analysis tools (`setting_row` in analysis_tools.rs, QuantitySpec::tall gone) and the list box in a feature dialog (1 px short of its
  fields); the ruler compares a switch in a box with that box's fields (it compared with fields outside) and redraws before every measure.
- agent/design-helpcards b4e2feb118 (checked out in design-next), its own change, last: the drawing's help cards in all nine languages, with a guard test.
- All UI crates' tests up to design-help: green 06:57 (2,630). Clippy of the whole stack (b4e2feb118): green 08:48 on ymini2, no error in its output.
- The size test has NOT run yet on 157af69910 and b4e2feb118 (scale.sh ran out of time in the queue, 08:55). Detached on spark since 09:06, they go on
  without a session; only read their files in ~/tmp/design: uistack2.out ("UISTACK2 exit": all UI crates' and the app's tests, size tests included),
  mut3.out ("MUT exit": the proof, in ~/agents/design-even/src, source put back at its end), nib/picsall.log ("PICS-ALL-DONE": shots29 and shots30:
  Drawing properties, Preferences, Hole table, analysis panels, Routing curve, German help cards; the app was built 08:26 from b4e2feb118).
- Then: fix what the size test finds, no exceptions; proof mut3 (last switch of Dimensions and last row of Tables moved: must be named); pictures light and dark at 200 % to the lead, at most 8: Drawing properties, the mass panel over the list, Measure, the
  Views fixes; tick with one/tick.py, also DEAD-HELP; tell look when agent/design-tall has landed (look waits with `measure_low`).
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

