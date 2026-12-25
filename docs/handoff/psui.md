# psui (Part Studio UI): current state
Updated 2026-12-25 07:10 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-uf3 (branch psui-flushdrag), psui-handoff (branch psui-secdrag; docs on psui-ho). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (vibex9 is gone): **spark** first, for crate tests (`NOSHAPE_RB_HOST=spark`, cargo -j 8), app builds and replays; **ymini** is rb.sh's
  default for psui* (one FIFO build slot, see MAC below), for what needs macOS; **vibe2** only when spark is held (cargo -j 3; its
  slot is for bool's gate and qa). spark is the user's production machine: DECISIONS "spark" first.
- Crate tests on spark: NO slot (lead 05:57; the slot is for replays, suites, gates, timing). Plain cargo queues itself, one at a time: sync with
  rb.sh, then run detached there (/root/psui-scratch/gpu-cargo.sh pattern: `nohup setsid`, ends ALL-DONE), since the ssh connection drops now
  and then and ends an attached run. Never start test binaries past cargo (par-test.py): that skips the queue. rb.sh drops env prefixes: set
  them inside the script. `git diff --name-only origin/main | xargs -r touch -c` first.
- Replays: detached through ~/bin/slot on spark, <=90 min a ticket, one display per ticket:
  `ssh spark 'nohup setsid bash -c "~/bin/slot bash ~/tmp/psui/fil.sh <app> <src> <out> <names…>" > ~/tmp/psui/<tag>.wait 2>&1 < /dev/null &'`
  (/root/psui-scratch/fil.sh; ends SIX-DONE in the .wait file). Older run*.sh scripts name vibex9 / vibe2 paths.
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

## NOW (12-25 08:34)

- **Orders (lead, ~07:50):** the two failing tests of the section and detail drags, the Midpoint tool, then the edge reach. The 17:00 candidate is named around 11:00. At most 40 lines per command, waits in the background with
  the turn ended; spark tickets of at most 40 min, 5 apps wide; report only a land or a failure; end the turn at 180k.
- **On main:** triad (ccb18bec37), midpoint rule (d914bda61e), drawing dimension drag (8016e8a512). Still owed for them: rows in docs/parity/interaction-feel.md with their takes (also the Ctrl box and leader cases);
  TAKE-ASM-BOX-CTRL ticked once a take on current main shows it.
- **psui-spark:** q7 is through (08:31), so spark's ~/agents/psui-spark can go, by that name (check first that psui-handoff's src there has the take scripts, or sync it).
- **1. Section and detail drags** (psui-handoff, branch **psui-secdrag**: the commit, a fixup!, then the Midpoint test; autosquash and split before landing). Not green yet.
  - `a_cutting_line_hovered...`: dragged across, the end moved about 3e-9 m along the line by the pixel's rounding, over the old 1e-9 limit. Now under half a pixel along counts as not moved (drawing_extra.rs, MoveSectionPoint).
  - `a_detail_circle_is_moved_by_its_centre_grip_only`: after a drag from the rim nothing is selected. Cause not known; guess: the press takes the Front view or starts a box (both clear the selection). The run prints what is hovered at the rim
    ("DBG hover" in the log; that print is already out of the commit).
  - Still missing against live: one letter of the cutting line moves alone (needs a place per letter; cut_line_looks takes the arrows' direction from the letters); an unselected circle's centre pressed moves nothing; the line's middle dragged
    selects nothing in the new takes, the parent view in drw-tools-1119 (second look first); ops' drag can't move an end or a letter.
- **2. Midpoint, a sketch point first, then a straight part edge near its middle:** live keeps two picks, ours makes MIDPOINT (hm1224-edgemidp t2 s73 at 0 px, hm1223-edgemid2 t2 s108 at 6 px). capp (without the midpoint rule) does it too,
  so it's older. An arc's middle and 8 px and more along the straight edge match. In both takes the edge's middle lies about on the Origin: guess, not shown. New test `midpoint_on_an_edges_middle_over_the_origin_waits_for_a_third_point`
  (feel_tests.rs) prints the hover for each distance. Code: behaviors.rs ~5055-5090 (what is hovered), sketch.rs ~2780-2800 (the click).
- **Running for 1 and 2:** ymini2, unit psui-sd1, /root/psui-scratch/sd1.log ends "END rc" (at 08:26 it had not started: next in line behind another agent's run). From the code the rim's press fits a drag of the
  Front view (hole_press_view or the view under it): it clears the selection on release, and the circle, kept in the view's coordinates, doesn't change.
- **3. Parallel-mate drag** (TAKE-ASM-FLUSH-PARALLEL-DRAG; psui-uf3, branch psui-flushdrag, 86fcb503dd): the rebuilt test failed as in the take (over Connector(0), nothing else hovered): the viewport only lets
  parts take a press. Fix: `glyph_over_part` / `glyph_press` in assembly_view.rs: a mate glyph or connector with a part under it drags the part once the pointer moves; released still, its press is handed back as
  the click (count and modifiers kept). No take presses exactly on a glyph; the evidence is the press 21 px beside the connector. Not tested yet: full assembly-ui tests and clippy on ymini, unit psui-flush,
  /root/psui-scratch/fl3.out ends "MAC5-DONE". Green: land it with the two run.py commits on the branch (or apart).
- **4. Triad replays** with run.py's `triad_as_live` (commit on psui-flushdrag, not landed; q6 done, spark s-q5/tappx): triad4 t1 matches; triad4 t2 s94 one still selected (live none). What is left in triad2 s44, triad3 s83, triad5 s13,
  triaddrag s72 is the ring's angle: live 20 deg, ours 17.044 or 15; triad5 s59 live 17.699, ours 15. Our snap (ring_snap) has live's 5 deg rule, so the angle before the snap differs: compare the triad's centre and the press
  (/root/psui-scratch/rings.py lists live's ring drags and pixels). TAKE-ASM-TRIAD-FIELD stays open. The seven asm-triad-* takes differ at step 2 in the menu's lit row (live 25/26, ours null) or its rows (rotate-90): not looked at.
- **run.py:** cd38a7e4c4 (psui-flushdrag, test_compare.py passes): a drawing's view and annotation places are compared at the release, since live's document has them unchanged while held. To do: a Part Studio POINT
  "of EDGE" compares as EDGE (edgemid-face s109); a dragged view read EDGE while held in live, VIEW in ours (viewdrag2 s2): same view, look at the held picture before calling it the same.
- **q7** read (results also in /root/psui-scratch/q7r; alld.py lists every difference of a take, recmp.py counts, undosel.py the undos). Every view position matches but for held steps: "how views move together" is
  no fault. detail3 from s59 is the rim's drag making an undo step (fixed in psui-secdrag). dimdrag2 ran on capp, without the landed drag: play it again on main. sectline t1/t2: "not done after 586s", play them with 3 apps.
  - **New: Undo in a drawing leaves nothing selected in live** (24 of 26 undos with something selected; the other two are an edge read under the pointer with nothing to undo). Ours keeps it when the undo changes nothing of
    the selected view (sectiondrag s46, s64, s82; detail3 s65). Undo/Redo go through the document (drawing_view.rs ~2877 only propagates; the selection is cleaned at ~1055). Redo isn't in the takes. Write the test, then fix.
  - sectiondrag s40: the section's scale reads "1:1" in live, None in ours, after the line's end was dragged: not looked at.
- **5. Edge reach** (branch psui-flange3: 2919974658, a434cd672b): judge spark's s-pd/diff (18 of 239 played) on capp and mapp, 675 takes left. None that matches now may stop matching.
- **TAKES-1225-SELECT:** live2 answered (relay): after a box drawn at hand speed the next click works normally (empty clears, the selected point deselects). A 30 px box held 1.5 s swallows the click in four of four tries; whether
  speed or rest decides is still being measured. Compare `BoxClick` (sketch_mode.rs ~903) with the first part.
- **Mate dialog hovers:** live2's two takes are alike (3a6b8c4012); replay them on ours.
- **Then:** second take of the hole table; spark's uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112, not looked at);
  BSURF-ONE-U-ONE-V, PICKS-1223, DIALOG-FIELDS-1223, TAKES-1225-TOOLTIP, TAKE-DRW-DIM-FIRST-EDGE s15, TAKE-DRW-LEADER-SELECT s68, FLANGE-EDIT-HISTORY-ERROR (comes with the edge reach). When done with
  them, delete sapp, tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp and s-* on spark by name.
