# design: current state (2026-12-29 02:01 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. One landing (branch agent/design-inset, worktree design-next): QUEUED 13be695a at 01:49 (the same code as 98be9dc0 without 29 scratch files in its history)
- Toolbar set, look pick, text inset, Measure over the small buttons (`cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs). Tests, clippy and pictures were right.
- If it fails, that comes first; 6ec1a5fc (the guard, worktree design-landguard) is stacked on it: requeue both.
- When it is on main: delete tag design-inset-tmpfiles; qa plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED; tell look; rebase the branches below with one/stack.sh.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes (branch agent/design-icons3 7b467cc24b on 13be695a, worktree design-even), NOT queued
- Lead: queue it without asking once ymini is green (one/mrg.log, MRG-DONE) and the pictures are looked at in 200 %; by 03:30 UTC for 0.4.122, else 0.4.123.
- Pictures: spark, wrapper pid 3276143, NIB2-DONE in ~/tmp/design/nib2.log, shots ~/tmp/design/nib/shots/{light,dark,classic}/<scene>.
- Then tick the ticket, land.sh, send the lead the sha, three picture names and the release-note sentence.
- one/arity.py and one/byname.py <tree> find calls that pass a changed function wrongly without a compiler.

## 3. Mass and Measure (branch agent/design-mass on 2, worktree design-noclassic; 0.4.123, stays on its branch until after the cut)
- PS-MASS-OVER-LIST (New: beside the list; Classic: live's place), ASM-MEASURE-CUTS-RAIL (hangs from the rail's upper end and covers all of it), MEASURE-SWITCH-END (kept, a sentence in docs/DESIGN.md).
- New, its own commit: PS-MEASURE-CUTS-STRIP. A Part Studio's Measure goes up to the strip's upper end where it would end over it (`measure_low`, `standing` in hung.rs), and its rows scroll in a low window.
- Lint on ymini2 (one/mass-clip.log, CLIP-DONE), then tests on ymini, then pictures (one/mass-pics.sh on spark after NIB2-DONE, as it builds in design-even's folder there), then tick the four with one/tick.py.
- agent/design-help and this one conflict only in docs/DESIGN.md.

## 4. Small tickets and help (0.4.123; agent/design-small 4403118441 on 2, on it agent/design-help 279a715c21; not compiled since the rebase)
- DEFAULT-TOLERANCES-SEARCH-DEAD and the Chinese Draft are done (new: DEFAULT-TOLERANCES-TABS-EMPTY); every "?" opens our guide at its tool, Labs is gone. Cargo.lock changes at the first build. Touches preferences-ui, release-ui, history-ui (look's).
- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- The drawing's help texts (`drawing_help.rs`) aren't translated.

## To prove, then tick in docs/TICKETS.md
- NEW-LOOK-REPAIR-MENU-LIT: fixed with a test on design-even; play it with the new app: `cd /root/design-scratch/clk; bash one.sh 184 light wo`
  (also `wa`, `wb`; `--app` in one.sh).
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Classic comparison
Complete on the old tip (parts 1 to 6), every difference explained: clock, carets, branch name on the cream chip, Release name's border, Tab
leaves Description, random ids in a configuration's settings, 3D scenes that differ from themselves (proven by three plays each).

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- Insert shows a configuration's number but can't take a typed one (assembly_behaviors.rs `render_insert_config`); Change configuration can.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.

