# design: current state (2026-12-28 07:15 UTC)

## 28 Dec 07:40 UTC, newest first (wins over what stands below)
- design-next's tip is `7b8630dd60` (pieces b92bbb9180, ef88e24689, ce96f3ed9d, 7b8630dd60); switch and even restacked on it. `restack.sh 8` now also runs `piecefix.py` (each piece compiles its own tests).
- red22 (old tip): green but the assembly's menu dialogs' size test. Fixed since, New only, not compiled yet: number fields under a name rounded 8, Animate's playback, Mass properties' fields (measure.rs), Description 64 high (`two_fields`), Insert's foot line (`form_foot`), Isolate's Component controls 4 px over its select.
- `design-red23` on ymini2 waits for RED22-DONE: sizes, clippy, every app crate, TIP6-DONE, each piece's clippy, RED23-DONE (red23.log; waiter w23.sh).
- Classic comparison: part 2 clean, part 3 clean so far (`ssh spark python3 -I - <k> < earlyk.py` lists a part's differences); 4, 5, 6 and 1 to come.
- `design-nx9` after nx6: 31 scenes of dialogs no picture has shown yet (nx32-01..04).
- design-even's theme test on spark ran out of time in the build queue (EXIT 124): run it again, on ymini2. The timing still waits for its ticket.

Older sections: `git log -p -- docs/handoff/design.md`. Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt,
docs/DESIGN.md. Scripts and logs: /root/design-scratch.

## Branches (all on main `eb18df7234`)
- **agent/design-p1**, worktree noshape-wt/design-next, tip `cf4f98014e`: four pieces that land together: shared parts; drawings;
  Part Studio, assembly, Variable Studio; the rest. A trial merge with main has no conflicts.
- **agent/design-switch** (one commit: Move to document and the Release dialog get the shared document switch), lands second, alone.
- **agent/design-even**, worktree design-even (eight more commits: the first points of the step 5 list), lands third.
- `restack.sh 8` puts design-next's uncommitted changes into the pieces and rebases the other two. Not while a run copies the tree.

## Tests
- red20 (ymini2, the pieces before the last fixes): theme, ui, app-core, drawing, variable, release, history, preferences, start, app
  and clippy green. Red: size tests of Part Studio's document pickers, the assembly's menu dialogs, Feature Studio's Import. They
  came up because the size test now hovers every item at each side of a document switch.
- Fixed since, New only: Rotation angle, Upload/Select, six search fields of the pickers, Insert's search field (assembly), the
  room over Import's kinds (`kind_tabs`), the line in Instance properties, the new view's name.
- red22 (unit design-red22, red22.log): the fixes' tests, clippy, app-core and Part Studio in full (TIP5-DONE), then clippy of pieces 3, 2,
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
