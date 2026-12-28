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

## NOW (12-28 20:12 UTC; older history: git log of this file)
- **In the land queue on vibe2:** psui-entry dad47e8a89 (entry, qa1228, chooserwait, four commits; in check), psui-updhelper a2a6101a (UPDATE-HELPER's tests; in check),
  psui-repnum (being queued from psui-next3, unit psui-landrep). psui-follow-psui-linkmenu (psui-bom) queues linkmenu after entry (log follow-psui-linkmenu.log).
- **psui-fskeep 893e87997a, parked (GOGGLES-MODEL-SPEED; lead's first item):** a Feature Studio commit runs only the changed custom features, mass and the inside-out
  check are found once a body, a query that shows nothing makes no meshes. ymini: units psui-fsk2, fsk/run2.log ("FSK-DONE"; red runs must fail). Then land it, and take
  before/after medians and the ten slowest features. The private copy is in ~/tmp/psui/gog (mode 700): logs before.log, dbg.log, all.log; delete it afterwards.
  Open: the first list took more than 440 s of CPU without the profile on, 247 s with it; the display mesh's 60 s limit (mesh.cpp 1727) is suspected, not proven.
- **VIEW-UNDER-BAR (on main), still to do before 02:30 UTC:**
  - Pictures: unit psui-aftergreen takes them on the lead's machine once /root/green has the change (ubp/aftergreen.log, "AFTER-DONE"); then ubp/shotcmp.py new against
    base, 200 % check under the toolbar, whole windows into /root/lead-scratch/design/next-16/view-under-bar-light.png and -dark.png, tell the lead.
  - Replays on spark: ~/tmp/psui/ub/build.sh waits in the build queue behind qa and design (about 21:45-22:15 UTC). Then `~/bin/slot timeout -k 20 2380 bash
    ~/tmp/psui/ub/play.sh top` (20 takes near the top edge; "BAR <name>" = the change's fault: tell the lead at once, it comes off main if not fixed), then `takes`.
- **Coded, tested, parked, each waits for live2's second take:** psui-sectend 2497efe530 (hm1228-drw-sectend-half) on psui-heldlook (-drw-heldlook t2) on psui-chooserpics
  (-drw-choosercfg3 repeat); psui-draglim 60087b9586 (ASM-DRAG-LIMITS: draglim-pin / -pinlim / -planar t2, -parallel, -ball) on psui-p3s (-asm-insert-redo repeat).
- **On main today:** VIEW-UNDER-BAR (966a428c), asmlook, lk2, notecust, hatchorder, frameline, winplace (its ticket stays open until qa has seen the first update from 0.4.122).
- **After the landings:** entry: tick its tickets, tell qa (asm-revolute-limits-values-ok, the triad ring's View normal to). Release notes go to the lead, one line each.
- **Rulings:** a new Gear moves with the first drag (live's dead first drag is its fault; note live2's typed "1" take in live_defects). INSERT-RESULTS-AS-LIST-DEAD
  and ASM-INSERT-CONFIG-NUMBER-FIXED are look's. Older files' Pin slots and X/Y-limited mates keep their old axes until type or connectors change.
- **spark, set aside by the lead:** psui-al, psui-app, psui-ht, psui-entry (en/run.log), 335992 (25 takes, "PLAY-DONE"), psui-nv ("NV-DONE": replay a miss once, then
  file and fix). After the 25 takes: tick per take, land psui-play2n c08d02e05c, tell qa.
- **Also open at live2:** hm1228-asm-linkedsub-rows, -draw, -used; DRW-OUT-OF-DATE-OTHER-TAB; drw-inversion2; paneledit4 t2, panelsketch / panelrect t2; appsel3 t2;
  fblend-side2; rp517-*; hm1229-drw-twops; whether Replace… clears a version picked before.
- **Replays still owed:** hm1225-drw-breakdrag (s27, s34), hm1226-asm42-seed58, boxhist -n0 -n1 -pp1 -pp2, pointpick, tk3's, hm1221-userflow3 (s109 too), hm1227-cfg-mass4 s8;
  7797533200 after cfgasm4 t2. SPLIT-SKETCH-PICKS-WRONG-SKETCH and FILLET-BOX-TAKES-TWO close after replays. The other open psui tickets are coded.
- **How to run:** tests on ymini (one ticket, at most 40 min, target psui-undo), pictures and takes on spark through ~/bin/slot, nothing new on vibe2.
  Worktrees psui-bom, psui-next3 (code), psui-handoff (docs).
