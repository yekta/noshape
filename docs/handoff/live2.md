# live2 handoff (12-22 23:04 UTC): RESUME HERE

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

## Settled 12-22 evening (all in live/REQUESTS.md)
- COINCIDENT-N-LINES and -2 (skasm), closed: slide = the foot on line 1 of the nearest plumb start. With the far line the only plumb one ((e), coinlines-g2) that line's direction wins, drawn second or third: line 1 turned about its midpoint, slid by the plumb foot (l24/c421/erule.py, 0.0001 mm). Which direction wins: see COINCIDENT-N-LINES-3 below.
- SLOT-RIM-DRAG (skasm): Newton on |centre - Point| - r from the old centre, W = diag(1, 1/7), path doesn't matter; user's s648 exact. live/skasm/slot-rim-1222.json.
- psui: held sketch line (heldline-1222.json), DRW-CLOSED-SHEET-REF, IMAGE-LIBRARY-SEARCH (matrix-open-1222.json), DRW-EXT-OVER-EDGE's reach is in screen px (extoveredge.json `zoom`), no reference card without a configuration (refcard3), MEASURE: 1900 = the three faces added up.
- drw-insert-view-top-1to1 and the old ISO sheet takes: closed. On main: 1e67644a9a, 06d4af8368 (Keep tools), e65d1fdbd5 (ea167-trim), all named in the relay for qa.

- Closed since 22:07: DIA-ARROW-NEAR-RIM (psui/dia-arrow-1222.json), DRW-REFCARD (a) to (d) (drawing/refcard.json), PTCIRCLE-LEVEL (sketch/ptcircle-level.json), core's IMPELLER-43. ce23b55d47 (cm375, fa143) is on main and named in the relay.

## Queued to land (branch live2-cov)
- 5b311a9a: hole452-chain-inch / -gap-blind-25-ok start with live's Termination and depth. When on main: name it in the relay for psui and qa.

## Recording or queued, and where each answer goes
- FIRST, skasm COINCIDENT-N-LINES-3 (two lines, line 2 plumb; only the direction is open, (e)'s rule gives the ends): g4, h1, h2, h3, k1 read, in REQUESTS. Fits so far: nearest plumb line longer than line 1 (20.35 mm) = line 1's direction, shorter = the plumb line's. L4: k5 (near, longer; expect line 1's), k2 (far, longer; line 1's), k3 (longer but ending before line 1; tells length from reach). Then REQUESTS + relay; skasm waits with the code.
- skasm DIM-INSIDE-LOOP: dimloop-L (4 s rest) and -L5 (9 s), two takes each, and L0--t1 (at once, 0.3 s): the 8.25688 mm dimension is made every time. L0--t2 and dimloop-rect (labels lr1, lr2, tb1, tb2, lr-once, lr-5s, lr-mid, tb-out) to come: `python3 c421/loopread.py dimloop-…` -> sketch/dimloop.json. The old takes that made none rested 5.7 s, so rest isn't the reason.
- skasm: dragclick ((a) to (e), (g)) -> dragclick.json. midspan (c420/ana_mid.py) -> levelpar.json `midspan`. arcmid -> arcmidsplit.json. hingestep-a, -c -> HINGE-LIMIT-STEPS (labels orig, each-N, forty, orig2).
- psui: linereach (c411/ana_reach.py), extband2 -> sketch/extpicked.json. fl364-folder-drag-out, msp372-pick-then-open, measure-three-faces --t1/t2 (c421/cmpstate.py compares every step's state) -> REQUESTS 21:36.
- NEW, no seeds yet: skasm RIM-DRAG-PATH (P2, 22:34, after HINGE-LIMIT-STEPS: the centre after every single pointer move, held `move` steps with "jump": true); psui FILLED-FIELD-ROW (P3, 23:00).
- qa 19:48: asm41-tip (does the mate row's tooltip show values?), subasm-undo (already answered by behaviours.md), dr441-insert x3, doc-units-angle-decimals (must start as Pascal), ps-shift-mod-click-faces. Not queued: dr441-export-empty-drawing (L4 only; four old drawings of unknown origin in L4's document), the 13 vs-ps-*, vs-insert-set-last-viewed, pi193-int-dim-length.

## Clean up at the end
- Leftover tabs on L4: list c410/g_left.js, delete `ELS=<ids> bash c410/run4.sh $PWD/c410/g_rmel.js`. The "live2 uip …" documents.
- REST by hand: L2 `bash c410/run.sh $PWD/<script>.js <KE>`, L4 `bash c410/run4.sh …`; use `await import('node:fs')` in those scripts.
