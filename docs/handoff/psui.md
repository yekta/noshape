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

## STATE 2026-12-17 10:48 UTC

Landed since 07:18: psui-om (c4a3a90a55), psui-pl (0becfead51: hover re-asked when the sketch tool switches between a
drawing tool and another, set_tool + sketch_cancel_leaving; line-h-iso s109), psui-dm (a5f0394f: out of a sketch a
shown sketch's curves pick through parts, `pick_over` in builder.rs unless the sketch is only shown for now (new
SceneOptions::shown_for_now); a curve's midpoint behind a part isn't taken (behaviors.rs sketch_midpoint_hidden, CPU
ray via face_depths, cached in ui.midpoint_hidden); ui_script: another sketch's line midpoint in a sketch = EDGE owner
null). Queued: psui-d2 fffbe4b9 (dblmid-sel s28: the 2nd press at a selected line's middle sets dblclick_related to
its sketch, row related + line blue through; Offset drops Implicit/Vertex from model_selection, offset-c s66).
Worktrees: psui-d2 (remove once it lands), psui-rr (replay tree, checked out at fffbe4b9c4; reuse it).

Replay rr1 (18 scenarios, vibe2): 15/18 matched (all cm1216, line-h-iso, none-a/line-a/dim-a). rr3 (dblmid-sel,
dblmid-unsel, offset-c at fffbe4b9c4) was running at handoff: results in /root/psui-scratch/rr3.out (vibe2
~/tmp/psui/rr3-*). rr2 had dblmid-unsel match.

Open: live draws a hovered/selected shown-sketch line through the face (s15 orange, s19 selected); ours doesn't (the
lines `on_top` instance mode draws only SELECTED, so making the lit copy on_top hid hovered lines: 4 hover-matrix
failures). Needs a renderer flag (lit = hover too) if wanted. Main CI Windows red in
audit::preselected_faces_fill_drafts_neutral_plane_and_shells_faces_to_remove: skasm has it; 0becfead51 touched sketch
tool switching (say_hover_again in set_tool / Esc), told the lead (skasm was over 200k).

Later: Boolean-in look diff, material retakes, r3a/r3b, flange s126.
