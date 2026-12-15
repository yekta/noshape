# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 19:1x UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 18:55 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - NEXT (lead 19:1x; live2 answers in /root/lead-scratch/relay/live2-c153-0750.md section "19:0x", read with grep/sed):
    (1) s47 IS a rule: live ranks a TANGENT crossing over a PERPENDICULAR one even 0.11 mm farther: fix in sketch_mode
    infer's crossing min (tangent before perpendicular), fix the wrong inference.rs comment, rp33/rp34 + rp30. (2) Midpoint
    grid: a woken line offers its ENDPOINTS too and the nearer wins (live levels with line 2's start at y 20.24, ours with
    its midpoint 24.23): read the grid rows, refit the uncommitted rest rule below to them, then commit + land both.
  - QUEUED 5ea25aa9 (4 commits: row-48 part 1 POINT_AT_START_REST; spline handle reads "Point" at its tip; spline +
    handle "Min dist"; dump "wokenKinds"). Tell the lead if it fails; fix forward in skasm-mac.
  - UNCOMMITTED in skasm-mac (crates/scene/src/sketch_mode.rs), tests t77 + replays rp36-38 (vibe2, b50) running:
    (1) row 48 hover-line-middle: before a tool's first click a line's midpoint wakes only after a rest of
    POINT_AT_START_REST on its snap (`rested_mid`, from last_move); after a click / in a chain at once as before; a click
    on a midpoint wakes it (`wake_mid` in `place`). live2 6 takes ev1215-sketch-hover-line-middle-{walk-40ms,
    stop-40ms-at-nearest-sample,jump-4px-from-midpoint}--t1/t2 (seeds in /root/live2-scratch/l24/rt/sc + out, staged
    vibe2:tmp/skasm/sc36): no wake. 5 old tests got a rest backdate. live2 measures the grid (0/2/4 px x 150/300/600 ms):
    fit the threshold when it lands. (2) Offset: a click on a point no curve ends at takes the nearest curve within 6.5
    px (live2 offset-pick-hexagon-selfix s126: JF1, the construction circle, 1e-4 mm nearer than the side). Tests
    a_line_midpoint_wakes_only_once_the_line_is_started_as_live2_ev1215, a_click_on_a_lone_point_offsets_the_nearest_curve.
    rp36 = 6 takes + hexagon; rp37 = 29 midpoint seeds; rp38 = rp29's 13. Hexagon still differs at s101 (spline handle
    drag: live moves the END point with the handle and re-solves the fit points; ours moves the tip): not fixed, check
    s126/s133 by hand (python on rp36 json vs out/).
  - live2 selfix re-takes (rp35 on b49): construction-after-spline-click and dimension-model-edge-pick MATCH.
  - s47 (session-sketch-heavy, probe-below-profile-hover): ours PERPENDICULAR(line 3)+HORIZONTAL at (20.102, 3.098),
    1.996 mm from the pointer; live TANGENT(arc 6)+HORIZONTAL at (19.992, 3.098), 1.999 mm: live took the one 0.01 px
    farther, a tie. Asked live2 REQUESTS 12-15 18:32 (end click 2 px left / 2 / 4 px right). No change until answered.
    The inference.rs comment "over VERTICAL + HORIZONTAL 0.1 mm further" (f35fba2c) is wrong (the diag cursor was half
    a pixel off): fix it with the s47 change.
  - Side bug seen (not fixed): the woken circle/arc tangent block pushes `u` (base + off) even when the pointer is near
    base - off (inference.rs ~711): circle 11 gives TangentTo at (15.39, 1.64), the wrong side. Harmless here; check
    LINE-TANGENT-WHICH-SIDE tests before touching.
  - L2EE row: fillet s27 fixed on main (4358d27a); dim-line-midpoint matched (rp24); s97 fixed (queued); probe-below
    s25 to check with rp30 (vibe2 rp30.sh, 4 L2EE seeds) after 5ea25aa9 lands; then close TICKETS row 85.
  - Row 48 left: 5 line2-end-then-start-* (PARALLEL; live2 16:4x control re-take: the original still gives PARALLEL;
    live2 checks a stepped move, wait); hover-line-middle: see above (uncommitted).
  - P2 skasm rows left: 48, 85 L2EE, 873 DEPTH-2021 (needs an OK step from live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
