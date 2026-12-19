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

## STATE 2026-12-19 21:13 UTC
Landed today: interaction-feel rows 9839647240; isorow ad8e865001 + e290933fa0; vars-a 5ba2dbeb17; extend selection
253d22c4d1; Extend picked-line colour 0ed32eaeaa; hover pause floor bb2e0d513a; Split middle mark 989082450c; spline tip
disc 33b1e74cc3; glyph click clears a plane 7a7d5363bb; parallel plane 5b2baf8e13; box click 947d1f2472 + 121dc4d57b;
planesk iso pick_through 5625f3dbaa; pattern pick + slot refused 996fcb6443; Plane row FACE cf6f39637e; empty click
after a pattern handle drag a no-op a68b3f9f08; Transform with nothing picked has no handles d137c8f48f.
patseed replay on 449a9126: 7/9, the 2 misses (d t2 s50, d1 t1 s61) are the long-drag lane split: lead counts them as
matching (tell qa so it doesn't flag them; qa was over 200k when this was written).

Queued (fix forward from the same worktree on a failure, then remove the worktree everywhere by exact name):
- 9fba09ec (psui-pp3, log land-pp3.log): Use on a model corner away from the sketch origin makes a point (qa pointpick
  model s71); a point's tile with Show constraints on is hit where it stands between pixels (glyph s192, s280).
- 12bae308 (psui-slot, log land-slot3.log; carries 0eea8f85 + bd4da470; supersedes the line below): also a chain of
  lines' slot built as live (Sketch::line_chain_slot: own points, +10 COINCIDENT +6 TANGENT +6 OFFSET, no EQUAL).
- 0eea8f85 (psui-slot, log land-slot2.log; carries bd4da470): each slot of a session has its own Ø (s162); a curve
  joined to a previewed slot's curve adds itself, one slot round the chain with its outer corner rounded
  (Sketch::offset_rounding); a refused slot's message goes with the next slot (s162, s181).

IN PROGRESS (worktree psui-xfbox at origin/main, nothing edited yet): transform3 value boxes (p7 replay, our states
/root/psui-scratch/p7/; live focus.text): B s78 a drag of the picked line's body opens the X box "0 mm" (ours none),
15+Enter "15 mm" box stays; D s184 a rotate drag ending at 0 shows "0 deg" (ours shows the rotate box only when
xf_angle != 0); C s136 "10.1 mm" matches. Plan (scene sketch_mode.rs): in tool_down's Transform arm, `Some(e) if
selection.contains(&e)` starts DragState::Handle(MoveX) with xf_grab (body = X arrow, live tr185-spline-body-x; take A:
after OK only +15 x, so the vertical body drag moves nothing), plus a new field xf_body_press: Some(p); on release
(~l.7490) open the MoveX box when the pointer moved past XF_ARROW_MIN_DRAG_PX even if the offset didn't; a new
xf_rotate_shown flag set on a Rotate release keeps the rotate label (pattern_labels ~l.8240) at 0 deg; clear both where
xf_move_box is cleared (~l.2398, ~l.7929, set_tool). Tests: both boxes after the drags. transform3 s51 constraints 7/8
is skasm's.
NEXT after it: hovcomb-sk s354 (lead 21:3x): live2's answer 09492b67 is in the relay file under "21:0x live2 → psui": a
passing move never wakes the corner, and a tile row sits up-RIGHT of its anchor, never under the line. Fix both,
tell qa. Then qa rescores sktools2 slot (12bae308) and pointpick (9fba09ec).
pointpick s842: live contradicts itself (the same ±30 px crossing box keeps P7 in pointpick, clears it in boxclick;
t1 = t2 both); live2 queued box-history variants n0/n1/n2/p7 on both lanes; ours follows boxclick until then.
hovcomb-sk s354: the walk to L1 passes ~8 px from corner (40,10); ours wakes its Coincident row, which takes the hover
and the click; live picks L1. live2 queued corner takes a/b/c (does a passing point show its row, where): then fix
the glyph linger / row placement and tell qa.
Replays running (vibex9, green copy 449a9126): p7 transform3 t1/t2 + planesk t1 (/root/psui-scratch/p7.log; planesk
stops at s1, score from s49 with cmpfrom.py), then p4 sktools3 t1 with shots (p4.log; compare hovers/previews with
live2's shots /root/live2-scratch/l24/ev/shots/<take>-<shot>.png via sktcmp.py / hovcmp.py, ours +(242,90)).
Lead's order: sktools3 hover/preview rows (202cb0bb24: Use lights edge/midpoint/face/vertex; Intersection lights all of
Part 1; 3-point arc bulge follows the pointer; Transform "0 mm" box after a drag, 15+Enter moves only the box; Esc1
drops the manipulator, Esc2 ends the tool) and the transform3 manipulator look (value boxes "0 mm", "10.1 mm", "0 deg").
skasm owns sktools3 intersect s47, use s70, crect s83, arect s91, cparc s109, transform3 behaviour, chaincorner,
wakefirst.

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-pp3, psui-slot (landing), psui-xfbox (in progress), psui-sk (replay-only at origin/main), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
