# live handoff (2027-01-01 00:18 UTC): RESUME HERE

There is one live agent now (thread name "live (live2)"). This file: what is done today and what comes next. How to run the lanes, the
rules in force and settled questions: docs/handoff/live2.md. Older text of this file: docs/handoff/archive/live.md.
Requests come in only by /root/lead-scratch/relay/live2-c153-0750.md (live/REQUESTS.md too since the lead's 07:32; read it by grep, never whole).

## Order (lead, 12-26 21:03)
Next section. Now: second takes as they come, each posted to who waits for it; a free lane is filled at once. At most 40 lines cut at 160 characters per command, end the turn at 180k. Synthetic only.
Tabs: delete only a tab my own void take created and named in its file. Kept in the REST scratch document: "live2 corners t1", "live2 corners t2" (never delete), "live2 L corner ...", "live2 uvflat ...", "live2 floor t1/t2", "live2 tilt try/t1 to t6", "live2 wide round t1/t2", "live2 blade t1/t2", "live2 narrow rims t1/t2". In L4's document "start hole-plate Copy 1" (e20ed0eebb3f1ecaaa7a1625) and perhaps "Part 1 Drawing 1 (4)" are left: the drawing can't be told from the four that stay.
After a drag that may do nothing, never send Ctrl+Z blindly. A declined call: skip that one action, name it, carry on. Queue finished takes to land as they come.

## State 01-01 14:32 (FIRST: the made-up sketches whose sizes follow a variable; the batch on vibe2)
- **FREE GEOMETRY WHEN A VARIABLE CHANGES SIZES** (lead 13:37, 13:51, 14:11; not holding 0.4.127, which ships with 0.4.126's solver). Order: (1+2) does the way matter, does opening and ticking the sketch fix the shape: two lines to the lead; (3) skasm's bottle; (4) cf-parameter-pattern's third rectangle; (5) the spline. Rest straight to skasm (relay; its thread refuses messages) and qa.
  - So far: three-link chain, one step = three steps = by way of 6, same points, back at 0 as drawn (job linka). A free spline end stays put at every value, and 20 again = as drawn (take hm0101-sk-varsplfree t1).
  - **Done:** (1+2) live always starts from the STORED sketch; a tick with nothing changed stores nothing, a tick after a drag stores the whole shown shape (rule SKETCH-SHAPE-FROM-THE-STORED-SKETCH; the tests to rebuild are at the end of behaviours.md's "01-01 Where a sketch's free geometry goes"). (3) The made-up bottle, one take 14:28: OK at 0.3, 0.6, 1, the neck never turns over; sent to skasm by relay; again in a second studio with Revolve and Shell, both OK (14:35). Train plate (14:31): line 16 grows LEFT as in 0.4.126, main is wrong; the fixed line stays.
  - **Running (rt/chain58.out):** mbottleb (0.3, 1, 1.6, 0 from drawn), linkb, qasplb (spline), shellchama/b (core 13:59), mbotrevb, varspla, varslotb, varsplb. pattern-copies-madeup.json: no difference in 0.4.126, df1e8d9e and main (qa 14:3x), so patcopy, patcopyb are NOT played.
  - **On L2:** hm0101-sk-slotdim t1 (lead 14:26: a dimension changed in the open sketch without a drag, and a line drawn: is the whole shape stored?), hm0101-sk-spltan t1 (how the app writes a spline-line Tangent). Their t2 after reading t1.
  - Point 2 DONE (slotedit3, two takes alike): ticking unchanged stores nothing, ticking after a drag stores the whole shown shape. Probe only, never listed.
  - **Train plate: two takes alike, sent to skasm + lead (14:47).** Third rectangle: settled, not for live (lead 14:38). Bottle: settled.
  - **Lead 14:48:** spline and no-drag tick next, numbers straight to skasm, one line to lead; after both are read, delete "the take's own document still waiting for the trash": probe mydocs (c436/mydocs.js, lists only) shows which one. The four old drawings and "live2 corners t1/t2" stay.
  - **skasm 14:47 (REQUESTS 12996):** box-corner circle and free S: jobs corner, frees written (c436/varround.js), NOT to play before skasm answers in the relay (what 0.4.126 and main give, invented or not).
  - spltan t1, slotdim2 t1 on L2 (slotdim t1 void). varslotfree t1 at L4's front again.
  - qa: pattern2/pattern3 turn over in neither version: NOT for live (jobs mpat*). New whole case pattern-copies-madeup.json (c436/mk_patcopy.py, patcopy.fs, jobs patcopy/patcopyb): play only once qa says 0.4.126 and main differ. cf-parameter-pattern's d values are negative by entry; live's boxes on file (behaviours 11-03).
  - Made-up sketches only, numbers checked with c436/shared.py (0 shared): skasm/openold-0101/{bottle,impeller,train,pattern2,pattern3}-madeup.json. Before live, 0.4.126 and main must differ on them: yes for bottle and impeller; asked qa for train (rebuilt whole) and pattern2/3. Then jobs mpat3, mpat2, mpat3b, mtrain (in c434/rest29.sh; swap in with c436/swapafter.sh).
  - The six studios with a document's own numbers are deleted (14:10), local copies too; old spline answers are void.
- **core 13:59 (REQUESTS 12985):** chamfer and straight edge on the shelled block: jobs shellchama, shellchamb queued. **hm0101-fillet-pinring t1** picked the wrong face: pinring2 t1 at L4's back gives the refusal's words.
- bool 01-01 13:00 (Fillet through a shelled wall): all SENT to bool and core: 10.24 mm builds, 10.245 refused, "Failed to fillet selections." The take throughwall t1 has an unsolved sketch (circle snapped to a midpoint): don't land it; clean pair hm0101-fillet-throughwall2 t1/t2 at L4's back.
- core 13:24 (ring round a pin): numbers all SENT 13:45 (limit 2 mm = half the ring, included). Left: only the refusal's words, take hm0101-fillet-pinring t1 (L4; c434/filwords_rd.py).
- L2 repeats single takes that need no Extrude/Insert/Plane (c436/mkt2.py makes the seeds, rt/onetake.py lists more): mateok, mateunder, yorder, pinorder, pinjoin2, pinreplace2, snaptime2, snapslow. tabredo-cancel answered 13:21. 24 names wait in rt/next1230.txt for the next batch.
- Takes monitor = Monitor with `bash c436/watch.sh` (30 min, re-arm).
- No context limit any more (lead 06:58): never end a turn because of context size.
- **core 10:32 (REQUESTS 12935):** SENT, two runs alike (3 mm ball rule; compare with evVolume 17960.718261 and 10491.125332). Nothing open.
- **bool 10:36 (REQUESTS 12942):** SENT, two runs alike: both plates build, outer top flat, no dimple. Nothing open.
- **Batch live2-0101c**: starts test green on ymini 12:4x; QUEUED e0355520 (1 commit(s); crates: noshape noshape-app-core noshape-assembly- on vibe2. When on main: tell qa that hm1231-sk-dropquick is there. If it fails: fix in worktree live-handoff, land.sh again. **Next batch: rt/next1230.txt (all starts exist).**
- **core 08:35 (REQUESTS 12902):** 21 lofts SENT 08:50; table in behaviours.md "Lofts where only the first step differs". The rule is unknown; core may name deciding shapes (script c436/loft6.js, c436/loft6.fs, reader c436/step6.py).
- **core 10:12 (REQUESTS 12929):** three loft cases SENT, two runs alike (c436/loft7.js, rt/r29/loft7a.log). Nothing open unless core wants poles.
- **bool 08:48 (REQUESTS 12913):** all SENT by 09:18: ignored up to a tenth of the shortest edge at the contact, at most 10 µm. Nothing open.
- **bool 09:48 (REQUESTS 12921):** first run SENT 09:57: every plate builds as the plain offset with sharp edges (c436/shellpred.py), the pin with its side removed is refused. Second run alike. Pin controls SENT 10:1x: no chamfer refused, a bore that joins the caps builds (two separate caps are refused). Second run of the bore alike. Nothing open.
- **psui:** tabredo, yorder, tabredo-tabs2, hidebeside3 all answered; second takes of tabredo-insert and tabredo-tabs2 agree, listed. Never land hm1230-tabredo-tabs (failed delete steps).
- **psui 10:12 to 10:17:** patmenu, drw-unpinorder, asm-snaprel, asm-hidebeside3 SENT. Left on L4: drw-firstscale-c (DONE, agrees, nothing to send; write only if a scale breaks its rule), and at the back hm0101-sk-tabredo-cancel (does a cancelled sketch in one tab drop the other tab's Redo). One take each is enough.
- **qa:** hm1231-sk-dropquick: t2 differs from t1 in the quick pull let go at once (steps 25, 27, 28, 29: no Vertical). By the lead's word those four steps are marked not compared (state null, `not_compared`) in both recordings and the pair lands with the NEXT batch (in rt/next1230.txt; **don't run put.py on it again**, it would put the states back). skasm told through the relay only.

**Older, from 06:35 (one "## State" heading only in this file: pushhand.sh drops all but the last):**
- **Batch of 20 recordings + 5 starts** (live2-0101b): test green on spark, QUEUED as ad1c4d7f on vibe2 01-01 09:46; names moved to rt/landed0101b.txt, shots linked. If it fails: fix in worktree live-handoff, land.sh again. **Next batch:** the 25+ names in rt/next1230.txt, after this one is on main; it needs start pins-ends2 (rt/morestarts.json) added to starts.json and the test `the_starts_made_by_ops` run again (spark). Tell qa when hm1231-sk-dropquick is on main.
- **Open answers, all psui:**
  - 02:58 (REQUESTS 12775): all three SENT 05:41 (hideothers2, parteye-ok; matepicked); 12775 ticked; matepicked t2 alike, listed.
  - (older) 03:41 (12786 to 12789, P3): usedbelow, drw-resettext, hidebeside, snapfree all SENT; only drw-pinagain t1 is left (L4); then tick 12786.
- **Answered 01-01 by 06:40:** core 06:00 hm0101-lowtop (two runs); skasm 06:05 hm0101-sk-slotapart and -slotgap8 (both two takes alike, listed for the next batch). **Open:** psui hidebeside3 and pinjoin2 (L4), 
  - Shift+Y over empty space with nothing selected (showlast t1): does nothing, SENT; t2 on L4.
- **skasm 11:03 (12949) SENT and ticked (relay only, messages refused):** tangent-tiltbelow, -tiltleft, -tiltleft2 (two takes each, alike, listed): no half turn in any; their rule expected one at the -X wall.
- **core 11:49 (12953) SENT and ticked:** one rim alone beside the post, 3 mm, 1 mm and with the upright edge: all build, the round runs into the post's wall (bypostrima/b).
- hm1229-asm-pressedge: two takes agree in what moves (23 of 23, 5 of 5), the poses drift by up to 100 mm: written up, DON'T land it. hm0101-drw-shadedcol2: two takes alike (sheet equal to the pixel), listed. hm0101-asm-hideothers2: two takes alike, listed.
- hm1229-asm-parstep: two takes alike (turns to 0.08 deg), listed in rt/next1230.txt. parstephalf t1 written up (turn = pixels x fixed angle, by mm; jumps back past 146 deg), psui still to be messaged (was compacting); t2: same rule (6.3 deg/mm, jumps back), other poses: written up, DON'T land it. hm1229-use-undo-tool: two takes alike, listed.
- hm1231-var-renopen-sketch3: two takes alike, listed. hm1231-drw-firstscale-b and -c t1: all six scales follow the rule, nothing to send.
- **skasm:** tangent of round pins (walls, ends, ends2) SENT, rule holds in all cases. Slotties sent 09:51 (one take, relay). Parturn, parturnr answered (rule of 12-31 holds). ellarcside and angle60 (+ angle60short) SENT 10:19 and 10:31. The 11-08 take sketch-constraint-refusals: skasm drops it itself after the batch lands.
- **core** 05:38 facebypost: first pass SENT (3 mm -74.79, 1 mm -8.16 mm3, both 13 faces); second run alike, written, ticked. **bool, design:** nothing open.
- **Second takes:** write the asker only if one differs from the first. Check `bash c435/t2check.sh NAME 5`, file `bash c435/fileit.sh NAME </dev/null` (it adds the name to rt/next1230.txt). Draft waiting for its second takes: c435/beh-ofs-room.md. psui still wants t2 of replface-far, replfeat-two, replfeat-x and clean sk1b, sk2b, ex1b.
- **Queues:** `python3 c430/qed.py 2|4 list|front|back NAME--t1`, playing now c420/L2.q.now and L4.q.now, finished rt/run.log, results rt/out/. After every change `python3 c435/stchk.py`.
- **REST jobs:** `setsid nohup bash c435/chain.sh JOB.. > rt/chain.out 2>&1 < /dev/null &` (one lock; "done JOB" in rt/r29/chain0101.log). Stop at the first 429 or 503 till the next day. Never edit c434/rest29.sh while a job runs from it.
- **Landing:** c435/landbatch.py (dry first). Never land the local branch live2-1231t (it removed qa's `ours` steps). Don't land: list in c434/hand-top-old-0101a.md and in the compaction notes; landbatch excludes them.
- **Recorder:** uip/drwpos.js corrected for portrait sheets 12-31 06:03, not yet seen in a take: check the first one's click position.
- **Rules of the lead:** no more takes about picking or snapping at the Origin; write to the lead only for a decision, a blocker, the release or finished work; no change to how Chromes are restarted (24 h).
- 05:05: psui stopped once with "every Claude account at its limit" and ran again a minute later.
- 05:45: lead asked for disk space: about 2.8 GB deleted (step shots of filed or void takes: c435/shotold.py; old live-scratch frames and uipshots: c435/oldlive.py). Named shots stay.
- Older notes: c434/hand-top-old-0101a.md, -1231a.md, -1230b.md, -1230.md.

## The lead's resume order of 12-26 23:46: the sharper text take and its second, skasm's chamfer grid (DONE), then the open probes. The order of 12-26 ~21:03 before it: 1 to 4 DONE; 5 (rimdrop, sketch-hover-over-d) last on L2.
- 1. SHELL-SETBACK-RIM and SHELL-WAVY-END-TIGHT answered to bool (two runs each; scripts c433/rimshell.js, wavy.js, reader rimrd.py; data live/bool/shell-setback-rim-1226, shell-wavy-end-1226).
- 2. core's three answered; Move face Rotate confirmed in the UI (09:08, final: OK only below 90 degrees either way). hm1226-pocket-fillets t1 (L4; c433/pocketui.py) looks at the two pocket fillets again. The four-edge corner: live refuses all, nothing to take.
- 3. REQUESTS.md: nothing open but the parked sheet-metal row 6572; the 51 rows never ticked were answered, now ticked.
- **REST: open**; at most one script every ~4 minutes, 650 ms between calls, stop at the first 429/503 and leave it until tomorrow. Nothing queued but the few body.js reads in lowwall t2 and mfslab-deep t2 (they write to l24/keep; that folder must exist).
- REST tabs left in the scratch document: "live2 rim t1/t2", "live2 wavy t1/t2" (and one failed "live2 wavy t1"), "live2 stepcorner t2" (8b40d278b7b9a98caf746de5). New scripts on ps-head.js delete their own tab.

## On the lanes (14:49; l24 = /root/live2-scratch/l24, order in c420/L2.q and L4.q, running take in .q.now)
- **L2:** asm-mc-spline-sides--t2 (running), then hm0101-sk-slotdim2 t1, hm0101-drw-pinreplace2 t2, hm0101-asm-snaptime2 t2, hm0101-asm-snapslow t2, hm1230-asm-cfgvarbox t2, hm1230-sk-flangetiles t2, hm1230-sk-ofsellwhole t2, hm1230-sk-ofssplell t2, hm1230-sk-ofssplell3 t2, hm1230-sk-ofssplitline t2, hm1230-sk-parturn t2, hm1231-sk-valdbl t2, hm1231-sk-wildc1 t2, hm0101-sk-angle60short t1, hm0101-sk-varsplfree t2
- **L4:** cfg29-asm-change-configuration--t2 (running), then hm0101-sk-varslotfree t1, hm1230-hideopen-ex1b t1, hm1230-hideopen-ex1b t2, hm1231-var-renopened3 t2, hm1231-var-renopened4 t2, hm0101-parteye-open t2, hm0101-rowbelow t2, hm0101-hidenew t2, hm0101-showall t1, hm0101-showall t2, hm0101-parteye-other t2, hm0101-sketch-y t2, hm0101-asm-mateesc t2, hm0101-rowesc t2, hm0101-rowreapply t2, hm0101-rowown t2, hm0101-rowredtip t2, hm0101-asm-mateemenu t2, hm0101-sk1menu t2, hm0101-sk2hides t2, hm0101-parteye-ok t2, hm0101-ex2yb t2, hm0101-ysel t2, hm0101-yrows t2, hm0101-asm-hidebeside t2, hm0101-usedbelow t2, hm0101-yselisolate t2, hm0101-fillet-throughwall2 t1, hm0101-fillet-throughwall2 t2, hm0101-fillet-pinring2 t1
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
