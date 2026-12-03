# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 12:35 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 12:35 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md.
  - MEASURE MATRIX P1: 443/443 (22 lines allowed). QUEUED from worktree skasm (branch skasm-core7: 5 earlier commits +
    "parallel planes' Max dist, true Min dist point between circles"; t119 full round + t121 matrix green). If it
    fails: fix forward there.
  - Done: two parallel planes read Max dist (measure_picks, only_planes); refine_min alternates nearest points after
    OCCT's part_distance (s-arc#10; kept only where the distance shrinks, so ties keep OCCT's pair). T1s
    two_parallel_planes_read_their_distance_as_max_dist, min_dist_between_an_arc_and_a_circle_lies_on_their_centres_line.
  - Allowances in measure_matrix_tests.rs, ACCEPTED by the lead 12:2x (DECISIONS): KERNEL_TICKETS circle#14 (2 lines,
    drop when EXTRUDED-CIRCLE-FRAME lands); CONTINUOUS_TIE (7 rows: X-Y length within 0.002, Z exact); DISCRETE_TIE
    (ellipse#3, s-line#26, spline#1/#8: X/Y/Z up to sign). Live's tie points are where its optimizer stops (live's
    measure-matrix-live-ties.json, 668dbb772b: no rule fits more than 10 of 12 pairs).
  - EXTRUDED-CIRCLE-FRAME rewritten (6c8a9fd6b1, lead 12:2x): cap EDGES take the sketch frame; the FACE keeps its -X
    seam (DECISIONS 12-02 line 240, text23 s17); extrude down / symmetric / other planes unrecorded in live.
  - IN FLIGHT (worktree skasm, uncommitted, Mac round t122): the canvas-clicked Origin measures as a point (live
    mrq-origin, REQUESTS 07:59 notes): ui.planes_picked_in_graphics renamed picked_in_graphics and takes the Origin
    picked in the graphics; PartStudioView::origin_is_point (sketch open or canvas Origin) replaces in_sketch in
    measured_picks / studio_measure / MeasureCache (field origin_point). New test measure_feel_tests
    the_origin_measures_as_a_point_only_when_clicked_in_the_graphics (Bench "origin-click": canvas Origin + edge y 30
    -> quick "Min dist 30"; list Origin + edge -> "Length 40"). Green -> commit, land, report.
  - Next after it: my handoff's older items (END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip); ask the lead.
  - Tools: /root/tmp/skasm/mmrow.py <kind> (diff rows), ties.json (live's ties copy). Ours: rsync
    mac:noshape-host/skasm-tmp/mm-ours/. Mac rounds: mac-t119.sh (full), mac-t121.sh (matrix only), mac-t122.sh
    (origin + clippy + matrix + psui measure/plane): sed t1NN, run
    `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits. psui measure
    takes 300 s (one compare test waits a timeout): not a regression.
  - OCCT props_linear is 0.13% off on ellipses (KERNEL-ELLIPSE-LENGTH-PROPS); measure uses its own curve_length.
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
