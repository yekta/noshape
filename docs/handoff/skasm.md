# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 17:55 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 16:44) is in docs/handoff/archive/skasm.md.

## Now

- **On main:** P1 (the click lost after press, hold, drag) and b12 (d0d76143, 17:28, both of its sentences in the v0.4.118 notes, eight tickets ticked).
- **edgecoin = agent/skasm-edgecoin (worktree skasm-exact), 32efba7622 and 048a56e01d on main f31bc3c9a5, not queued yet:** a constraint tool's
  unused copy of a part's edge goes with the tool; a part edge's middle reaches as far with no tool as with one. Green: clippy, whole UI crate (1,460),
  2,003 takes (none worse but the four bk471 takes at s139, expected until live2's retakes). qa's four app takes (unit skasm-e9, e9.log, beside main's app):
  edgemid-face t1 the same as main (179 of 187; s173 is a Part Studio pick 8 px inside a face, psui's), edgecoin t1 165 of 182 (main 163), two still playing.
  **When they are through and none is worse: git fetch, git diff --stat origin/main...HEAD, land.sh from skasm-exact in a unit, by 22:00 for the 05:00 cut.**
  On main: one sentence for the notes to the lead, tick SKETCH-EDGE-CLICK-AFTER-TOOL. Stays different in edgecoin t1: s206 (P3), s213, s225 ... s297 (focus, b13).
- **b13 = agent/skasm-b13 (worktree skasm-next), head d6cbd0fc75, nine commits, still on the OLD edgecoin (feaaafac36); next cut, not tonight.** Uncommitted
  there, commit one fix each when green:
  1. scene sketch_mode.rs accept_text: a free point under the text's second corner comes to the corner (SKETCH-HOVER-PLANE-POINT-PLACE).
  2. the same file, near_along: Vertical and Horizontal carried onto a line or a model edge only within 7.5 px along it (SKETCH-LINE-END-PULLED-PLUMB).
  3. sketch drag_hold.rs, solver.rs: of a Parallel pair the end nearest to the pulled one gives way (live, 55 of 55 pulls).
  4. part-studio-ui sketch_label_feel_tests.rs: a drawing tool's first click over icons, values and an open box (tests only).
  Running: skasm-j1 (ymini2, one ticket for sketch, scene, first-click UI tests; j1.txt), skasm-tx (spark, text and edge tests; tx.txt).
  After edgecoin is on main: git rebase --onto origin/main feaaafac36, then the full run (sketch, scene, whole UI crate with no filter, model-core, ops, the
  2,003 takes with vibe2's p9.sh PROGRAM SRC LIST OUT PARTS against e9, sc183-chamfer-drag, clippy).
- **Infento's pick (b13's 0a13cfd28e, crates/ops/src/parity.rs):** unit skasm-pk on ymini (pk.txt; logs ~/noshape-host/skasm-keep/pk/<studio>.{new,old}.log),
  ten studios set up as models of their own, since parity_models skips assemblies. In 1dc32b the edge of four faces now gives Fillet 2 one edge. To read: Fillet 2's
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
