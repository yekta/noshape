# live2 handoff (12-22 21:10 UTC): RESUME HERE

live2 captures live Onshape for the other agents (UI takes, REST probes) and answers their questions. Everything older: docs/handoff/archive/live2.md.
Scratch = /root/live2-scratch/l24 (`l24` below); recorder = /root/live2-scratch/uip/run.mjs + patch.js + selpx.py.

## Rules in force
- Never ask the user; decisions go to the lead as "decision needed: …". Reports at most 5 lines. "Queue empty" only after checking the relay and live/REQUESTS.md (also its end).
- Agent ids only from /root/lead-scratch/roster.md; agent_status before a message, nobody near 200k or compacting. Relay: /root/lead-scratch/relay/live2-c153-0750.md, "## HH:MM live2→recipient", short.
- /featurescript is blocked for our account until about 12-22 21:10 UTC: no call before, no second account. Nothing on the list needs it any more.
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
- "EDGE = over 60 orange px in a view's box" is a convention our test export copies: a short edge under the tool's cursor (51 to 57 px) reads [].

## Settled 12-22 evening (all in live/REQUESTS.md)
- COINCIDENT-N-LINES (skasm): (a) to (f) + the repeats of (e). Rule for (b), (c), (d2), (f): slide = the foot on line 1 of the nearest plumb start. (e): line 3's direction, line 1 turned about its midpoint, slid by line 3's foot (l24/c421/erule.py, 0.0001 mm). Open only: what makes (e) take line 3's direction.
- MATE-TURN-TIE-AXIS (skasm), closed: mateConnectorCS is the connector, matedCS the frame after the mate's turn. The fillet's own X is (0,1,0), an extruded cylinder's along x too. (a), (b) PLUS_Y, the rest MINUS_Y. live/skasm/mate-turn-tie-1222.
- EQUAL-CIRCLE-KEEP, UF5-UPRIGHT-PICK, THIN-FACE-PICK (a table, not a rule), MATE-BOX-TIPS, CORNER-THREE-ROUNDS, STD-CONE-POINT-SHORTEST, DRW-MENU-ROW-OVER-SHEET, HOLE-TABLE-ORIGIN-LIT, MAX / MIN, DIM-LABEL-FOLLOWS, FRAME-MENU-LINKED-ROWS, DXF-ARC-READS-CIRCLE, BOX-WINDOW-HIDDEN-EDGES (hidden = visible), GLYPH-ROW-LINE (arc, jumps). The lead's 19:07 list is done and reported.

## Queued to land
- live2-cov: 9ef14435 (insert-view-top-1to1) queued; its three earlier commits are on main and named in the relay. On top, local only: ea167-trim's retake; land.sh once 9ef14435 is on main. When on main: name the takes in the relay for qa and psui.
- c5566261 (from the live-handoff worktree, branch live2-keeptools): 13 Boolean takes without the stale Keep tools seed (qa KEEP-TOOLS-SEED-STALE). When on main: tell qa the sha.

## Recording or queued, and where each answer goes
- hm1222-heldline--t1/t2 -> psui 20:05 item 2 (P3): js label = state + offset, `pre` = what is lit.
- diaarrow2-c12 / -c40 / -a40 -> psui/dia-arrow-1222.json. closedref2, libsearch2 -> matrix-open-1222.json. cm375 / fa143 --t1/t2: compare and land (PSUI-BATCH-1450 item 3).
- qa 19:48: asm41-tip (does the mate row's tooltip show values?), subasm-undo (already answered by behaviours.md, psui 20:05 item 3), dr441-insert ×3, doc-units-angle-decimals, ps-shift-mod-click-faces. Not queued: dr441-export-empty-drawing (L4 only; four old drawings of unknown origin in L4's document), the 13 vs-ps-* and vs-insert-set-last-viewed.
- skasm: ptclevel -> ptcircle-level.json; dragclick ((a) to (e), (g)) -> dragclick.json; midspan (c420/ana_mid.py) -> levelpar.json `midspan`; dimloop-*, arcmid -> dimloop.json, arcmidsplit.json. COINCIDENT-N-LINES-2 (coinlines-g: l24/c421/coin.py, fit.py) and SLOT-RIM-DRAG (slotrim: slot centre after each drag) -> REQUESTS under each.
- psui: linereach (c411/ana_reach.py), extband2 -> sketch/extpicked.json, zoomreach (c420/ana_menu.py) -> extoveredge.json, refcard1-3 -> drawing/refcard.json. qa P3: viewtop (the Projected view's parent after step 7).
- Unchecked ISO sheets (the reader assumes 11 x 8.5): drw-sheet-properties-iso, drw-inspection-table-iso-scrolled.

## Clean up at the end
- Leftover tabs on L4: list c410/g_left.js, delete `ELS=<ids> bash c410/run4.sh $PWD/c410/g_rmel.js`. The "live2 uip …" documents.
- REST by hand: L2 `bash c410/run.sh $PWD/<script>.js <KE>`, L4 `bash c410/run4.sh …`; use `await import('node:fs')` in those scripts.
