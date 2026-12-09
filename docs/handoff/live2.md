# live2 handoff (2026-12-09 20:11 UTC): RESUME HERE (full state also in docs/handoff/live.md)

Agent ids only from /root/lead-scratch/roster.md. Reports ≤5 lines. Scratch /root/live2-scratch/l24 (lanes L2 CDP 9342, L4 CDP 9344).

## Lead order 12-09 (re-sent after compaction): state
1. DONE: Show-constraints glyphs, every type, for skasm (batch 572, kit l24/b572). Answer:
   /root/onshape-research/live/skasm/constraint-glyphs-1209/index.md. REQUESTS has an answered row, behaviours.md has a section, and
   skasm was told at 20:0x.
   - Zooms: z1 fit 5.63, z2 4.73, z3 3.16 and z4 0.98 px/mm (z4 = 30 wheel notches; gen.py z4). Analyses are cg572-*.txt
     (b572/ana.py; ~/tmp/live/ovl.py for overlap hover, ztop.py for draw order).
   - Collisions: nothing moves, merges or hides (tile flags hidden/expanded stay false). At z4 icons overlap and MIDPOINT draws
     on top: it is the first indicator and also in a warning state, so it's open which of the two puts it on top. Hover goes
     to the nearest centre, except inside the on-top icon.
   - Takes NOT landed: the sketches are REST-built and the actions ran inside live-only JS (act.tpl.js), so conv49 leaves an
     empty start + "dblclick Sketch 1" only. Replayable takes would need a start file holding the scenes plus runner-step
     retakes. The lead decides whether that is worth it.
2. DONE: bool seed 30 (chamfer): live/bool/seed30-chamfer-1209/index.md, REQUESTS answered, bool told. Live gives 0.263121 mm³
   with 5 faces (OCCT's 0.263 order). Built as REST features in a scratch doc (deleted forever) and read via bodydetails +
   massproperties; script ~/tmp/live/s30/b30.js is the pattern for the next seed. Seed 79 is dropped (bool 19:49: no longer
   differs).
3. WAITING: Helix (hx496-revs-5, chain l24/b565/chainhx2.sh on L4). It needs the FeatureScript endpoint, which still answered
   429 at 20:11. Features, bodydetails and massproperties answer 200. Check with ~/tmp/live/s30/s30.js
   (CDP=9342 KS=... node /root/live-pw/kern/nrunpg.mjs); once it stops 429ing, run the chain.

## Show constraints (ruling 76ad9cf2ae)
The account setting has been OFF since 18:04 and read false at 20:11 (~/tmp/live/scon.js). Takes tick the box inside and record
the setting (show_constraints_account + config_files via l24/scmeta.py).

## Landed / queued
B571 fillet glyphs on main (0d506f07ab). B572: research only (see 1).
