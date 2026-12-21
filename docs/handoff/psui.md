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

## STATE 2026-12-21 05:54 UTC
Landed: S4 68937849dc (+ assembly feel test fix); psui-s4 removed everywhere. USER-FLOW-1 closed (qa 462/462).
USER-FLOW-2 t1 replay (uf2a, build psui-dbx release 05:26 = main fff2016908): 85/317, first diff s19. Triage sent
(lead: send the count again once live2's seed is in):
- skasm: s52 Line on x axis HORIZONTAL (ours PERPENDICULAR); s85 fillet R5->R3 live moves the horizontal line (ours the
  vertical); s100 measure follows.
- live2 (~06:5x): adds "remembered" hole (Metric Counterbore Drilled 5, cbore 9.75 x 5, Blind 12) + chamfer width 1 mm
  to the scenario; it cascades ~150 states (row name -> s180 row click -> pattern -> rows).
- s19 / s221 Sketch tooltip expanded or not: live race (t2 s221 short at the same 2.06 s). Mirror titleState: ruled.
- MINE (after sk28): a tooltip stays after a click / dropdown pick (s279 "Mirror plane", s282 "Extrude 1 <- Sketch 3",
  s287 "Right"; live none); s291 Reapply checkbox click: live focus.text "on" (ours null); s306 var cell hover tooltip
  "25 mm" (ours none); s309 typing "30 mm" in the var table: live autocomplete list (mm, max, min), ours none.
  Compare: python3 /root/psui-scratch/firstdiff.py <live.json> <ours.json>; files uf2-live-t1/t2.json, uf2a-ours.json.
sk28 s21 (box position): ours label lookup (probe scenario psui-probe-box: click {"dimension":"5"}) gives window
(1062,488), as the GPUI probe zz_probe_iso_fillet_box (psui-dbx, uncommitted, panics PROBE line: box local 373.5,322 =
label-104/-30, up-left of the arc as fillet_box_at) - but the app PAINTS the box at 1201..1409 x 549..595 (#ccc rows,
shot 18-20), i.e. (+243,+91) off its label, from the Enter on. Live's box left is ~1209..1218 (its margin took the
click), so live's box is near where we paint ours: our label/fillet_box_at may be what is wrong, and the click reaching
the viewport says our hitbox is at the label place, not the painted one (paint vs layout mismatch?). Probes running
05:52 (DONE, decisive): a click at (1305,585) inside the PAINTED box closes it (focus none: it reached the viewport); a
click at (1062,470) at the LAYOUT place keeps it (focus "5 mm"). So the hitbox (layout) is at the label (958..1167 x
458..505) but GPUI paints the box (+243,+91) away; the 209 px / 13+34 px #ccc rows show it is the GPUI box, not the
frame's OTF box (sketch.rs ~2855). Next: why paint != layout for the dim box in the app only (cached underlay slice
mod.rs ~9842 reusing paint from another offset? a deferred/anchored child? Readback viewport mode?). Then compare the
corrected painted place with live's (box left ~1209..1218 at s20) and decide whether fillet_box_at moves too.
LEAD RULES: hand off and end the turn at 200k. For big replay triages write a script that prints only a summary
(e.g. /root/psui-scratch/stepdiff.py, run_dbg.py PAIRDIFF); never read state JSON whole.
SKFILLET-REACH (relay 00:0x): live lights a line to ~5 px and a corner to ~8 px along its bisector.
ROUND-VALUE (live2 19:3x): ours already drops trailing zeros (format_quantity, previews + labels, mm + inch).
sk3 shot items closed: arc3 mark + ellipse dot (247dc55246), label colour (same ink, thinner glyphs only), conic
tool-on dot (replay artefact: same-position mousemove), cparc fixed value (= sk3 frozen R), label gap (sk3).
TEST FILTERS: GPUI test modules are mounted as part_studio::sketch::ui_tests::<name>: feel, hover_matrix, snaps,
measure_matrix, sketch_glyph, sketch_hover, sketchtools, list, dialogs... Pipe through `bash ~/noshape-host/tfilt.sh`.
CONTEXT (lead 19:00: 335k): print only numbers or one-line verdicts from replay JSON, diffs and test lists.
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

Open rows: S4 held-start / released-back replay (hovcomb354-a rp3s);
S5 band width (needs a capture). Compare scripts sktcmp.py / hovcmp.py.
hovcomb-ps s262 a live seed gap. emptyq5 (low): /root/qa-scratch/suites/emptyq5-psui.txt.
Worktrees (max 3, DECISIONS 949dbaaabf): psui-dbx (s21 investigation; probe test + box test uncommitted), psui-handoff.
Then: parx 3-app repro, escdist-t2 s23, hm1218-qprobe, tdel-dt-n1, nout, rr12 rev591 s77.
