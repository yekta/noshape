# design: current state (2026-12-29 01:41 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. One landing (branch agent/design-inset, worktree design-next, QUEUED 98be9dc0 at 01:38; lead and look told): toolbar set, look pick, text inset, Measure
- Order (lead 00:07, 00:30, 00:41): one change, queued once tests, clippy and pictures are right; still open at 02:00 UTC: tell the lead what. Release waits until 03:00-04:00 UTC.
- An open Measure covers the three small buttons and ends on their lower edge; the covered bar isn't drawn (`cover`, `unless_covered` in crates/ui/src/cover.rs) and is back
  when the panel closes, another tool takes its place or the selection is cleared (tests in assembly-ui, part-studio-ui, ui).
- The assembly's panel is in a cached layer that isn't laid out again with the bar: `cover` keeps its place as long as the panel is on the screen. It ends 12 px above
  the bar or covers all of it (`hung`, crates/ui/src/hung.rs), at any window height. No other place in the assembly depends on a new layout this way.
- Tests (ymini), clippy (ymini2) and pictures (spark, app of 01:25:54, looked at in light, dark, Classic and a 600 px window) are right.
  Pictures: /root/lead-scratch/design/next-16b (measure-*, mass-properties-*). land.sh started 01:28 (log one/land.log).
- When it is on main:
  qa plays lookpick122.py and ticks LOOK-PICK-NOT-RECORDED.
- In a 600 px low window the New panel hangs 279 px down, so about 75 px of rows are left; they scroll.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes (branch agent/design-icons3 3706836d85, worktree design-even, on 296a9a7e85, not yet on the queued 98be9dc0: `bash /root/design-scratch/one/stack.sh 296a9a7e85`)
A drawing's open right panel lay over its Measure button (seen at 300 %): the button now stands beside it (`beside_panel`), 12 px off it, with a test; pictures nib-drwmeasure.
4c2c6aa60a: every UI crate's tests, clippy and coverage green; the app crate found two faults (Tab manager's header, Import's Units), fixed in 3706836d85: app crate running on ymini (one/app1.log),
pictures on spark (pid 3276143, NIB2-DONE in ~/tmp/design/nib2.log, shots ~/tmp/design/nib/shots). New since: the drawings' names stand further in, a ruler rule for names over fields (`measure_flush`), an assembly's Measure
scrolls in a low window (ASM-MEASURE-RUNS-OFF-LOW-WINDOW), Workspace units, and nine places whose names or fields stood out of line (View properties, which also scrolls in a low window, Break view, Revision table, Inspection, Exploded views, Insert's configuration). even2.tmp.sh runs on ymini (one/even3.log, EVEN-DONE), clippy on ymini2 (one/clipe2.log, CLIPE-DONE).
Spark ~/agents/design-even/src is synced for job 3143442 (~/tmp/design/icons3b.sh, ends ICONS3-DONE).
Then `coverage::`, clippy, Classic comparison, pictures (~/tmp/design/nib/run.sh and dlg.sh through slot), land, tick.
one/arity.py and one/byname.py <tree> find calls that pass a changed function wrongly without a compiler.

## 3. Small tickets and help (0.4.123; worktree design-noclassic: agent/design-small, on it agent/design-help)
On 2's tip (help is 95b6431b4b); stack.sh moves them too.
DEFAULT-TOLERANCES-SEARCH-DEAD and the Chinese Draft are done and ticked (new: DEFAULT-TOLERANCES-TABS-EMPTY); every "?" opens our guide at its tool, Labs is gone. Tests: small.tmp.sh on ymini, all green 22:13. Cargo.lock changes at the first build. Touches preferences-ui, release-ui, history-ui (look's).
- agent/design-noclassic 08bd40622f: never before New is the default.
- New against Classic, UI audit, 3 rounds: first frame median 14.4 / 14.5 ms, UI cpu 7.0 / 7.3 ms; only opening Hole costs over 5 ms more cpu (15.5 to 23.4, same first frame). (One step of the
  script finds "Boss 5" out of sight in New: its rows are taller.)
- Parked on spark (the lead's): 214724, 1348523.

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

