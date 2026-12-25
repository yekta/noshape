# psui (Part Studio UI): current state
Updated 2026-12-25 21:15 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-undo (branch psui-tips), psui-uf3 (branch psui-loopm), psui-handoff (docs on psui-ho; psui-rapp = what rapp is built from). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (DECISIONS 02:46 12-25): **ymini / ymini2** crate tests and clippy, at most ONE ticket of mine on each (`NOSHAPE_RB_HOST=ymini NOSHAPE_RB_ONLY=1`, one ticket with all steps, as fl9.sh); **spark**
  replays, pictures and the app builds they need (production machine: DECISIONS "spark" first), through ~/bin/slot, 5 apps, at most 40 min a ticket, scripts detached in ~/tmp/psui; **vibe2** only the land queue.
- Runs longer than a turn: `systemd-run --unit psui-<name>`, never a plain background task. land.sh of code as a unit too (precheck 90 to 750 s).
- The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
- Land only with `tools/tiers/land.sh` (`--status` for results). Start an rb.sh run, wait until it builds (its sync
  done), then land.sh: land.sh's rebase during an rb.sh sync breaks that build.
- Live: Chrome on :107, CDP 127.0.0.1:9333, helpers /root/live-pw; captures are asked of live2 in
  onshape-research/live/REQUESTS.md (dated `date -u`). Recorded behaviour: onshape-research/live/behaviours.md.
- Private documents: work on a mode-700 copy in ~/tmp, delete it after.
- GPUI tests: platform keys as "secondary-…"; marks (`ui_script::mark`) only record while a scenario runs, so tests
  find controls by `debug_selector`.
- psui owns docs/parity/interaction-feel.md (the feel matrices; all matched as of 11-15): keep it current.
- A new menu label needs its line in crates/ops/src/coverage.rs (`cargo test -p noshape-ops --test all coverage::`).

## Tools (/root/psui-scratch)

- `uip-some.sh <out> <names…>`: release build on the rb host, then the named ui-parity scenarios on one Xvfb (:392).
  Run: `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/noshape/… paths on spark, /home/ngyekta/… on vibe2). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## NOW (12-25 23:20)

**For tonight's release notes** (one line per change; the last block only if psui-drw lands in time):
- Tooltips: the first shows after 0.4 s of rest, the next at once, they go at once, and never two at a time.
- Drawings: a section line tied to a model edge no longer keeps the drawing computing without end, and its dragged end stays where it is let go.
- Sketch: with Dimension, Coincident or Midpoint an edge's middle is easier to take.
- A click right after a quick move of the pointer takes what lies under it, never what was lit before.
- Cancelling a sketch shows its message with Restore while the next one asks for a plane.
- (psui-drw) Drawings: dragging a view leaves its detail view where it is; a detail circle is selected on its own; a section line's arrows select it; a section line that ends inside the part cuts only the strip it covers.

**On main:** the loop, tooltips (48f234bf), psui-triad (15b994688e), psui-jump (2cb02885; its vibe2 copy is deleted, its ymini2 copy is in use, see 1). For the next report to the lead: the tooltips' frame time (0.27 ms median, p95 0.32 ms, 200 features, release).

**Landing by itself:** psui-drw (qa's five drawing tickets, 50570b1eab, worktree psui-uf3): unit psui-land in land.sh's clippy, log /root/psui-scratch/land-drw.log ("QUEUED", "END rc"). On main: delete ymini ~/noshape-host/agents/psui-uf3 (30 GB) and vibe2 ~/agents/psui-uf3 by exact name, and the open duplicate of DRW-SECTION-CUT-TO-LINE in docs/TICKETS.md.

**1. Ring's angle (assembly triad), being traced:** live reads 20 deg for ring-x pulled (30, 40) px (hm1224-asm-triad2 s44, -triaddrag s72, all takes); ours 17.044 and 15. By our own rule from the press (ring 94 px out) it is 18.74, so 20; 17.1 is the angle from the first move, 15.65 from the second (or the last moves missing). The code takes ring_v0 at ToolDown, so the cause isn't found. Test with prints `a_ring_counts_its_angle_from_the_press` (last commit "wip" on psui-reach, worktree psui-undo) waits on ymini2: unit psui-ring, log ring.log, lines "RING k …". It is the only difference left in both takes (all later ones follow from it), so its mend closes TAKE-ASM-TRIAD-FIELD. Take the prints and "wip" out before landing. If the test gives 20, look at the replay's way instead (ui_script.rs "drag", the triad's centre at the press).

**2. Balloon's tip (hm1225-drw-balloondrag t2 s54, s68), a real fault:** live leaves the tip wherever it is let go (along the edge, inside the face, on another edge). Ours likely drops the move: `move_leader_end` (crates/scene/src/drawing_tools/annotation_edit.rs:373) returns false for a Balloon without a PointRef, so the tip stays at the old place, and the next press where live's tip is drags the whole Front view (s68). Not proven yet: write the test first (feel.rs, beside `the_end_of_an_unselected_notes_leader_is_dragged`), then let the anchor take a plain point of the view. The held-only selection differences there are the reader's.

**3. Edge reach + FLANGE-EDIT-HISTORY-ERROR** (branch psui-reach in worktree psui-undo, rebased on main with the jump fix; d60d07fe6c without the wip): the flange take matches (158 states, but played on rapp, which is without edge reach). Old and new give the same result in all 12 pairs played; 9 of the 21 pairs are still to play, with the 39 differing picks of s-pd/diff. Then full tests of render, app-core, assembly-ui, part-studio-ui and clippy on ymini2, land.

**4. spark:** r1.sh waits in the slot queue (5th at 22:59; 49 of 194 takes have a result, some stopped by the limit). Local wait b9r42a3dp ends about 23:52: arm it again (`waitq.sh r1.out R1-DONE`). Results: `r1res.txt` in /root/psui-scratch (made 22:59), `getr.sh <take>` fetches our states into r1o/, `steps.py <take> [n]` lists every differing step.

**Read from r1, settled:**
- Midpoint: edgemidp t2 (192), edgemid2 t2 (68), edgemid-move t1 and t2 (168) match. edgemidp t1, edgemid2 t1 and edgemid t1 differ only in the tooltip's longer text, a timed step: play again with 3 apps. edgemid t2 and boxhold2 t1 hit the limit: play again.
- edgemid-face: no fault. Live's state says EDGE for the midpoint too; live2 read the pixels (relay 02:12 and 02:48): the click takes the midpoint, as ours.
- Triad menus: 7 of 11 match, the others haven't played. triad4 t1 matches (114).

**After that:** hm1225-drw-sectcut against ours; hm1225-drw-sectend (live2); whether live's detail circle still has its resize grip; then the oldest open P1/P2 of mine in docs/TICKETS.md.

**5. spark:** r1.lst has 176 takes: the flange session, capp/mapp pairs (old and new reach), Midpoint, the balloon drags (hm1225-drw-balloondrag, new), 11 triad menus, triad drags, boxes, the rest. It waits (ticket 17:27) behind qa's v0.4.115 plays and older tickets.

**Read and settled:** hm1223-edgemid2 s108 and edgemidp s73 have tests on main (ce4c324391), their plays are in r1; the thin strip (live's Part 2) matches (hm1218-thinreach-rb t1 in s-pd/ok); TAKE-ASM-TRIAD-FIELD's values and signs were mended on 12-24 and 12-25 (f16f930f11, 8cc1f951c8, ccb18bec37), only its replay is left; TAKE-DRW-HELD-POSITION is ticked.

**Then the list** (as of 16:59; HELD-POSITION is on main as c4dd356bb7, and edge reach mends FLANGE-EDIT-HISTORY-ERROR, so both of those need only their takes looked at):

Order from the lead (15:48): a failed land first; then the flange ticket, edge reach, the Midpoint replay with the triad menus, HELD-POSITION. spark is with the release until about 17:45. At most 40 lines a command, one ticket on each Mac, end the turn at 180k, report only a land or a failure.
- **On main:** the no-turn drag, the hole callout (a085c7cb8a, 9bb9e09d91), the cutting line's body (fbfd15c8d9).
- **On main too:** 4d57456a as c4dd356bb7, the click after a slow box in a Part Studio (closes TAKE-DRW-HELD-POSITION).
- **Edge reach** (branch psui-reach, checked out nowhere now, on f2f28d0694 or later; four commits, one is a `fixup!`: autosquash before landing). It mends FLANGE-EDIT-HISTORY-ERROR (ticked there): after the 70 live's hole is r 11.88, so the take's click is 6.8 px inside it along the diagonal; live's square
  reaches the rim, ours took an edge from the background in a 5 px circle. The test makes the same click. **Tested, green** (er1: part-studio-ui, app-core, render, assembly-ui, clippy); on main's code without the change the flange test fails at "the rim lights" (er0).
  It lands only after r1's and pd3's takes are judged: none that matches now may stop matching.
- **On main:** e9c56afe, an instance's row clicked with a mate dialog open selects nothing, and two Midpoint tests.
- **On spark, waiting by themselves:** r1.sh (r1.out: "RB-DONE", "R1-DONE"): builds rapp from main + slow box + edge reach (~/agents/psui-handoff/src: don't sync psui-handoff there before R1-DONE), then r1.lst, 163 takes in tickets of 40 min: the flange session; the 12 takes from s-pd/diff that aren't in diff18.txt, on
  capp (old reach) and mapp (new); edgemidp, edgemid, edgemid2; asm-triad2 to 5, triaddrag; boxhold, boxout, sectmid, holecall-*; the open tickets' takes (leaderdrag2, asm-box3, bs146-*, ASM-TAKES-1223); what q9 and q10 had. Results ~/tmp/psui/s-q5/<app>/<take>.txt. q9 and q10 were emptied for it. pd3 (625 left, 30 differing) goes on.
- **To judge from r1:** Midpoint (edgemidp s73, edgemid2 s108; perhaps mended by skasm's d9d680b61d and 30145f538d); where ours opens the triad's menu (live's opens upwards, its last row under the pointer and lit; os_menu.rs lights such a row); edgemid-face t1 s109 (EDGE in live, POINT in qa's candidate); triad3 t2 s54.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **Then:** the oldest open P1/P2 of mine; spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); UNITS-PRESSURE-SEED (live2); hole table (775e6e8874). When done, delete my apps (sapp,
  tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp, rapp) and s-* on spark by name. qa's list of the candidate's misses: `cd /root/qa-scratch; python3 bin/first114.py`.
- **Settled, no change:** triad4 t2 s94 (live's one odd take); drw-box s15; assembly box then click; mate limits; hovers with a mate dialog open (dialoghover: as in the matrix); np135 s1 (pointer rounding); en60-edit-keep-tools s29 (read a moment before the dialog opens).
