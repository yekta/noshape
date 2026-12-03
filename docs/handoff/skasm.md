# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 11:15 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 11:15 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md.
  - MEASURE MATRIX P1: 415/443. QUEUED from worktree skasm (branch skasm-core7, 4 commits, the last 947349c9b5;
    folds dbedcae4 + c7c314ff). Mac round 11 green (core/model measure, clippy, 3 sketch tests, matrix, psui measure
    29/29, ops measure). If it fails: fix forward in worktree skasm, land.sh again.
  - In since 353: connectors last (also after sketch picks); Max dist across seams; sketch PICK ORDER (scene
    sketch_mode PickList / first_list / note_pick / first_pick; model_picks puts regions first; MixedKey 4th field
    refs_first -> model-core measure_picks); line square to an axis: Center axes dist from axis to line; max_row: equal
    pairs -> least (dz, dy, dx) (fits 8 of 12 discrete ties), best <=4 distinct starts within 1 % refined (ellipse#2);
    point on a full circle's axis -> Min/Max to the circle's start (c + x_dir r). Matrix test: TESSELLATED (18 named
    lines, live 0.001 off measuring its tessellation) and LIVE_PICKS (s-circle#1/#5: live's click took the centre).
  - LEAD ORDER NEXT (11:1x):
    (1) circle#14 (connector at Part 2's rim centre, z 20): ours measures to -X, live +X. Kernel circles get x_dir from
        the sketch plane (build.cpp case 2, pm.ax2_at): check Part 2's sketch plane x and whether edge_info's x_dir
        flips with edge orientation / the prism's top cap; match live (may show in arc starts too). Land.
    (2) the 4 discrete ties least-(dz,dy,dx) misses: ellipse#3 (Z +10), s-line#26 (X +30), spline#1/#8 (+30,+5): needs
        each shape's direction; maybe dump Max dist points (a, b) into the ours JSON to find the rule.
    (3) continuous ties (circle#6, cylinder#1/#9, s-circle#3/#7, s-region#1/#3, plane-face#3/#17, s-region#10...): where
        live's shown dx/dy/dz agree within display tolerance -> named CONTINUOUS_TIE allowance; where a component
        differs, find live's rule from 2-3 rows (nearest the pick? first along the parameter?), ask live for captures.
  - Tools: /root/tmp/skasm/mmcmp.py (classes; ignores allowances), mmpanel.py, mmmax.py (near/far), mmrow.py <kind>.
    Ours from the Mac: rsync mac:noshape-host/skasm-tmp/mm-ours/. Mac round script: mac-t111.sh pattern (sed t106 ->
    t1NN), run `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits.
  - OCCT props_linear is 0.13% off on ellipses (told the lead); measure uses its own curve_length.
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests now; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
