# live2 handoff (12-22 23:46 UTC): RESUME HERE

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

## Settled since 23:04
- COINCIDENT-N-LINES-3 closed: the NEAREST plumb line's x reach decides (at least as wide as line 1 = line 1's direction, narrower = the plumb line's); 17 of 17 takes. skasm coded it (a9c7fb0c5b, not landed). Starts level with the Origin: assumed by symmetry, no take.
- HINGE-LIMIT-STEPS closed: live/skasm/hinge-limit-1222.json. 89.7217 deg is the pointer's own angle, one move further reads exactly 90; ours maps the pointer to 103.7 deg. In REQUESTS and the relay; skasm's last message still waited for it, so point it there.
- d84c041146 (hole452-chain-inch, -gap-blind-25-ok) is on main, named in the relay for psui and qa. Nothing of mine is queued to land.

## Recording or queued, and where each answer goes
- FIRST, skasm RIM-DRAG-PATH: (b), (c), (d) answered, live/skasm/rim-drag-1222.json. To come: hm1222-rimstop-a (L4; its first take crashed) and -e (L2): `python3 c421/rimread.py <name>`; labels <case>-n<moves>, r = repeated, "-undone" = after Ctrl+Z (must read the start again), -a's j-up = 3 moves, then one 40 px jump. Add both to the json, REQUESTS and the relay. The sketch data doesn't change while the button is held: only values after release count.
- skasm DIM-INSIDE-LOOP: the 8.25688 mm dimension is made after 0.3, 4 and 9 s of rest. dimloop-L0--t2 and dimloop-rect (labels lr1, lr2, tb1, tb2, lr-once, lr-5s, lr-mid, tb-out) to come: `python3 c421/loopread.py dimloop-...` -> sketch/dimloop.json.
- psui FILLED-FIELD-ROW: hm1222-fieldrow-tag, -linear (L2), -mirror (L4); js c421/rowcls.js reads every row's class and colours (labels a, a2 = reopened Tag; c = not reopened; b, b2 = reopened Mirror / Linear pattern, which hold Extrude 2, not Extrude 1). Check that Linear's direction edge was taken.
- psui: linereach, linereach2 (c411/ana_reach.py), extband2 -> sketch/extpicked.json. fl364-folder-drag-out, msp372-pick-then-open, measure-three-faces --t1/t2 (c421/cmpstate.py) -> REQUESTS 21:36.
- skasm DRAGCLICK: hm1221-dragclick--t1 gives (a) to (d): the first click after the drag keeps the selection, the second clears it. From (e) on it's void (Ctrl+Z removed the circle). hm1222-dragclick2--t1/t2 has all cases, one line each: `python3 c421/dcread.py <name>` -> sketch/dragclick.json.
- skasm: midspan (c420/ana_mid.py) -> levelpar.json `midspan`. arcmid -> arcmidsplit.json.
- qa 19:48: asm41-tip (does the mate row's tooltip show values?), subasm-undo (already answered by behaviours.md), doc-units-angle-decimals (must start as Pascal), ps-shift-mod-click-faces, pi193-int-dim-length, the 13 vs-ps-* with vs-insert-set-last-viewed (L2; check that `variables` is read, and that their start documents get made), dr441-insert x3 last on L4.
- The four dr441 takes (with export-empty-drawing) are last on L4, in their own document "live2 uip dr441" (e6b240f002e831c88a783bcf): a file rt/st/<take> names the state file lane.sh uses for that take, here .nstate-uip-4dr.json. The document is mine: delete it once they are read.
- Lessons: a drag of 1 or 2 moves changes nothing, and Ctrl+Z after it removes the step before: put spare far Points in the setup. A line end within 8 px of being plumb with another end snaps VERTICAL (11 px is clear). "Target crashed" in rt/<name>.log = no output: queue it again.

## Clean up at the end
- LEAVE (lead, 12-22): four old drawings in L4's scratch document 060c0461ca301a2c112f155e, not all proven mine: "Part 1 Drawing 1" and its (1), (2), (3), ids 9ed84c016daab626e465427f, 3a27f92159e0738c87834879, 4f0b57d94bff885e07b4a00b, 0e3b95019d33aaf0416334a0. Dates I read earlier, by name in that order (which date is the last edit and which the creation wasn't checked): 12-15 00:12, 12-22 01:01, 08:04, 09:34. Creator: not read, REST's metadata doesn't give it and the document's history no longer reaches back that far.
- Leftover tabs on L4: list c410/g_left.js, delete `ELS=<ids> bash c410/run4.sh $PWD/c410/g_rmel.js`. The "live2 uip …" documents.
- REST by hand: L2 `bash c410/run.sh $PWD/<script>.js <KE>`, L4 `bash c410/run4.sh …`; use `await import('node:fs')` in those scripts.
