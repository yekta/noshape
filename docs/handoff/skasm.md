# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 19:47 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **On main:** P1 (the click lost after press, hold, drag) and b12 (d0d76143, 17:28, both of its sentences in the v0.4.118 notes, eight tickets ticked).
- **edgecoin (76b82c9c, worktree skasm-exact; don't touch it) is in the land check since 19:33** (daemon.log on vibe2, `grep -a skasm-exact`). A constraint tool's unused
  copy of a part's edge goes with the tool; a part edge's middle reaches as far with no tool as with one. When it's on main: one sentence for the notes to the lead ("In a
  sketch, a click on a part's edge right after a constraint tool selects the edge again instead of nothing"), tick SKETCH-EDGE-CLICK-AFTER-TOOL, delete vibe2's
  ~/agents/skasm-exact/target (6 GB; keep its src while p9.sh reads the takes there). If it fails: ~/land/results/*-skasm-exact-*.out, fix forward, by 22:00 for the 05:00 cut.
  Stays different in edgecoin t1: s206 (P3), s213, s225 ... s297 (focus, b13).
- **b13 = agent/skasm-b13 (worktree skasm-next), head 63d576c71d, seventeen commits, all committed, still on the OLD edgecoin (feaaafac36); next cut, not tonight.** The newest five:
  1. 169906393c the rest of the Parallel rule (fixed end passed over, double tie the right end, a joined end slides along the third line): green on spark, 23 of live2's
     pulls as tests. It lands only once live2's second takes agree.
  2. 75a4f8e514 an assembly opened again from the store builds no source of a stored studio: tests green (assembly 192); the time is still to be measured. Before, on
     spark's scissor-lift: 25.6 s with a full store, 29 s without. That the test fails without the fix hasn't been checked.
  3. c539cd7560 tests only: a drawing tool's first click over icons, values and an open box. 4. 4d7f325d6d Offset's arrow within 4 px on screen. 5. 63d576c71d a finished
     pattern's spacing once, where the tool had it (SKETCH-PATTERN-SPACING-TWICE). **3 to 5 have not been compiled or run yet.**
- **Running, don't start again** (watch each unit with systemctl is-active, results in /root/tmp/skasm):
  skasm-tz (spark, building the release CLI, then mq3.py: two openings with an empty store, three with a full one; tz2.txt), then skasm-tq (spark: scene, the pattern,
  a_step_of_a_take and first-click UI tests of 3 to 5; tq.txt); skasm-j2 (ymini2, set aside behind the release's: sketch, scene, first-click, model-core; j2.txt; its waiting copy
  has 3 to 5); skasm-pk2 (ymini 52011: Infento 1dc32b, scissor-lift 2d82a0 and d7ea10, every feature that differs with and without the fix; pk2.txt).
- **After edgecoin is on main:** git rebase --onto origin/main feaaafac36, then the full run: sketch, scene, whole UI crate with no filter, model-core, assembly, ops, clippy, and
  the takes on vibe2 (p9.sh PROGRAM SRC LIST OUT PARTS; lowest priority, pause above load 60 with skasm-unlp's script unlp.sh). List b12f/y27.lst (3,689 = the 2,003 and the 1,686);
  baselines e9.res and ec-unl.res (both edgecoin's build). Look at sketch-offset, sketch-offset-open-chain, sc183-chamfer-drag, sk37-linear-pattern-then-dim-edit, sk38-linear-*.
- **The 1,686 recordings that were in none of my lists have all played on edgecoin's build:** 1,469 match, 124 partly played, 93 differ (ec-unl.res; the takes in unl/). New: the
  pattern's spacing, and P3 SKETCH-POINT-ONTO-CIRCLE-TOP. Read and left: three lines made Parallel (known, no rule), el466-*, cp465*, dimown-*, rim590/rim592 (a click read
  while the circle is still being drawn), used22-* s33/s34 (the player's model), skdim18-circle-rims-normal s19 (an exact tie, live's two takes differ), sh419 s29 (one old
  take whose pointer jumps), tc586-rim-tangent s77 and tr165-* (known kinds, not traced further).
- **Infento's pick (b13's 0a13cfd28e, crates/ops/src/parity.rs):** ten studios scored, none worse with it (18:33); skasm-pk2 on ymini lists every difference of 1dc32b, 2d82a0, d7ea10 (pk2.txt).
  They are set up as models of their own, since parity_models skips assemblies. In 1dc32b the edge of four faces now gives Fillet 2 one edge. To read: Fillet 2's
  volume (was 162.188 mm3 too much, should be about -5.771) and whether any of the other nine changes. Tell core.
- **The Spline's lost first click: no fault** (constraint icons were shown; the take plays with them hidden since e844260eb5). P1's round 2 on spark is cancelled.
- **live2 still to come:** hm1226-tie-equal, hm1226-tie-block, second takes of the four Parallel takes (change the rule only if they say otherwise), chadrag t2,
  the four bk471 retakes, a text's second click on a free point, a line's end and a corner. REQUESTS.md is closed; relay /root/lead-scratch/relay/live2-c153-0750.md.
- skasm-b17 (app replays) is set aside on spark by the owner's order (~/.slot-aside-first): leave it.

## Next

1. Open: 22 + 13 undecided "Show constraints" takes, SPLINE-ARM-DRAG-IN-APP (1 to 2 um), SKETCH-OFFSET-DISTANCE-FROM-CLICK, MEASURE-ARCS-MIN-MAX, SK28-SELECT-FOCUS,
   P3 SKETCH-EDGE-BEHIND-EDGE, SKETCH-EDGE-REACH-HALF-PIXEL, SKETCH-UNSOLVABLE-LINE-STRETCHED. ue470-depth-25 s153 is psui's.
2. Infento's speed: the 37 s of CPU by feature type on a quiet Mac, take only the largest part, time it once in the app.
3. The app replays (skasm-b17) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, SKETCH-POLYGON-ELLIPSE-CONIC, SKETCH-FILLET-ARROW-458, DEPTH-0750,
   SKETCH-LINE-FROM-EDGE-VERTICAL, ASM-SELECT-OTHER-POPUP, ASM-FASTENED-EDGE-ORIENTATION, ASM-INSERT-TWO-CLICKS-ONE-INSTANCE.
4. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
5. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.
6. Then the next open sketch and mates tickets by priority, daily work first.

## Clean up (look first, exact names)

- After skasm-pk: ymini agents/skasm-next (48 GB), skasm-keep pk, pk-m.sh, pk.diff, sci, mqw, inf. After b13: ymini2 agents/skasm-next.
- After edgecoin: vibe2 ~/agents/skasm-exact, ~/tmp/skasm/p1/{e9,ec}, ks, bk, b13a, spd. spark ~/tmp/skasm/{p1x, pp, appr, mb17, mdq, dqs}, agents/skasm-exact.
- Tags skasm-b11-pre*, skasm-b8-pre, skasm-pre-trimdrop, skasm-b13-wip, skasm-b13-pre, skasm-edgecoin-pre.

## How to run

- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=<host> NOSHAPE_RB_ONLY=1 (without ONLY it falls back to vibe2). One waiting ticket per Mac.
- Takes: vibe2 ~/tmp/skasm/p9.sh PROGRAM SRC LIST OUT PARTS, nice 19, 8 at once, 4 while a land check runs. Lists: /root/tmp/skasm/b12f/y25.lst (2,003), y26.lst (667).
  Here: rsync the results to /root/tmp/skasm/<dir>, bash cmpv.sh <dir>, python3 cv.py OLD NEW (baselines v9, v24n, e9 = main + edgecoin).
- The player needs NOSHAPE_PART=i/n (0-based). Older notes: docs/handoff/archive/skasm.md.
