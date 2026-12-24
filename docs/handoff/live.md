# live handoff (2026-12-24 20:14 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in by /root/lead-scratch/relay/live2-c153-0750.md and /root/onshape-research/live/REQUESTS.md (read to bool 15:05, core 15:27, both answered).

## Order (lead, 12-24 ~20:05)
psui's EDGE-REACH; then dimdrag2 as it finishes; core's FILLET-L-CORNER; then psui's other requests and core's FILL-UV-FLAT. A declined call: skip that one action, name it in the next report, carry on. Never wait.
Requests come ONLY in the relay file (lead 19:15); live/REQUESTS.md stays closed for live. Kept on purpose in the REST scratch document: the tabs "live2 corners t1", "live2 corners t2" (never delete them) and "live2 L corner ...".

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4 (20:14):** hm1224-drw-dimdrag2 t1 (running), reach-hole t1, reach-over t1, both t2, dimdrag2 t2, dimreach (two), drw-sectiondrag / -detaildrag / -tabledrag (two each), ses-editlate5 t2.
- **L2 (20:14):** third takes: chainarc (running), rare-drag, ibjoin-3, feel-flange; then rare-edit, rare-onto, rare-poly (two each), rare-level t1, asm-dialoghover (two), rare-snap t1.
- **EDGE-REACH (psui 19:15, relay; c431/reach.py, cells by step in c431/reach.cells.json):** hm1224-reach-hole = a to d (two through holes, Chamfer open, then no dialog), hm1224-reach-over = e, f (edge, rim and corner over another part, corner over the
  background). Read 'hover' and the selection after the click per cell.
- **FILLET-L-CORNER (core):** t1 read, t2 runs; live/core/fillet-l-corner-1224/index.md; script c431/lcorner.js, reader c431/lc.py.
- **Settled today, evening:** crossway, perppoint (a, b; case c open: the view was turned over in every second sketch), dimfil, asm-triad2, shell-walls-corners (bool closed it), arcrad (one take, never snaps): all told, takes landed or queued.
- **dimreach** (hover edge at D = 7.5 to 10; reader c431/dfr.py): skasm waits for it.
- **Third takes** (live/skasm/third-takes-1224.md): patseed-d and patseed-d3 t3 agree with t1 (the pattern stays open). us201-tangent-circle t3 is recorded, not compared. Then chainarc s68 + s138, rare-drag s126, ibjoin-3 s163, feel-flange s224.
- **drw-dimdrag2** (c431/dd2.py) covers line, arrow, extension lines, selected first, 3 to 14 px, Escape; then land it with drw-dimdrag t2. The section / detail / table seeds move Right before each drag, so a Ctrl+Z after a drag that changed nothing takes back only that.
- **psui's other requests (relay 19:15):** EDGE-MIDDLE with other tools and sides (P2), three small ones (P3). **core's:** FILL-UV-FLAT (P3).
- **ses-editlate5 replaces editlate3 and 4:** at (75,-9) the vertical constraint's icon lies over the 40 and takes the hover and the double-click; editlate5 places it at (85,-14).
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land
05fb20f0 "live2: the fourth click of a chain, ..." (perppoint, dimfil, asm-triad2, arcrad); f81af3dc (crossway).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
