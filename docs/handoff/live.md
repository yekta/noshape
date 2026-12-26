# live handoff (2026-12-25 07:44 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md stays closed for live, lead 19:15).

## Order (lead, 12-25 21:50)
Read sectcut t2 and projplace t2, then the Tag take and its second. All lanes busy: a free lane is filled at once from the largest groups of skasm's differing takes that have one take only. Synthetic sketches only. At most 40 lines per command; don't end a turn only because something is queued; hand off at 180k.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2", "live2 narrow rims t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## FIRST: the lead's list of 07:32 (nothing of it is started yet; REST, one script at a time, two runs each, c409/guard.js in front, synthetic only)
Lead, 12-26 07:32: "Next while your second takes play: 1) bool's question SHELL-SETBACK-RIM (REQUESTS.md): a Shell of 1 mm where fillets run tangent into the opened face: does live's wall end straight above the rim, or follow it? Volume and faces, with a synthetic body of the same kind. It decides a fix for a Shell of 113 s, so before the rest. 2) core's three questions in the relay (Move face's Rotate angles, the four-edge corner, two fillets in a pocket). 3) Then the open rows of REQUESTS.md, oldest P1 first. At most 40 lines cut at 160 characters per command, end the turn at 180k."
- So REQUESTS.md (/root/onshape-research/live/) is to be read again, by grep, never whole (12001 lines).
- **1. SHELL-SETBACK-RIM (bool, last line of REQUESTS.md):** bool's case (3) is the synthetic control: box 60 x 40 x 20, 3 mm fillet on the four edges of its bottom, bottom flat face removed, 1 mm inwards: OK or error, volume, faces, the wall's lowest points at a fillet's rim (a vertical step, or does the inner wall curl back to the opening?). Also outwards 1 mm. bool also asks for an import of its setback-part.step (a "public part"): NOT done, the lead asks for a synthetic body of the same kind. That part has 26 faces: 7 planes, 12 cylinders and 3 spheres of r 3 mm (upright edges rounded too, corners as spheres), 5 spline faces (from a STEP grep, nothing else looked at); so add a control with the upright edges rounded 3 mm as well.
- **2. core, relay /root/lead-scratch/relay/live2-c153-0750.md:** line 2936 (23:48: Move face, Rotate, block 40 x 30 x 10, side x = 40 about its top edge, 80 89 95 180 270 280 350 degrees; one run is enough), line 3833 (00:53: fillet round a corner of four edges, data to live/core/fillet-step-corner-1226/), line 3895 (02:07: two fillets whose fills overlap in a pocket, data to live/core/fillet-pocket-two-1226/). Read each whole. My count of read posts had skipped these.
- **3.** Then the open rows of REQUESTS.md, oldest P1 first.
- Pattern to copy: c433/boss.js (sketch, extrude down / Add, fillet by a picked face or edge, faces with type, radius and area, volume; about 25 calls a run), run with `TAKE=t1 timeout 110 bash c410/run.sh $PWD/c433/boss.js`. Say the number of calls in the relay when over 20.

## The lead's list of 07:32: done (07:44)
- 1. SHELL-SETBACK-RIM and SHELL-WAVY-END-TIGHT answered to bool (two runs each; scripts c433/rimshell.js, wavy.js, reader rimrd.py; data live/bool/shell-setback-rim-1226, shell-wavy-end-1226).
- 2. core's three answered (one run each; c433/ps-head.js + mfrot.js, stepcorner.js, pockettwo.js; data live/core/moveface-rotate-far-1226, fillet-step-corner-1226, fillet-pocket-two-1226).
- 3. REQUESTS.md: nothing open but the parked sheet-metal row 6572; the 51 rows never ticked were answered, now ticked.
- **REST is stopped since 07:41: a 429 (Retry-After 1 s) after about 170 calls in six scripts within 6 minutes. No REST until the lead allows it again; then at most one script every few minutes.** Not run for it: c433/stepcorner2.js (single edges; nobody waits for it).
- REST tabs left in the scratch document: "live2 rim t1/t2", "live2 wavy t1/t2" (and one failed "live2 wavy t1"), "live2 stepcorner t2" (8b40d278b7b9a98caf746de5). New scripts on ps-head.js delete their own tab.

## On the lanes (07:44; l24 = /root/live2-scratch/l24, order in c420/L2.q and L4.q, running take in .q.now)
- **L2:** breakdrag t2 (running), hm1226-tieend t1 (skasm 07:35: which end of a Parallel or Perpendicular partner stays; seed c433/tieend.py; one take, a second where it surprises), hm1226-drag16-asm-cyl80 and hm1225-asm-insert-esc-pending / -ok-pending (psui 07:37, two takes each), asm-mcdrag t1, six old assembly takes again (two each, ASM-TAKES-1223), sectend t1, 13 old sketch takes again (hm1225-re-OLDNAME--t1), slottiles2 t2, sectend t2, dragcancel t2, hm1226-unturned2 t2, balloonsel t2, orddrag5 t2.
- **L4:** corner-inside t2 (running), corner-cha t2, hm1226-drw-notesel2 t1, centerdrag t1, re-sketch-mirror-box-select t1, symdrag t1, linedrag t1, 13 old sketch takes again, then the second takes of projnext, orddrag2, raddrag2, orddrag3, orddrag4, datumdrag, edgeback, edgetop, notesel2.
- A `burst` drag needs `to` = the press target plus `dpx`; it doesn't know `rel_px` ("drag target not found"; that voided slowplane t1 once).
- New in the recorder (uip/run.mjs): burst drags take `glide: {from, n, step_ms, wait_ms}` (a timed way onto the press), `nopress`, `cast` (every frame kept in l24/cast).
- Waiters: `bash c430/wj.sh TAKE...` in the background (a session restart ends them, the lanes go on). A drawing step that reads state costs 16 s.
- Readers: `python3 c433/drwcmp.py NAME` (states of a pair, sketches and dialogs too), `c433/pairpx.py NAME` (their pictures), `c433/recmp.py OLDNAME` (hm1225-re-OLDNAME--t1 against the old recording on main), `c432/skcmp.py NAME` (a sketch pair), `c433/ebread.py tN` (reads hm1225-edgebox: change the name in it to edgebox2), c433/js/tiles.js (live's own list of constraint tiles, for a js step).
- **Starts with an assembly** (two-blocks, pin-block, config-blocks ...) open the ASSEMBLY unless the seed has `"studioOnly": true`. That voided three Tag takes.
- Two hovers less than 1 px apart don't count as new to live; without a tool Escape doesn't clear a selection, a click on empty does.

## In the land queue
"live2: an edge is taken within 5 whole pixels …" (edgebox2 t1 t2, levelpull t2; queued 07:39; then clean.py). Ready to land with corner-cha: corner-glyph t1 t2 (278 states alike). aeae07fabe (remembered Hole for the hole callout takes) is on main.

## Next, in this order (relay read to its end at 07:44; the last requests by others are skasm 07:35 and psui 07:37, both queued)
0. **The lost click:** done and landed but for dragcancel t2 (then land it and slowsel t1; holdclick's files go).
0b. **unturned (skasm 02:30, posted from t1):** nothing tied to a level L1 moves; without HORIZONTAL the Perpendicular ones stay too, only Parallel turns. t1 drew no rectangle in its free part (the button showed the last tool), so hm1226-unturned2 (key g) t1 and t2 are the pair to land; `c433/unsum.py TAKE`.
0c. **SKETCH-MIDDLE-BACK-EDGE (skasm; seeds c433/edgeback.py, edgetop.py, reader c433/ebackrd.py TAKE):** both t1 posted (near edge wins, hidden end points count, a disc's centre isn't offered); then both t2, append c433/beh-edgeback.md, land. **Note after its drag (psui 04:21):** note, balloon: not selected (posted 06:3x); geometric tolerance and a note without leader: c433/notesel2.py.
0d. **Ordinate values (psui 23:57):** posted 05:24: 1:1, snaps level with the other value within 8 px (seed orddrag4, reader `c433/ordtx.py TAKE [away|undone]`); orddrag5 (half zoom): px of screen, posted 06:4x; beh-orddrag.md is ready. projnext, orddrag2 to 4, raddrag2: second takes, behaviours.md, land.
0e. **CORNER-INSIDE:** answered (with Show constraints on, the coincidence's tile covers 4 to 7 px inside the corner); second takes, then c433/beh-corner.md, land corner-glyph and corner-cha, of corner-inside only t2.
4. **slottiles2 t2 (skasm 21:55, answered from t1):** confirm the same tiles light, write the rule (relay 22:16) into behaviours.md, land the pair.
5. **breakdrag:** compare t2, tell psui, append c433/beh-breakdrag.md to behaviours.md, land.
6. **sectend t1:** an end pulled 260 px out stopped 74 px outside the part: the limit; then t2, tell psui.
7. **The hm1225-re- takes:** recmp.py; where the new one agrees with the old, tell skasm "confirmed"; where not, queue --t2 and land the new pair.
8. **mcdrag, datumdrag, centerdrag, symdrag, linedrag:** read t1, queue t2. **ASM-TAKES-1223:** land the new pairs where the old one is wrong, say so in the ticket.
9. **Named position of a subassembly (skasm 05:26, rare, last; one take):** an instance locked to a named position, that position renamed / deleted / changed in the subassembly's tab: the instance's menu, the lock, where the parts stand.
- Offered, not asked for: core the words of FILLET-FACE-FOOT-LOOP case (b)'s error; skasm distances under 7.4 px inside an ellipse. bool, qa, design: nothing open.

## Answered since 21:50 (relay, behaviours.md; two takes alike each)
psui: section line and detail circle, section line's end pulled (both on main, cleaned), Projected view and its 22.5 degrees. skasm 20:05: the circle beside the slanted line's continuation is TANGENT (ours wrong), the rim 3 px above a level line isn't (ours right). core: Tag's words. Core's narrow-chamfer rims and psui's thin strip were answered at 17:12 and 17:15.

## Answered since 16:47 (all in the relay; nothing left to do)
- **skasm, LEVEL-ACROSS-LOW (19:18, 19:39, final; built by skasm):** the pointer must have been on the upright before the level line's first point (rule in behaviours.md).
- **skasm, SPLINE-SECOND-LEVEL (20:32):** the second point goes level only with a line's end its first point lies on, never with a free first point.
- **core, narrow chamfer's two rims (17:12, REST, two runs, core/narrow-chamfer-rims-1225):** radius 0.5, 0.8, 0.85 OK as two separate rounds with a cone strip between; 0.86, 0.9, 1, 2 ERROR on both parts, body unchanged; never one round of the two.
- **psui, thin strip (17:15, hm1224-thinmass):** Part 1 is the 50 x 1 x 15 strip (750 mm3), Part 2 the ring under the hole's rounded rim, 604.219 mm3 and 1291.167 mm2, box 14 x 14 x 15.
- **skasm, PICK-WITHOUT-HOVER (18:46):** a press right after a jump takes what a hovered click takes; another lit edge is never picked; Dimension at 0 and 5.5 px takes the MIDDLE.
- **psui, callout balloons dragged (17:55).** On main and cleaned: balloondrag, nohover-b, lowgrid (its t1 output stays until the level rule is final: c433/lgsim.py reads it).
- **Recorder:** an ordinary click or hover GLIDES in even steps of at most 10 px; `jump: true` is one move. `n` on a view that is already normal turns it over (x mirrored).

## Answered since 14:28
- psui: the hole callout (all six pairs alike in every pixel, 15:20: its rule can land), the cutting line (14:53; the old note had END and MIDDLE swapped, corrected), a slow box in a Part Studio, the pin slot's 0 end, EDGE-MIDDLE (16:15: about 9 px, less to the right and below).
- skasm, DRAG-HOLD-CLICK: draghold2 t2 again drops clicks in other cells than t1, so "let the click act" stands; not posted, not to land. Outputs of hm1225-draghold and -draghold2 can go by exact name.
- **Readers:** `c432/skcmp.py NAME` (two takes' sketch states), `c432/refs.py TAKE` (new geometry and constraints with their ids per step), `c432/boxt.py T1 T2` (click after a box or drag), `c432/pxcmp.py NAME [x0]`, `c422/fails.py TAKE`.
- **Seeds:** "mods" is a STRING ('shift'); a list fails every click. "mod" is Ctrl here. A take's step number is the seed's index + 1. A burst drag needs 12 or more moves about 19 ms apart. A hover with "ms": 0 waits 500 ms: use 1. The assembly canvas is y 96 to 961: check that a press lands inside it (rec "at"). c430/qed.py `front` adds a take that already runs a second time: look at both .q.now first.
- New readers: `c433/pairpx.py NAME...` (shots of t1 and t2 that differ, without toolbar, list and tab bar), `c433/nhr.py TAKE`, `c433/secpx.py TAKE`.

## Landing (older)
Nothing is queued. On main and cleaned: the assembly boxes and mate limits, the callout pairs, sectmid, pinslot-limits3, boxout-ps, edgemid2, ses-editlate5.
Not to land: hm1225-boxout-asm3 t1 (void, a face was selected first); delete its output by exact name.

## Done since 02:50 (two takes alike each, landed, in behaviours.md)
sqplumb, rimline, lowicons, lowlevel, rimend, drw-sectline2, edgemid-move, drw-sectiondrag, drw-detail3, asm-bomclose, rare-onto, rare-poly; core's LINE-EDGES-TILT (REST, core/line-edges-tilt-1225) and its round wider than the chamfer (REST, core/round-wider-chamfer-1225, two runs, closed; tabs "live2 wide round t1/t2").
Since 08:10: rare-level, asm-dialoghover, rare-snap, rare-onto2, drw-table3, poly-drag, spline-chord, spline-chord2 (on main, cleaned); poly-drag2, par3-picks / -drawn321 / -free, drw-table4 (on main, cleaned). boxhand2, boxspeed, boxhold2, boxhold3, lineunder (on main, cleaned).

## Done today (names hm1224-..., two takes each unless said; rules in /root/onshape-research/live/behaviours.md, last entries)
- **psui, told:** drw-viewdrag, drw-viewdrag2 (by an edge), asm-treedrag, asm-multidrag2 (both free), asm-multidrag4 (one fixed), drw-box, asm-box3 (Escape takes the box off, the release selects nothing), drw-leaderdrag2, asm-emptydrag2.
  asm-triaddrag, asm-dialogdrag. One take so far: drw-dimdrag.
- **skasm:** perplevel (its fit is open again, see perppoint), crosslevel, rare-drag, rare-level, rare-snap, ses-arcprofile, ses-slotplate2, ses-editlate2 (editlate4 replaces its last
  part), extdrag, axisreach, centreother, edgecoin, edgemidp, fixplane, lineorder-a to -g, perpside-a / -b, pointlinger2 to 6, rimtangent-edge / -fine, usedline, usedline2.
- **core, told:** FILLET-REFUSAL-THREAD (two takes, core/thread-fillet-1224/index.md: 1 mm fails in 0.5 s, 0.02 mm builds in 1.5 s; live's groove ends after 11 turns), RAIL-EDGE-FILLET-ALONE
  (one take). Offered core: the same thread with 0.8 mm pitch, to tell the helix from the sweep's end. **qa:** the P0 fillet shapes.
- **bool, told in the relay:** SHELL-WALLS-FILL-PART, SHELL-WALLS-TOUCH-LINE and walls that meet in a point (bool/shell-walls-fill-1224, -touch-1224). **core, told:** FILL-UV-STEP (core/fill-uv-step-1224, one take; u flips at 5 and 20 mm).
