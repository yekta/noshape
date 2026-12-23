# live2 handoff (12-23 21:02 UTC): RESUME HERE

live2 captures live Onshape for the other agents (UI takes, REST probes) and answers their questions. Everything older: docs/handoff/archive/live2.md.
Scratch = /root/live2-scratch/l24 (`l24` below); recorder = /root/live2-scratch/uip/run.mjs + patch.js + selpx.py.

## Rules in force
- Never ask the user; decisions go to the lead as "decision needed: …". Reports at most 5 lines. "Queue empty" only after checking the relay and live/REQUESTS.md (also its end).
- Agent ids only from /root/lead-scratch/roster.md; agent_status before a message, nobody near 200k or compacting. Relay: /root/lead-scratch/relay/live2-c153-0750.md, "## HH:MM live2→recipient", short.
- /featurescript: NOT called since the block, so whether it answers again after 21:20 isn't known. core needs nothing from it (cone point: all 35 sizes match live's table; IMPELLER-43: my 22 picks are enough, core 22:3x). If something does need it, ask the lead first, one call, stop at the first refusal, no second account.
- REST: one script that reads everything, c409/guard.js in front, stop at the first 429 / 503 (DECISIONS 1538eab1c1).
- Synthetic sketches and parts only, never the user's files; hat8 / hat15 / hat15b / dock never go to Onshape. pro2 is for release captures only. Never print or commit credentials.
- Every action is a plain step; js steps only read (42ca3ca1fe). Two takes for anything that changes our behaviour, and a surprising state is confirmed once another way: the shot's pixels or live's own state (93e254d995).
- Never Read PNGs (compare by script). Delete by exact list, never by glob. Only `systemctl stop` on my own l24-pp-* units, never a computed pid. Never the lead's Chrome on CDP 9333. Commit without AI attribution.
- Clean up in the same turn what is finished (949dbaaabf). This file lands alone, docs only, from /root/projects/noshape-wt/live-handoff.

## The two lanes
- Units l24-pp-L4q (CDP 9344) and l24-pp-L2q (CDP 9342) run `ev/laneq.sh <n> c420/L<n>.q`: first name out, recorded, next. Running take: c420/L<n>.q.now. Log: rt/run.log ("QUEUE EMPTY L<n>" at the end).
- Edit a queue under flock on c420/L<n>.q.lock (python fcntl), no restart. Start an ended unit again: `systemd-run -q --unit l24-pp-L<n>q -E HOME=/root -E PATH=$PATH -E TAKE_TIMEOUT=5400 bash <l24>/ev/laneq.sh <n> <l24>/c420/L<n>.q`.
- L2 takes only what `python3 ev/sticky.py rt/sc/<seed>.json 2` allows (rc 0; rc 3 = L4 only: Extrude, Insert) and starts in /root/live2-scratch/.nstate-uip-2.json.
- Seeds rt/sc/<name>.json, output rt/out/<name>.jsonl + .json, logs rt/<name>.log, shots ev/shots/<name>-<shot>.png. Wait for a take with `until [ -s rt/out/<name>.json ]`. rc=0 isn't enough: look for `"ok":false` and "Target crashed".
- By hand: `CHECK_ONLY=1 bash ev/signed.sh <n> x` (signed in?). Land takes: c420/landretake.py `put NAME…`, c420/cmpretake.py `<name>…`, then commit + land.sh from the live2-cov worktree.
- A take's output is named by the seed's inner "name": change it when copying a seed. A drag of 1 or 2 moves may not start (use 5 or more, 5 px or longer). A held `move` step with "jump": true is ONE mouse move.
- The recorder deletes every tab made while a take runs: make new starts between two takes, holding the queue's lock (l24/c421/mkstarts-gap.sh, mkcfgdrw.js: config-block-drawing and config2-block-drawing on L2).
- "EDGE = over 60 orange px in a view's box" is a convention our test export copies: a short edge under the tool's cursor (51 to 57 px) reads [].

## Settled (all in live/REQUESTS.md or the relay)
- skasm: RIM-DRAG-PATH, DIM-INSIDE-LOOP, ARC-MID-SPLIT; HINGE stays P3. psui: FILLED-FIELD-ROW, EXTEND-PICKED-LINE-COLOUR, LINEREACH-DRAW, MEASURE-ESC-THREE-FACES (03:14). qa 19:48: on main (5ef86a5f5e, 86c2a0ba, 6f33d8ca23), all named in the relay. skasm 03:48: MIRROR-CONSTRUCTION-LIT, CIRCLE-OVER-SIDE, DRAGCLICK (live/sketch/*.json). qa 03:16: 13 takes on main (aa808b957a). psui: FOLDER-EXPAND-HOVER (no, a hover opens nothing).

## Settled since 04:24 (all in the relay / REQUESTS)
- Frame menu "Update linked document" (qa, v0.4.110): not empty, one row "10 Series, V2 ⇨ V2"; off buttons and the other tab: 04:45, 04:49. psui has a fix committed. REACH under icon / dimension text / sketch text: live/sketch/edge-covered.json. MIDSPAN closed (the pointer's way decides, levelpar.json `midspan`). BOX-VERTICAL, CAME-FROM-TILTED, EXPLODE-FLIP closed. vs-insert-set-last-viewed on main (0b7353ddf2). Their dumps are deleted.
- On main (255666e71a): frame-feature-menu-update-linked, fl364-folder-drag-out (+ script), sketch-line-menu-planes-section, tx178-rclick, section-view-two-planes. qa is told.
- skasm: DIM-SPLINE-END-ARM (a free point in reach beats a Fixed one, live/sketch/fixed-point-pick.json) and ARC-TILE-ISO (a Dimension click on a shown Fix tile picks the tile; the old take ran with Show constraints off; live/sketch/fix-tile-dimension.json). psui: FRAME-LIBRARY-VERSIONS (all V2, 40 Series V3, AISC V6; live/frame-library-versions.json). Dumps deleted; L4's leftover copies and the test document of 12-16 deleted ("live2 uip template mm" stays, takes copy it).

## Next, in order (lead 14:41 and 15:56)
Order: 1) long natural sketch sessions, synthetic, 40 to 80 steps, two takes each (hook profile, flange, an existing sketch from a tilted view); 2) combined states (hover on a selected edge while a dimension is placed, box select over constraints, construction lines over model edges, zooming in mid-command); 3) the sample's doubtful recordings. Land each take as a scenario at once, a line to skasm and psui in the relay, what looks new into behaviours.md. Report when 1 and 2 are on main or a sign-in rule stops me; end the turn at 180k.
- Seeds come from l24/c427 (sess.py = the class, a.py hook, b.py flange, c.py tilted, states, zoom, on-edges) and c428 (dhp, dbox, scan2, chain, edgemid). Read a take with `python3 c427/say.py <take>`, failed steps `c422/fails.py`, compare two takes `c420/cmp12.py <name>`, land with `python3 c428/put.py <take>--tN…` + commit + land.sh in the live2-cov worktree.
- Points 1 and 2 of the order are recorded, both takes (lead told 20:2x). On main: distpar, arcsdrag, polydim, defbox; feel-hook, -flange, -zoom, -on-edges, -tilted (both), feel-states--t1; edgemid, edgemid2, chainarc, hole17-sketch-three-points-ok (0b7857ecf6). In the land queue as d9fb2ca5, not on main at 21:01 (title "live2: combined states (second take), a line from an arc's end near an axis, …"): feel-states--t2, tanh, tanv, underlabel, tiledrag, tilefast (both), tileblue--t1.
- Recording at 21:01: L2 arcscorner t1, t2; then L2 is EMPTY, give it work. L4 clickafter t1/t2, grey-insert, -edge, -mass t1/t2. All names hm1223-….
- Finished, NOT READ yet (background wait bfdb8cy5u prints fails.py for some of them):
  1. underorder t1/t2 (skasm, DIM-UNDER-LABEL). underlabel (two takes) has a line or end point under a label winning, with Dimension and with no tool; label-over-curve-1211 has the label winning 12 of 12. Question: was the line drawn before (A) or after (B) the dimension, or is it the dimension's own line (C)? Shots <point>-<tool> (hover) and <point>-<tool>k (click), tool 1 = Dimension, 0 = none; seed c430/under.py, read like c429/ulit.py + uread.py. skasm is asked not to change the no-tool side before it.
  2. tanr t2 (skasm): `python3 c429/tanread.py tanr t2`. t1: the tangent's reach is 7.2 px yes, 7.4 no, at 60, 145 and 300 px alike. Its last step is a js read (c429/consg.js: constraintGraph and buildConstraintsCollection) for constraintRefs. Then land the pair without the js step (t1 is ready as c430/tanr1.seed and tanr1.live).
  3. polyscan t2 (skasm): `python3 c430/poly.py t2`. t1: y 447 always JFE (probably the corner point); y 454 JFB, but JFF at x 1191, 1195, 1196. Which id is the side and which the circle isn't known yet.
- Then read: arcscorner (does corner (30,20) slide by (+5,-2) and (-5,+2); colours of the top line, left line and arc before), clickafter (psui 19:42: second click on a selected face, plain (a), after Copy 2 items + Escape twice (b), after a closed menu (c), after a menu on the face itself (d)), grey-* (psui 19:52: focus after pressing a greyed field, after Tab, after Shift+Tab; c430/focus.js in the js steps).
- Answered in the relay: TANGENT-OR-AXIS (VERTICAL within its reach, 8 px yes and 10 no, then the tangent, then HORIZONTAL; two clean takes each), CHAIN-ARC-TILTED (closed), POINT-TOOL-JUMP-SNAP, DIM-EDGE-MIDPOINT (10 px round a model edge's middle, all three tools), hovcomb-ps s261 (the take's gap), TILE-DRAG (live takes the tile if the pointer is on it or at most 5 px outside at the FIRST MOVE after the press, else a selection box; light blue tiles like white ones). feel-states t1 and t2 differ only at s133-139: the first click after a selection box sometimes does nothing.
- constraintRefs (skasm 16:05): uip/run.mjs should also write `state.sketch.constraintRefs`, one [name, [sorted entity ids]] per item of `constraints`. A constraint's id is "<entity>.startSnap0" / ".endSnap0"; the model has `constraintGraph` and `buildConstraintsCollection` (consg.js at the end of tanr t2 shows them). Patch between takes, test, then record sk31-time-drags again.
- Point 3, doubtful recordings (docs/TICKETS.md, 69917ba2ea): KEEP-TOOLS-SEED-STALE, SAMPLE-ASM-REST-REFERENCE, TAG-FORM-SEED-1223, DRW-INSERTED-VIEW-SELECTION-KIND, HOLE-452-SEEDS marked "fixed, to verify". Open: UNITS-PRESSURE-SEED (live's documents have the account's units: Pressure psi; tests/ui-parity/starts.json only has "units": "mm", so ui_script.rs must learn the other units), DOCS-PAGE-SELECTION (start docs-page is in neither lane's start file).
- behaviours.md has the tangent, label and tile rules; the label entry needs underorder's answer.
- Lesson: after undo live still snaps to the undone geometry: fresh geometry for every case, never the same spot.
- core, no hurry: BOUNDARY-FREE-RIM (STEPs of three sets of the plain pair, REQUESTS 16:09).
- Settled: DISTANCE-HOLDS-PARALLEL, DEFINED-DRAG-BOX (a) to (c), the Horizontal tile's right-click box from above (10 x 10 px). The first click after a selection box sometimes does nothing (hm1223-boxclick): no rule, nothing to build, skasm told.
- Two takes of feel-flange differ at s224 only: two tiles on one spot, Delete takes the TANGENT or the COINCIDENT.
- bool may still name another block, height or pair of faces for the sleeve.
- When there is time: 25 old tabs "live2 imp …", "live2 smooth-mix …", "live2 meas fs" in the REST scratch document 26fdce778de637a2577916ee (mine, of 12-17 and 12-18): ask core whether it still reads them, then delete.
- Delete the dumps by exact name once the pairs are on main (also feel-hookP, -flangeP, -tiltedP, tileabove0, tileabove, polytiles, boxclick, tiledrag0, tanaxis: done 19:1x; next the pairs of d9fb2ca5 and 0b7857ecf6).
- Lead 14:27: the rule "synthetic documents only" holds also for documents of the parity set: no copy of c2-surf-workshop-pipe or any other into live. Build a synthetic pair instead.
- Print less per call: only the states a question needs (lead 13:46).
- REST 429 at 13:40 (two scripts side by side, Retry-After 14 s): one script at a time, never two.
- Ruling 12-23 10:20 (docs/DESIGN.md): looks are ours now. No recordings whose only aim is Onshape's look (colours, sizes, icons, shadows); which state shows when, what wins a click, wording, order and timing still count.
- Lesson: live scales the whole sketch at its first dimension. Never compute world or px points before it; give a throw-away circle the first dimension, or draw at size without one.
- Lesson: a glyph after ONE jump of the pointer can differ from the one after the next move: read both. `dpx` belongs inside `on`, elsewhere it is ignored.
- Lane stopped in mid-take (`systemctl stop l24-pp-L<n>q`): its tab stays; id in rt/out/<take>.partial.json, deleted with c423/deltab.js, then `bash c423/q.sh <n>`.
- Done 12-23: USER-FLOW-6 is on main (be0fedd654; its text corrected in f253efae5f: after Roll to end live has Sketch 2 and Linear pattern 1 in error, one hole left; lead and qa told). b442b93c is on main as 255666e71a, un414 as 7b2e0f6069: the queue rebases, so look for a commit's TITLE on main, never its number. psui 06:30: text box line, centerline squares. skasm 07:52: Fastened on a rounded corner.
- Both Chromes restarted and compared with old shots: same pixels. A fresh --kiosk Chrome shows a 1919x1079 page, all recordings have 1919x992: bin/win992.mjs sets it, lane.sh runs it before every take and records at no other size.
- 06:58: the daily apt upgrade (needrestart) ran our finished restart units again (L2's second sign-in; 2 of 6 for L2, 1 for L4). Now a Chrome younger than 24 hours isn't restarted and Chrome gets a scope of its own. L2's Chrome was closed at 08:00 (idle); the next L2 take signs in again.
- Recorder: a feature dialog's own field comes before any other text of that name (Fillet's Radius; run.mjs.bak1223b).

## Sign-in limits (lead 12-23 05:5x: yes to signing in again, for the daily restart and after the idle close)
- Main account only, never pro2. Credentials are read inside the sign-in process (bin/login2.mjs), never printed or logged; it returns one status word.
- One lane at a time, between takes, holding that lane's queue lock. The daily restart only when that Chrome has been up 24 hours. At most 6 sign-ins a lane a day (counted over 24 hours, c420/signins.log); past that keep the Chrome open and tell the lead.
- A captcha, an emailed code, a lock, an "unusual activity" notice or a refusal: no second try, the timer goes off, tell the lead.
- All of it is in bin/relogin2.sh, the only way a lane signs in (three real sign-ins on 12-23, all fine). A stop writes c420/signin.stop, switches l24-lanechrome.timer off and posts in the relay; c420/signin.alert holds the same lines: look at it at the start of each turn and pass it on to the lead. ev/lanechrome.sh: the idle close after 90 minutes and the daily restart (c420/restart.ok is set, the timer is on). lane.sh no longer loads the credentials. Backups: *.bak1223.
- With a lane's Chrome closed, c410/run.sh (L2) uses its last saved cookies: a 401 or 204 there means the lane is signed out.

## Notes
- Recorder, 12-23: `{"button":"Document menu"}` and the Workspace units fields now work from any start, not only whole documents (uip/run.mjs, backup run.mjs.bak1223).
- Lessons: Escape doesn't clear a selection: click empty space and read that it is empty. `"quick": true` on every plain step makes a take 3 to 4 times faster (then put waits of 600-800 ms). `python3 c422/fails.py <take>…` lists failed steps ("ok":false is only in the jsonl, not in the log). "Target crashed" = queue it again, look at `free -m`. A drag of 1 or 2 moves changes nothing. A line end within 8 px of plumb with another end snaps VERTICAL. A file rt/st/<take> names the state file lane.sh uses.

## Clean up at the end
- LEAVE (lead, 12-22): four old drawings in L4's scratch document 060c0461ca301a2c112f155e, not all proven mine: "Part 1 Drawing 1" and its (1), (2), (3), ids 9ed84c016daab626e465427f, 3a27f92159e0738c87834879, 4f0b57d94bff885e07b4a00b, 0e3b95019d33aaf0416334a0. Dates I read earlier, by name in that order (which date is the last edit and which the creation wasn't checked): 12-15 00:12, 12-22 01:01, 08:04, 09:34. Creator: not read, REST's metadata doesn't give it and the document's history no longer reaches back that far.
- Leftover tabs on L4 (none at 05:50): list c410/g_left.js, delete `ELS=<ids> bash c410/run4.sh $PWD/c410/g_rmel.js`. The "live2 uip …" documents.
- REST by hand: L2 `bash c410/run.sh $PWD/<script>.js <KE>`, L4 `bash c410/run4.sh …`; use `await import('node:fs')` in those scripts.
