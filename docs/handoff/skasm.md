# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 13:49 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 13:49 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread pinned to Bbedward. Ids only from /root/lead-scratch/roster.md.
  - QUEUED 8b8042a2 (3 commits: measure canvas Origin, spline reach P0, circle 7 px + part midpoint P0s); it folds
    c6e5dc46 / b97b3981. The lead reports lands; on a failure, fix forward from worktree skasm (branch skasm-core7).
    After the land: close TICKETS rows FEEL-SKETCH-SPLINE-PICK-REACH, FEEL-SKETCH-CIRCLE-REACH-7PX and
    FEEL-SKETCH-OPEN-PART-POINT-PICK (all marked skasm; docs-only from this worktree).
    What landed: in_sketch_reach OUTSIDE_SQUARE 5.5 (live's 5 px round the pointer's pixel); sketch eval.rs
    screen_box_distance_to measures curves through a polyline (1% of distance). Sketch Select click takes a lit
    Reference::Implicit Midpoint. Tests in measure_matrix_tests.rs use StandardView::Trimetric (qa/live takes' camera
    is the default Trimetric, not Isometric!): helpers view_default, sketch_entity, sketch_click(_lit).
  - live a5fcab8a: EXTRUDED-CIRCLE-FRAME rows (cap circle EDGES the sketch frame; cylinder FACE Parasolid's). Drop
    circle#14's allowance in measure_matrix_tests.rs when core lands it.
  - NOW: END-CAP-OFFSET-ERROR, UNCOMMITTED in worktree skasm (backup patch /root/tmp/skasm/endcap-wip2.patch +
    loop_offset.rs.bak2). loop_offset.rs offset_outward now grows in 8 steps (fn joined per step, survivors carried).
    frames.rs grown_sharp in end_cap for grow > 0. T1s: loop_offset tests (square, 1001 = 814.41 mm2,
    every_8020_profile_grows) + sheetmetal_frames end_cap_offset_grows_a_slotted_profile_as_live: t127 (vibex8) and
    t130 (Mac: model-core lib 148, frames, clippy) GREEN; t132 full noshape-model 741 GREEN.
    Oracle (t127 dump, checkdump.py with venv/bin/python): 214/216 ok; 40-4093 and 40-4096 at 2 mm miss 1.86 / 0.24
    mm2 (stepping changed nothing). 40-4093: our outline runs A-offset (wall (3.09,5.68)-(1.93,9.99)) straight to
    (3.48,11.93) on the lip's carrier, skipping wall B (2.02,10.67)-(3.67,13.54)'s offset piece (3.98,10.07)-(4.66,11.25)
    that the round buffer keeps (a 0.93 mm2 triangle, twice by symmetry): the slot neck (3.54 mm) closes at 2 mm.
    TEMP test loop_offset::tests::diag_4093 (#[ignore], prints segments) is running as t131 on vibex8 (output
    /root/tmp/skasm/t131.out); REMOVE it before commit. Decide: fix (likely the trace or a join), or land as is (live
    matches on 1001; misses are 2 profiles at 2 mm) and file the rest. Then commit, land, report.
  - Mac rounds: /root/tmp/skasm/mac-t1NN.sh (t130 End cap round, t132 model suite); run
    `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits first.
    vibex8 is fine for builds when no qa timing run holds it (checked 13:23); lead: don't queue behind own Mac run.
  - Still open after: ASM-INSERT-DROP-ANCHOR-SPLINE-PART (bounds are the mesh's, tight; live's camera/box unknown:
    needs a capture), cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
