# live2 handoff (2026-12-09 20:25 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).
Markers go to rt/run.log; wait on them with until-loops.

## Queue (lead 12-09 20:2x/20:3x), in order
0. psui FRONT: B574 dc574-dbl-selected-unselected (kit l24/b574, start block). A double-click on (a) an unselected face, (b) a
   selected face, (c) an unselected edge, (d) a selected edge, as runner steps, plus a live-only reader (js/dc-block.js; CDP presses
   120 ms apart; after1 = the selection after the first press, readMs = time to read it) writing l24/b574/dc-block.json.
   Queued on L2 after the B573 probes (marker "B574 L2 DONE").
   - Expected from B570: dbl on an unselected face/edge → nothing selected; dbl on a selected edge → still selected.
     dc411-face-click-dbl clears the face with Escape before its dbl, so it is case (a).
   - When done: read the per-step selection (rt/out/dc574-*.json) and dc-block.json. Tell psui (agent_status first). Then:
     notes.json, ../b212/apply.py, conv49, scmeta.py; this one IS replayable, so land it.
1. B573 replayable constraint-glyph takes (kit l24/b573, gen.py). Scenes are drawn in the UI (cc153/cc206 pattern); each glyph is
   aimed at by live px with ours_on {"constraint_glyph": "<type>"}. Probe takes cg573-probe-{lines,curves,act} (L2) and
   {points,stack,stack-z4} (L4) write shots/<take>/gpx.json (glyph type → px, read with live's hover flag).
   - Probe findings so far (lines, points), to fix in gen.py SCENES before the real takes:
     (a) Inference adds extra constraints: L1 starting at the origin → origin COINCIDENT; endpoints aligned with the origin or
         other points → point HORIZONTAL/VERTICAL. Shift scenes off the axes and keep every endpoint's x and y ≥3 mm apart.
         Suggested lines scene: L1 (3.3,4.1)-(33.3,4.1), L2 (48.3,-0.9)-(48.3,31.6), L3 (6.2,16.1)-(23.7,28.4),
         L4 (28.1,11.9)-(44.6,26.3), L5 (57.7,2.3)-(72.5,14.6). Constraint clicks go at their midpoints.
     (b) A Point tool click right after another point is lost (P2 and P4 missing, so Midpoint and Symmetric never ran). Draw a run
         of points in one Point tool session, with W(600) after the tool click.
   - Then the real set (lead: the smallest set that covers the rules): placement takes lines (H, V, PAR, PERP, EQU),
     curves (CONC, TAN, EQU arc/circle, FIX circle), points (COI, MID, SYM, FIX point); one stack row (creation order); one z4
     collision (stack + MIDPOINT, 30 wheel notches at world [15,0,0]); actions on the 'act' scene (L1 H + L2 V): hover, click,
     Shift+click, Delete, right-click, one take each.
   - Each take: OPEN + scene + FIT + shot + per-glyph hover/click by px (gpx.json) with ours_on, plus shots. No live-only JS in the
     real takes. Answer facts: live/skasm/constraint-glyphs-1209/index.md. Land with scmeta.py (Show constraints false).
2. Helix via the UI: hx496-revs-5 (sc already drives the dialog). Its curve read is now REST
   (l24/b565/js/helixrest.js: bodydetails + tessellatededges → length, start/end, z range) in place of the FS curvedef.js.
   Queued on L4 after the B573 probes (marker "B568HX L4 DONE"). Read rt/out/hx496-revs-5.json and write it up where the hx496
   answers live.
3. Asked psui, core and skasm at 20:1x for live captures they're waiting on; queue their replies.

## Done this session
- B572 answer (constraint glyphs, z1-z4) → skasm. Seed 30 → bool (live 0.263121 mm³, 5 faces; scratch doc deleted forever).
- Show constraints account setting OFF (read 20:11 via ~/tmp/live/scon.js).
