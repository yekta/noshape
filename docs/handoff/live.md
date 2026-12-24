# live handoff (2026-12-24 19:00 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in by /root/lead-scratch/relay/live2-c153-0750.md and /root/onshape-research/live/REQUESTS.md (read to bool 15:05, core 15:27, both answered).

## Order (lead, 12-24 16:1x)
DIM-DRAG-KINDS, then CROSS-DRAWN-WAY and PERP-PLUMB-NO-ORIGIN (skasm waits for all three), then what psui still asks in REQUESTS, then core's synthetic requests. Synthetic only. Tell who asked after each pair.
Shell walls that touch are settled (bool and the lead told; bool/shell-walls-touch-1224): along a sheet OK and unchanged; along a line or in one point an error.

## Next (both lanes record by themselves; order in l24/c420/L2.q and L4.q; l24 = /root/live2-scratch/l24)
- **L2 (19:00):** hm1224-perppoint t1 (running), arcrad-0 / -p2 / -p4 / -m4 / -p6 / -p9 t1, dimfil t2, third takes (below), rare-edit, rare-onto, rare-poly (two each), rare-level t1, asm-dialoghover (two), rare-snap t1.
- **L4 (19:00):** hm1224-crossway t2 (running), perppoint t2, us201-tangent-circle t3, asm-triad2, drw-dimdrag2, dimreach (two each), drw-sectiondrag / -detaildrag / -tabledrag (two each), ses-editlate5 t2.
- **DIM-DRAG-KINDS:** radius, diameter and the 3 to 5 px cases settled, told and on main (three pairs). Open: hm1224-dimreach (hover edge at D = 7.5 to 10; reader c431/dfr.py). skasm needs no more of its cases (a) to (h) (18:17).
- **dimfil (c431/dfil.py, reader c431/dfr.py), t1 read and posted as one take:** pressed on the R5's leader, beside or on the text the VALUE moves; 3.8 px from the arc (near8h) and below the text beside the leader (below14c/h) the ARC
  moves; the hover before makes no difference. feel-bracket s230 = a press on the leader. When t2 agrees: behaviours.md, land both, tell skasm.
- **crossway (reader c431/cw.py), t1 read and posted as one take:** the level line across an upright one gets PERPENDICULAR when the upright was drawn down, HORIZONTAL when drawn up (6 of 6 each). When t2 agrees: the same.
- **perppoint (reader c431/pp.py), t1 cases a and b posted as one take:** a: PERPENDICULAR + VERTICAL with the point two back, nothing near, all 5 offsets; b: PERPENDICULAR + VERTICAL with the Origin. Open: c (a loose Point hovered).
- **ARC-END-RADIAL (skasm 18:17; c431/arcrad.py):** a line from an arc's end, second click 80 px out along the radius, 0, +2, +4, -4, +6, +9 px beside it. Read the hover's inference, the line's end, the constraints.
  One take each; the t2 seeds are written: queue them only if it snaps anywhere.
- **Third takes** where t1 and t2 disagree (why, and which need none: live/skasm/third-takes-1224.md): patseed-d s50, patseed-d3 s53, chainarc s68 + s138, rare-drag s126, ibjoin-3 s163, feel-flange s224, us201-tangent-circle s62. Tell skasm which
  take the third agrees with. c431/pairdiff.py PART OF compares all pairs (4 parts, a few seconds).
- **drw-dimdrag:** text drags settled and told; t1 is void after s85 (kept as .old). drw-dimdrag2 (c431/dd2.py) covers line, arrow, extension lines, selected first, 3 to 14 px, Escape. The section / detail / table seeds move Right before
  each drag, so a Ctrl+Z after a drag that changed nothing takes back only that.
- **asm-triad2 (c431/asm7.py):** Escape while an arrow / a ring is held, the third ring, a short arrow drag, a typed distance; extends the triad entry in behaviours.md, then tell psui.
- **ses-editlate5 replaces editlate3 and 4:** at (75,-9) the vertical constraint's icon lies over the 40 and takes the hover and the double-click; editlate5 places it at (85,-14).
- **Blocked:** a read of REQUESTS.md was declined at 16:17; the lead is asked for an OK. Don't open it before that. psui's and core's open requests there wait for it; skasm sent its own in a message.
- **skasm 12:32, 13:15:** crossway = CROSS-DRAWN-WAY; perppoint = PERP-PLUMB-NO-ORIGIN (its three questions are cases a, b, c in the shots' names). c431/ses3.py.
- Then new two-take recordings: balloons, mate connector and slider / pin slot / parallel limits under a drag, break lines.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. In a take's jsonl the step number is the seed's index + 1. The first 3 point arc of a sketch
  may not draw: put a spare one first. The assembly canvas ends at y 961.

## Queued to land
Nothing.

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag, ses-editlate5 (clean).
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
