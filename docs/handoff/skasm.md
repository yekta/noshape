# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 13:12 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 13:12 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md.
  - MEASURE MATRIX P1 443/443 (22 lines allowed; ties accepted, DECISIONS). QUEUED b97b3981 (measure stack + canvas
    Origin): lead reports lands; report a land/failure. live a5fcab8a (lands after it): EXTRUDED-CIRCLE-FRAME rows
    (ecf-*, docs/parity/extruded-circle-frame-live-1203.json): cap circle EDGES always the sketch frame (+x, ccw; down,
    Symmetric, Front, Right, part face); cylinder FACE Parasolid's. Drop circle#14's allowance when core lands it.
  - UNCOMMITTED in worktree skasm (branch skasm-core7, on top of b97b3981): (a) End cap offset, (b) the P0 feel test.
  - NOW 1: P0 FEEL-SKETCH-SPLINE-PICK-REACH (lead 12-03: taken from psui; TICKETS row marked skasm, 38113fd845).
    Test measure_matrix_tests.rs a_click_just_off_a_sketch_spline_selects_it_in_its_sketch (iso camera set directly,
    0.063 mm/px about (116,-60.13,0), Sketch 10, ViewportEvent::Click pick None) REPRODUCES (t125: selection [] vs
    [EntityId(24)]). Screen offset to the spline (-5.92, +0.52) px = 5.94 px, nearly level: sketch.rs in_sketch_reach
    outside-region path uses OUTSIDE_SQUARE 4.9 px (box distance), so 5.9 fails. Live clicks select at 5.9 (Part
    Studio too). Live's 3D pick rect: MOUSE_PICK_RADIUS_PX 5 -> 11x11 device px (behaviours 42871) + the curve's drawn
    width; hover data (fc11d 47026: iso 6 px out lit / 7 not; Top 4/5 with constraints on). Fix idea: click reach
    (sketch_pick_at) as live's pick rect (box <= 5 + half the drawn width, ~6), keep hover's 4.9 only if hover data
    needs it; check sketch hover tests (psui sketch feel) don't move. Remove the eprintln "spline pick" from the test.
    Then: t1NN = the test + psui sketch reach/hover tests + clippy; land; report to the lead (5 lines).
  - NOW 2: END-CAP-OFFSET-ERROR. New crates/model-core/src/regen/features/loop_offset.rs (offset_outward: carriers
    moved, vanished arcs dropped, neighbours meet at carrier intersections nearest the old joint (same carrier: the
    midpoint), turned-back pieces dropped, carriers that never meet bridged by a line, then outer_boundary trace
    (split at crossings, rightmost turn from the leftmost piece), merged same-carrier pieces). frames.rs grown_sharp
    (outer wire -> Seg loop chained, -> Segment2d, make_face_2d) used in end_cap for grow > 0 (else OCCT as before).
    T1s: loop_offset tests (square; 1001 = 16 sides, 814.41 mm2, 14.7) + sheetmetal_frames
    end_cap_offset_grows_a_slotted_profile_as_live (18 faces, 48 edges, 4072.051 mm3): t124 GREEN; clippy t123 clean.
    TEMP test loop_offset::tests::dump_all (marked TEMP-DUMP) must be REMOVED before commit. Oracle: rsync'd dump
    /root/tmp/skasm/lo-dump.json (t125, 256 samples per arc) -> `/root/tmp/skasm/venv/bin/python
    /root/tmp/skasm/checkdump.py /root/tmp/skasm/lo-dump.json` (sharp must contain the round buffer and lie in the
    mitre one; earlier 16-sample dump showed misses <= 2.8 mm2 on 40 Series, likely sampling: recheck). Then commit,
    t-round (model-core lib loop_offset, model sheetmetal_frames, clippy), land, ec73-offset replay if cheap.
  - Mac rounds: /root/tmp/skasm/mac-t12N.sh (t123 full End cap, t125 dump + spline test); run
    `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits first.
  - Still open after: cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
