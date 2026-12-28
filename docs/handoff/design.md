# design: current state (2026-12-28 07:15 UTC)

## 28 Dec 09:22 UTC: comparison parts 2-5 judged (read this first)
- **Explained, nothing to do:** strip 977,332/675 = the clock's minute; 1 x 16 and FeatureScript documentation = caret; branch chip = CLASSIC-BRANCH-NAME-CREAM; Release name border; focus-version = Tab leaves Description; t-skdim, r-text, view-cube-iso, docs-create-document, compare-no-differences, other-workspace-compare = smoothing or soft shadow of the resting 3D view not finished in one of the two.
- **Two real Classic changes, dark only, FIXED** (Isolate's slider ring, the name on a dragged instance). Cause: a typed `rgb(0x..)` goes through `[bridge-hex]` in dark, a theme token does not. `hexdark.py` / `hexdark2.py` (in /root/design-scratch) compare every replaced colour: five more of the kind fixed (dragged tab, two labels in assembly_panels, the dragged variable, the colour scale's tick; the drawing ones sit in the always-light area). Classic-dark got `slide.rim/clear`, `color-scale.tick-ink`, `drawing.tip/search-line`; white on the accent is `on_accent(role::surface_panel())`. design-switch and design-even checked: none.
- In the pieces since: **design-next tip `9a5cb73ab2`**, switch `4d8c02a034` (has its four test fixes now), even on top (14 commits, tree unchanged). Only syntax + guard checked: theme's `classic_draws_v0_4_111s_colours` and a compile are still to run (red25 on ymini2 has the new files; its ticket is parked by the lead). The land check compiles and tests all of it.
- **Still to prove:** three pictures differ in zoom (ver-linked-selective-update.light, ver-merge-compare-base.light 04, r-context.light), one way or the other. `design-cre` (cre.log, `CRE-DONE`; ticket 1784287, third in order) plays them three times in both apps -> spark `~/tmp/design/px-c3--re1..re3/{a,b}`. If the old app (a) differs from itself between the three, it is timing.
- Then part 6 (px-c3-6) and part 1 (cr3b), read all lines with `earlyk.py <k>`; then `landprep.sh` and land the four pieces. The picture of the fix (t-drop-asm, own3-isolate, dark) after the picture runs, when spark may be rebuilt.
- main: no conflicts with design-next at 09:17.
- Pickers' test, still open on design-even: Upload 31 high (give it and its row `flex_none`), 62 x 30 round 6 inside Rotation angle (cause unknown: print the box's fill in the ruler), Add custom features' search 10 in (select_item.rs:2631) and URL field 11 in (select_item.rs:~2245), tab name while renamed (workspace.rs:1963) `px(typed_side(2.))`.

## 28 Dec 07:40 UTC, newest first (wins over what stands below)
- design-next's tip is `7b8630dd60` (pieces b92bbb9180, ef88e24689, ce96f3ed9d, 7b8630dd60); switch and even restacked on it. `restack.sh 8` now also runs `piecefix.py` (each piece compiles its own tests).
- 08:20 UTC 28 Dec. design-next tip `ad4a6a61df`: every app crate green on ymini2 (red23, part-studio-ui in full too); Feature Studio Import moved into piece 1, the pieces'
  clippy repeats at the end of red24). `design-red24` repeats what failed before the last fix; `design-red25` follows it (red25.log: RUN25-DONE, RUN26-DONE, RED25-DONE) with
  design-even on top (even.tmp.patch: clippy, sizes, all ten app crates). vibe2's run is redundant (its EXIT 124 was queue time).
- Landing the four pieces: `bash /root/design-scratch/landprep.sh` (ticks both Classic tickets, message, rebase), then the design-land0 unit.
- Classic comparison: parts 2 and 3 clean but for the expected differences; 4 and 5 wait for spark's slot since 07:53, then 6 (cr3.log), then 1 (cr3b.log).
- agent/design-even: tip `3dc3f55bbf`, 13 commits (`restack.sh 13`), chk.sh green, none compiled since the tenth. New: the drawing dialogs' switches
  (lead's decision, docs/DECISIONS.md), a size test rule that a card's switches end where its fields do (`Ruler::measure_switches`), a size test of Insert
  with a configured Part Studio, Insert's shown number in `read_field`, numbers at the field's start in Graphics preferences and Variable Studio's
  configurations. Values written on the model (`value_side`) and in the mass table stay at the right on purpose.
- For the lead: Insert shows a configuration's number but can't take a typed one, and a text input not at all (assembly_behaviors.rs
  `render_insert_config`); Change configuration can. Behaviour, not mine.
- `design-nx9` after nx6: 31 scenes of dialogs no picture has shown yet (nx32-01..04). The timing still waits for its ticket.
- /root/design-scratch/mrg/design-next has no tests/ui-parity now (skip-worktree, to save disk); mrgsync.sh puts it back before a sync.

Older sections: `git log -p -- docs/handoff/design.md`. Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt,
docs/DESIGN.md. Scripts and logs: /root/design-scratch.

## Branches (all on main `eb18df7234`)
- **agent/design-p1**, worktree noshape-wt/design-next, tip `cf4f98014e`: four pieces that land together: shared parts; drawings;
  Part Studio, assembly, Variable Studio; the rest. A trial merge with main has no conflicts.
- **agent/design-switch** (one commit: Move to document and the Release dialog get the shared document switch), lands second, alone.
- **agent/design-even**, worktree design-even (13 more commits: the first points of the step 5 list), lands third.
- `restack.sh 8` puts design-next's uncommitted changes into the pieces and rebases the other two. Not while a run copies the tree.

## Tests
- red20 (ymini2, the pieces before the last fixes): theme, ui, app-core, drawing, variable, release, history, preferences, start, app
  and clippy green. Red: size tests of Part Studio's document pickers, the assembly's menu dialogs, Feature Studio's Import. They
  came up because the size test now hovers every item at each side of a document switch.
- Fixed since, New only: Rotation angle, Upload/Select, six search fields of the pickers, Insert's search field (assembly), the
  room over Import's kinds (`kind_tabs`), the line in Instance properties, the new view's name.
  1 alone (PIECES-DONE).

## Classic comparison (spark, nothing may differ)
- cr3.log parts 2 to 6, then cr3b.log part 1 (CRB-DONE). Pictures in spark's ~/tmp/design/px-c3-<part>.
- Fine: the clock's minutes, a blinking caret, a 3D view still settling, the Release name field's border (#cccccc again), Explode's
  click-away, a drawing's sheet frame dimension, tabs overflowing the tab bar.

## Then
1. Land the four pieces (unit design-land0 runs chkland.sh), tell look the sha, tick RELEASE-NAME-BORDER-CLASSIC.
2. Switch, then even: each rebased, compiled, tested, Classic unchanged, landed alone.
3. New against Classic in time: audlook.sh, unit design-evgo, aud.log. A clear slowdown is fixed before New becomes the default.
4. Pictures (nx31-01 to 05, gallery, nx2nd to nx4th, all queued on spark): each looked at in light and dark at 200 %, the
   whole window to /root/lead-scratch/design/next-15.
5. Step 5 list: /root/lead-scratch/design/step5-list.md.
6. Open, look's: `a_dimensions_arrow_ends_on_an_unbroken_curve`, `a_values_number_has_its_rim_head_on_tilted_and_in_a_closed_sketch`.

## Since 08:00 UTC 28 Dec
- Comparison part 3 is complete (132 scenes): only the expected differences. Parts 4 and 5 wait for spark's slot.
- `form_foot` was defined twice in crates/ui (the tip did not compile): the one in pane.rs is `settings_foot` now. The pieces were
  restacked (tip `34c8b1b8c0`, switch `d417f47ea5`, 9 commits of even up to `1b8c59487e`); the fixed files and the pieces' patches
  were copied into the running red23 (ymini2) and v2 (vibe2). `design-red24` (ymini2, red24.log) repeats what failed before it.

## Four red size tests on design-even / design-switch (28 Dec, 08:33 UTC; from ev-b.log, not compiled since)
- New top commit on agent/design-even (restack is now 14, not 13). In it: Move to document's test opens in `dialog_window` and Add items' kinds
  are `kind_tabs_at` + `tall_tab`; both tests come from agent/design-switch, so move these parts (workspace_tests.rs, release_dialog.rs,
  pane.rs `kind_tabs_at`, ruler.rs) into the switch commit before it lands. ruler.rs: a line hidden under a later card is skipped, a line over
  both columns of a dialog with an upright line between them may be wider than the switch. `form::name_room`, `picker_held`, `picker_height`.
- red25's even.tmp.patch was written again at 08:33 with this commit (628df4bcaa) in it, so red25 compiles and tests it.
- Still open in `every_box_of_the_document_pickers…`: Upload in Select image 31 high (at 588,569), a box 62 x 30 with rounding 6 inside
  "Rotation angle" (382,174; quantity_field.rs), Add custom features' text 10 in (914,210, box 288 x 32) and 11 in (Other documents, 953,159).
- workspace.rs:1963 (a tab's name while renamed) has its text 3 px in: 12 as everywhere, not done.
- 08:47: red24 green (tests and clippy of the finished four pieces). Pieces 1-3 alone failed on `band_to_edge` in main.rs: piecefix.py puts the
  new name in; tips now design-p1 `0ef022824d`, design-switch `d5b0211ad4`, design-even `fd9db960b6`. red25 starts with "clippy app of piece 3/2/1".
  Landing the four waits only for that and the comparison (parts 4-6, then part 1 again).
- 09:06: comparison parts 4 and 5 are in (`earlyk.py` with 4 and 5): part 4 has 26, part 5 fewer than 40 runs with differences. Expected ones:
  669,569-1049,599 (Release name), 432,291-445,301 / 572,472 (branch names in dark, to be confirmed). Not explained yet, look with cmpk.py:
  977,332-985,426 and 977,675-985,769 (r-start-places, rel-settings, docs-account), t-drop-asm.dark 427,310, asm-menu-isolate + own3-isolate
  .dark 494,298-560,393 (120 px), own2-fs-docs.light 338,167 (caret?), 3D views in ver-compare-no-differences, ver-linked-selective-update,
  ver-merge-compare-base.light 04, r-context.light, ver-other-workspace-compare.dark 03. Part 6 runs since 09:04:37.
