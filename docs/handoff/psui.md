# psui (Part Studio UI): current state
Updated 2026-12-19 18:48 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 18:48 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a; Split middle mark 989082450c; spline tip
disc 33b1e74cc3; glyph click clears a plane 7a7d5363bb; parallel plane neither lights nor takes a click 5b2baf8e13;
box click 947d1f2472 + narrowing 121dc4d57b; planesk iso pick_through 5625f3dbaa; pattern pick in tool + slot refused
996fcb6443; Plane row reads as FACE cf6f39637e; the empty click after a pattern handle drag is a no-op a68b3f9f08 (live2
patseed: 6/8, the 2 long centre drags commit on one lane only; lead: keep the rule). qa told; it rescores pointpick,
boxclick/2 and sktools2 cpat/lpat/lpat2/lpat3/slot on a green with them.

Queued: d137c8f4 (worktree psui-hdrag, log /root/psui-scratch/land-xf.log): Transform with nothing picked has no
handles (the hidden manipulator's X arrow took a click on a line: live2 hm1219-sktools3-transform s56). On a failure:
fix, re-land from psui-hdrag. Landed: remove psui-hdrag (local, vibex9/vibe2/ymini) by exact name.

In progress: qa hovcomb-sk s354 (all 3 takes; log /root/qa-scratch/suites/zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzhovsk2/
score-local.log): editing Sketch 1 in iso (Shift+7) after Sketch 2 on Front, a click on L1 at world (25,10,0) picks it
in live, ours picks nothing. Probe queued (bg, /root/psui-scratch/hovtr.log): the take cut at s356, NOSHAPE_UIP_DUMP=1
(what the graphics pick under the pointer), results vibex9 ~/tmp/psui/hovtr/run.log. Suspect: the Front plane square
or Sketch 2 in front of L1 along the iso ray.

hm1219 sweep: p1 + p1b done. planesk t1/t2 stop at s1 (live's Plane dialog on a remembered "Line angle": artefact;
s67/s187 fixed); pointpick s823 = box click (fixed after that green); hooksnap s126 and sktools-extend s51 are skasm's
(hooksnap 3e0db2369b, extend 604e00dc1e), the extend selection diffs after s151 follow from its geometry.
qa has scored every take of p2-p5 (sktools fillet/mirror/offset/trim/trimdrag, sktools3, snapk2, splhandle, boxclick):
work from qa's score logs (/root/qa-scratch/suites/*/score-local.log), don't replay them. sktools3: transform s56
mine (queued); skasm owns intersect s47, use s70, crect s83, arect s91, cparc s109 and transform3. Next: read the
sktools (fillet/mirror/offset/trim) score log for hover/preview/selection diffs; replay patseed a-e + d1-d3 on a green
with a68b3f9f08. /root/psui-scratch/cmpall.py <live> <ours> .sketch. lists every non-sketch diff (slow on 600+ states).

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-hdrag (landing), psui-sk (replay-only at origin/main), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
