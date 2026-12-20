# psui (Part Studio UI): current state
Updated 2026-12-20 12:20 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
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

## STATE 2026-12-20 17:00 UTC
Landed 12-20: Intersect faces-only 0b4ba5c29a + own-curve skip d5a30fb82e, Fillet seeds 15fb5c693c, glyph-drag click
016d3f45a6, XF-BOX 198fd34a29. qa closed s431, s411, transform3; boxhist passes.
LANDED (lead 17:1x): 949d83ce, 3147f690, fbc7b960: remove psui-shots, psui-isect2, psui-slot3 by exact name. Was queued: psui-shots 949d83ce (sktools3 previews; re-shoot 65 flags,
/root/psui-scratch/sk5flags.txt); psui-isect2 3147f690 (INTERSECT-TWICE: every click a separate copy, undo ends the tool,
a preselected face sectioned at start); psui-slot3 fbc7b960 (slot3 s193: the chain slot's corner arc stored clockwise);
psui-p0 c4734949 (P0 macOS CI 50624682633: settled_frame waits until the current scene's frame is on screen; Mac 1/15
failed before, 0/30 after; reported to the lead).
EDGE-PIXEL-PICK (relay 13:0x): replays on vibex9 ~/tmp/psui/ep1..ep5, matrix via /root/psui-scratch/epdump.py <scenario>
<stderr> (+ epmat.py). Iso none13/fillet/isect/isect13 match live; none-iso +9 at x20 (live edge midpoint at 8.79 px,
ours face: 0.4 px boundary); tilt differs only at band edges (-6 ours edge / live face, +2 ours top edge / live bottom,
+12 ours Top plane / live bottom edge). Live fits a 5 px pick square + 0.6 px line (r_eff 5.57-5.61 for 30 deg slant);
ours is 6.5 px round + square rule. ep4/ep5 (extrude-iso, use-iso, use13-iso, isect13-tilt) still running.
hovsk3 s354 OPEN: replay ~/tmp/psui/hv354 reproduces: at step 353 (iso, pointer walked from (+61,+21) onto L1's middle)
L1's HORIZONTAL tile sits at (918,451) top-left with the pointer at (921,464): on the tile, so the click selects the
glyph (live: L1). Row should be ~-39 px off the line (hover_only) - find why it lands on the line. A rect-based UI test
in worktree psui-s354 (a_level_line_walked_onto_in_iso_takes_the_click) PASSES: not reproduced yet (triangle + L2's row
crossing on the way in the scenario).
LEAD 17:0x: match tilt's -6 (live face) and +12 (live bottom edge) edge-pick rows; x20 +9 is noise.
Next: tilt -6/+12, then s354, FEATURE-LIST-FEEL (relay 14:0x, item 8 corrected), MANIPULATOR-DRAG (live2 capturing),
the remaining sktools3 rows with SKTOOLS3-READS DONE (relay "15:2x live2 → psui", takes hm1220-sk3r-*:
cparc R centred on the radius or ~15 px outside away from the pointer; line value 16-17 px box gap, left of the
drawing direction; transform handles grey #959ca2 / hover #4574af / drag #19539a, no rotation arc).
Open from the shots (sk3verdicts.md): label offset (live ~21 px off a line, ours 14-16), cparc's fixed blue value left of
the centre (unread), idle pointer dot (conic via search / ellipse after commit), transform arrows (grey outlined shafts,
rotation arc in the drag), arc3 third-click mark, hovered line 6 px vs 4.
SCORE LINE window box (lead 07:0x): first click on a selected item after a +-30 px window box (or a glyph drag) keeps
it; an empty click clears. Expected misses: boxhist n0 t1/t2, n1 t1/t2, n2 t1, p7 t2 (step 171 is 4/10 in live).
Replays: run directly on vibex9 over ssh: /root/psui-scratch/rp3.sh (states + dumps) and rp3s.sh (+ a shot per step),
copied to vibex9 ~/tmp/psui: `ssh vibex9 'cd ~/tmp/psui && (bash rp3s.sh <tag> <display 393-395> <seeds...> > x.out 2>&1 &)'`;
results in ~/tmp/psui/<tag>/run.log, dumps <seed>.json.stderr. Build: psui-sk (branch psui-sk = main + queued commits +
uncommitted copies), `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c 'cargo build -q -j 4 --release -p noshape'` (~35-50 min
at load 50). Never rebuild while replays use the binary.
live2 09:0x hover: a point lights and wakes on any pointer event on it (no rest); woken stays at 66-140 px: compare with our
POINT_AT_START_REST 250 ms / START_WOKE_KEEP_PX 67. ZOOM-REACH: ours fixed px; point reach circle is skasm's.
Compare tools: sktcmp.py <seed> <live shots> <our shots> [filter]; amap.py <shot> x0 y0 x1 y1 [step] (crops ours to live
coords); rows.py, fitc.py, stepctx.py <scenario> <live> <ours> <step>. Live DOM probes /root/live2-scratch/l24/rt/out/.
Other: ellipse pointer dot after a commit; transform enter-15 after the box. use s70, transform3 s51, chaincorner, wakefirst
are skasm's. s842 (pointpick) an expected miss.

Open rows: picked-line core blend (live's Extend band shows the line faintly in its core (190,200,146)); trim span
colours (live core (208,176,144), ours flat (240,192,128)); fillet corner reach 7-10 px; S4 held-start / released-back;
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees: psui-shots, psui-isect2, psui-slot3, psui-p0 (queued), psui-s354 (test WIP), psui-sk (replay-only), psui-rr, psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
