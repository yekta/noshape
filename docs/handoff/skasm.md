# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 11:46 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 11:46 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md.
  - MEASURE MATRIX P1: 429/443. QUEUED from worktree skasm (branch skasm-core7: the 4 earlier commits + "Measure's Max
    dist finds a planar face's curved boundary exactly"; Mac round t118 green). If it fails: fix forward there.
  - Done this block: farthest_near keeps a PLANAR face's search result only if it beats the boundary edges' by > 2e-7
    (OCCT counts points 1e-7 outside a face as on it; the search stalled off the boundary's farthest point). The 18
    "TESSELLATED" allowances were this and are deleted. Only KERNEL_TICKETS remains in measure_matrix_tests.rs:
    circle#14's 2 lines for EXTRUDED-CIRCLE-FRAME (TICKETS d473ab94d6, owner core, bool's gate; lead: (a) is the fix,
    drop the allowance when it lands). Cause: op_prism seat_circles (kernel features.cpp:352) restarts extruded cap
    circles at gp_Ax2's default x for -d; live keeps the sketch circle's frame (behaviours.md "Extruded cylinder (F)").
    New T1: measure::tests::max_dist_to_a_ring_finds_its_outer_circle_exactly.
  - LEAD ORDER NEXT (11:4x), the 14 left:
    (1) top#2 / offset-plane#12: two parallel planes (Top + Plane 1, 10 apart): live's panel reads "Max dist 10" with
        X/Y/Z Max rows, ours "Min dist" (user's complaint: a different quantity shown). Check the quick row too.
    (2) s-arc#10 (sketch arc + Part 2's top rim): Min dist point off (X 9.234 vs live 9.211, Y 33.769 vs 33.775); the
        min-distance location, probably the same flat-optimum issue on the min side.
    (3) continuous ties: circle#6, cylinder#1/#9, s-circle#3/#7, s-region#1/#3: live's shown dx/dy/dz agree within the
        display tolerance -> named CONTINUOUS_TIE allowance; otherwise find live's rule from 2-3 rows.
    (4) discrete ties ellipse#3, s-line#26, spline#1/#8: live's data is in docs/parity/measure-matrix-live-ties.json
        (live 668dbb772b, lands after its batch 124). Live: reversed, arc#1/spline#1/spline#8 take the SAME geometric
        pair; line#1 and s-line#1 take first pick's END and second's START in both orders (pair differs by order);
        ellipse#1 the first pick's start (342,-10) and x 318 on the second. The file has every edge's FS start/end/dir
        and Part 1's top-face vertex/edge order. My finding (t113 dump, script /root/tmp/skasm/mmties.py): the misses
        look pick-order independent (plane-face#13 = s-line#26's same pair; Part 2's cylinder always its z 20 end, its
        Parasolid v = 0); least-(dz,dy,dx) fits 8/12. Derive the rule from params with the new file.
  - Live also (REQUESTS 07:59): hole circles read Center 10 | Max 11.662 | Min 10 in both orders (the matrix order;
    ours already). Origin: clicked on the CANVAS it is a vertex: + a vertex reads only Min dist 25; + a line edge Min 15,
    Max 25, Length 40 in any order; from the feature list it adds nothing (ours). Check our canvas-click Origin.
  - Tools: /root/tmp/skasm/mmcmp.py, mmpanel.py, mmmax.py, mmrow.py <kind> (ignores allowances), mmties.py (parses DBGMAX
    lines; the debug prints are removed from the code). Ours: rsync mac:noshape-host/skasm-tmp/mm-ours/. Mac round:
    mac-t118.sh (full) / mac-t113.sh (matrix only) / mac-t115.sh (MEASURE_SEL one row): sed t1NN, run
    `NOSHAPE_RB_HOST=mac tools/tiers/rb.sh bash -c "$(cat /root/tmp/skasm/mac-t1NN.sh)"`; touch -c edits. psui measure
    takes 300 s (one compare test waits a timeout; also in t111): not a regression.
  - OCCT props_linear is 0.13% off on ellipses (KERNEL-ELLIPSE-LENGTH-PROPS); measure uses its own curve_length.
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: Mac slot for crate tests; vibex9 builds/matrix; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
