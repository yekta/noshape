# psui (Part Studio UI): current state
Updated 2026-12-16 06:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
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

## STATE 2026-12-17 13:45 UTC

FIRST after compaction (lead 12-17 ~14:10): live2's hm1217-sweep-pre answer (relay
/root/lead-scratch/relay/live2-c153-0750.md, "12-17 14:0x for psui"): Sweep opened with a preselection fills only
"Faces and sketch regions to sweep" and drops what that field doesn't take; Sweep path never fills from a
preselection. Fix lkind s60 that way (mod.rs `preselect`, for sweep), one test; ask live2 for a second take so it
lands as a scenario. rr9 (line-c/d/e/h-jump/h-woken, none-b..e at c4939cb3c4) was running: /root/psui-scratch/rr9.out.

Landed today: psui-pl 0becfead51, psui-dm 37d38559d5, psui-d2 24f5ec2b81, psui-oc 79d0f134d1 (Offset drops another
sketch's picked point, hms1215-offset-c s95), 5e0d4811c0 + b22e353878 (Trim / tool keys l c g r a t m d / any
constraint drop a selected sketch region; q and Escape keep it; live2 hm1217-flow, -keysel, -toolsel, -toolsel-ch:
all 8 toolbar tools tried clear it in live).
Queued: psui-lm c4939cb3 (a selected sketch line keeps its middle only when the pointer stayed on it since its click,
`ui.clicked_still_hovered`; from elsewhere the midpoint; hm1216-lmid s49, lmid2 s52, lkind s34). Remove worktree
psui-lm (+ host copies) once it lands. psui-rr = replay tree (detached at 7ac695e3a2; reuse it).

Replays (vibe2, display 395, zrep5.sh): offset-c t1/t2, offset-d t1, lmid, lmid2, dblmid-sel/-unsel,
dbl-selected-unselected, cm1216 edge/feature-row/sk-constraint/sk-point, line-b all MATCH.
Open: hm1216-lkind s60: Sweep opened with 2 sketch lines + a midpoint preselected: live both fields empty (red), ours
fills Sweep path (mod.rs `preselect`: first field that takes it). live2 probe hm1217-sweep-pre (a line alone, a part
edge alone, region + line) queued; decide from it.
Open (look): live draws a hovered/selected shown-sketch line through the face; ours doesn't (needs a renderer flag;
lines' on_top draws only SELECTED).
Not mine: Windows CI region (skasm: regen debounce wall clock; block_part waits, e1571b0162).

Next: unreplayed psui seeds (hms1215-line-c/d/e/g-*/h-jump/h-woken, none-b..g, cm1216 *--t2 takes), then Boolean-in
look diff, material retakes, r3a/r3b, flange s126.
