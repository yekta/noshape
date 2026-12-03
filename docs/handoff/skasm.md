# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 10:26 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 10:23 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md. core7 LANDED
    (b9dc1412).
  - MEASURE MATRIX P1: QUEUED c7c314ff (worktree skasm, branch skasm-core7 rebased onto main: 9fddcc9b61 +
    c7c314ff50), 353/443 (from 133). Mac rounds t103-t105 green (core/model measure, clippy, psui measure 29/29,
    readout, the 3 sketch tests, ops measure e2e). If it fails: fix forward in worktree skasm, land.sh again.
  - Rules now in: 3+ picks -> Area, Length totals (Origin counts); whole part beside X -> X alone; connector = its
    origin; sphere Radius/Area/Diameter/Center, point+sphere Min/Area/Center/Max; ellipse radii rows + exact Length
    (measure.rs curve_length; OCCT LinearProperties is 0.13% off on ellipses, kernel props_linear still is: told the
    lead); curve lying in a face -> Face tangent angle + Curvature deviation first; point + full circle exact Max;
    in a sketch: regions in model_picks (measure as faces), Origin beside ONE of the sketch's own picks dropped
    (beside a model pick it counts: sketch-key-l-twice), spline/ellipse picks exact edges (sketch_pick_shape).
    Harness: select() clears v.selection in a sketch (stale Part Studio picks made every sketch row "mixed").
  - REMAINING 90 rows by class (Mac t105 outputs): 87 panel-only, 2 quick names, 1 quick value.
    - ~24 Min+Max sub-row signs flipped: 22 a mate connector picked first (live measures toward the connector),
      ~13 in a sketch where live keeps PICK ORDER across sketch entities / model picks / regions.
    - 44 Max dist rows: some ties (equal max at another point: arbitrary), some real refine errors stuck at a seam
      (ellipse#2 332.301 vs 332.307, cone#2 104.480 vs 104.499, ellipse#6).
    - 9 Center axes dist sign, 6 Max-only sign, s-circle#1/#5 concentric (decode first), s-arc#10 Min point.
  - IN FLIGHT (worktree skasm, UNCOMMITTED on top of c7c314ff50):
    - measure.rs: measure_with sorts connectors last (stable); farthest_near wraps u/v of full-turn faces and t of
      closed edges across the seam (was clamp); T1 seam assert in ellipses_spheres_and_three_picks_measure_as_live.
      Mac round 6 (mac-t106.sh, log /root/tmp/skasm/mac-t106.log) was started with exactly these.
    - PARTIAL (not in t106, not built): scene sketch_mode.rs `PickList {Entities, Model, Regions}`, SketchEditor
      `first_list` + `note_pick()` called at the 3 push sites (sketch_mode model/region click, sketch.rs ~1932).
      TODO: model_picks puts regions first when first_list == Regions; model-core `measure_picks(ctx, sketch, refs,
      refs_first)` (measure_with = false) with shapes ordered refs-then-sketch; call it from
      update_sketch_mixed_measure + sketch_panel_measurement with `first_list != Entities`; matrix harness select()
      sets ed.first_list from the first pick's list. Then Mac round (mac-t104.sh pattern), land.
  - Tools: /root/tmp/skasm/mmcmp.py (classes), mmpanel.py; print only rows being fixed. Live mm-live, ours mm-ours
    (copy from the Mac: ~/noshape-host/skasm-tmp/mm-ours, or vibex9 ~/tmp/skasm/mm-ours). Mac scripts
    /root/tmp/skasm/mac-t104.sh (full) / mac-t105.sh (psui only); run NOSHAPE_RB_HOST=mac (lead 10:0x: Mac slot).
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests now; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
