# live2 handoff (12-23 09:38 UTC): RESUME HERE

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

## Next, in order (requests from other agents go first whenever one arrives; all in live/REQUESTS.md at its end)
L4's queue records by itself, in this order: hm1223-cyldown, cyldwell, dimpix, holeoff, then the six retakes of point 4 (all --t1). Every seed also has a --t2, NOT queued: queue it with `bash c423/q.sh 4 <name>…` once the first take reads well (two takes before an answer).
1. P0 MC-CYL-AXIS-ENDS (psui): when does a cylinder's side give the connector at an END of its axis? Read with `python3 c423/cylrd.py <take>` (glyph -> z along the axis; its z reads 3.7 low in iso, 26.3 = the middle 30). So far, one take each, NOT answered yet:
   - cylfine--t1 (r 5, h 60 up from Top at (40,-20), iso, rest 1.3 s, pointer jumps in from the left): the MIDDLE at every height on the side, also 0 to 2 px from the end's place and 15 px from the top one; the ends only on the rim edges.
   - cylax--t1 (the same at the Origin, rest 1.9 s, pointer walks in from below left): ends at some heights (38 and 34 px from the bottom one, up to 41 px from the top one, also where the end is hidden), the middle at others nearer to the bottom end (15 to 27 px). Spoiled near the bottom: the Origin point lights there itself.
   - Guess to test: after about 2 s of rest live changes from the middle to the nearest point. cyldwell--t1 shows it: 5 heights, two ways in, 9 shots over about 4 s each (names iso-z<way><height>n<k>).
   - cyldown--t1: the same cylinder extruded down (bottom or start of the extrude?). holeoff--t1: the wall of a through hole d 10 in a 30 mm block, iso and steeper, away from the Origin (holeax--t1 has it at the Origin; not read).
   - In an ASSEMBLY (Fastened, 0.7 s rest, a rounded corner's face, posted 07:52): the middle, or the bottom end for a low click.
2. psui's second P0: the lead speaks of two. Only MC-CYL-AXIS-ENDS was in REQUESTS at 09:4x: look for a new one at the end of REQUESTS and in the relay.
3. P1 DIM-VALUE-HIT-BOX (psui, hm1217-flow s222): dimpix--t1 (make: c423/mkdimpix.py): four values of 12 at px (1150,250), (1150,560), (1600,250), (1600,600); a: nothing under it, column and row; b: a level line through the centre; c: a line 11 px above; d: a rim through the centre. One shot per pointer position (`<k>c<dy+50>`, `<k>r<dx+70>`, after a click `<k>s<dy+50>`, `rest` = nothing hovered). The value's hover is NOT in the preselection list hlog.js reads, only in the pixels (compare the value's own pixels with `rest`); curves are in the list. Check first in the `built` shot that all four values are there. From the thrown-away first take only this holds: a line 11 px above the centre lights from 17 to 6 px above it.
4. Retakes, all --t1 queued: ce438-sketch-plane-repick (psui P3 CE438-SKETCH-PLANE-REPICK: after step 26, is Sketch 2's circle drawn, where, what colour, and what does Sketch plane show?); qa 07:48: drag16-asm-free, drag16-asm-revolute, asm42-gear-typed (moved transforms), loft-surface-thin-tabs (focus after the click on Thin), docs-doc-menu-versions-and-history (an empty selection there?). Copies of the repo's seeds under hm1223-<name>.
   New, psui 09:25, both P3, not started: FL-FOLDER-DRAG-PILL and FL-TOP-DROP-TIP (REQUESTS, last two entries).
5. Then delete those takes' dumps by exact list, land the retakes (landretake.py expects hm1222- names: rename), tell qa and psui in the relay, re-check relay and REQUESTS.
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
