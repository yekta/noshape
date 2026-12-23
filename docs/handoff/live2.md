# live2 handoff (12-23 02:24 UTC): RESUME HERE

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
- skasm: RIM-DRAG-PATH, DIM-INSIDE-LOOP, HINGE stays P3. ARC-MID-SPLIT (sketch/arcmidsplit.json): a constraint icon lies over that arc's middle, live lights the icon and the click selects the constraint (three takes, seen in the pixels); nothing special about the Origin.
- psui: FILLED-FIELD-ROW, EXTEND-PICKED-LINE-COLOUR, LINEREACH-DRAW.
- qa 19:48: items 1, 3 to 6 on main (5ef86a5f5e, 86c2a0ba). Item 2: 15 vs-ps-* retakes queued as 55f50980 (nothing changed in live, they now hold `variables`); named for qa in the relay.

## Recording or queued, and where each answer goes (in the lead's order)
1. MIRROR-CONSTRUCTION-LIT (skasm, ev1214-probe-sketch-mirror s86): hm1223-mirrorlit--t1/--t2 (L4; c422/mkmir.py). js labels read c422/bar.js: `lit` = look of Construction, Mirror, Line and every button with a rare look, plus `sel`. Cases line, constr (starts as a construction line), esc (Escape twice before Mirror), ctrl (no Construction press), none. First check that `constr-made` made the line construction. No reader yet.
2. EDGE (lead: a Point or line end under a constraint icon, a dimension label, a text; two zooms, two takes): 12 seeds rt/sc/hm1223-edge-{icon,label,text}-z{1,2}--t{1,2}.json written (c422/mkedge.py), NOT QUEUED. The setup alone runs first on L4: hm1223-edgep-{icon-z1b,icon-z2,label-z1,label-z2,text-z1,text-z2} (edgep-icon-z1 crashed, no output).
   - In each setup check: "ok":false, the model (label `model`), and that the cover really lies on the targets: `python3 c422/tiles.py hm1223-edgep-icon-z1b-glyphs hm1223-edgep-icon-z1b-covered` prints the icon tiles in px (20 px tile; fill 222,241,251 at rest, 178,221,246 hovered, 144,206,241 selected). Targets in px: icon P0 (1000,320), E0 (1300,320), P14 (1014,580); label P0 (1000,350), E0 (1300,350), P26 (1026,610); text P0 (940,313), E0 (980,313), Pbelow (925,334). If they miss: correct the px in mkedge.py, run it again, then queue the takes (text on L4 only).
   - Known: over an icon the normal preselection is empty (the icon has its own hover), so read icon hover from the pixels. With the constraint selected, a point on the arc 4 px right of the tile lit nothing: the icon's reach is still to be measured.
   - Answer -> live/sketch/edge-covered.json, relay to skasm and psui, report to the lead (the user's own complaints).
3. DRAGCLICK (skasm): hm1223-dragclick3--t1 read (`python3 c422/dc3.py <take>`, `python3 c421/dcread.py <take>`): right after a click nothing is preselected until the pointer moves; with the pointer moved away and back all nine drags move something, and the first click after keeps the selection, the second clears it. --t2 (L2) recording: if equal, write sketch/dragclick.json (its `did_not_move` part is then explained), ANSWERED in REQUESTS (~11411), relay.
4. CIRCLE-OVER-SIDE (skasm): hm1223-circleoverside2--t1/--t2 (L2; c422/mkcos2.py, reader `python3 c422/cosread.py <take>`; `:clr` must be an empty selection). The first version is void: Escape does not clear a selection in live, so clicks toggled. Its geometry was right. -> sketch/circle-over-side.json, REQUESTS ~11873.
5. midspan: b45, b80, c80 read (all exactly on the midpoint, MIDPOINT + VERTICAL); a10 recorded, not read; a16, s45, b20, b30 on L4 (`python3 c420/ana_mid.py <k>`) -> levelpar.json `midspan`, relay skasm.
6. psui: fl364-folder-drag-out (L4), msp372-pick-then-open, measure-three-faces (L2) --t1/t2 (c421/cmpstate.py) -> REQUESTS 21:36.
7. qa: hm1222-vs-insert-set-last-viewed--t2 (L4): the Insert dialog's order was count, width, height in the stored take and width, count, height in --t1; `python3 c422/vsdiff.py` compares --t1 with the stored take. Put it only if --t2 agrees.
8. qa's new P3 lines at the end of REQUESTS (00:15, 00:32), two takes each, no seeds yet: sketch-line-menu-planes-section, tx178-rclick s29-32, section-view-two-planes, un414-inch-type-units.
- Lessons: Escape doesn't clear a selection: click empty space with nothing under it and read that it is empty. A drag of 1 or 2 moves changes nothing, and Ctrl+Z after it removes the step before. A line end within 8 px of being plumb with another end snaps VERTICAL (11 px is clear). "Target crashed" = no output, queue it again; look at `free -g` (at 02:22 a qa process of 8 GB had filled memory; qa was told, 9 GB free again at 02:23). A file rt/st/<take> names the state file lane.sh uses for that take.

## Clean up at the end
- LEAVE (lead, 12-22): four old drawings in L4's scratch document 060c0461ca301a2c112f155e, not all proven mine: "Part 1 Drawing 1" and its (1), (2), (3), ids 9ed84c016daab626e465427f, 3a27f92159e0738c87834879, 4f0b57d94bff885e07b4a00b, 0e3b95019d33aaf0416334a0. Dates I read earlier, by name in that order (which date is the last edit and which the creation wasn't checked): 12-15 00:12, 12-22 01:01, 08:04, 09:34. Creator: not read, REST's metadata doesn't give it and the document's history no longer reaches back that far.
- Leftover tabs on L4: list c410/g_left.js, delete `ELS=<ids> bash c410/run4.sh $PWD/c410/g_rmel.js`. The "live2 uip …" documents.
- REST by hand: L2 `bash c410/run.sh $PWD/<script>.js <KE>`, L4 `bash c410/run4.sh …`; use `await import('node:fs')` in those scripts.
