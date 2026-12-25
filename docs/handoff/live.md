# live handoff (2026-12-25 02:49 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 ~02:46)
The rebuilt detail view and hole table takes, then skasm's two seeds (SQUARE-OR-PLUMB, RIM-ON-LINE-END), then the rest in the relay's order. Core, bool and qa have nothing open.
After a drag that may do nothing, never send Ctrl+Z blindly: check the undo step first (nudge a view before each case, so that a stray undo takes only the nudge). Queue finished takes to land as they come.
A declined call: skip that one action, name it in the next report, carry on. Never wait. Kept on purpose in the REST scratch document: the tabs "live2 corners t1", "live2 corners t2" (never delete them), "live2 L corner ...", "live2 uvflat ..." and "live2 floor t1/t2".

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (02:49):** hm1225-edgemid-move t1 (running), hm1225-drw-detail3 t1, hm1225-drw-table3 t1, drw-sectline2 t2, edgemid-move t2, drw-sectiondrag t2, detail3 t2, table3 t2, ses-editlate5 t2, edgemid2 (two), thinmass t1.
- **L2 (02:49):** hm1225-lowicons t1 (running), hm1225-sqplumb (two), hm1225-rimline (two), lowicons t2, lowlevel t2, rimend t2, rare-onto t1, rare-edit t2, rare-onto t2, rare-poly (two), rare-level t1, asm-dialoghover (two), rare-snap t1.
- **psui, drawing drags** (readers `python3 c431/dsay.py TAKE`, `c431/secl.py TAKE`, `c432/bb.py TAKE` = boxes of changed pixels): the detail view and its circle on the parent told from detail2 t1; detail3 (c432/drwn.py) repeats it with label, second rim place, centre and parent; table3 has nine places of a hole table. sectline2 t1 told (letter, label, Top). When both takes are in: compare, behaviours.md, land, tell psui; then delete the dumps of detail2 t1, detaildrag t1, tabledrag t1, drw-dimdrag t2 by name.
- **psui, an edge's midpoint:** edgemid-face settled (t1 = t2, told, in behaviours.md). edgemid-move (c432/midmove.py) answers: does one more px turn the lit edge into the midpoint's mark alone, and where the midpoint lets go. Readers `c432/emf.py`, `c432/emp.py` (pixels; the state calls a midpoint kind EDGE). Then EDGE-MIDDLE hm1224-edgemid2 and hm1224-thinmass t1 (Part 2's volume and box).
- **skasm:** `python3 c431/rim.py TAKE` reads sqplumb, rimline, rimend, rimup; `python3 c432/lowt.py TAKE` reads lowicons, lowlevel, lowwide.
  - lowicons: is it the hover or the constraint icons that turn PERPENDICULAR into HORIZONTAL (LEVEL-ACROSS-LOW)? "Show constraints" was on in only one of the sketches before. Also the 8 mm cell that drew no line.
  - rimup settled (t1 = t2, told, in behaviours.md). rimend t1 told, t2 to compare.
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch may not draw: put a spare one first. The assembly canvas ends at y 961. "Show constraints" is per sketch: on in all cells of a comparison or in none.

## Queued to land
4e2ab7a399 (five commits): the triad after a drag (asm-triad3, 4, 5), a dimension's value lights from 7.5 px (dimreach), edgemid-face, rimup, drw-sectline. Once on main: `python3 c431/clean.py NAME--tN ...` removes a landed take's recording and shots (all of them two takes).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
