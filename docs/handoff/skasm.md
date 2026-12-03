# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 12:40 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 12:40 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md.
  - MEASURE MATRIX P1: 443/443 (22 lines allowed: KERNEL_TICKETS circle#14 x2, CONTINUOUS_TIE 7 rows, DISCRETE_TIE 4
    rows; both tie allowances ACCEPTED by the lead 12:2x, in DECISIONS). Landed or in the queue with the next item.
  - QUEUED b97b3981 from worktree skasm (3 commits; the last: "Measure takes the Origin clicked in the graphics as a
    point"; t122 green: origin test, clippy, matrix 443, psui measure 30, psui plane 57). Lead wants a report when it
    lands or fails. Design: ui.picked_in_graphics (was planes_picked_in_graphics) takes the canvas Origin;
    PartStudioView::origin_is_point (sketch open or canvas Origin) feeds measured_picks / studio_measure /
    MeasureCache.origin_point. Test measure_feel_tests the_origin_measures_as_a_point_only_when_clicked_in_the_graphics.
  - EXTRUDED-CIRCLE-FRAME rewritten (6c8a9fd6b1): cap EDGES take the sketch frame; the FACE keeps its -X seam
    (DECISIONS 12-02 line 240). Drop circle#14's allowance when core lands it.
  - NOW: END-CAP-OFFSET-ERROR (TICKETS; frames are mine though the row says core). Live ec73-offset
    (docs/parity/end-cap-live-1201.json): Offset 2 mm -> Part 3 18 faces, 48 edges, 4072.051 mm3 (814.41 mm2 x 5),
    box +-14.7, slots gone. The cap is the OUTER loop only (offset 0: 46 faces = 44 sides + 2). Found with shapely
    (/root/tmp/skasm/ecoff.py, venv /root/tmp/skasm/venv): the exact round offset of loop 0 is 814.05 mm2, box 14.7,
    no holes (the slot closes); a full mitre 814.87 (box 14.724). Live = sharp joins only where the offset curves
    meet off-tangent: each segment's carrier offset (line shifted, arc r +-2; the concave r 0.508 grooves vanish),
    survivors extended to meet (the top line meets the corner arc's r 4.12 circle TANGENTLY at x -10.58: solve as the
    foot point), self-overlap (the slot) dropped. Plan: own 2D offset in frames.rs (or kernel-free Rust): raw offsets,
    drop inverted/vanished, intersect neighbours, then resolve global self-intersections by keeping winding >= 1
    regions' outer boundary (or OCCT union of the bands + replacing radius-2 join arcs by extended neighbours). Check
    against 814.41 mm2 and 16 side faces; T1 in frames tests; then ec73-offset replay.
  - Tools: /root/tmp/skasm/mmrow.py <kind> (diff rows), ties.json (live's ties copy). Ours: rsync
    mac:noshape-host/skasm-tmp/mm-ours/. Mac rounds: mac-t119.sh (full), mac-t121.sh (matrix only), mac-t122.sh
    (origin + clippy + matrix + psui measure/plane): sed t1NN, run
    `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits. psui measure
    takes 300 s (one compare test waits a timeout): not a regression.
  - OCCT props_linear is 0.13% off on ellipses (KERNEL-ELLIPSE-LENGTH-PROPS); measure uses its own curve_length.
  - Still open after END-CAP-OFFSET: cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
