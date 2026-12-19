# psui (Part Studio UI): current state
Updated 2026-12-19 01:25 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-19 01:25 UTC
Landed 12-18 late (all in green 7a7c362b0, qa rescoring hovcomb-sk/-ps x3, vars c/d/e): S1c fill 66e32c330e, box corner +
empty .features 7858bed11e, runner held-move from drag start 69abe421b6 (hovcomb-sk S4 + hovcomb-ps P5 were this runner bug),
vars-e scorer (rolled-back Variable owner "###name = #value") 6e6618ee4b, START-VIEW-SCALE closed 61b317d7fa (template camera
artefact noted in the 10 dxf-fix-file/imp377 seeds). Worktrees of these removed (local + hosts).

Queued (check by subject in origin/main's log, then tell qa the shas, remove worktree by exact name + vibex9/vibe2/ymini copies):
- psui-camesc d173ef3b "one Esc on the camera menu closes it and an open Isolate / Make transparent (live2 hm1218-transp-c)".
- psui-filldrag (land log /root/psui-scratch/land-filldrag.log; sha there): 2 commits:
  "a window takes a line through its corner only with an end inside" (cause of main red 23:45 on 7858bed11 and the failed
  undotab land 430d651d: an edge along the window's diagonal through both corners; fillet-drag test now holds its press 60 ms)
  + "each tab keeps its own Redo…" (UNDO-PER-TAB-VARS, vars-a; qa waits for its sha). Then also remove psui-undotab.

Findings: hovcomb-ps P4 (c) was a recorder artefact (live2: stray view-cube click + Escape); qa dropped it. live2 transp seeds
hm1218-transp-{a,b,c} queued 8b51ca62: replay them (face px (1131,533) opaque (103,127,140), transparent (195,205,212)).
parx s161 (qa zzzzzzzzzzzzzparx3, 3-app shards on vibe2): still 0 PARALLEL with bcb8c1218a; my 1-app replay matched. The CPU
fallback runs only when no GPU pick covers the pointer: reproduce 3 apps at once with nav trace on vibex9 (uiprt.sh = uiprgs.sh
with the worktree's release app). My release build there sat 2 h in the slot queue (qa emptyq5) and was killed: retry.
Local disk 83% (noshape-wt 61 GB, not mine). Worktrees: psui-camesc, psui-filldrag, psui-undotab, psui-rr (replay-only), psui-handoff.

Next:
1. TOP (lead 01:2x, user "the dimension tool isn't drawn properly"): live2 hm1219-dimdraw (queued 53c5252f), each dimension in
   every state; notes /root/lead-scratch/relay/live2-c153-0750.md section "live2 → psui: hm1219-dimdraw". Measure ours against
   those shots once it lands (colours, value box size/font). Circle/arc-length follow-up capture still running.
2. filldrag/camesc lands -> qa shas (vars-a); remove worktrees.
3. Re-replay hovcomb-sk/-ps on a green with 69abe421b6 (qa is rescoring; take their results), then the S7, S6 cells; transp seeds.
4. parx 3-app repro. Later: emptyq rows (qa files), escdist-t2 s23, hm1218-qprobe, tdel-dt-n1 menus, nout, rr12 rev591 s77.
