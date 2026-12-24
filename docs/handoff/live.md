# live handoff (2026-12-24 14:20 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in by /root/lead-scratch/relay/live2-c153-0750.md and /root/onshape-research/live/REQUESTS.md (read to skasm 13:15, core 12:25).

## Order (lead, 12-24 12:5x)
1. psui's drags and boxes, second takes. 2. DIM-DRAG-KINDS, own curve / other curve first. 3. core's synthetic thread edge (done). After each pair tell who asked.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L4:** hm1224-drw-leaderdrag2 t1 (running), -asm-box3 t1 + t2, -drw-leaderdrag2 t2, -ses-editlate3 t1, second takes of asm-triaddrag, asm-dialogdrag, drw-dimdrag,
  then drw-sectiondrag / -detaildrag / -tabledrag (two takes each), ses-editlate3 t2.
- **L2:** hm1224-dimown-radius t1 (running), -dimown-diameter t1, -dimkinds0 t1, -dimown-radius t2, -dimown-diameter t2, -crossway t1 + t2, -perppoint t1 + t2, then
  rare-edit, rare-onto, rare-poly, asm-dialoghover (two takes each).
- **asm-box3 replaces asm-box2** (don't land box2): there every box starting at y 965 began on the tab bar and drew nothing (p2-lr, half-lr, half-rl, all-lr, add-lr, Escape void).
  Valid and alike in both box2 takes: a crossing box selects both touched parts, a box to the right round Part 1 selects it, nothing lights while held; with a FACE selected first, a
  crossing box changes nothing. In box3 check in the pixels that a box shows in every -held shot (tint), then tell psui: Escape, half boxes, Shift / Ctrl.
- **dimown** (c431/dk1.py; skasm 12:17): value 10 px above the pointer, its own or another curve 4, 5, 5.5, 6, 7 px below the pointer. A radius value is CENTRED on its placing click
  (the older "Ø12" note, click = ink's left top, doesn't hold for it). `python3 c431/dchk.py TAKE` measures ink and curve from the 'drawn' shot: check it for radius AND diameter before
  trusting a take; `python3 c431/down.py TAKE` reads what is lit at the hover and what the drag moved. The first version (pointer 23 px below the value) is deleted.
- **After dimkinds0 (layout):** write DIM-DRAG-KINDS (a), (b), (c), (g), then (d) to (f), then (h)'s straight line (skasm 12:04 to 12:15).
- **skasm 12:32, 13:15:** crossway = CROSS-DRAWN-WAY; perppoint = PERP-PLUMB-NO-ORIGIN with its three questions (cases a, b, c in the shots' names). c431/ses3.py.
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land (vibe2; look for the titles on main)
- "live2: drawing views dragged by an edge, several assembly parts dragged together (two takes each)", "live2: drawing selection boxes, second take (Escape, Shift, both ways round)".

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box (Escape takes the box off, the release selects nothing).
  One take so far: asm-dialogdrag, asm-triaddrag, drw-dimdrag.
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate3 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
