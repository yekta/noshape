# live handoff (2026-12-31 22:54 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md too since the lead's 07:32; read it by grep, never whole).

## Order (lead, 12-26 21:03)
Next section. Now: second takes as they come, each posted to who waits for it; a free lane is filled at once. At most 40 lines cut at 160 characters per command, end the turn at 180k. Synthetic only.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2", "live2 narrow rims t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## State 12-31 21:17 (read this first)
- **P1 for 0.4.127 (REQUESTS 14:49 skasm): DONE, two takes of each order, identical (c435/delhostcmp.sh).** ofsdelhost and ofsdelhostb without a 3 are void.
- **core 15:11 and bool 15:13: ANSWERED, second runs identical, nothing left.**
- **skasm 14:49 + 15:38, the Offset tile on an S spline (P2): ANSWERED 15:51** (hm1231-sk-ofsstile2 t1: the tile follows the last move, anchor = where the curve first lit), ticked. t2 = t1.
- **Queues:** `python3 c430/qed.py 2|4 front|back NAME--t1`, playing now: c420/L2.q.now, L4.q.now, finished: rt/run.log, results rt/out/. After every change of a queue `python3 c435/stchk.py`. 34 first takes of 12-28 to 12-30 are missing in rt/out: c435/gett1.sh NAME (fileit.sh calls it) takes them from main.
- **Lead 12-30 09:05: message the lead only for a decision, a blocker, something that touches the release, or finished work; progress goes in this file.**
- core (low walls), bool (cone Shell), psui custom standard content: all answered, in behaviours.md, nothing left.
- psui 11:43 (keys on a table cell) and 14:18 (one click on a configuration's name): ANSWERED, REQUESTS ticked.
- **skasm, arc end beside its circle (P3):** arcbeside5 SENT and written into its ticket (crossing line: the end goes to the crossing; without one it stands plumb over the line's end). **hm1231-sk-arcbeside6 t1** (asked 12:49, L2 after the key takes): the same at 19 px/mm, line's end 0.05 and 0.185 mm inside, then outside. Reader c435/besiderd.py.
- **skasm 13:06, 0.2 mm rounding, new radius (P2): ANSWERED 14:06,** roundsmall2 t2 = t1, filed.
- psui 13:51 + 14:54 (Use on areas, on a part's face): ANSWERED, ticked. hm1231-use-facerect t1 (inside first): the same, nothing left.
- **psui's order (15:08): 1.** an assembly's Checkbox table: ANSWERED 15:47 (hm1231-asm-cfgkeys5 t1; cfgkeys3 void). **2.** standard content (next line). **3.** hm1231-ps-cfgkeys4 t1 (Space / Enter on the read-only Value cell; send psui Enter on the first row and Space on the last), ANSWERED 16:14. hm1231-ps-varother3 t1 (14:48 case 3 + 4): ANSWERED 16:10. Read with c435/keysrd.py; REQUESTS 14:48 ticked. draglim-ball2 t2 sent 16:13 (direction repeats, tilt does not).
- **psui 14:38, Update and the tick for Onshape's OWN standard content (P3):** ANSWERED 16:08 from hm1231-asm-stdupd2 t1; ✕ (as Escape) and the pale tick (does nothing) sent 16:2x from t2. All done. Read with c435/std3.py; generator c435/mk_stdupd2.py, c435/stdupdrd.py and the X-names labels. Custom content's results: behaviours.md 12-31 13:54.
- **German / Japanese look:** deja, dejaiso, debom all read. debom's answer to design stands in the relay (17:01); message_agent refused it ("asked you … answer it instead"): try design again once.
- **core 12-31 16:27, hm1231-pocketwall: DONE** (two runs each, alike; core told 17:10, 17:16).
- **core 12-31 17:36, hm1231-pocketwall-out: DONE** (one run, core told 17:4x).
- **skasm 12-31 17:00 and 17:06 (P2): DONE** 18:24 (ofsrevalue2, b2, b3, ofstrimarc3, ofsdelloop told; behaviours.md). skasm confirmed 18:3x: no repeat, nothing left from today.
- **psui 12-31 17:24 (a click beside the box in a configuration table): DONE** 18:38, told; behaviours.md. No t2s; hm1231-cfg-besidebox* not to land.
- Three of my short replies were cut off 18:30-18:33 (nothing lost).
- **Never edit c434/rest29.sh while a job runs from it** (17:02: the tail of a run was garbled, no data lost); restgap2.sh runs from its own copy.
- **bool 12-31 16:42, hm1231-shellround3: DONE** (9 picks, two runs alike; bool told 17:4x; behaviours.md last section).
- **design 12-31 16:41 (Callout property lists): DONE** 18:37, all three questions told (calloutprops t1, callbomcol2 t1).
- **psui's t2s wanted** when they exist: replface-far, replfeat-two, replfeat-x. All other t2s: write only if they differ from t1.
- **psui, Parallel mate with limits (P3):** hm1229-asm-parstep t1 read and told 21:12 (behaviours.md last section); t2 and hm1231-asm-parstephalf t1 (the same drag at half the zoom: does the turn go by pixels or by mm?) wait at the end of L4.
- **psui, drawing scale lines :** told 21:3x and 22:1x, all in behaviours.md. hm1229-drw-scaleline t1, t2 the same (not to land); hm1231-drw-scaleline2 t1: with the parent's Scale label unticked a view made from it still gets its scale line (ours: none), the preview shows none (as ours). t2 is at the front of L2: write psui only if it differs, then file the pair.
- **psui, a second view inserted at 1:2 on a 1:1 sheet (P3):** answered from hm1231-drw-insscale t1 (no line on Back, "SCALE 1:2" on the projected view, as ours); t2 at the back of L2, tell psui only if it differs.
- **psui, SKETCH-PLANES-HIDDEN-OWN-UNDO-STEP (P3):** hideopen-sk1 t1 read and sent (relay); not to be listed (part-menu rounds void: Parts (0) while Sketch 1 is open). Clean version hideopen-sk1b t1, t2 at the back of L4; sk2 t1 plays, ex1 (sk2 menu entry corrected to "Hide other sketches") and ex2 t1 next. The menu of a row below the open feature has no "Hide": name the entry in full in seeds.
- **psui, VAR-RENAMED-UNDER-DRAFT:** the new Extrude (renopen, renopen-undo) two takes each, filed; the accepted Extrude (hm1231-var-renopened, -renopened2) t1 read, t2 at the back of L4. All in the relay. Still to read: hm1229-var-renopen-sketch t1 (L2). Then one message to psui and the section in behaviours.md.
- **Disk (lead, 12-31):** identical step shots in ev/shots share one file now (`python3 c435/shotlink.py`, run it with each landed batch); uip/run.mjs removes an old step shot before it writes (backup run.mjs.bak-1231b). `python3 c435/shotold.py` lists the step shots of landed pairs older than two days.
- **psui, FEATURE-UNCHANGED-OK-STEP: closed** (hm1229-ps-okstep pair filed; hm1231-ps-okstepsup t2 at the end of L4, file the pair). **Origin takes: closed** (hm1229-dim-origincmp t1 read, t2 dropped, one take only: not to land).
- **psui, told 21:1x to 21:3x, one take each, t2s at the end of L4 (write only if one differs):** Undo with Use / Dimension on turns the tool off (use-undo-tool); a press at a part's outline moves it when the part is under the pointer, no margin (asm-pressedge; its old 42-step t1 is rt/out/pressedge-old1229.json, not to land).
- **Landing:** 44a95cfe (live2-1231u, 20 pairs) queued 20:56, the lead reports failures (the batch before is on main as 8b04174c59). Never land the local branch live2-1231t: it removed qa's `ours` steps from six seeds; c435/landbatch.py now keeps main's seeds. rt/next1230.txt holds the next batch (empty at 21:04), land at about 20 (`python3 c435/landbatch.py`, dry first). For every finished t2: `bash c435/fileit.sh NAME`, `python3 c434/stepdiff.py NAME`.
- **core 12-31 20:32 (hexagon socket, edges picked together):** answered 21:04 (c435/sockpairs.js; jobs sockpa, sockpb, sockw 1 and 2). The wider body's second run (sockw3) is the same. A rim just outside or inside the corners: only if core asks.
- **Don't land:** hm1229-asm-linkedsub-rows2 (its t1 needs what an earlier take left), hm1228-asm-linkedsub-used (company accounts only), hm1229-sweep-beadslot2 (step 349 fails in both). hm1229-asm-linkedsub-keep t1 needs no t2: 12-30's REST read settled it; its text was cleared again (hm1231-asm-linkedsub-empty). hm1225-dragcancel was already on main.
- **skasm Parallel:** two lines settled, three lines open. Don't queue t2 of par2, par2a, par2b, arcbeside. plumbcorner5 t2: DON'T land.
- **REST:** `bash c435/restq.sh JOB..` (list c434/rest29.sh, 180 s between jobs), stop at the first 429 or 503 till the next day.
- **Recorder:** uip/drwpos.js corrected for portrait sheets 12-31 06:03, not yet seen in a take: check the first one's click position.
- **No more takes about picking or snapping at the Origin beyond the queued ones (lead).**
- Drafts waiting for t2s: beh-few.md, c435/beh-ofs-room.md.
- A call was cut off 06:03 to 06:12 (lead's yes 06:12); nothing lost.
- Finished items and older notes: c434/hand-top-old-1231a.md, -1230b.md, -1230.md.

## The lead's resume order of 12-26 23:46: the sharper text take and its second, skasm's chamfer grid (DONE), then the open probes. The order of 12-26 ~21:03 before it: 1 to 4 DONE; 5 (rimdrop, sketch-hover-over-d) last on L2.
- 1. SHELL-SETBACK-RIM and SHELL-WAVY-END-TIGHT answered to bool (two runs each; scripts c433/rimshell.js, wavy.js, reader rimrd.py; data live/bool/shell-setback-rim-1226, shell-wavy-end-1226).
- 2. core's three answered; Move face Rotate confirmed in the UI (09:08, final: OK only below 90 degrees either way). hm1226-pocket-fillets t1 (L4; c433/pocketui.py) looks at the two pocket fillets again. The four-edge corner: live refuses all, nothing to take.
- 3. REQUESTS.md: nothing open but the parked sheet-metal row 6572; the 51 rows never ticked were answered, now ticked.
- **REST: open**; at most one script every ~4 minutes, 650 ms between calls, stop at the first 429/503 and leave it until tomorrow. Nothing queued but the few body.js reads in lowwall t2 and mfslab-deep t2 (they write to l24/keep; that folder must exist).
- REST tabs left in the scratch document: "live2 rim t1/t2", "live2 wavy t1/t2" (and one failed "live2 wavy t1"), "live2 stepcorner t2" (8b40d278b7b9a98caf746de5). New scripts on ps-head.js delete their own tab.

## On the lanes (22:54; l24 = /root/live2-scratch/l24, order in c420/L2.q and L4.q, running take in .q.now)
- **L2:** asm-mc-spline-sides--t2 (running), then hm1228-sk-ofsstepin t2, hm1228-sk-ofsstepdragin t2, hm1228-sk-ofsnotchdragout t2, hm1228-sk-ofsnotchroom t2, hm1228-sk-ofsnotchin t1, hm1228-sk-ofsnotchdragin t2, hm1228-sk-ofsrectthin t2, hm1228-sk-ofsrectthintop t2, hm1228-sk-ofsrectthinrev t2, hm1228-sk-ofslinespl t2, hm1228-sk-ofssplclosed t2, hm1229-extrude-ok-fast2 t2, hm1229-sk-ofsrectthincw3 t2, hm1228-sk-ofsnotchorig t2, hm1228-sk-ofsnotchorigb t2, hm1228-sk-ofsstepfresh t2, hm1228-sk-ofsrndfresh t2, hm1228-sk-ofsrectorig t2, hm1228-drw-roworder t1, hm1228-drw-inversion3 t1, hm1229-sk-noplane t2, hm1229-drw-toolhelp t2, hm1228-tolpicker-novs t2, hm1229-sk-overd4 t1, hm1229-sk-overd4 t2, hm1229-sk-linetwice t2, hm1229-sk-refusals t1, hm1229-sk-refusals t2, hm1229-var-renopen-sketch t2, hm1229-sk-arcsgap2 t2, hm1230-sk-slotlevel t2, hm1230-use-midmap t2, hm1229-asm-tangent-drawn t1, hm1229-asm-tangent-drawn t2, hm1229-asm-held-ell t1, hm1229-asm-held-sub t1, hm1229-asm-held-ell t2, hm1229-asm-held-sub t2, hm1228-asm-chgcfg-large2 t2, hm1230-sk-slotgrabdrag t2, hm1230-sk-ofsarrow t2, hm1230-sk-slotvar t2, hm1230-sk-ofsextr2 t2, hm1231-sk-ofsorigbez2 t1, hm1231-sk-ofsorigbez2 t2, hm1231-drw-insscale t2
- **L4:** cfg29-asm-change-configuration--t2 (running), then hm1230-hideopen-ex1 t1, hm1230-hideopen-ex2 t1, hm1229-drw-firsttall t2, hm1230-tabredo-insert t1, hm1230-tabredo-tabs t1, hm1230-sk-arclevel2 t2, hm1230-sk-ofsfreespl t2, hm1228-rp517-farfirst t2, hm1230-measps t2, hm1230-sk-slotties t1, hm1230-sk-parturn t1, hm1230-sk-parturnr t1, hm1230-dim-angle60 t1, hm1230-sk-ellarcside t1, hm1230-sk-dimsignvar t2, hm1230-sk-par4b t2, hm1231-bool-offsetwords t2, hm1231-drw-firstscale-a t1, hm1231-drw-firstscale-b t1, hm1231-drw-firstscale-c t1, hm1229-asm-parstep t2, hm1231-asm-parstephalf t1, hm1229-use-undo-tool t2, hm1229-asm-pressedge t2, hm1231-ps-okstepsup t2, hm1231-var-renopened2 t2, hm1231-var-renopened t2, hm1230-hideopen-sk1b t1, hm1230-hideopen-sk1b t2
- A `burst` drag needs `to` = the press target plus `dpx`; it doesn't know `rel_px` ("drag target not found"; that voided slowplane t1 once).
- New in the recorder (uip/run.mjs): burst drags take `glide: {from, n, step_ms, wait_ms}` (a timed way onto the press), `nopress`, `cast` (every frame kept in l24/cast).
- **No more waiters:** unit l24-read (c433/readd.sh) writes each finished take's reading to rt/read/<take>.txt, for a t2 also the comparison with t1; the readers stand in c433/readers.txt (one line per name). `bash c433/next.sh` in the background returns when a new one is there. A drawing step that reads state costs 16 s.
- Readers: `python3 c433/drwcmp.py NAME` (states of a pair, sketches and dialogs too), `c433/pairpx.py NAME` (their pictures), `c433/recmp.py OLDNAME` (hm1225-re-OLDNAME--t1 against the old recording on main), `c432/skcmp.py NAME` (a sketch pair), `c433/ebread.py tN` (reads hm1225-edgebox: change the name in it to edgebox2), c433/js/tiles.js (live's own list of constraint tiles, for a js step).
- **Starts with an assembly** (two-blocks, pin-block, config-blocks ...) open the ASSEMBLY unless the seed has `"studioOnly": true`. That voided three Tag takes.
- Two hovers less than 1 px apart don't count as new to live; without a tool Escape doesn't clear a selection, a click on empty does.

## In the land queue
Nothing. Everything up to 079c8bcef6 (tie pairs, Perpendicular, strip-face5, bk471 x4, used22 x2) is on main and cleaned.

## Next, in this order (relay read to its end at 17:00; later posts by others may stand between mine)
0A. **skasm and core, chamfer's Distance 1: DONE** (relay 00:11, behaviours.md at the end; two runs, 39 cells): before V2211_CHAMFER_IMPROVEMENTS (the chamfer's own asVersion) it lies on the face left of the edge, after it on the older face. Scripts c433/chamside2.py, chamver.py, chamcw.js; data live/core/chamfer-side-1226. Offered: edges of a Boolean, a revolve, a sweep, imports.
0B. **skasm, a text ending on a point (17:39):** text-end3 t1 posted 00:20: with "H" (narrower than the box) the lone point moves to the text's end, with "HHHH" (wider) the text slides, eight rounds alike; a line's end always moves; a rectangle's corner on the Origin stays and the text's size gives. OPEN: text-end3 t2 (compare textn.py on both), text-end4 t1/t2 (is it the width against the box? "HH" 2 mm wider and tighter, "HHHH" wide, "H" tight; seed c433/textend4.py). When two agree: rule to skasm at once, behaviours.md, land text-end, -end2, -end3, -end4 pairs.
0C. **psui, one take each posted, t2 queued:** explode-missing (23:53: a step that lost a part is red and still moves the rest; reader c433/explrd.py), bom-mass (00:22: one missing mass gives "No value" on the subassembly's and the top row), callout-idle (00:15: the dialog stays open; reader c433/calrd.py; when t2 agrees land both, take the old dr463-balloon-second-pick out and close DRW-CALLOUT-CLOSES-AFTER-SECOND). breakhover t2: confirm, behaviours.md, land. explode-reset and lock-deleted t1 (16:51, for the cut of 12-28): read, post, queue t2. chafree t1 posted to skasm (far ends stand still, 5 mm stays).
0D. **skasm 20:22 / 20:57 (P3, last on L2):** rimdrop t1/t2 (a point or a line's end dropped on a rim beside the centre's plumb, 0 to 8 px; COINCIDENT and VERTICAL? reader consrd.py), sketch-hover-over-d again and with the message closed first (check in the take that the click closed it).
000. **Parallel and Perpendicular, which line gives: FINAL** (behaviours.md, DECISIONS de981e775b): the nearest end before the pull, 55 of 55 pulls with a third line in two takes; Perpendicular: the level line stays. Still to confirm: perpfree, perpon t2 (L4). Before posting CONFIRMED run the reader on BOTH takes: some old rt/read t1 files are empty.
001. **core 12-26 evening, all answered:** boss plate fillets and chamfers (live refuses all six chamfers with the hole), 1 mm face fillet beside the R3 partial fillet (c433/partface.js, reader partrd.py; data live/core/partial-face-fillet-1226). bk471-set and re-bk471-hole-fillet t1 good (s139 = 8.25688); when the other three are read: `c433/inplace.py bk471-<name>`, land all four, tell skasm and qa. The same for sketch-hover-construction-states and -dimension-states.
002. **Thin faces:** ruled 3.2 px in every direction (DECISIONS de981e775b); strip-face5 has two takes alike. strip-faceoff t2 (L4) left.
003. **core:** lowwall confirmed (23:26; bodies live/core/lowwall-1226; the takes had failed helper steps, not landed). mfslab-deep t2 left.
00. **Move face Offset (lead 09:17/09:25, core 09:09):** done, all posted (relay 10:03, table) and in behaviours.md: neighbours extend, a swallowed chamfer is gone, never small walls. hm1226-mfoff, -mfoff-cham, -mfslab (t1 each) queued to land 10:03 (028120bb6b), then clean.py. Left: faces and edges read directly by REST once it is open: c433/mfoffrest.js (V=plain, V=cham; about 14 calls each); core's part (core-segv-1226.x_t, qa: synthetic) needs its import too. Data for core-segv to live/core/moveface-slab-1226/.
00z. **core:** chamfer's first picked edge confirmed by t2 (posted). Pocket fillets: my UI takes pocket-fillets and pocket-order had picked the wrong edge (corrected 12:3x, dropped); REST stands: both at 15 mm OK 57841.9768 whatever the overflow box or order, 25 mm error. hm1226-pocket-corner t1 t2 (c433/pocketcor.py, L4) gives the UI's words; check b alone at 15 mm = 7041.4 mm3 first.
00y. **REST:** all posted (chamfer block, ids of the chamfer merges, pocket at 15 mm). core-segv part: imports empty over REST in three ways, closed. Nothing more is waiting for REST.
00a. **psui 09:28 / 09:37:** cylhold and cylholdup t1 posted (to the right: at once -6.344 degrees and 0.555 mm up, the same from 5 to 140 px; straight up: no turn, 0.0748 mm per px); second takes if psui builds on it. hm1226-asm42-seed58 t1 on L2 (reader c433/cylrd.py TAKE).
00c. c433/todelete.txt is empty again (the tab went at 12:13).
0. **The lost click:** done and landed but for dragcancel t2 (then land it and slowsel t1; holdclick's files go).
0c. **SKETCH-MIDDLE-BACK-EDGE (skasm; seeds c433/edgeback.py, edgetop.py, reader c433/ebackrd.py TAKE):** both t1 posted (near edge wins, hidden end points count, a disc's centre isn't offered); then both t2, append c433/beh-edgeback.md, land. **Note after its drag (psui 04:21):** note, balloon: not selected (posted 06:3x); geometric tolerance and a note without leader: c433/notesel2.py.
0e. **Text drags (psui 04:21):** notesel3 t1 posted (an unselected note or tolerance moves and stays unselected; a selected tolerance pulled by its symbol stays selected); two odd single cases need t2. Then land the notesel3 pair, clean notesel and notesel2.
0f. **skasm, L profile: settled, posted:** the LEFT one of two free uprights or level lines keeps its length (twelve profiles). A waiter compares the nine second takes; if they agree append c433/beh-lprof.md to behaviours.md, land the pairs (px2sk.py, put.py), write to skasm only if one differs.
0d. **Ordinate values (psui 23:57):** posted 05:24: 1:1, snaps level with the other value within 8 px (seed orddrag4, reader `c433/ordtx.py TAKE [away|undone]`); orddrag5 (half zoom): px of screen, posted 06:4x; beh-orddrag.md is ready. projnext, orddrag2 to 4, raddrag2: second takes, behaviours.md, land.
4. **slottiles2 t2 (skasm 21:55, answered from t1):** confirm the same tiles light, write the rule (relay 22:16) into behaviours.md, land the pair.
6. **sectend t1:** an end pulled 260 px out stopped 74 px outside the part: the limit; then t2, tell psui.
7. **The hm1225-re- takes:** recmp.py; where the new one agrees with the old, tell skasm "confirmed"; where not, queue --t2 and land the new pair.
8. **mcdrag (drafts c433/beh-mcdrag.md), mcclick, datumdrag, symdrag, linedrag:** read t1, queue t2. **ASM-TAKES-1223:** land the new pairs where the old one is wrong, say so in the ticket. centerdrag is dropped: its clicks fell in the dashes' gaps, and a centerline's grips are known (relay line 95).
9. **skasm:** named position lock settled and posted (nplock2, nplock3). Parallel: free lines: drawn first keeps; line 1 on the Origin: line 3 keeps (posted 11:28). L profile: low step goes with the top, high step stays (one take each).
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
