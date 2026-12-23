# live2 handoff (12-23 01:24 UTC): RESUME HERE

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

## Settled since 23:48 (all in live/REQUESTS.md and the relay)
- skasm: RIM-DRAG-PATH (live/skasm/rim-drag-1222.json), DIM-INSIDE-LOOP (sketch/dimloop.json), HINGE stays P3 without a retake.
- psui: FILLED-FIELD-ROW (psui/filled-field-row-1223.json), EXTEND-PICKED-LINE-COLOUR (sketch/extpicked.json), LINEREACH-DRAW (sketch/linereach-1223.json, two identical takes).
- qa 19:48: items 1, 3 to 6. 5ef86a5f5e (doc-units-angle-decimals, ps-shift-mod-click-faces) is on main and named. ff754554 (four dr441 takes, pi193-int-dim-length) is queued; needed LAND_BIG_DELETE=1, because the Insert dialog now lists one Part Studio instead of 30. "live2 uip dr441" is deleted.

## Recording or queued, and where each answer goes
- skasm DRAGCLICK: dragclick2--t1 = --t2, sketch/dragclick.json, relay. Only b, c, f count (there the drag moved something: the first click after does nothing, the second is ordinary). In a, d, e, g, h, i nothing moved, as the pointer hadn't moved since the selecting click. hm1223-dragclick3--t1/--t2 (L2) leave and come back first: `python3 c421/dcread.py <name>`, and check that each drag moved geometry (skallfull before / after) and the hlog `pre` (labels still-<case>, back-<case>).
- skasm ARC-MID-SPLIT: sketch/arcmidsplit.json has -a and -b (Origin arc not lit, not split; off the Origin 4 of 4 split). hm1222-arcmid-d (L2) draws the off-Origin arc first: `python3 c421/arcread.py hm1222-arcmid-d`.
- skasm CIRCLE-OVER-SIDE: hm1223-circleoverside--t1/--t2 (L2; seed c421/mkcos.py). Labels <case><px from the side>:lit / :sel, `on` = Show constraints on. Check first that the polygon, the four circles and four lines exist and that f's circle and g's line are construction -> sketch/circle-over-side.json.
- skasm midspan: b45, b80, c80 on L4, the rest on L2 (c420/ana_mid.py) -> levelpar.json `midspan`.
- psui: fl364-folder-drag-out, msp372-pick-then-open, measure-three-faces --t1/t2 (L2; c421/cmpstate.py) -> REQUESTS 21:36.
- qa item 2: 15 vs-ps-* and vs-insert-set-last-viewed (L4). The first two are fine: `variables` is read and the start document gets made. `python3 c421/ssum.py NAME…` groups what differs from the stored take. Then landretake.py put, land, name the commit for qa.
- Lessons: a drag of 1 or 2 moves changes nothing, and Ctrl+Z after it removes the step before: put spare far Points in the setup. A line end within 8 px of being plumb with another end snaps VERTICAL (11 px is clear). "Target crashed" in rt/<name>.log = no output: queue it again. A file rt/st/<take> names the state file lane.sh uses for that take.

## Clean up at the end
- LEAVE (lead, 12-22): four old drawings in L4's scratch document 060c0461ca301a2c112f155e, not all proven mine: "Part 1 Drawing 1" and its (1), (2), (3), ids 9ed84c016daab626e465427f, 3a27f92159e0738c87834879, 4f0b57d94bff885e07b4a00b, 0e3b95019d33aaf0416334a0. Dates I read earlier, by name in that order (which date is the last edit and which the creation wasn't checked): 12-15 00:12, 12-22 01:01, 08:04, 09:34. Creator: not read, REST's metadata doesn't give it and the document's history no longer reaches back that far.
- Leftover tabs on L4: list c410/g_left.js, delete `ELS=<ids> bash c410/run4.sh $PWD/c410/g_rmel.js`. The "live2 uip …" documents.
- REST by hand: L2 `bash c410/run.sh $PWD/<script>.js <KE>`, L4 `bash c410/run4.sh …`; use `await import('node:fs')` in those scripts.
