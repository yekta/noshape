# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 10:23 UTC. Read docs/DECISIONS.md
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
  - NEXT (90 rows left): panel sub-row values/signs (LinearLimit X/Y/Z: grouped by /root/tmp/skasm/mmpanel.py),
    concentric sketch circles s-circle#1/#5 (live Min=Max=6, Length 37.699: decode first), cone/torus Max dist
    104.480 vs 104.499 (max_row refine), connector + sphere sub-row signs (sphere#6).
  - Tools: /root/tmp/skasm/mmcmp.py (classes), mmpanel.py; print only rows being fixed. Live mm-live, ours mm-ours
    (copy from the Mac: ~/noshape-host/skasm-tmp/mm-ours, or vibex9 ~/tmp/skasm/mm-ours). Mac scripts
    /root/tmp/skasm/mac-t104.sh (full) / mac-t105.sh (psui only); run NOSHAPE_RB_HOST=mac (lead 10:0x: Mac slot).
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests now; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
