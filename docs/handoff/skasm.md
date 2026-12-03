# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-03 09:26 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- 12-03 09:26 RESUME HERE (newest; the only current block; older blocks are in the archive).
  - Thread: fresh one pinned to Bbedward (lead 09:00). Ids only from /root/lead-scratch/roster.md. core7 LANDED
    (b9dc1412); psui told.
  - MEASURE MATRIX P1, worktree /root/projects/noshape-wt/skasm (branch skasm-core7): commit 7347ec4eae + UNCOMMITTED
    edits on top, not landed. x9-t99 failed 3 psui sketch tests from 7347ec4eae (the 4th, hover-feel, was load; passes
    alone). Uncommitted fixes:
    - menus.rs: `measured_picks(sel, in_sketch)` (no whole parts; Origin only measured in a sketch, live
      sketch-key-l-twice s12 "Point"); studio_measure(ctx, sel, in_sketch) uses it; MeasureCache has `in_sketch`;
      selection_readout's count = measured picks; whole part + X measures X alone (early None only if ALL are parts);
      no X/Y/Z sub-rows under a distance < 1e-7 (live: 61 rows of 0.000, none with sub-rows).
    - sketch.rs mixed_key fallback skips a text (`sketch_text_readout(cx).is_none()`): fixes the text Area test.
    - measure.rs: resolve_shapes `_` arm: a mate connector = vertex at its origin; generic `_` pair: edge+face ->
      Min, Max, Area, Length (else Min, Area, Max); line+plane Parallel dist from line to plane; Center dist (line or
      point + circle) always from the centre; circles + default plane keep Length / Curvature deviation (panel; the
      old parity-open-1120 ms3 capture was the quick line; T1 updated with quick_line asserts).
    - ops query.rs query_measure: whole parts dropped, the rest measured, note kept; e2e measure_takes_no_whole_part
      updated (part + top face = the face's rows). Needs the ops e2e run before land.
    - measure_matrix_tests.rs has TEMPORARY `DBG` eprintlns in measure() (drop before commit).
  - TODO NEXT (not written yet): 3+ picks -> totals only (Area, then Length; live cylinder#19, vertex#24), and the
    Origin counts as a pick there (origin+2 vertices -> nothing, vertex#25): measure_shapes `shapes.len() > 2` ->
    face_area + edge_length; measured_picks keeps the Origin when sel.len() > 2 (same in model measure()).
  - RUNNING: x9-t101 (rb.sh bg, log /root/tmp/skasm/x9-t101.log; script x9-t101.sh: core lib measure, model measure,
    clippy, the 3 sketch tests, matrix + DBG, psui measure). Queued for a vibex9 slot at 09:2x (core parity + psui
    release held both). If the thread restarted it is orphaned on vibex9: check ~/tmp/skasm/t101*.txt there.
  - SKETCH CONTEXT (110 rows, all ours quick []): ui_state falls back to the stale measure_panel_state when
    ui_sketch_measure returns None (its readout is always []). The DBG lines in t101m.txt show ed.selection / model
    picks per selection: find why sketch_readout is empty (readout_entities filtered by sk.entity? sketch_data None?).
  - Open: ellipse edges (12x6 at 330,-10): ours Length 58.207 vs live 58.131 (exact) and no ellipse rows (live:
    Min radius, Ellipse center, Min rad pt, Max radius, Ellipse center, Max rad pt, Length); measure.rs has no
    ellipse rows at all; check whether our extruded ellipse edge is a true Ellipse curve. Max dist sample points
    (13.022 vs 13.029; equal-distance pair picked differently, arc#1).
  - Tools: /root/tmp/skasm/mmcmp.py (classes), mmpanel.py (panel-only diffs by row names); print only the rows
    being fixed. Live files /root/tmp/skasm/mm-live, ours mm-ours (copy from vibex9 ~/tmp/skasm/mm-ours after a run).
    Count 133/443 before these fixes.
  - Land: after t101 + ops e2e green: drop DBG, commit, `git fetch -q origin && git diff --name-only origin/main |
    xargs touch -c`, land.sh from worktree skasm. Report count to the lead.
  - Still open: END-CAP-OFFSET, cs105 parametric fit, sw93-scale-flip; Delete face 2 parked.
  - Hosts: vibex9 builds/matrix; Mac slot used by lead-macwatch; vibex8 qa timing: don't build there.
- Mac script: /root/tmp/skasm/mac-t77.sh (T dir falls back to ~/tmp/skasm off the Mac). vibex8 crate tests:
  /root/tmp/skasm/x8-g1.sh pattern. Replays: uipr2.sh on vibex8 (r67 last).
- qa had filed no sketch rows from depth batches 98-111 by 00:00; the measure P1 comes first now.
