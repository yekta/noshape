# psui (Part Studio UI): current state
Updated 2026-12-19 14:19 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests: rb.sh default host ymini (DECISIONS eb3f2900a9, rb-hosts psui* ymini; worktree based on eb3f2900a9+); its slot
  queue 2+ deep: NOSHAPE_RB_HOST=vibex9. Replays and app shots stay on vibex9.
- App builds and replays on vibex9 (lead 11-29 13:00; vibe2 is the land queue's alone): `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
  bash -c "$(cat script)"` until the rb-hosts change (psui* → vibex9) lands; replays through ~/bin/slot there, ≤3 apps, ≤90 min per
  ticket. The script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui;
  `git diff --name-only origin/main | xargs -r touch -c` first. Scripts in /root/psui-scratch/run*.sh (b18/b19 scripts still name
  vibe2 paths: point them at vibex9). The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=vibex7 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/ngyekta/… paths). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## STATE 2026-12-19 16:17 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a; Split middle mark 989082450c; spline tip
disc 33b1e74cc3; glyph click clears a plane 7a7d5363bb; parallel plane neither lights nor takes a click 5b2baf8e13;
box click 947d1f2472 + narrowing 121dc4d57b (qa told: rescores pointpick s822 + boxclick/2); planesk iso pick_through
5625f3dbaa (live2 told). Remove worktrees psui-box and psui-plane (local, vibex9/vibe2/ymini) by exact name.

Queued: f2b40846 from worktree psui-pat (log /root/psui-scratch/land-row.log), 2 commits: (1) a circle with an entity
picked IN the pattern tool commits on an empty click (`pattern_picked`, live2 hm1219-sktools2-cpat s80, -lpat s99); a
slot an arc can't take is picked, then refused on the next click (make_slots, -slot s131/s143); (2) a selected Plane
feature row reads {"kind":"FACE","owner":null} (ui_script.rs, planesk s67). On a failure: fix, re-land from psui-pat.
Then tell qa (it asked: sktools2 selection cpat/lpat/slot).

Waiting on live2: hm1219-patseed-{a..e}--t1/t2 (REQUESTS "PATTERN-SEED-ONLY", ~17:30-18:00): does one preselected
circle commit on an empty click, with/without a copy drag? Decides lpat2 s93 / lpat3 s100 (live: no commit after the
copy drag, ours commits). Live's shots: the drag changed the preview; the click changed nothing.

hm1219 sweep (lead: fix hover/preview diffs as each part reports; geometry to skasm): the old all1 run died when its
Xvfb did (pointpick t1), not a timeout; its 15/16-entity diffs were hooksnap t1's cascade. Parts, one slot ticket each,
`/root/psui-scratch/sweep-part.sh <out> <takes…>` (worktree psui-sk at origin/main, green copy ~/tmp/psui/noshape-green
= 6caa0f7c5; refresh with `ssh vibex9 'cp ~/green/noshape ~/tmp/psui/noshape-green'`), run in background, log
/root/psui-scratch/<out>.log, results vibex9 ~/tmp/psui/<out>/run.log:
- p1 RUNNING (started ~15:10, slow: ~35 min per planesk take): planesk t1/t2, pointpick t1/t2, hooksnap t2,
  sktools-extend t1/t2. planesk t1/t2 stop at s1: live's Plane dialog opened on a remembered "Line angle" (artefact).
  Score from s49 with features dropped (see /root/psui-scratch/cmpfrom.py): s67 fixed (f2b40846); s187 (Plane 1
  parallel to the face sketch took the click) should be fixed by 5625f3dbaa: recheck on a green with it.
  For core/lead: Line angle plane with nothing picked is an error in live (title + row red), ours ok + message.
- p2: sktools-extend2 t1/t2, fillet t1/t2, mirror t1/t2, offset t1.  p3: offset t2, trim t1/t2, trimdrag t1/t2.
- p4: sktools3-* (landed 9bf39e4868; live2's notes: Use hover lights edge/midpoint/face/vertex, Intersection lights
  all of Part 1; 3 point arc bulge follows the pointer; Transform: "0 mm" box after the drag, 15+Enter moves only the
  box, first Esc drops the manipulator keeping tool + selection, second ends; others end with one Esc).
- p5: boxclick t1/t2, boxclick2 t1/t2, planesk t1 (green with 121dc4d57b + 5625f3dbaa), chaincorner, snapk2, splhandle.
- qa already scored sktools2-* (its log /root/qa-scratch/suites/zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzsktools2/
  score-local.log: geometry to skasm by qa), dimdraw*, s7*, extend3, pointpick-glyph/-model: skip those.
skasm batch to send: hooksnap t1 s126 ours adds a VERTICAL on the 3rd Point-tool click (30.5, 52); sktools2 s148 spline
end-handle drag (live2 8c1402968b).

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-pat (landing), psui-sk (replay-only, p1 synced from it: don't edit), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
