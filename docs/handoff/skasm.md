# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

## State 12-31 00:15

On main for 0.4.125: the same value gives the same sketch every run; a slotted path's end (three tickets, last commit 58ac6a2b36).

**1. The offset stack** is on main, a0a798b1ce (33 commits, 23:12); its tickets are ticked. No recording is known to have got worse with it. (Corrected 23:20: the replay I had called main's was agent/skasm-planekept's, base 9b98649263 plus its five commits, which main never had.) Still wrong, cured only on planekept: planeedge2 t1/t2 s88 (029d30142f), linetwice t1 s45 (d4df1f1a90), feel-hook t1/t2 s240 (8a7153f14c, the app, SKETCH-DIM-CURVE-OWN-POINT), edgecoin t1/t2 s213 and edgemid2 t1/t2 s495 (8e2c7bd676, the player). ofstrim39 s63 is core's SKETCH-OFFSET-SPLINE-CORNER-RUNS-ON.
- To remove by exact name: the skasm-ppat worktree and its Mac copies; its target on ymini is the target of every check below, so that one last.

**2. Hole table rows** are on main (c81955d70b, 00:08) and in 0.4.125, the pick. HOLE-TABLE-ROWS-LOW and DEPTH-2021-SKETCH-DRAWING are ticked; what is left is HOLE-TABLE-LAST-MM (P3). Its worktree, branch and vibe2 copy are gone.

**3. agent/skasm-line2** (worktree skasm-arccol), 16 commits that main lacks, to land as one: the thirteen of agent/skasm-line (spline value, double-click, plumb with the rightmost, slot of lines cut to its outside, closed path's radii, caps that just touch, arc's end on the Origin's column, clockwise arc's width end, overlapping tiles, WILD-VALUES, a tile on a value, a negative offset on a counter-clockwise arc, the player's double-click), a point dragged past several close ones, two tests' geometry (387f58a8ae), the player's release (2e8b4ed6e8). The pick is made (lead, 00:08): it queues for 0.4.126 as soon as its five checks are green, the slot-cut test included. Still to run: skasm-valt, then skasm-tip.
- **The lead's question (12-30):** a_slot_of_lines_that_comes_back_into_itself_is_cut_as_live is not on main: it is new, with the slot cut (43bb2660bb). It fails only in a tree without the caps commit (5a879732cc), whose rule its 6 mm loop needs. skasm-tip runs it on a tree with both; the stack isn't queued before it passes there.
- qa's four slot misses: slotloopsized s76 and slothooksized s76 are cured by the slot cut (they then stop at s105, which is the caps commit's, and at s91, HOOK-NARROWED, no rule). slotloopgap s49 and slotlowfirst s77: read them in skasm-tip's takes. SKETCH-SIZE-MOVES-JOINED-END is on main (12081c94f4), ticked.
- Green: skasm-wilda (23:28), skasm-pts (23:49; both tests fail without their rule; no take worse than before; two of the ui tests had wrong geometry, fixed in 387f58a8ae).
- threepts s85 (five takes) was the player's fault, not the rule's: it let the button go on the raw spot (6.54 px aside), not on the whole pixel the last move went to, so the point "hadn't rested there". Fixed in 2e8b4ed6e8. **Takes with a held move and a release don't compare between a player before and after it** (nor do scripted double-clicks, e1db32cc24): tell qa when it lands.
- Running, ymini: skasm-valt, then skasm-tip (the caps, offset and release tests each without its fix, sketch and ui tests, 627 takes, clippy, the tiles under feel-flange s216). It replaces skasm-caps and skasm-ofsn.
- Then, after the lead's pick: rebase, the sketch, scene and part-studio-ui tests and the slot takes on the result, land.sh from a full tree.

**Live2's answers:** the hooks show no rule; Parallel on two lines is in SKETCH-PARALLEL-WHICH-TURNS (the click order doesn't matter; drawn first, flatter or lower isn't settled): no code before hm1230-sk-par3a, -par3b are read.

**Next stack: agent/skasm-kept2** (worktree skasm-kept2; line2's commits and five more: the player picks a plane, 33b0b2a47c; a Dimension's arc to a line's end, 164d3bbd1b; the line's end not woken, d5e2c8b42d; a plane tied to a point, 253444c89e; the player really double-clicks, 2175c1be26). ymini2: skasm-ktc (type check and hm1228-sk-ofsstep), -kept2 (tests, four rules taken out), then the 1,015 sketch takes in three parts, each with this stack (kept2n1 to 3) and with main (main9c1 to 3), both with this stack's player.
- **The base is real main, 9c78f36313.** The 548 (of 880 takes) was agent/skasm-line; the 485 (of 650 takes) was agent/skasm-planekept on 9b98649263, which main never had: neither is main's number, and they aren't the same takes. Main's number comes from main9c1 to 3.

**After the release:** a fresh Infento ticket and one for each difference left (Transform 15, Sketch 28 and 10's frame, Fillet 5 and 12, Draft 1, Extrudes 45, 50 to 52, 97), on vibe2.

**Asked of live2:** the slot's end; quarter arcs' second takes (SKETCH-LINE-ON-FROM-ARC-LEVEL: the first show no rule); more shapes of a line, arc, line slot; second takes of arcscusp, closedstay, beadslot2, tilerows.

**spark:** one ticket with a new app for qa's 44 recordings, br3, br4, br6 and the spline pair.

**Parked:** a variable's width on an unsized closed path, SKETCH-HORIZONTAL-FOLDS-OUTLINE, the sheet metal tickets. SHELL tickets are bool's. SKETCH-OFFSET-CURVES is core's.

## Orders in force (the lead)
- One ticket per Mac; my builds run on the Macs; what is private only on vibe2 (one heavy run at a time there). Never wait in a loop for ymini2.
- While a ticket waits: the next open skasm ticket that needs no machine. A ticket for each difference before code; each fix's test must fail without the fix; one commit per fix.
- Reports only for a landing or a failure, five lines at most. Turns end at 170 to 180k with "compact me".

## Sorted, not tickets
- sk39-polygon-count-*: a polygon's count changed on its label moves live's centre by 0.131 mm (44 to 6) and 0.037 (44 to 8), the corner radius kept; ours keeps the centre. Rule not found, not fitted.
- om400-circle-on-line: live makes no circle with its centre on a line's midpoint (one take): its own failure. te150g-p2 s21: a line started 6 px from the Origin, level with it, is VERTICAL with it in live, HORIZONTAL here (one take).
- rim590, sk36, sketch-fully-defined and other old takes probably differ only in when the recorder read the state (a guess): br2 decides.

## Settled, don't go through it again
- ASM-MATE-DRAG-433, Cylindrical: psui's (psui-cyl). rev-* and slider-* are fine. ue470-depth-25 s153: psui's.
- asm-insert-spline-part-ok s4: a loose box round spline faces: leave it. MODELS-1222-SHEET-METAL: hem-jog and loft-basic left, both rare.
- FS-DEFAULT-PLANES-ARE-SHEETS, FS-CHANGED-FACE-OLD-QUERY: low value. ERR-SM-BEND-WORDS: parked with the split piece names.
- LOFT-WIRE-3-PROFILES-SHAPE = LOFT-MID-KNOT (core, parked): with live's knot our face is exact; the knot's rule is not known.
- hm1227 arccentre5/7: coded, fe66947560.

- **INFENTO-MORE-ERRORS, state 00:30** (scripts in /root/tmp/skasm/inf4: chg.py STUDIO prints where a part's difference changes, rgn.py STUDIO N a feature's queries; the rebuilt documents f0, i74 and
  i1d.noshape are there and in vibe2 ~/tmp/skasm/i74, r25.py N prints a feature's regions):
  - f0eedd: Loft 1 and 2, Fillet 3 and Fillet 2 are core's. Chamfer 2 is the version rule above: check in skasm-cv's run.
  - 74d3d6: L-joint's Fillet 2 is core's. Extrude 24, Extrude 32 and Fillet 10: judge after skasm-cv's run.
  - 1dc32b: 334 features differ (343 before b13's fix). The first of them is Extrude 10, the spline's side above, and much hangs on it: judge the rest after skasm-cw. Large wheel tyre's box differs from
    Boolean 2 on (live's is 2.8 mm larger round, volume and faces equal): most likely live's loose box, not looked at.

## Clean up (mine; look first, exact names)
- vibe2 ~/agents/skasm-pr/{clip700 (private), p57, slotui}; ~/agents/skasm-occt57 (ask bool first). ymini2 agents/skasm-dev. ymini ~/noshape-host/skasm-keep/dbg. Here /root/tmp/skasm, /root/keep/skasm-clip. Never /root/skasm-scratch/shellcorpus.
- Branches after the landings: agent/skasm-land4, -land4-bak, -land5, -land6-old, -land6-pre, -land6-pre2, -land6-main1229, -land6-0737, -land6-0830, -after3-0745, -after3-0907, -after3-pre, -closed2-pre, -closed2-wip, -dragbefore, -probe-level, -cs; agent/skasm-second once second2's commits are on main.

## How to run
- Crate tests: rb.sh from the worktree with NOSHAPE_RB_HOST=yminiX NOSHAPE_RB_ONLY=1. The tree is copied when rb.sh starts, not when its turn comes.
- Long runs: `systemd-run --unit=skasm-NAME --collect -E HOME=/root -E PATH="$PATH" -E NOSHAPE_RB_ONLY=1 -E NOSHAPE_RB_HOST=yminiX --working-directory=<worktree>`; logs also in ~/noshape-host/skasm-keep on the Mac.
- Takes: takes.tmp.sh and takes.tmp.lst in skasm-perp (642 takes, tools/ui-parity/play.py with the part-studio-ui test binary). /root/tmp/skasm/pc.py prints a take's clicks and constraints.
- Older notes: docs/handoff/archive/skasm.md.
