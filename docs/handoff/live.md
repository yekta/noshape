# live handoff (2026-12-25 06:18 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 ~02:46)
The rebuilt detail view and hole table takes, then skasm's two seeds (SQUARE-OR-PLUMB, RIM-ON-LINE-END), then the rest in the relay's order. Core, bool and qa have nothing open (core's LINE-EDGES-TILT of 06:03 is answered and closed).
After a drag that may do nothing, never send Ctrl+Z blindly: check the undo step first (nudge a view before each case, so that a stray undo takes only the nudge). Queue finished takes to land as they come.
A declined call: skip that one action, name it in the next report, carry on. Never wait. Kept on purpose in the REST scratch document: the tabs "live2 corners t1", "live2 corners t2" (never delete them), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2" and "live2 tilt try/t1 to t6". In L4's document a stopped take left "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)"; the drawing can't be told from the four that stay, so both are left.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (06:18):** hm1225-drw-table4 t1 (running), hm1225-boxquick t2, hm1225-drw-table3 t2, edgemid2 t1, ses-editlate5 t2, edgemid2 t2, thinmass t1, table4 t2, hm1225-rare-edit t1, t2.
- **L2 (06:18):** hm1225-rare-onto2 t1 (running), hm1225-boxquick t1, rare-poly (two), rare-level t1, asm-dialoghover (two), rare-snap t1, rare-onto2 t2, then hm1225-par3-picks / -drawn321 / -free t1, and the three t2.
- **psui, quick box (06:07, TAKES-1225-SELECT):** hm1225-boxquick (c432/boxq.py): 20 cells; per cell a js step with the selection after the box, one after the click and one with the events' times; shots win30-empty-03 and so on.
- **skasm, PARALLEL-N-LINES (06:03):** hm1225-par3-* (c432/par3.py): which of three lines keeps its direction; read the lines' ends in state.sketch.geometry after the Parallel click.
- **psui, hole tables:** table3 t1 told (04:04, corrected 04:10: its table is the header only); compare t2. table4 (c432/tab4.py) has five rows; lines at x 594, 693, 792, 892, 1006, 1104 and y 410, 443, 476, 510, 544, 577, 610. Readers `c432/tabv.py TAKE`, `c431/dsay.py TAKE`. Then EDGE-MIDDLE edgemid2 and thinmass t1 (Part 2's volume and box).
- **skasm:** rare-onto2 (c432/onto2.py: 4 to 10 px off an ellipse, a conic, a polygon, each at its own place; reader `c432/onto.py TAKE`). rare-edit (c432/redit.py) repeats hm1224-rare-edit with a chamfer that starts ({'tool':'Sketch fillet','menu':'Chamfer'}); hm1224-rare-edit stays unlanded, its Split and Extend are told; delete its two takes once the new pair has landed.
- **Comparing two takes:** `c432/skcmp.py NAME` (sketch states, ids ignored), `c432/pxcmp.py NAME [x0]` (shots), `c432/skw.py TAKE` (what each step changed).
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch may not draw: put a spare one first. The assembly canvas ends at y 961. "Show constraints" is per sketch: on in all cells of a comparison or in none.

## Queued to land
Nothing (rare-onto is on main as e1b5f57cc3, its files are cleaned).

## Done since 02:50 (two takes alike each, landed, in behaviours.md)
sqplumb, rimline, lowicons, lowlevel, rimend, drw-sectline2, edgemid-move, drw-sectiondrag, drw-detail3, asm-bomclose; core's LINE-EDGES-TILT (REST, core/line-edges-tilt-1225) and its round wider than the chamfer (REST, core/round-wider-chamfer-1225, two runs, closed; tabs "live2 wide round t1/t2").

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
