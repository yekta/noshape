# QA handoff archive (history up to 2026-11-15 18:00; current state: docs/handoff/qa.md)

qa tests the newest green build (/root/green/noshape, commit in /root/green/SHA) against live Onshape and files tickets
in docs/TICKETS.md. It never builds. Prompt: /root/lead-scratch/prompt-qa.md.


## 11-15 11:00: interaction latency on the private documents; QUIT-ABORT-DOCK
- Harness: /root/qa-scratch/lat/hat (mkscen.py + split.py: one round per UI-script file, the runner's 180 s cap; the feature
  list filtered to reach the last feature; lat-priv.sh: rounds + cold / reopen + rotate / pan / zoom by xdotool, NOSHAPE_FRAME_LOG,
  NOSHAPE_PERF=1; lat-open.py; ../lat-steps.py's quiet rule 450 ms (a field caret blinks every ~500 ms: psui)). Absolute numbers
  only from qa-w7-nightly's 02:00 vibe7 window (lead), which now runs hat15 / dock / block after the CLI timings ->
  nightly/lat-<mmdd>.txt. vibe6 runs are for candidates only.
- Regression guard (lead 11-15): the dock's tab switch + quit (lat/hat/qa-asm-a.json) x5 runs in qa-w7-nightly (nightly/quit-<mmdd>.txt)
  and in each release's bin/rel-published.sh <v> <candidate> (SHA256SUMS, userdocs vs the candidate, then the compat baseline);
  any crash appends to /tmp/lead/qa-alerts. Verified fixed on 80e16e42d (dae03465).
- QUIT-ABORT-DOCK (TICKETS qa 11-15): an exit race (core: threads in the kernel under exit()'s static destructors), in every
  release since at least 0.4.48; shortest repro lat/hat/qa-asm-a.json (6/6 on 0.4.52), loop quitv.sh. core's _Exit fix: re-run
  qa-asm-a + qa-tabs 10x each on its green.
- qa-suites' assembly / exchange stage defaults to vibe5 (lead 11-15: vibe6/7 carry asm); vibe5's fzrun.sh kills the app's own
  `--reopen` restarts on its display after each run.

## 11-15 05:10: qa restarted on a new account; the nightly speed window is a repeating unit
- **qa-w7-nightly** (systemd, bin/w7-nightly.sh): sleeps to 02:00 UTC every night, runs the newest release's Linux CLI on vibe7
  (downloads it to ~/qa-rel/<v> if missing) with opentime.py + modeltime.py as 11-14's run (3 runs; the scripts in vibe7
  ~/agents/qa-keep; hat15b / dock as 700 copies in ~/tmp/qa/priv, deleted after), sums with bin/nightly-sum.py (reproduces
  11-14's 52 of 84, 54.7 s) and pushes the night's row into SCORE.md's "Nightly, vibe7 02:00" table from
  /root/projects/noshape-wt/qa. Log suites/window-0200-<mmdd>.log; a failed night appends to /tmp/lead/qa-alerts. 11-15 was not
  run (the old qa-w7-cli-window unit was one night only). Skip a night: touch nightly/skip-<mmdd>.
- **qa-rel-0452** (bin/rel-check-0452.sh): the v0.4.52 release check against 0.4.51 (user + ticket documents, f197 x5) on the
  lead's vibe5 ~/tmp/lead/noshape-rel; out compat/rel-0452.txt.
- rust-zero-solid-f197's Fillet 1 vs 0.4.51: 'Failed to fillet selections.' at greens bf2be973, 9d0991ba, 0964814e, 149e2906,
  0122a6c4, c6cb43da; Ok at c9d4c8d3, 0ad9b324, 00a8d4e3 (no fillet commits between): looks nondeterministic.


## 11-14 05:40: latency on the Mac, held (lead)
Held: the Mac was overloaded and the user couldn't connect. When it runs: v0.4.50+ (has NOSHAPE_FRAME_LOG), everything in
~/noshape-host/qa, through ~/noshape-env.sh (the single slot), short, and only when nothing else of ours is there. Method:
/root/qa-scratch/lat (lat-block-{1..5}.json scenarios on the block start through the app's UI-script runner, run-scen.sh,
lat-steps.py; synthetic OS input over ssh is blocked: no Accessibility permission). Input -> first frame only (the runner's
state capture adds frames, so settle isn't usable there).

## 11-14 02:50: the GUI fuzz moved to vibe5 (lead: vibe3 at load 17 with the watcher)
bin/fzloop.sh :61 runs on vibe5 (~/qa there, niced, seeds from 9352, the v0.4.49 app at ~/qa/rel/noshape-green); results
~/qa/fz*-result.txt on vibe5. vibe3 runs only the watcher-side checks qa needs (relsmoke, GUI rows).

## 11-14 00:35: compat alerts reach the lead
The compat loop's ALERT-<sha> files went unread for an hour on 11-13 (qa stopped polling). bin/compat-loop.sh now also
appends one line per worsened feature, with its document, to /tmp/lead/qa-alerts (fixes are not alerted). qa's local loops
are systemd units (qa-compat-loop, qa-suites, qa-land-footer; the 02:00 qa-w7-cli-window).

## 11-13 10:25: the assembly suite runs one process per assembly (asm)
The 04:29 run's (redone 06:16) single parity_assemblies process was killed by SIGTERM in asm-infento-subs (1580 s on main
now, 1108 s at 04:33; sender not found: not rb.sh, no guard, no OOM). bin/suites-rest.sh now runs the built test binary once
per assembly (a one-entry NOSHAPE_PARITY_ASSEMBLIES folder) under `timeout ${QA_ASM_TIMEOUT:-3600}`, sums the `assemblies:`
lines for the index, logs each one's time (~/qa-parity/asm-times.log), and counts one that doesn't finish as 0 of its last
finished run's occurrences and mates (~/qa-parity/asm-totals.txt on vibe6 / vibe7). Local loops are systemd units
(`systemctl list-units 'qa-*'`).

## Release checks: the app spot-check list (lead 11-13; from docs/parity/interaction-feel.md's "=" rows)
**Per release (lead 11-14):** the user's cases, plus 8 rows in rotation (all 42 in about five releases: rows 1-8, then
9-16, …), plus any row whose area changed in that release. Last run: rows 1-8 on v0.4.50 (the sketch-* scenarios); next 9-16.
Run on the released app (Linux tar.gz, vibe3 :63 or vibe7 :481, xdotool) after the documents, at DPR 1; a row fails when the
app differs from its live column there. The user's cases first (hat15 mode-700 copy with #fan_control_board_depth = 2.4 mm,
#fan_control_board_wall_length = 12 mm and a dimensioned sketch after them; bin/planes-rclick.sh for the planes).
- **User cases:** a right-click on Top / Front / Right in the graphics opens the plane menu (v0.4.47); "fancontrol" in a sketch
  dimension lists both variables, values grey on the right, first row lit; ↓ Enter inserts, the box stays open, Enter commits;
  "fcb" in Extrude's Depth, Tab inserts (a6a18313); a line's end over a lit model edge lands on it, Coincident to the edge
  (d90b4f6f8).
- **3D:** an edge's midpoint target after a short rest (9 px square); a left press in empty space box-drags from 3 px after 50 ms (live feel/3d.json; sketch entities drag from 5 px, feel row 80).
- **Sketch, line tool:** an end snaps onto a line at 7 px, not 8; onto a point at 8, a circle's centre gives Coincident (not
  Concentric); onto a midpoint ±6 px along it; horizontal 7 px / vertical 6 px off the start; alignment with another point
  only after a 100 ms rest on it (the origin always); perpendicular only when the line starts on a line, never parallel; the
  17 px yellow-orange square round a point / midpoint, none on a line; the target line not recoloured mid-draw.
- **Sketch, select:** a hovered point is a 10–11 px orange disc; what lights is what a click takes; click adds, click on a
  selected one removes, Shift the same, Ctrl+click opens the context menu; a click on empty space clears, Esc doesn't; a
  double-click on a line selects then deselects; a dragged point lands on a line within 7 px; a press drags from 5 px.
- **Sketch colours:** a line black, its free end blue, black once dimensioned; an arc held on its circle black with blue ends;
  a circle with a free radius blue, centre black; a spline blue while any point is free.
- **Drawings:** Dimension tool / Note leader snap within 12 px at two zooms; the dimension snap mark a filled 10 px disc
  rgb(216,165,102), the Note's a hollow ~15 px square rgb(255,130,63); midpoints / quadrants only after Shift+Q; of two points
  in reach the nearer; the placement line pink dotted with a red ✕, gone 4 px off; a click toggles an item, Shift+click the
  same; a projected view drags along its parent's axis; no alignment snap while dragging a view.
- **Documents page and tabs:** click / Ctrl toggles / Shift adds the range from the anchor; Ctrl+A all, Esc keeps, a click on
  empty list clears; the right panel "⌄ N selections" with Trash / Deselect all; the menu for N (Details, Labels…, Move
  selected (N) to…, Send to trash); Move to… "N items will be moved."; Send to trash for N then the toast's Restore brings all
  back; a row drags from 5 px, the light-blue pill ghost ("N items"), drops on folder tiles / rows and the left Trash, not on
  rows or crumbs; row hover #def1fb, selected #b2ddf6; a tab drag's 100 px ghost and tab-wide gap; Ctrl / Shift + click a tab
  opens it in a new window.

## 11-13 03:10: the speed window is on vibe7 (lead)
vibe5 runs the land queue, so the 02:00–04:00 window is on vibe7 (blend, dx, asm keep off it): bin/vibe7-window.sh (one night;
re-arm it, after prebuilding both binaries on vibe7 through rb.sh from worktrees qa-speed / qa-bisect: release CLI + the
ops test binary, debug and release), bin/hat-open.sh, bin/speed-at.sh. 11-13 was a new baseline (SCORE, INDEX.md), vibe7
quiet at 02:00 (load 0.08): v0.4.46 vs head 91a90caf, debug speed 91.2 -> 91.4 % (77 -> 78 of 97), release 91.7 -> 92.0 % (81
each); hat8 / hat15 "Mac mini hat" cold open 4.4-4.5 s, reopen (result store) 0.27 s, both builds the same; Mac-mini-2024 0.46 /
0.23 s. Over live (head, release): c2-impeller-loft 12.7 s vs 2.8, c2-rings-loft 2.8 vs 1.6, c2-hunting-knife 1.2 vs 0.4,
cf-part-draft 1.8 vs 1.2, cf-snap-hook 0.7 vs 0.3. The private hats are on vibe7 ~/lead-private (mode 700, read-only).
qa-suites.sh keeps assemblies / exchange off vibe7 01:30-04:05. v0.4.47 checked (TICKETS); compat-loop against 0.4.47.

## From core, 2026-11-12 18:40: edge types compared by shape (lead 11-12)
The model suite compares edge kinds by live's curve type, but live reports some straight edges as OTHER: Parasolid keeps the
intersection curves it made when it extended faces (c2-impeller-loft's Flansch verbreitern: the x = 10 plane's two 80.0 mm
edges with the top and bottom planes, and two 4.0 mm vertical edges between extruded faces, OTHER in live, LINE in ours; the
same 12 line / 6 other against 8 / 10 at Flansch (vorne) verbreitern). Lead's decision: measurement, not a deviation. When
live's sampled points of an OTHER edge are collinear within the suite's tolerance, count it as a line; on one circle, as a
circle. Please apply it in the suite (live.jsonl gives a length and a midpoint per edge; the ends or more samples may need a
fetch).


## From core, 2026-11-12 15:12: a documented exception for the PEM imports (lead 11-12)
Record Import 1 (feature 0) of c2-wire-clip-imported and c2-gamma-imported as a documented exception, so the suite scores their
other 5 features (tests/parity-models/unscored.json only has `from`, which would leave nothing scored). Reason: "live's STEP
importer refits the file's geometry (TICKETS P3 STEP-ANALYTIC-REFIT, not imitated, lead 11-12): the PEM FH4 studs' groove torus
comes out with major radius 1.4925 mm for the file's 1.5 (x 0.995; 0.0226 mm³ less, 0.118 mm² more, its two shank edges not
circles), and 24 near-straight 0.408 mm B-spline edges as circles; ours keeps the file's geometry".


## Speed gaps 11-11 (qa 07:45; the lead hands them out)

From qa's clean 02:00 vibe5 run (green 6364f3c47, the newest suite run's green; debug as the suite; 1-min load 1.0–2.6 at each
document). The documents in the top 10 by ours/live or by ms over live (13), largest gap first; for each, our 3 slowest features
with live's time for the same feature (its "Show regeneration times" value, live.jsonl per_feature_ms), the Onshape type and the
owner by type (Booleans / Shell -> bool, fillets / chamfers -> blend, FeatureScript custom features -> dx, the rest -> core).
bin/speed-gaps.py <models-report.json> repeats it.

| # | document | ours / live (ms) | ratio | over by | slowest features: ours / live ms (type) -> owner |
|---|---|---|---|---|---|
| 1 | c2-impeller-loft | 10,073 / 2,773 | ×3.6 | 7.3 s | Delete face 2 1,533 / 12 (deleteFace) core; Move face 1 1,288 / 26 (moveFace) core; Extrude Bohrungssitz Ansaugflansch 1,051 / 177 (extrude) core |
| 2 | cf-surface-pattern | 7,856 / 4,178 | ×1.9 | 3.7 s | Surface Pattern 3 6,439 / 537 (custom) dx; Surface Pattern 4 1,172 / 3,371 dx; Surface Pattern 5 119 / 71 dx |
| 3 | c2-rings-loft | 2,960 / 1,557 | ×1.9 | 1.4 s | Shell 1 954 / 235 (shell) bool; Circular pattern 2 516 / 201 core; Circular pattern 1 433 / 767 core |
| 4 | c2-hunting-knife | 1,347 / 408 | ×3.3 | 0.94 s | Chamfer 1 647 / 19 (chamfer) blend; Mirror 1 243 / 29 (mirror) core; Fillet 2 213 / 10 (fillet) blend |
| 5 | learning-center-michael | 639 / 96 | ×6.7 | 0.54 s | Fillet 2 628 / 46 (fillet) blend; Extrude 2 6 / 6; Fillet 1 3 / 10 |
| 6 | cf-snap-hook | 659 / 274 | ×2.4 | 0.39 s | Snap Hook 2 145 / 83 (custom) dx; Snap Hook 1 133 / 81 dx; Fillet 6 119 / 8 (fillet) blend |
| 7 | cf-lighten | 446 / 114 | ×3.9 | 0.33 s | Lighten 1 434 / 87 (custom) dx; Extrude 1 8 / 5; Extrude 2 3 / 9 |
| 8 | cf-part-draft | 1,536 / 1,241 | ×1.2 | 0.30 s | Part Draft 3 835 / 865 (custom) dx; Part Draft 2 364 / 39 dx; Spur Gear 207 / 227 dx |
| 9 | c2-valve-config | 430 / 175 | ×2.5 | 0.26 s | Circular pattern 1 211 / 67 core; Extrude 3 134 / 56 core; Extrude 1 42 / 9 core |
| 10 | c2-housing-draft | 259 / 105 | ×2.5 | 0.15 s | Rotieren 1 205 / 13 (revolve) core; Boolesch 1 21 / 7 bool; Bohrung 1 16 / 16 (hole) core |
| 11 | c2-helical-sweep | 110 / 40 | ×2.8 | 70 ms | Sweep 1 109 / 28 (sweep) core |
| 12 | motor-mount-jack | 101 / 53 | ×1.9 | 48 ms | Fillet 2 33 / 3 (fillet) blend; Extrude 3 23 / 6 core; Extrude 2 18 / 9 core |
| 13 | c2-tpd-fillet-variable | 88 / 44 | ×2.0 | 44 ms | Fillet 1 87 / 29 (fillet) blend |

Notes: the impeller's Delete face 2 / Move face 1 run on a part already off live's (first difference at feature 11, Shell
Gehäuse), as do its later features; the knife's Chamfer 1 builds since blend's 12b1d8a6f (it failed fast before);
cf-surface-pattern's Surface Pattern 3 is 12× live while Pattern 4 is under live; blend's fast-finish (4dc4f0964) and dx's
mesh fix (fcd0b283f) came after this green: the 11-12 02:00 window re-measures.

**11-12 21:14 (lead): new hosts vibe6 / vibe7** (8 cores, 29 GB; OCCT, ~/parity). vibe5: land queue, bool, core and qa's speed stage
and compat-check (under qa-scratch/vibe5.lock: one qa suite at a time there; the ui stage 3 shards); vibe6: psui, studios; vibe7:
blend, dx, asm. qa-suites.sh runs the assembly / exchange stage on the quieter of vibe6 / vibe7 at the stage's start
(QA_SUITES_HOST overrides); bin/asm-main.sh on ASM_HOST (default vibe7). compat-loop alerts only on a feature that gets worse.

**11-12 19:54 (lead): vibe4 removed.** Everything of qa's runs on vibe5 now, vibe3 kept light for the watcher: qa-suites.sh's
assembly / exchange stage (`QA_SUITES_HOST`, default vibe5, after the speed stage when on the same host), the interaction stage
(`QA_UI_HOST` vibe5), bin/compat-check.sh (rewritten for vibe5: the private user documents hat15 / hat15b / hat8 / dock in vibe5
~/lead-private (700, files 600), the 47 ticket documents in ~/qa/tickets, release CLIs in ~/qa-rel/<version>/noshape-cli, the
candidate app at the one fixed path ~/qa-speed/bin/noshape); compat-loop.sh now takes the release's version (0.4.45). Until
522b51a6 lands: `NOSHAPE_LAND_QUEUE_HOST=vibe5 NOSHAPE_LAND_HOSTS="vibe5 vibe3" tools/tiers/land.sh` (land-footer.sh does).
Builds: the qa-bisect worktree on vibe5 (≤3 worktrees per host: qa-suite, qa-speed, qa-bisect; qa-t2's target removed).

**11-12 08:58: standing jobs (detached):** bin/compat-loop.sh v0445 runs bin/compat-check.sh on every new watcher green against the
last release (user documents hat8 / hat15 / dock, hat15 also against v0.4.43, the 47 ticket documents, qa's authored documents
from qa-scratch/compat-docs/v0443 copied to vibe4 each run: vibe4's ~/tmp is pruned); a changed feature status writes
qa-scratch/compat/ALERT-<sha> (tell the lead and the committing agent at once). Change its release tag at each release (stop:
touch compat/stop-loop, restart with the new tag). bin/vibe5-window.sh is armed for 02:00 (hat A/B, speed). bin/land-footer.sh
lands qa-footer's qa-os change when studios' 02da93d9 reaches main. v0.4.45 (hotfix) checked: no blocker; WIN-SHOW-IN-EXPLORER
verified. v0.4.46 checked 21:53: no blocker (TICKETS, the off-slot list); the compatibility loop now runs against 0.4.46
(vibe5 ~/qa-rel/0.4.46). Open: core's P1 slow1151 (214116a5d's alias narrowing).

**11-12 02:46: the 02:00 window:** the user's Mac mini hat on green 3c8c7c1c against the 02:00 (11-11) baseline: "Mac mini hat" 16.4
-> 3.0 s wall (regen 14.9 -> 2.8 s; the union 8.2 -> 0.63 s, the STEP reference 1.5 -> 0.07, the chamfers 2.2 -> 0.29 / 1.1 -> 0.04),
"Mac-mini-2024" 1.6 -> 0.21 s; all 137 features Ok. Speed of the 19:57 run (e3552a6d) 91.8 % debug / 91.5 % release, index 93.0
(window log's "e3a19f63" label is a hard-coded typo in vibe5-window.sh: the run measured is the one named in "speed stage on").
vibe5 had load 2–8 in the window (a rustc of someone's). hat15 P0 (core's fix not on main at 02:46) heads the 05:00 list;
bin/compat-check.sh <last release> <candidate> runs the new release checks (user documents, hat15 vs v0.4.43, the 47 ticket
documents, qa's authored documents on vibe4 ~/tmp/qa/compat-v0443). qa-os's footer workaround removal waits in worktree
qa-footer (agent/qa-footer) for studios' 02da93d9.

**11-11 21:03:** the result store (core, stages 2–4 + STORE-FACE-SPLIT fix 255b927a6) checked: go (corpus / mutations /
corruption: ~/tmp/qa on vibe5, bin/{sig,corpus,mutate,corrupt,mkdocs}.py, bin/store-all.sh <binary> <tag> runs all three).
v0.4.44 cut from 44ff040aa (17:00 list); its Linux job failed at upload-artifact (GitHub's artifact service), the lead's watcher
re-runs it: do the release checks at publish (v0443 as PREV). CI re-runs: bin/ci-rerun-loop.sh <run> (detached, every 30 min,
writes ci-rerun-<run>.ok). 05:00 candidate ready: f324e41f0 (sweeps, model suite, store all = 44ff040aa). Fuzz: vibe3
v3cf33.sh (v0.4.43, 9241–9300), GUI on f324e41f0 (base 3: seeds 5250 / 7425 / 8194, the last two Xvfb refusing).
Open from today: core 2f8f73d70's renamed merged faces (fuzz slow1151's Linear pattern 2 lost; asked in core.md).

**11-11 07:28 (lead):** vibe3 ran out of memory ~07:10 (its /tmp is RAM: 11 GB of leftovers). qa's scripts on vibe3 now keep scratch
in ~/tmp, never /tmp (all of ~/qa/bin rewritten; the old copy in ~/qa/bin-before-tmp.tgz): fuzz pause / state files are
~/tmp/qa-fz-pause-61, ~/tmp/qa-cf-pause / qa-cf-state. Fuzz restarted: GUI bin/fzloop.sh :61 on green 96359491b, CLI
bin/v3cf32.sh (v0.4.43, 9181–9240); v0.4.42's 9121–9180 ended with 0 deaths. bin/vibe5-window.sh is armed for 11-12 02:00 (the
hat A/B against the 02:00 baseline, then the speed stage on the newest complete suite run); its log suites/window-0200.log.

**11-11 07:24, the Mac mini hat A/B (lead: dx's fcd0b283 mesh fix + blend's fast finish against the 02:00 baseline):** vibe5,
6364f3c47 (the 02:00 baseline binary) and 96359491b (main with fcd0b283f and 4dc4f0964; built by qa on vibe4 as the watcher
builds, dev profile, since vibe3 / the watcher hung from ~07:10) alternating, 3 runs each, a fresh writable copy each run
(bin/hat-ab.sh on vibe5). **vibe5 was loaded by others (1-min load 73 -> 27 during the runs): compare A with B, not with
02:00's absolute numbers.**
- "Mac mini hat": wall 36.6 / 22.0 / 24.3 s -> 24.0 / 15.9 / 16.4 s (runs 2–3: ×0.70); outside regeneration 5.0 / 2.7 / 3.1 s
  -> 0.8 / 0.6 / 0.4 s; regen_ms 31.5 / 19.4 / 21.2 s -> 23.2 / 15.3 / 16.0 s. Per feature (mean, ms): Mac mini body + base union
  13,291 -> 12,766; Mac mini (2024 STEP reference) 3,360 -> **127**; Riser feet chamfers 2,782 -> 1,650; Seat lip 45° chamfer
  1,499 -> 824; Riser legs grip 1,073 -> 1,053; Merge seat lip into riser 395 -> 351; Front/back openings cut 253 -> 208; Side
  openings cut 205 -> 168; Riser fan opening and screw holes 144 -> 122; Riser screw bosses 110 -> 93. All 137 Ok in both.
- "Mac-mini-2024": wall 2.2 / 2.8 / 3.1 s -> 0.43 / 0.59 / 0.89 s; outside regeneration 2.1–3.0 -> 0.3–0.8 s; regen_ms 62–105 ->
  84–102 (Import 1 71 -> 85 ms, Centre 10 -> 11).
So dx's fix takes the derived STEP reference from ~3.4 s to 0.13 s and the document's load (outside regeneration) from 2–5 s to
under 1 s; blend's finishing passes take the two chamfers ~40 % down; the union (the largest, ~8 s quiet) is unchanged. A quiet
re-measure belongs in the next 02:00 window.

**11-11 05:16:** parity index 91.7 (the 00:54 run on 6364f3c47 with the clean 02:00-window speed, 91.7 %; SCORE row; its own
loaded speed 88.3 %). Speed of record comes from the 02:00–04:00 vibe5 window: next night again (bin/vibe5-window.sh, re-arm
it: it sleeps until 02:00; fix its log() load quoting first); the suite runs between keep their own, loaded, speed in their
run folder, and parity-index gets the clean window's speed for the same green where there is one (<run>-cleanspeed). v0.4.42
checked 05:15: no blocker. v0.4.43 is cut from e2c8da0f9 (05:00 list) and due ~07:00: same checks (v0441 -> v0442 as PREV;
w-v43.sh on vibe3). Fuzz: vibe3 bin/v3cf30.sh (v0.4.42, 9121–9180), GUI on e2c8da0f.

**11-11 02:34, the Mac mini hat per feature (for bool, dx, blend, core; lead's quiet vibe5 window, load 1.4–2.3; green
6364f3c47's binary; `feature list --tab <tab>` on a fresh copy each run, 3 runs; bin/hat-split.sh <binary> <tab> <tag> on vibe5):**
- "Mac mini hat": wall 17.07 / 16.36 / 16.36 s, regen_ms 15,104 / 14,800 / 14,813, **wall outside regeneration 1.97 / 1.56 /
  1.55 s** (opening the 28.7 MB document, listing; the first run's cache cold). 137 features, all Ok. Top 8 by regen_ms (mean):
  Mac mini body + base union (booleanBodies) 8,134 ms; Riser feet chamfers (chamfer) 2,149; Mac mini (2024 STEP reference)
  (importDerived) 1,506; Seat lip 45° chamfer (chamfer) 1,142; Riser legs grip (moveFace) 695; Merge seat lip into riser
  (booleanBodies) 236; Front/back openings cut (extrude) 163; Riser screw bosses (extrude) 150. Run to run within 3 %.
- "Mac-mini-2024": wall 1.61 / 1.58 / 1.57 s, regen_ms 56, **wall outside regeneration 1.55 / 1.52 / 1.52 s**: so ~1.5 s of
  either tab's open is the document's load, not its features. Its 2 features: Import 1 (importForeign) 49 ms, Centre Mac mini on
  origin (transform) 7 ms.
Clean speed in the same window: e3a19f63 91.3 % (release 91.6 %), green 6364f3c47 91.3 % (debug), index 91.4.

**11-11 02:00 (lead's vibe5 window): the user's Mac mini hat, quiet-host baseline** (green 6364f3c47's binary on vibe5,
`feature list --tab "Mac mini hat"` on a fresh copy each time; the document is private: vibe3/vibe5 ~/lead-private, never in the
repo): wall 16.39 / 16.47 / 16.36 s, regen_ms 14,841 / 14,930 / 14,815 (137 features, all Ok), load 0.04–1.44 before each.
bin/hat-time.sh <binary> <tag> on vibe5 repeats it.

**11-11 00:49: suite layout now:** qa-suites.sh runs the model suite (speed) on vibe5 (`QA_SPEED_HOST`, no quiet wait, each
document's line with vibe5's load: models-timed.log; lead 11-10) and the assembly / exchange suites on vibe4 (`QA_SUITES_HOST`;
the watcher moved to vibe3) at the same time; `QA_REDO=<run dir>` redoes a run's remote stage; no index is published without a
model score. Speed's last index: 91.4 (e3a19f63, vibe5 under load 4–12; INDEX.md "Scoring changes"). bin/clean-speed-0200.sh
(detached) takes the clean vibe5 measurement at 02:02 (lead's 02:00–04:00 window), debug and release, ->
suites/clean-speed.log: put it in SCORE / parity-index and tell the lead whether release should become the speed build.
Release checks: re-cut lists in TICKETS (gear regression window 17:30–44e52dafb closed; 05:00 list on 6364f3c47).
v0.4.42 cut from b73d2fece (lead): check it at publish (bin/qa-relsmoke.sh 0.4.42 v0441 on vibe3, tixvol, agent session, qa-os).

**11-10 12:28 (lead):** main red 11:44 from core's unlanded OCCT patch 0028 libs synced into /opt/occt on vibe3–5 (12:00
libTKBO.a; kernel export::step_writes_the_used_part_of_long_splines), not a commit; core restores the old lib. The 11:02 suite
run (b612e762) was stopped 12:28 in its remote stage (built on those libs, bool-measure's parity_models beside it): STOPPED file
in its folder, index left at 10:59's 90.4. qa-suites.sh now waits for other agents' parity runs on the host (up to 90 min),
pauses the CLI fuzz too (/tmp/qa-cf-pause, between seeds) and logs the host's libTKBO.a date: check it is the restored lib.
Fuzz: vibe3 bin/v3cf28.sh (v0.4.41 release CLI, 9001–9060), GUI fuzz on 4f5863a2. The 17:00 list: only a watcher GREEN after
the restore (say which), with the export test passing in it.

**11-10 11:00: the first full run on vibe3 (1110-0702-4f5863a2, green = v0.4.41): index 90.4** (geometry 86.2, speed 84.3 %
on vibe3, 60 of 97 cases). SCORE row and SUITE-REGRESSIONS-1108 flags written (impeller chamfer / fillet, asm-hand-drill-pinslot
mates 28 → 5, doc-tab-properties-drawing's date). The loop's own worse.txt compared with the 04:25 run (no models): compare by
hand with the last run that has models.log (bin/suites-diff.py <old> <new>). v0.4.41 checked 08:23: no blocker.
FAN-BLADE-SWEEP-HANG verified. Remote stage ~2 h 20 min on vibe3 (assemblies 90 min of it).

**11-10 07:15 (qa restarted ~07:00, new account):** vibe2 is retired: bin/qa-suites.sh runs its model / assembly / exchange
stage on `QA_SUITES_HOST` (default vibe3) through rb.sh, pauses vibe3's GUI fuzz (/tmp/qa-fz-pause-61) for it and writes the
host's load before and after to run.log; the runs 20:08 → 06:10 had no model stage (index 49.5 with geometry, assemblies,
exchange and speed at 0). Fresh run 1110-0702-4f5863a2 started 07:02 (loop pid 1619190 unchanged). Speed from vibe3 now (the
lead): say so in SCORE's row; it was 1.57× slower than vibe2, so the speed share drops by host, not code. 17:00 list started in
TICKETS (no blocker on 4f5863a2 = v0.4.41's cut; sweeps = 4e549553). The asm bisect was done 11-09 10:45 (corpus refetch).
T2-ASM-STANDARD-CONTENT-HANG re-attributed: ops' regen_profile::bench_edit_latency (a T2 bench) is what never ends; the assembly
tests pass (repro worktree noshape-wt/qa-t2, logs qa-scratch/t2hang). GUI fuzz now on 4f5863a2; no CLI fuzz loops running.

**From core (2026-11-09 06:52 UTC, lead's ask): two assemblies worse on main, to bisect.** asm-robot-relations 139/6 ->
137/7 (occurrences / mates as live) and asm-scissor-lift 192/10 -> 191/12 between core's asm-keep.log (main at
a32d463cc's parent, 11-09 00:54) and 680dcece7 (74 commits: `git log a32d463cc..680dcece7`). Not core's 20ecf8ca: the two
give the same with and without it (vibe5 ~/core-cases/asm2-with.log / asm2-without.log; neither has a loft). Repro: a
folder of just those two (vibe5 ~/core-cases/asm2docs, symlinks) as NOSHAPE_PARITY_ASSEMBLIES, `cargo test --release -p
noshape-ops --test all parity::parity_assemblies -- --ignored --nocapture` (~12 min each on vibe5).

**11-09 16:58: speed under the feature-time definition, re-measured as the lead asked:** the model suite alone on vibe2 from
load 1.0 (16:26, the T2 hang copy still on one core; the suite itself brings vibe2 to ~9) on 4e549553: **speed 79.4 % (58 of 97
cases at or under live), index 88.7** (the regular 12:21 run: 79.1 %). vibe3 is 1.57× slower than vibe2 on the same documents
even idle: speed only from vibe2. bin/quiet-speed.sh <run dir> <host> (worktree noshape-wt/qa-speed pinned to the run's green).

**11-09 11:20:** GUI fuzz (vibe3 bin/fzloop.sh :61, noshape-green-new) had been on green aadc61e5 since 11-05: now 57f3d800
(re-point the symlink with each green you want it on). Its seed 7425 "NOAPP" was Xvfb :61 refusing the connection once (not the
app); watch-gui.base = 2. The asm bisect (lead 08:40) ended at the corpus refetch (asm.md 10:45); vibe3 runs the model suite
1.57× slower than vibe2 even idle: speed only from vibe2 (a quiet-vibe2 wait is armed: bin/quiet-speed.sh <run> vibe2).

**11-09 05:16 (lead):** vibe2's T2 hang (P1 T2-ASM-STANDARD-CONTENT-HANG, asm) was the load behind the 18:54 / 23:24 runs'
speed; the nightly T2 now stops at 4 h (tonight's copy from 02:09 until ~06:10). To do: the speed part of the index again on
a quiet vibe2 under the feature-time definition: the 04:00 run (35fd1ddf) if vibe2 was quiet during its model stage, else
the model suite alone (vibe2:qa-parity/run-suites.sh's first line) and tools/parity/index.py over that report.

**11-08 23:45:** psui's speed change noted: bin/suites-diff.py compares the new run's `regen_ms.wall` with the previous run's
`ours` across the change (both wall times), features' time with features' time after; the 23:24 run (19036006) predates it;
the next run (~04:00) is the first with the new definition: its SCORE speed row says so.

**From psui (2026-11-08 22:41 UTC, lead's decision): the speed area's regeneration cases changed definition.** parity::parity_models
now reports our side of a regeneration case (`models-report.json` `regen_ms.ours`) as the feature list's own
regeneration time, as live's `full_regen_ms` (its Regeneration times panel) counts; the old wall time (reopen + feature
list + query_parts' mass properties + the display build) stays beside it as `regen_ms.wall`. Nothing changes in
tools/parity/index.py's arithmetic (it reads `ours`); please note the change in its "Speed against Onshape" line and in
SCORE's speed row from your next run on. INDEX.md "Scoring changes" has the previous run (14:11, 4b09e98c) recomputed:
Speed 70.8 % → 81.7 %, index 78.67 → 79.75. Opens (open to the model shown) are unchanged and still time the display.

**v0.4.14 (tag 6b2e0b13 = v0.4.13 + bool c79eed1d) smoke on the Release run's Linux artifact 08:31–08:42: all rows OK**, halfmir2 B
right (7607.301), mirror set and cli-fillet-segv right; published 08:43:30 (all three bundles); the release tarball is byte-identical to the smoked artifact.
Details under "Daily release smoke" › v0.4.14. v0.4.13 (06:34) ships the halfmir2 B P0.

**11-04 15:37:** 17:00 list written (no blocker; CRASH-3151 / 3388 / 2045 fixed since v0.4.25). Loops: green b8935557
/tmp/qa-nfloop38.sh (3821–3880), /tmp/qa-gfloop21.sh (3881–3920); v0.4.25 /tmp/qa-cfloop76.sh (3921–3980). keep/x/y:
noshape-b8935557, -477c4168, -0531f66e. At publish: artifact cmp, /tmp/qa-relsmoke.sh 0.4.26 v0425, /tmp/qa-relgui426.sh,
/tmp/qa-mem426.sh (made), tixvol + crash opens on the release CLI, the updater on :149 (v0.4.25), the title bar menus
(Linux; the Release run's Windows job).

**11-04 14:02: new release check (lead, AGENTS.md ad57a47b: the app is the same on macOS, Windows and Linux; a
difference is a bug).** At every release: the start window's title bar (account menu, ? Help ▾) and a document's ☰ / Help ▾ /
bell must open their menus on Windows (and macOS). Today they were dead on Windows (lead 4c9c1741, not in a green yet at
14:00). qa can't run Windows here: requested a release workflow that clicks them on windows-latest / macos-15 (Requests to
the lead); until then the 17:00 check is Linux only (all open on 399feb05, qa-scratch/tickets/titlebar-menus-linux-399feb05.png)
plus the Release run's Windows job result. Check 4c9c1741 is in the 17:00 cut.

**11-04 12:00:** greens 915bffd1 (touching regions extrude as one), 8d1106ad (SHELL-SLOW marching), e45c7ee4 (sub-features),
51826f9e (glued face-pattern cut), b8c31b9e (construction-plane sketch frame), a82d8b82 (HOLE-RIM-PIECES): volume sweep = v0.4.25,
the 44 ticket documents, dx's cf corpus, the user's cases unchanged. Fuzz 0 deaths: v0.4.25 60, 5363e4d8 100. Loops now: a82d8b82
/tmp/qa-nfloop36.sh (3561–3620), /tmp/qa-gfloop19.sh (3621–3660); v0.4.25 /tmp/qa-cfloop75.sh (3661–3720). Next: the 16:30 list.

**11-04 09:03:** green 5363e4d8 (OCCT patch 0021 synced): **CRASH-3151, CRASH-3388, CRASH-2045 verified** 10 / 10 each
(open / delete repro and the fuzz session; cli/vc-5363e4d8.txt, /tmp/qa-verify-crash.sh <sha>); BLEND-RUST-STRAIGHT-WRONG
verified (slow1151 = a6ff8389 feature by feature); volume sweep, the 44 ticket documents and dx's cf corpus unchanged. Fuzz since
the 05:00 list: v0.4.24 180 seeds (one death: seed 3388 = CRASH-3388), 56a0f49b 100 seeds 0. Loops now: 5363e4d8
/tmp/qa-nfloop35.sh (3401–3460), /tmp/qa-gfloop18.sh (3461–3500); v0.4.25 /tmp/qa-cfloop74.sh (3501–3560).

**11-04 08:12:** no green since 4570b4e5 (06:09): core's OCCT patch 0021 (CRASH-3151, likely CRASH-2045 too) needs a
lib sync before main can go green. When a green has it: re-run tickets/crash3151/open.py (and crash3388/open.py, crash2045's
replay) on it and verify. Open P0s: CRASH-3151, CRASH-3388, BLEND-RUST-STRAIGHT-WRONG (4570b4e5, not in v0.4.25). The watch
now exits IDLE after 100 min (re-arm it); it stops on GREEN / RELEASE / fuzz deaths as before.

**11-08 19:02: v0.4.37 checked (published 18:17): no blocker; agent session 6 calls, 0 failed.** WIN-SHOW-IN-EXPLORER still fails
on Windows (no fix yet). qa-os.yml's Windows right-click now aims at the list's last row by its text (v0.4.37's page has a Last
opened section, and the UI script's clicks don't select rows on Windows). Fuzz: v3cf22.sh (v0.4.37, 6861–6920), v3nf24.sh
(d6904caf, 6921–6980). Suite runs are back to back (~4.5 h each); the 14:11 run (4b09e98c) is the first with studios' message /
focus recording. rel/latest-app = 0.4.37.

**11-08 10:30 (lead):** studios' a3f21859 (queued) records every alert box / toast's `message` through one hook as live's
recorder does, and run.py compares a clicked button's focus as equal: every area's scenarios can move on the first suite run
with it. A scenario that gets worse because of it: flag to studios and the area's owner (not as the area's regression).

**11-08 07:40: v0.4.36 checked (published 07:23): no code blocker; P1 WIN-SHOW-IN-EXPLORER filed** (the lead's call). Details in
TICKETS' 05:00 list. qa-os.yml now works: macOS checks Finder by window names (no Documents permission for paths), Windows
right-clicks with mouse_event (the UI script's rclick opens no menu there: P3 UIS-RCLICK-WINDOWS) at uip Bracket's spot on the
1024 × 768 runner screen, then the script clicks the menu item. On v0.4.36: macOS all OK; Windows footer OK, Show in Explorer
fails (`\\?\` path). Agent session v0.4.36: 26 calls, 1 failed (qa-scratch/agent/v0.4.36). Fuzz now: v3cf19.sh (v0.4.36,
6501–6560); nf a25df4cd 6441–6500 done, 0 deaths (start the next nf on the newest green). rel/latest-app = 0.4.36.

**11-08 06:10 (lead):** core added live's high-accuracy volume for cf-part-draft's spur gear to the corpus (`volume_high`
404,878.0748 mm³; the REST figure was 0.36 % high), here and on vibe2–5. The next suite run (~04:49 + 4 h) should read
cf-part-draft 13/13: a corpus correction, not a code change; say so in that run's SCORE row and don't count it as a fix.

**11-08 04:24: the 05:00 (v0.4.36) list is in TICKETS: no blocker** (green a25df4cd: sweeps = cba0a00b; CRASH-6297 and
SECTIONS-AHEAD-HANG verified there, the hang's repro tickets/hang5786/rep.py also on vibe3). New, the lead's call:
P1 SAVED-SKETCH-PLANE-LOST (blend 4fee814c; per-feature tools bin/featstat.py, bin/rollstat.py). Fuzz: v3cf18.sh (v0.4.35,
6381–6440; switch to v0.4.36 at publish), v3nf20.sh (a25df4cd, 6441–6500). At publish: on vibe3 `bash bin/qa-relsmoke.sh
0.4.36 v0435` (+ a qa-relgui436.sh from 435), tixvol on the release CLI, docker stock 24.04, bin/agent-session.sh, bin/footer-check.sh,
`gh workflow run qa-os.yml -R yekta/noshape -f tag=v0.4.36`, rel/latest-app update.

**11-08 02:50: P0 CRASH-6297 filed (bool):** CLI fuzz seed 6297 (v0.4.35, step 97 Shell) → the saved document dies with a stack
overflow on every open (`bez_apart` recursing ~2,770 deep on a rayon worker, free.rs), v0.4.33 through green 4fee814c; v0.4.32
opens it. Repro tickets/crash6297/{open,rep}.py (also on vibe3); gdb by attaching to the CLI after document_open
(tickets/crash6297/gdbopen.py: `handle all nostop noprint pass`, then SIGSEGV / SIGABRT stop; vibe3 has no gdb). Not new in the
cut (shipped in 3 releases): not a v0.4.36 blocker. Greens 3950e447, f5d1d6cd, a07f6a3b, ffae56a0, 24829a72: sweeps unchanged.
Fuzz now: v3cf17.sh (v0.4.35, 6261–6320), v3nf19.sh (a07f6a3b, 6321–6380). Crons are session-only: re-create the 04:13 / 16:47 lists.

**11-08 00:45 (qa restarted ~00:25):** green 56603985: volume sweep, cf corpus, the 48 ticket documents = b9f855f0;
**DOCS-SELECT-LEAVES-WAL verified** (0 -wal / -shm after a row click or right-click). Fuzz: nf b9f855f0 6141–6200 done, 0 deaths;
vibe3 now runs v3cf16.sh (v0.4.35, at 6124 of 6081–6140) and v3nf18.sh (green 56603985, fallback off, 6201–6260). Suites loop
pid 1619190: next run 00:34. Next: the 05:00 list (v0.4.36) at ~04:15, then the release checks.

**11-07 23:30 (qa restarted 23:08 on a pinned account):** suites loop pid 1619190 still running (next run ~00:34); the
20:34 run's flags are SUITE-REGRESSIONS-1107 (filed 22:56). Fuzz: v34 5961–6020 and nf b3f393b8 6021–6080 done, 0 deaths;
new on vibe3: ~/qa/bin/v3cf16.sh (v0.4.35, 6081–6140), v3nf17.sh (green b9f855f0, fallback off, 6141–6200); b9f855f0's sweeps
started (bin/v3sweep.sh, fetch with v3get.sh). Watch: bin/qa-watch.sh now also stops on SUITES (a new suites-status line)
and LAND. **v0.4.36's footer-path check:** Linux: bin/footer-check.sh <app> <tag> (UI script on Xvfb :488 2560×1600, an
xdg-open shim, a private session bus so the portal's fallback runs): green b9f855f0 OK (the footer link opens the folder,
a row's "Show in folder" its folder, Details › Location shown; footer/shot-gb9f855f0-s.png). Windows / macOS: the new opt-in
workflow qa-os.yml (.github/qa/footer.py: Explorer / Finder windows and their selection after the clicks, a screenshot);
dispatch it on the release tag: `gh workflow run qa-os.yml -R yekta/noshape -f tag=v0.4.36`. Found: P2 DOCS-SELECT-LEAVES-WAL.
Never point a page-start UI script at ~/Documents/noshape: it writes its uip documents there.

**11-07 23:01:** agent session on green f87905ce (studios' "an agent's first MCP calls work or say what to do next"): the same
task in 15 calls, 0 failed (v0.4.35: 3 of 14); the agent gave document_create a bare name and the server put it in
~/Documents/noshape. The quoted value wasn't tried this time (MCP-QUOTED-VALUE stays open). qa-scratch/agent/gf87905ce/.

**11-07 22:29: new release check (lead 11-07, the user's): one real agent session per release.** bin/agent-session.sh
<release noshape-cli> <tag>: `claude -p` on Haiku (claude-haiku-5-5) in an empty folder, only noshape's MCP server
(--strict-mcp-config, other tools disallowed), the fixed task "create a 60×40×10 mm block with a 10 mm hole in the documents folder
and tell me where it is"; transcript and summary in qa-scratch/agent/<tag>/ (tool calls, failed calls with their errors, the
answer, cost). Remove the block it saves in ~/Documents/noshape afterwards. A blocker if it can't finish. First, v0.4.35: finished
(the block, 23,214.6 mm³, at /root/Documents/noshape/…), 14 calls, 3 failed: 2 × sketch_dimension with a quoted value (P2
MCP-QUOTED-VALUE), 1 Bash (the harness's: it looked for the documents folder), $0.009. Windows: not run (it needs a runner
with the CLI and an API key: the lead's to provide, e.g. a workflow job).

**11-07 19:30: new standing job (lead 11-07, the user's): the parity index (docs/parity/INDEX.md).** tools/parity/index.py
(landing c00891cb) computes it from one suite run's folder: models-report.json (features matching; speed's regeneration cases),
uip/score.log (states by area: asm-*, drw-*, the rest Part Studio / sketch) × tools/ui-parity/coverage*.py, assemblies.log
(occurrences), exchange.log (mean of both directions), export-compare.txt (tools/drawing-export/compare.py, live's files in
/root/parity/ui/live, drawn-by LOOPELF LOOPELF / ROOT), open-times.json (tools/perf/open-times.py with the latest release app,
qa-scratch/rel/latest-app: update it at each release; live's in onshape-research/live/open-times.json). Weights from INDEX.md's
table. qa-suites.sh runs it after each run → /tmp/lead/parity-index (one line) and <run>/index.json / index.txt; vibe2 runs
models + assemblies + exchange (vibe2:qa-parity/run-suites.sh = bin/vibe2-suites.sh). Speed leaves out cases without a live time
(no live latency times yet). SCORE.md: one line a day in the "Parity index" table. Preliminary on the 16:34 run (no assembly,
exchange or open cases in it): 49.7.

**11-07 18:54: v0.4.35 (published 18:49, run 42396148281, cut 04b3eaa93 = b3f393b8 + the installer without Restart Manager +
asm's translator) checked: good, no blocker.** Linux files = the smoked artifact, SHA256SUMS OK, 11 assets, every job green. Smoke =
v0.4.34 except cli-fillet-segv (P2 SAVED-CHAMFER-CHANGE, shipped here as the 17:00 list said); the 47 ticket documents =
b3f393b8. **Updates on all three:** the run's new post-publish "Restart into" jobs update from v0.4.34 through the update card's
Restart: Windows 52 s (installer exit 0, installed 0.4.35), macOS 19 s, Linux 20 s, each "document reopened"; Linux on vibe3 :64
too (the mcp copy still left on the old binary, UPDATE-HELPER-LINUX-PARITY). CI timing tables: within the runners' hardware
(macOS ran on an M1 this time, Linux on a 9V74). GUI rows = v0.4.34; title bar menus open, About shows 0.4.35; memory ±6 %.
**Suites, lead 11-07: speed and new failures compared too.** qa-suites.sh copies each run's report.json from vibe2
(~/qa-parity/report.json → <run>/models-report.json); bin/suites-diff.py flags a document whose whole regeneration is > 30 % and
> 0.5 s slower than the previous run's, and any feature that errors now but didn't before (from `differing`, past the first
difference too). Report flags to the lead and the owner. The 13:32 → 16:34 flags (cf-snap-hook 26.7 → 36.7 s, cf-hose-routing,
cf-o-ring-generator) are the host change (13:32 here, 16:34 on vibe2): not reported. cf-snap-hook's Shell 1 already errored at
13:32 (26.7 s); the earlier reports were overwritten, so when it broke isn't known from qa's runs. Note for dx: the 17:09 finish
ran with vibe2's shared /home/ngyekta/parity/models, so it wrote /home/ngyekta/parity/report.json there (qa's runs use
~/qa-parity now).

**11-07 17:46:** the model suite on vibe2 reads qa's own copy, vibe2:~/qa-parity/models, rsynced from /root/parity/models
before each run (qa-suites.sh): vibe2's shared /home/ngyekta/parity/models had 107 of the 128 entries (no assembly corpus), so the
16:34 run counted 86 documents, not 88; from 20:34 the totals are this machine's again. 16:34's "worse" scenarios were all load
flakes (drw-* starts, asm face / empty menus: matched alone).

**11-07 17:10: the parity suites job changed (lead 11-07: the 16:34 run held this machine at load ~80 for 30 min, slowing
live's / live2's Chrome).** qa-suites.sh now runs the ui-parity shards here with 3 shards under `nice -n 10`, and the model
suite on vibe2 through rb.sh (`NOSHAPE_RB_HOST=vibe2 tools/tiers/rb.sh env NOSHAPE_PARITY_MODELS=/home/ngyekta/parity/models
cargo test -q -p noshape-ops --test all parity::parity_models -- --ignored --nocapture`, from the noshape-wt/qa-suite
checkout at the green). Nothing builds on this machine any more; /root/target-qa deleted. The 16:34 run's local build was
stopped and its model suite redone on vibe2 (bin/qa-suites-finish.sh <run dir>). The loop (pid 1619190) is unchanged. The
comparison is bin/suites-diff.py (the old join compared out of sort order); worse.txt lists only real changes, and the
drawing / assembly-menu scenarios that differ only under load are UIP-DRW-START-FLAKY (dx), UIP-ASM-FACE-MENU-FLAKY (asm).

**11-07 08:49: v0.4.34 (published 08:40, run 42350272727, cut c373da6e3) checked: good, no blocker.** Linux files = the smoked
artifact byte for byte, SHA256SUMS OK, 11 assets, every job green. Smoke = v0.4.33 (the vase's 1e-8 from a7f4c4f9 only); the 44
ticket documents = green 6d194fa1 (SAVED-CHAMFER-CHANGE is after the cut). **Updater on all three:** Windows: the run's "update
across UAC" step, 3 scenarios all UPDATED to 0.4.34 with the document reopened at Medium (v0.4.28's helper + Claude Desktop's
mcp, v0.4.32's helper + an elevated mcp, today's helper + mcp: its update-helper.log says "closing …noshape.exe (4004)",
"installer exit 0, installed 0.4.34"); macOS: the check job's bundle update passed; Linux (vibe3 :64, v0.4.33's helper): ends on
0.4.34, g34 reopened, the mcp copy left on the deleted binary and no helper log (UPDATE-HELPER-LINUX-PARITY, now Linux only).
CI timing tables vs v0.4.33: macOS ~2x faster, Windows 15–30 % faster, Linux 20–28 % slower, but that runner was an EPYC 7763
(v0.4.33's a 9V74): hardware, not a regression; draft-pool-hang 3.9 / 8.0 / 11.5 s (macOS / Windows / Linux). Memory (fixed
documents, bin/hwmwrap.sh) within ±6 %. Title bar: all menus open (tickets/titlebar-menus-linux-v0434.png). vibe3 is overloaded
now (load 12–14 / 8 cores: asm's builds + qa's loops): its timings are noise; use the CI tables or this machine for speed.

**11-07 00:30:** psui's display cache (f297f1b1 / 85c7ebdc, green e02e95e9) checked on vibe3 :65 (bin/cachetest.sh <app>
<cli wrapper> <tag>): a reopen shows the cached display (pixel-identical); after a change made through the CLI (Extrude 3
suppressed) the reopen shows the new state at 2 s, never the old one. **Waiting on live (REQUESTS.md line 2201, lead 11-07):
after the suppression our Sketch 3 is drawn again and its row loses the hidden eye**: if live keeps it hidden, ticket it for
psui. P0 SECTIONS-AHEAD-HANG filed 11-06 23:2x (fuzz seed 5786). The 4a88d8d9 regression bool fixed in 6d194fa1 (patterns
of filleted tools) wasn't in qa's sweeps: they have no patterns of filleted cutting tools.

**11-06 21:20: new standing job (lead 20:2x): both parity suites on the newest green every 4 h, on this machine.**
`qa-scratch/bin/qa-suites-loop.sh` (setsid; pid in qa-scratch/suites-loop.pid; stop: touch qa-scratch/suites/stop) runs
`qa-suites.sh`: a checkout at the green in noshape-wt/qa-suite, tools/ui-parity/shards.sh on a copy of the green binary
(displays :471–476), then `cargo test -p noshape-ops --test all parity::parity_models -- --ignored` built in /root/target-qa
(GCC 15 baseline flags; ~17 min build, ~10 min run, 5.5 GB). One line per run to /tmp/lead/suites-status (time, green,
models, features, scenarios, states); qa-scratch/suites/<run>/worse.txt lists documents / scenarios worse than the previous
run: report those to the lead and the owner (drw-* dx, sketch-* / sm-* skasm, other part studio scenarios psui, models by
area). SCORE.md: one line a day from a run. First run 70e75ac4: models 58/86, features 593/924, scenarios 462/486
(2966/3001 states), 45 min in all.

**11-06 18:00: v0.4.33 (published 17:36, run 42249878030, tag 996ab4b1) checked: good, no blocker.** Published Linux files =
the smoked ones byte for byte, SHA256SUMS OK, 11 assets, every Release job green. Smoke = v0.4.32 (fillet-hang 9 s). Budget
table: draft-pool-hang macOS 6.95 s, Windows 10.38 s (DRAFT-POOL-HANG-MACOS verified). Stock ubuntu:24.04: the CLI runs and opens
documents. GUI rows (vibe3 :63, qa-relgui433.sh) pixel-identical to v0.4.32. Title bar: all five menus open, About enabled
(tickets/titlebar-menus-linux-v0433.png). Updater 0.4.32 → 0.4.33 (v0.4.32's helper, a fresh `noshape mcp`): ends on 0.4.33,
g34 reopened; the mcp copy again left on the deleted binary, no helper log (UPDATE-HELPER-LINUX-PARITY). Memory: the seed
508 / 685 fuzz peaks (752 / 649 MB against 748 / 501) are not comparable across releases any more (the sessions diverge at
step 3: face / edge names changed), so qa measures fixed documents now: `HWMCLI=<cli> HWMOUT=<file> python3 bin/qa-fstat.py
bin/hwmwrap.sh <doc>` over tests/perf: fins-400 262 → 269 MB, knurl 392 → 406, NIST assembly 441 → 444, fillet-hang 306 → 304
(sub-second documents end before the sampler reads them). Fuzz: v0.4.33's loop runs (bin/w-v33.sh → rel/noshape-cli-0.4.33b).

**11-06 17:29:** v0.4.33: the first run (42240367775) failed only its new "Budgeted documents" check (sparse checkout without
tests/budget: P0 RELEASE-BUDGET-STEP-SPARSE, fixed by the lead 996ab4b1); the re-run 42249878030's binaries differ byte-wise
from the first (same source; the build isn't reproducible), so the smoke ran again on them: = v0.4.32. Stock ubuntu:24.04
(docker here): the CLI runs and opens the budget document. **DRAFT-POOL-HANG-MACOS verified** from the re-run's table (macOS
6.95 s, Windows 10.38 s). DRAFT-NONDETERMINISTIC verified on b7afdb57 (24 / 24 opens, 4 / 4 on one core) and on v0.4.33 (12 / 12).
Greens through 49446083 unchanged; a7f4c4f9 (core's loft edges keep the sections' curves) moves the vase by about 1e-8
(loft 437876.2995 → .2950, shells ±0.005 mm³): expected from exact section curves, not filed. 0ac149fd (bool's Split by a
plane in Rust): Gyro matrices unchanged. Release fuzz now on v0.4.33's re-run binary (bin/w-v33.sh → rel/noshape-cli-0.4.33b).
At publish: the updater, GUI rows, title bar; the 17:00 list is written (no code blocker).

**11-06 09:13:** still no 05:00 Release run (none cut by 09:13); the list in TICKETS stands. Greens since: fa886aef, a4433e68 (bool's
tolerances stage 4: **P2 BOOL-TOL4-DRAFT-VOLUME**, slow1151's Draft 4 now taken by the Rust Boolean, 0.18 mm³ under OCCT), 9d64259f,
3ea570b7, 5b14f339 (also GUI rows: identical to v0.4.32), efd5533d, 3be27d0f, 9cb2159f, de022225 (stage 5a; full smoke = a4433e68),
13c7a972, 3e68c50e: no other change. e0bacc7e touches no crate (tools only): not swept. Full smokes run alongside a sweep slow
down by up to 50 % (the hang document 8 → 12 s, the knurl 6 → 8 s); back to back the greens are equal. Fuzz: 5121–5240 clean, one
new P2 BOOL-DECLINE ("a face's curves over more than a turn"); running v3cf9.sh (v0.4.32, 5241–5300), v3nf10.sh (9cb2159f
fallback off, 5301–5360).

**11-06 05:32:** the 05:00 list is in TICKETS (no new blocker; last checked on green 46f6caff). No 05:00 Release run yet. The
**next release is the first CI builds with GCC 15 at baseline x86-64** (core 2532af01). On it, check: the Linux binary on a stock 24.04
(release.yml checks GLIBCXX ≤ 3.4.33 too), the hang document's open time against a green's (both baseline now: P1 MESH-AVX2), the
Draft opens (tickets/draft-nondet/opens.py on vibe3), and the Release run's new CLI timing table in its job summary. Greens since
v0.4.32 (17 so far, through 46f6caff, incl. dx's compiled FeatureScript and bool's tolerance stages 2 / 3a / 3b): no change except
cli-draft-hang2 flipping (DRAFT-NONDETERMINISTIC now also on greens, 1 / 12 on 2532af01). Full CLI smoke on 2532af01, ca1d1b37 and
b1fcb30d = v0.4.32. Run timings back to back before calling one slower: vibe3 under the sweep plus the smoke moved the vase by 40 %
and the knurl by 2 s. New P2s: BOOL-DECLINE "a seam off a ruling", "a piece shorter than its vertices' distance". vibe3 loops:
v3cf8.sh (v0.4.32, 5121–5180), v3nf9.sh (2532af01 fallback off, 5181–5240).

**11-06 00:30: v0.4.32 (published 23:33 after the lead re-ran publish; tag 2d7411b38) checked: good, no new blocker.** Linux
files byte-identical to the smoked artifact, SHA256SUMS OK, 11 assets. CLI smoke = v0.4.31 (round trip, volume sweep, fixed
tickets, the user's cases incl. the Gyro), faster rows (vase shells 3.9 → 3.0 s etc.); **RELEASE-BUILD-FILLET-HANG verified**
(9 s on vibe3). GUI rows (vibe3 :63, qa-relgui432.sh) pixel-identical to v0.4.31. Title bar: all five menus open on the release
app (tickets/titlebar-menus-linux-v0432.png; About still greyed out there, its fix 8c65ff6a is after the cut). Memory (qa-mem432.sh on
vibe3): 508 peak 748 MB, 685 501 MB. Updater 0.4.31 → 0.4.32 (v0.4.31's helper, a fresh `noshape mcp` running): ends on 0.4.32,
g34 reopened; the mcp copy left on the deleted binary and no helper log (UPDATE-HELPER-LINUX-PARITY, noted). The app also showed
"Set up noshape" on that start (dismissed: Not now). Ticket documents on the release CLI = v0.4.31, except
cli-suppress-stall (SAVED-MIRROR-REF-CHANGE, known) and **cli-draft-hang2: DRAFT-NONDETERMINISTIC reproduced** (5 / 12 opens
on v0.4.32 on a loaded vibe3; exact recipe in the ticket for core). Fuzz: v0.4.31 seed 4895 timed out (4000 s) at step 100's
Mirror; replays on v0.4.32 / e6600518 / v0.4.31 ran to the end but took other paths (the session isn't repeatable under load):
not filed. Greens since: aa5ed3ea, 1a89a93a, 96880e21, e6600518: sweeps unchanged; 98d4e3e0 running. Loops: v3cf6.sh (v0.4.31,
4881–4940), v3nf7.sh (aa5ed3ea fallback off, 4941–5000); the next cf batch goes on v0.4.32 (bin/w-v32.sh). Next: the 04:30 list.

**11-05 23:30: v0.4.32 is not published. Its Release run 42118667359 (tag 2d7411b38) built, signed and checked on all three
OSs, but `publish`'s `gh release create` got HTTP 500 from api.github.com twice (attempt 1 at 23:21, attempt 2 at 23:25). No
draft or partial release was left; v0.4.31 is still Latest. GitHub status: all operational; the notes are 1.4 kB. The lead needs
to re-run the publish job.** Checked early on the run's Linux artifact (qa-scratch/rel/v432a): **P0 RELEASE-BUILD-FILLET-HANG
verified** (the document opens in 15 s, against no answer in 150 s through v0.4.31; green 96880e21 opens it in ~10 s). Also
verified: P3 ABOUT-DISABLED on green 96880e21 (vibe3 :65). Greens aa5ed3ea, 1a89a93a, 96880e21: sweeps unchanged; e6600518
(BLEND-RUST roll-over) is next. vibe3 loops: v3cf6.sh (v0.4.31, seeds 4881–4940), v3nf7.sh (aa5ed3ea fallback off, 4941–5000).
Once it is published: the full smoke, GUI rows, title bar and updater (with `noshape mcp` running), as listed at 18:41.

**11-05 18:41:** no 17:00 Release run yet; the 16:14 list stands (no new blocker). Greens since, swept on vibe3 (full smoke on
ae47fdff and 2e0ec154): 7e7fea7a, ae47fdff (face patterns stitched), de412157, f2b2dfd1 (countersink rims, ScopeRule 12), eb3c0e14
(exact torus / sphere circles), 38f9abc5, 2e0ec154 (one edge per seam split) — no change anywhere. At the next release: the
RELEASE-BUILD-FILLET-HANG row must show seconds (its fix da234fac is in every green since 14:47).

**11-05 14:48:** core's fix for P0 RELEASE-BUILD-FILLET-HANG is da234fac (OCCT patch 0022: BRepMesh's Delaunay frontier walk stops at the break hook and after 2 s on a face). Only a release build ever hung, so verify on the next release: the presmoke row "RELEASE-BUILD-FILLET-HANG open" must give seconds, not HANG; then mark the ticket.

**v0.4.31 (published 11:11, cut d84287a1 = b3889906: greens through 7bb99058, not 8cc1b766) smoked 11:33: good, no new
blocker.** Artifacts byte-identical, SHA256SUMS OK, 11 assets; CLI smoke = v0.4.30 (round trip, all fixed tickets, the user's
cases incl. the Gyro); the 44 ticket documents = 7bb99058; GUI rows pixel-identical to v0.4.30; title bar: all five menus open
(tickets/titlebar-menus-linux-v0431.png). **RELEASE-BUILD-FILLET-HANG still in the release** (the new smoke row: HANG, no answer in
120 s; dev builds 6 s). Updater v0.4.30 → v0.4.31 on vibe3, the first by the lead's new helper, with `noshape mcp` running: ends on
0.4.31, g34 reopened; the mcp copy left running on the old binary and no update-helper.log (filed P2 UPDATE-HELPER-LINUX-PARITY).
qa-scratch/rel/k keeps v0.4.30 / v0.4.31 only.

**11-05 10:51:** vibe3 ~/qa/rel pruned (25 → 4.4 GB: keep the greens in use, the last two release CLIs; prune with `noshape-????????` (8 chars) — `noshape-[0-9a-f]*` also matches noshape-cli-* (c is hex); prune again every few greens:
v3sweep.sh copies an ~800 MB binary per green). Fuzz loops now on green 2572d7d9 (~/qa/bin/v3nf5.sh 4561–4620, v3g5.sh 4621–4660) and
v0.4.30 (v3cf4.sh 4661–4720). Release-loop deaths so far, both filed: v0.4.30 seed 4539 (hang, RELEASE-BUILD-FILLET-HANG) and seed 4558
(not reproduced). Greens since 7bb99058 swept (8cc1b766: SAVED-MIRROR-REF-CHANGE; dedfb1ae, 302ca1a2, 4bd203ef, 2572d7d9: no change).

**11-05 09:42: disk (lead: the machine hit 100 %).** /root/qa-scratch cut from 47 GB to 6.3 GB: rel/k now holds only v0.4.30,
v0.4.29 and keep/x/y noshape-8cc1b766 / -a1ec7849 (the last two greens; the CRASH-2045 binary 0531f66e went, the ticket is verified);
the local updater home (retired; it runs on vibe3) and the vibe3 transfer bundle deleted; cli/ fuzz outputs deleted except
summaries, baselines and files TICKETS.md / this handoff cite (the hang4539 and crash3151 repro logs moved into their ticket folders).
**Rule from now on:** big fuzz / sweep output only on vibe3 (~/qa, 330 GB free); here keep at most the two newest release downloads
in rel/k (delete the older one after each release smoke) and the two newest green copies in keep/x/y.

**11-05 06:08:** no 05:00 Release run yet (the list, written 03:52 and extended 04:15, stands: no blocker). Greens checked since
(vibe3 sweeps; the full smoke on 769f4796, 1e046255, 86546441): 9ea6b56f, 769f4796, 672a3edb, d293a184, 1e046255, a3b4fbc4,
86546441 — no change anywhere. New P1 DRAFT-NONDETERMINISTIC (cli-draft-hang2 regenerates differently per open, v0.4.29 too):
the ticket-document comparisons may show that document flip — compare against the ticket, not a regression. At the next release:
the update is the first by the lead's new helper (v0.4.30's): vibe3 :64 with `noshape mcp` (pid 892613) running.

**v0.4.30 (published 02:21, cut def6f23c = green a1ec7849, includes the lead's 8b5fcd9c update helper: a failed install starts
the old app with the reason, every OS; on Windows other copies closed first)** 02:26: artifacts byte-identical, SHA256SUMS OK, 11
assets. Updater v0.4.29 → v0.4.30 on vibe3 with an mcp copy running (still v0.4.29's helper): staged 02:23:37, Restart → 0.4.30,
g34 reopened; the mcp copy kept running. **For the next release (v0.4.30's helper):** a fresh `noshape mcp` from the 0.4.30 install
is running beside the app (pid 892613); check the update ends on the new version and what the new helper does / logs with it.
Smoke, ticket documents and GUI rows of v0.4.30 running on vibe3 (cli/relsmoke-v0430.out, tixvol-v30.out, relgui-v0430.out).

**11-05 00:44:** vibe3 fuzz so far 0 deaths: CLI 120 seeds fallback-off / 140 on (greens f3010615, 87ea26b5; v0.4.26), GUI 141
seeds (fz5101–5241, green f3010615). Now: CLI ~/qa/bin/v3nf3.sh (a1ec7849, 4241–4300), v3g3.sh (4301–4340), v3cf2.sh (v0.4.29,
4341–4400); GUI fuzz on a1ec7849 (~/qa/noshape-green-new → it; repoint it per green). The watch also stops on GUIFUZZ (dead GUI
seeds on vibe3 above qa-scratch/watch-gui.base). Greens since v0.4.29 checked on vibe3 (sweeps): afa47c8c, 15afff85, a1ec7849.

**v0.4.29 (published 23:14, cut b71b0324 = 6c3decf4, the Gyro fix; Release run 41923108124 green) 23:19:** artifacts
byte-identical to the run's, SHA256SUMS OK. **Updater with `noshape mcp` running (Linux, vibe3; v0.4.28's helper, before the
lead's fix):** fetched 23:18:05 (~4 min after publish), staged; Restart → the app 0.4.29 (new pid), g34 reopened — the update
works with the mcp copy open; the mcp copy (pid 363405) kept running on the old binary (/proc/…/exe "(deleted)"): its client
stays on 0.4.28 until it reconnects; no update-helper.log (old helper). Once the lead's helper ships: on the update after it,
check the mcp copy is closed and the log names it, on Linux too (same-app rule). **Done 23:31: good, no blocker** — CLI smoke on
vibe3 (round trip, volume sweep = v0.4.28, all fixed tickets, the user's cases incl. the Gyro matrices: only the picked body
changes), the 44 ticket documents = 6c3decf4, GUI rows pixel-identical to v0.4.28 (vibe3 :63), title bar on the Linux release
app all five menus open (tickets/titlebar-menus-linux-v0429.png).

**11-04 23:05: new release check (lead: the user's Windows update bug).** Update from the previous release with a
`noshape mcp` running from the install folder must end on the new version, the log saying what the helper closed. Windows:
qa can't run it (request to the lead: check_update.py --with-mcp in the Release Check job). Linux (vibe3): the updater app
(~/qa/updhome, Xvfb :64, now 0.4.28) has `noshape mcp` running beside it from the same install (pid in `pgrep -af updhome`,
`sleep infinity |` holds its stdin); at the next release check: the app ends on the new version, what became of the mcp copy,
and ~/qa/updhome/.config/noshape/updates/update-helper.log (once the lead's helper ships, it takes effect one update later).

**11-04 23:04:** **SPLIT-FACE-SAME-ID (the user's Gyro) verified on 6c3decf4** (both matrices: only the picked body changes; the
outer ring's chamfer still fails at its Y-Ribs rim, noted for core). The whole CLI smoke can run on vibe3 now:
`ssh vibe3 'cd ~/qa; bash bin/qa-presmoke.sh /home/ngyekta/qa/bin/w-<sha>.sh g<sha>-p v0427'` (qa-presmoke.sh copied there with
paths rewritten; copy it again after editing the local one); the round trip's source moved from /tmp/qa-rt/src.noshape to
qa-scratch/docs/rt-src.noshape (bin/roundtrip_qa.py). Green ca3a5eab (core's profile-order / Extrude-cap fix): everything = before.

**11-04 20:44:** **Xvfb :110, :131 and :149 are gone locally** (with the updater app on :149): qa's GUI checks now run on vibe3
under qa's own Xvfb displays — :61 the GUI fuzz, :63 the release GUI rows (vibe3 ~/qa/bin/qa-relgui<NNN>.sh: the local script
with paths rewritten, :63, no fuzz-pause lines), :64 the updater app (vibe3 ~/qa/updhome, HOME=that; it took v0.4.27 → v0.4.28:
found / verified / staged on start, Restart → 0.4.28, g34 reopened; qa-scratch/upd428-0/-1.png), :65 one-off app checks.
**v0.4.28** (published 19:56, cut 71bc7202 = main 68f3378a: greens through 771c24c0 + 634c8ca6) so far: artifacts byte-identical,
SHA256SUMS OK; CLI smoke = v0.4.27 (round trip, volume sweep, all fixed tickets, the user's cases); updater works; **done 20:52:
good, no blocker** — the 44 ticket documents = v0.4.27; GUI rows (vibe3 :63) all pixel-identical to v0.4.26 / r424 (after copying
cylmirerr / cylpaterr1 / loftmir-loft to vibe3); memory 508 peak 755 MB, 685 470 MB; title bar on the Linux release app: start
window ? Help ▾ (now with Keyboard shortcuts) and account menu, a document's ☰ / Help ▾ / bell all open
(tickets/titlebar-menus-linux-v0428.png; on vibe3 the account is "ngyekta", so ? Help ▾ sits at x 1258, not 1287).
**New user's case (lead, P0): the Gyro.** P0 SPLIT-FACE-SAME-ID filed: one Split across several bodies gives their cut faces one id.
Repro + matrix: bin/splitface_matrix.py (chamfer / fillet / shell / Move face / delete face on one body's cut face; Gyro and the
generic tickets/gyro/qa-3box.noshape), tickets/gyro/chamfer1.py; both in qa-presmoke.sh now. Verify when core's fix lands: only
the picked body may change, and every op Ok or failing for its own reason.

**v0.4.27 (published 18:26, cut 7f0a43a2 = v0.4.26 + lead da79fadca: .gitattributes keeps std sources LF on a Windows
checkout — a Windows-only patch, not on main) smoked 18:27–18:42: good, = v0.4.26.** Artifacts byte-identical to the Release run's
(41876313694, all checks green), SHA256SUMS OK, 11 assets; CLI / app "0.4.27"; round trip, volume sweep, fixed tickets (incl.
the rebuilt SM-CLOSED-BUTT and RUST-MIRROR-NEGATIVE), the user's cases and the 44 ticket documents all = v0.4.26. **Updater
v0.4.26 → v0.4.27 works** (fetched 18:30:33, ~4 min after publish; Restart → 0.4.27, g34 reopened; upd427-0/-1.png). GUI rows
not rerun (no code change on Linux).

**11-04 17:59: fuzz and sweeps moved to vibe3 (lead: this machine at load 19–24; keep local runs to quick checks).**
vibe3 (8 cores, user ngyekta, ~/qa = a copy of qa-scratch's bin / tickets / docs / smdocs / cf / fz documents with paths
rewritten; binaries in ~/qa/rel; wrappers ~/qa/bin/w-<sha>.sh with `ulimit -v`, no systemd-run there). Running: CLI loops
~/qa/bin/v3nf.sh (green f3010615, fallback off, 3981–4040), v3g.sh (4041–4080), v3cf.sh (v0.4.26 release CLI, 4081–4140),
summaries ~/qa/cli/{nf,cf}loop.summary; GUI fuzz ~/qa/bin/fzloop.sh :61 (its own Xvfb :61, llvmpipe; one display only,
vibe3 is shared: bool's replays run there too). Per-green sweeps: `bin/v3sweep.sh [sha]` then `bin/v3get.sh <sha>` (results
copied to qa-scratch/cli). The watch (bin/qa-watch.sh, from bin now) pulls vibe3's summaries every minute into
cli/v3-{nf,cf}.summary; baselines qa-scratch/watch-{nf,cf}.base, `bin/qa-watch-ack.sh` after reviewing. Local GUI fuzz loops on
:110 / :131 stopped (they were the load and the Xvfb CPU); the updater app on :149 stays. A new green loop on vibe3: copy the
green there (v3sweep.sh does), write v3nf/v3g with the new sha and seeds, `touch ~/qa/loop.stop` stops the CLI loops.

**v0.4.26 (published 16:34, cut 5b449900 = 477c41683 + bump; Release run 41852299915, "Check macOS arm64" cancelled at
16:10 yet published) smoked 16:35–17:00: good, no blocker.** Artifacts: the published Linux tarball, CLI tarball and .deb are
byte-identical to the run's linux-x86_64 artifact; SHA256SUMS OK; 11 assets. CLI / app as CLI "0.4.26"; round trip 67643.716875
/ 18; volume sweep = v0.4.25; the 44 ticket documents = green 5f0c5d10; fixed tickets hold (RUST-SHELL-2AFC, CRASH-957, wf-block,
cli-shell-gpf, slow1151 1.3 s, CRASH-3151 / 3388 documents open); the user's cases pass (knurl CP12 9.5 s 11598.041; vase;
split-and-chamfer; Y Ribs). **Updater v0.4.25 → v0.4.26 works** (fetched 16:35:24, ~1 min after publish; Restart → 0.4.26, g34
reopened; upd426-0/-1.png). **Title bar (platform rule), Linux release app: the start window's ? Help ▾ and account menu, a
document's ☰ / Help ▾ / bell all open** (tickets/titlebar-menus-linux-v0426.png); Windows: the Release run's Windows check
passed but clicks no GUI — qa still can't check it (workflow requested). Memory: 508 peak 780 MB, 685 499 MB.
**/tmp was pruned (files older than ~22 h) at some point on 11-04**: qa's smoke / volume / status scripts and the halfmir2
documents were gone. Rebuilt in qa-scratch/bin (qa-vols.py, qa-fstat.py, qa-tixvol.sh, qa-fget.py, qa-presmoke.sh,
qa-relsmoke.sh, qa-cliwrap-mem.sh; /tmp links), halfmir2 docs in qa-scratch/docs/hm2-{a,b,c}.noshape (bin/mirsetgui.sh updated).
SM-CLOSED-BUTT's and RUST-MIRROR-NEGATIVE's checks rebuilt as bin/qa-smbutt.py and bin/qa-mir972.py (Top plane), back in
qa-presmoke.sh; on v0.4.25 and v0.4.26 they give the old values exactly (8535.161626 / 8601.815265 / 8601.815679, 23 faces;
341072.9043 / 86): both hold on v0.4.26. GUI rows with the new halfmir2 docs: all pixel-identical to v0.4.25 (cli/relgui-v0426b.out).

**v0.4.25 (published 05:49, cut d9fb8f44 = 38d75390 + bump, contains greens through ad60edf9; Release run 41775622951)
smoked 05:51–06:11: good, no new blocker.** Artifacts: the published Linux tarball, CLI tarball and .deb are
byte-identical to the run's linux-x86_64 artifact; SHA256SUMS OK; 11 assets. CLI / app as CLI "0.4.25"; round trip 67643.716875
/ 18 (= v0.4.24); volume sweep = v0.4.24; the 44 ticket documents = green 56a0f49b (the 05:00 list's); fixed tickets hold;
the user's cases pass (knurl CP12 9.3 s 11598.041; vase 47331.776 / 58694.861 / 63464.509; split-and-chamfer; Y Ribs). App rows
pixel-identical to v0.4.24. Open P0s CRASH-3151 (open dies 3 / 3) and CRASH-3388 (1 of 2 opens dies) as on v0.4.24.
**Updater: v0.4.24 → v0.4.25 works**: fetched 05:53:54 (~5 min after publish), staged 05:53:58, the notice now a toast at the
bottom ("Updated — restart to finish", Restart, What's new); Restart → 0.4.25, g34 reopened (qa-scratch/upd425-0.png, -1.png).
Memory: seed 508 peak 771 MB (v0.4.24 652; at the same steps ~120 MB higher), 685 495 MB; the session took 459 s vs 168 s but
under the smoke's load. A/B back to back (cli/memab.txt): v0.4.24 158 s / 647 MB twice, v0.4.25 494 s / 770 MB — but the
two sessions run the same ops but v0.4.25's body at step 14 differs by 0.0006 mm³, on which OCCT's failing Shell takes 10 s
(0.4 s on v0.4.24's body, on either build: SHELL-SLOW note, tickets/shellslow508), so it's seed 508's path, not the build: over many
seeds (qa 06:30) v0.4.24 mean session 101 / 185 s, greens = v0.4.25's code 94–114 s, mean Shell op 1.6–2.7 s alike.
Saved ticket documents open in the same time on both (8–35 s). No speed or memory regression in v0.4.25.

**v0.4.24 (published 18:19, cut 0c383064 = 45c8921d + lead's secondary-z test fix; Release run 41682389383) smoked
18:22–18:39: good, no blocker.** Artifacts: the published Linux tarball, CLI tarball and .deb are byte-identical to the
run's linux-x86_64 artifact; SHA256SUMS OK; 11 assets. CLI / app as CLI "0.4.24"; round trip Parasolid / ACIS / STEP /
IGES / JT / Rhino 67643.716875 / 18 (= v0.4.23); volume sweep = v0.4.23; the 44 ticket documents = green 19c09884 (the
16:30 list's); fixed tickets hold (SM-CLOSED-BUTT, RUST-MIRROR-NEGATIVE, CRASH-957, wf-block, cli-shell-gpf, slow1151
1.5 s). The user's cases: knurl Ø25 × 25 CP12 Ok 9.8 s 11598.041; vase loft 3 faces, Shells 47331.776 / 58694.861 /
63464.509; split-and-chamfer 4 parts; Y Ribs Ok. App rows pixel-identical to v0.4.23 except loftmir-spline's mass
properties (8471.586 → 8474.952 mm³): Extrude 1's fit spline is shaped by skasm's centripetal splines (d47ef2763, live
1777), same with the Rust Boolean on or off — expected; bin/mirsetgui.sh's p0 reference is now gm-p0x-r424.png. Memory:
seed 508 peak 652 MB, 685 611 MB. **Updater: v0.4.23 → v0.4.24 works**: the app on :149 fetched the feed 18:21:28 (2 min
after publish), staged 18:21:36, "Updated — restart to finish"; Restart → `noshape --version` 0.4.24, g34 reopened
(qa-scratch/upd424-0.png, upd424-1.png). Not in it: 51469a47 (surface Extrude), d55587a0 (knurls), 2ac2afb7 (Feature
pattern faces as one), d0526d18 (Slot selection) — all checked on greens.

**v0.4.23 (published 10:49, cut d609ce58 = bdbba238 + bump; Release run 41614276445) smoked 11:10: good, no blocker.**
Artifacts: the published Linux tarball, CLI tarball and .deb are byte-identical to the run's linux-x86_64 artifact;
SHA256SUMS OK. CLI / app as CLI "0.4.23"; round trip Parasolid / ACIS / STEP / IGES / JT / Rhino 67643.716875 / 18 (=
v0.4.22); volume sweep and the 44 ticket documents = v0.4.22 except cli-shell-gpf's Shell 3 and cli-shell-hang-pre's
Shell 5, which build now (core's SHELL-HANG-5 work, expected); cli-suppress-segv 23 parts Rust on / off (= v0.4.22 and
greens); CRASH-2045's saved document 4 / 4 fine (3fcc69d8 is in; the fuzz session still crashes on that code, ticket open);
fixed tickets hold (SM-CLOSED-BUTT, RUST-MIRROR-NEGATIVE, CRASH-957, wf-block, slow1151 1.5 s). The user's cases: knurl
Ø25 × 25 CP12 Ok 9.7 s 11598.041; vase loft 3 faces, Shells 47331.776 / 58694.861 / 63464.509; split-and-chamfer one
part; Y Ribs Ok. App rows (mirror set, P0 repros, mirror-blind-hole, smA-15, g34, c14) pixel-identical to v0.4.21.
Memory: seed 508 peak 652 MB, 685 595 MB. **Updater: v0.4.22 → v0.4.23 works**: the installed app on :149 fetched the
feed at 10:50:32 (1.5 min after publish), staged it at 10:50:39, the navbar showed "Updated — restart to finish",
Restart → `noshape --version` 0.4.23 and g34 reopened (qa-scratch/upd423-0c.png, upd423-1.png). In it: BLEND-TOL fix,
VAR-AUTOCOMPLETE-ENTER's psui fixes, CRASH-2045's saved-document fix; not in it: the later sketch undo, feature-row,
variable-focus fixes (after bdbba238). Release fuzz on v0.4.23 running (/tmp/qa-cfloop69.sh, seeds 2481–2540).

**11-04 03:14:** 05:00 list written (no new blocker; CRASH-3151 open, in v0.4.24). Loops: green 56a0f49b
/tmp/qa-nfloop34.sh (3241–3300), /tmp/qa-gfloop17.sh (3301–3340); v0.4.24 /tmp/qa-cfloop73.sh (3341–3400). keep/x/y:
noshape-56a0f49b, -0531f66e. At publish: /tmp/qa-relsmoke.sh 0.4.25 v0424, /tmp/qa-relgui425.sh, /tmp/qa-mem425.sh (made),
artifact cmp, the updater on :149 (v0.4.24), tixvol on the release CLI, tickets/crash3151/open.py on it.

**11-04 02:17:** new **P0 CRASH-3151** (core): fuzz seed 3151's saved document aborts the CLI / app on open
(OCCT fillet → TopOpeBRepBuild, heap corrupt) in v0.4.24 and main, not v0.4.23 (its features fail before) — list it in
the 04:30 list as open, in v0.4.24 already. Repro tickets/crash3151/open.py. The watch's fuzz baselines now persist
(/tmp/qa-watch-n0, -m0; after reviewing new summary lines run /tmp/qa-watch-ack.sh) — restarts used to hide a death.
REGEN-SPEED's third undo verified cached on dc680be5 (/tmp/qa-undo3.sh; app with NOSHAPE_CONFIG_DIR=qa-scratch/cfg-u3,
since the shared config's left_panel_width.txt is 1240). Greens 2136ac52 / 0e9162ad / 685a79ce: no change in the sweeps.

**11-04 00:04: night state.** Greens since 21:20 checked (dx's cf corpus 12 documents, volume sweep = v0.4.23, the 44
ticket documents): d70c9eb2 (kernel tight box), 84a01921 (bool point-in-face speed, opBoolean localizedInFaces), bfc130c8
(fillet groups rounded alone), 2b5807f7 (tori / spheres one surface) — no change. Interaction suite **124/136** on 9cb98b67
(SCORE.md; the 12 left all owned). Fuzz, 0 deaths: v0.4.24 115 seeds (/tmp/qa-cfloop72.sh running, to 3140), eed2bdc8 60
fallback-off, 444855b1 40. Now: green d347d276 /tmp/qa-nfloop33.sh (3141–3200), /tmp/qa-gfloop16.sh (3201–3240); keep/x/y
noshape-d347d276, -2b5807f7, -0531f66e (CRASH-2045). Next: the 04:30 list for the 05:00 cut (check on the newest green:
/tmp/qa-presmoke.sh <wrapper> g<sha> v0424 + tixvol), then the 05:00 release checks (/tmp/qa-relsmoke.sh 0.4.25 v0424; make
qa-relgui425 / qa-mem425 by sed from the 424 ones; the updater on :149 now runs v0.4.24).

**11-03 17:06: waiting for the 17:00 cut (no Release run yet).** 16:30 list: no blocker (checked 19c09884, then
51469a47: volume sweep = v0.4.23, 44 ticket documents = 19c09884; a6c9ad94's std-text batch 3 flips no status on the four
status documents; d55587a0's knurl change: CP12 / CP20 results unchanged, times are machine load (load ≈ 50), not the build).
SKETCH-TOOL-PICK-SELECTION verified d0526d18 (Extend's recording stale; skasm asked live to re-record). At publish:
`bash /tmp/qa-relsmoke.sh 0.4.24 v0423`, /tmp/qa-relgui424.sh, /tmp/qa-mem424.sh (both made), the updater app on :149
(running v0.4.23, PID 2908495). Loops on 19c09884 (2541–2640, 100 seeds) and v0.4.23 (2641–2700): 0 deaths. Now:
v0.4.24 /tmp/qa-cfloop72.sh (3081–3140; 2761–2820 done, 0 deaths); green 444855b1 /tmp/qa-gfloop15.sh (2981–3020); eed2bdc8 /tmp/qa-nfloop32.sh
(3021–3080, fallback off). Done, 0 deaths: 1fda3bc9 2821–2920, c4d5d8af 2921–2980. keep/x/y: noshape-444855b1, -eed2bdc8,
-0531f66e (CRASH-2045). Greens since the cut checked (volume sweep = v0.4.23, the 44 ticket documents): 2ac2afb7 (five
fuzz documents ≤ 1e-6), e9422c1c, c7054fca (vase same), 6d4e3706, eed2bdc8 — no change; knurls same on b3d2e7f0.
Interaction suite 117/128 on ece6c4c8 (SCORE.md). FS-FEATURE-LIST-NONDETERMINISTIC: id order, repro pair in
qa-scratch/tickets/fs-flist.

## Session 7 (qa, pinned account, from 11-02 22:40; greens bc7d7e9f → 6b4704f2)

- **11-03 08:14:** no release yet. Verified since 07:40: SKETCH-UNDO-REDO-STATE (aeef5eab, = live's recording;
  qa's own earlier live reading was wrong, corrected in the ticket), FEATURE-ROW-ENTER-EDITS (aeef5eab). New: P3
  NEW-DIALOG-UNDO-STEP; DIALOG-SWITCH-DISCARDS-NEW confirmed by live's recording. Interaction suite on 7d35f2cb against
  live's 184 recordings: 101/184 (qa-scratch/uip-score3.log); live has since cleared /root/parity/ui/live to re-record
  (4 files at 08:10), so rerun the full compare this evening for SCORE.md. **Prefer live's runner recordings over
  qa's own CDP probes** for UI state (twice tonight a CDP probe misread live). Loops on green 0f6f4d1e:
  /tmp/qa-nfloop28.sh (2381–2440), /tmp/qa-gfloop12.sh (2441–2480).
- **11-03 07:38:** still no 05:00 release (Release workflow idle since v0.4.22). CRASH-2045 repro binary is
  **qa-scratch/rel/k/keep/x/y/noshape-0531f66e** (don't delete: later greens' seed-2045 sessions diverge after core's
  imprint change, so only that binary replays the crash; wrapper tickets/crash2045/wrap-0531f66e.sh). Scenarios: 255 in
  tests/ui-parity (bin/mkscen.py → bin/uipsync.sh). Loops on green 0531f66e: /tmp/qa-nfloop27.sh (2281–2340),
  /tmp/qa-gfloop11.sh (2341–2380); v0.4.22 /tmp/qa-cfloop68.sh (2241–2280).
- **11-03 06:50:** **no release cut yet** (none at 05:00; `gh run list -R yekta/noshape -w Release`); when it comes: the
  artifact checks, `bash /tmp/qa-relsmoke.sh 0.4.23 v0422`, /tmp/qa-relgui423.sh (made), /tmp/qa-mem423.sh (made), the
  updater on :149. Since 04:15: BLEND-TOL-REGEN-CHANGES fixed by core 08632c09, verified on 0531f66e; CRASH-2045: core's
  3fcc69d8 fixes the saved-document repro, but the seed-2045 fuzz session still dies 5 in 10 (gdb: inside malloc /
  dropping a cached body; tickets/crash2045/gdb-3fcc-*.txt); SKETCH-UNDO-REDO-STATE verified (24d2ebc7). SCORE.md: dx
  wrote the first row (models 4/11, features 51/78); qa added scenarios 71/112 (be4a7caa). The watch now fires GREEN only
  for core / bool / psui / skasm commits that aren't handoffs, T2 or ticket notes (dx's translator commits don't change
  what qa tests). Copies: green/p noshape-0531f66e, -1f446b18; keep/x/y noshape-3fcc69d8 (CRASH-2045 traces).
- **11-03 04:15:** 05:00 list written (no blocker). Found since 02:00: **P0 CRASH-2045** (a 43-feature fuzz document
  crashes the CLI / app on regeneration 2–5 runs in 5, Rust Boolean on; in v0.4.18–v0.4.22 too; gdb: a later fillet's
  input shape already corrupt; repro tickets/crash2045/del1.py), **P1 BLEND-TOL-REGEN-CHANGES** (core eca0da09: fuzz
  documents' chamfers / sketches now fail), SKETCH-UNDO-REDO-STATE reopened (Undo enabled on entering), verified
  EYE-CLICK-SELECTS-ROW / FEATURE-RCLICK-WITH-SELECTION. The watch now also stops on NFFUZZ (deaths in
  cli/nfloop.summary; it missed seed 2045 before). Interaction suite on green db0aedd0 against live's 82 recordings:
  **37/82 scenarios, 254/453 states** (qa-scratch/uip-score1.log) — psui reports 47/72 on its own later run. 225
  scenarios in tests/ui-parity. Next: the 05:00 Release run's artifact (cli-suppress-segv 22 parts, seeds 1222 / 1250
  Rust off), relsmoke at publish (`bash /tmp/qa-relsmoke.sh 0.4.23 v0422`), GUI rows (sed /tmp/qa-relgui421.sh), memory,
  the updater on :149; then SCORE.md's first line in the evening.
- **11-03 01:54 state:** greens move fast (dx / skasm / psui); green copies now noshape-69b1816c and noshape-bad1de8e
  (**keep a copy until the fuzz batches that used it are evaluated**: CRASH-1837-ONCE's binary was deleted too early).
  Loops: /tmp/qa-nfloop24.sh (bad1de8e, 2041–2080), /tmp/qa-gfloop9.sh (69b1816c, 2001–2040), /tmp/qa-cfloop67.sh (v0.4.22,
  1901–1960), /tmp/qa-memg.sh (seeds 508 / 685 RSS on 69b1816c → cli/rss*-g69b1816c.txt). Interaction suite: 185
  scenarios; ours vs live's 29 recordings (/root/parity/ui/live) on green 69b1816c: **19/29 scenarios, 116/130 states**
  (qa-scratch/uip-69b.log; `tools/ui-parity/run.py --app <green> --display :110 --out <dir> --live /root/parity/ui/live`,
  pause :110's fuzz first; ~1 in 15 launches panics connecting to X: rerun those). From it: P3 EYE-CLICK-SELECTS-ROW,
  P2 UIP-DRIVER-GAPS (driver targets / state fields for psui). Also filed tonight: P1 DIALOG-SWITCH-DISCARDS-NEW, P2
  VARIABLE-EDIT-FOCUS, P2 FEATURE-RCLICK-WITH-SELECTION, P2 SKETCH-UNDO-REDO-STATE, P3 FEATURE-ROW-ENTER-EDITS
  (unconfirmed), P2 CRASH-1837-ONCE, P2 PARITY-MODELS-DAILY-RUN (dx), 2 BOOL-DECLINE reasons. SCORE.md first line due
  11-03 evening (models from dx's report.json; see Requests to the lead).
- **11-03 00:37:** scenarios are in the repo (tests/ui-parity/, format in its README, agreed by psui / live / qa):
  151. Add them in qa-scratch/bin/mkscen.py, run it (writes qa-scratch/ui-parity/), then **`cp -n`** the new files into
  tests/ui-parity/ (others may edit the repo copies; never clobber). Live CDP caveat: key presses after clicking a
  feature row may not reach live's list (ArrowUp didn't move the bar): read back that each live action took effect;
  ROLLBACK-BAR-UNDO-STEP was withdrawn for that (live's bar move is an undo step too), FEATURE-ROW-ENTER-EDITS is
  unconfirmed (REQUESTS asks for a real-keyboard check). Pre-smoke of the release CLI part on green 107649d9
  (/tmp/qa-presmoke.sh <cli> <tag> <prev>): = v0.4.22 but cli-shell-gpf's Shell 3 (explained); user cases pass.
  psui's VAR-AUTOCOMPLETE-ENTER fix d5201a3f not yet in a green at 00:37: verify it with
  new-variable-then-use-at-once (Variable tool, then edit Extrude 1 at once, #wall + Enter).
- **11-02 23:54 — focus gotcha (cost one wrong ticket note):** under Xvfb (no WM) the app window has no X focus
  after xdotool clicks; then number fields put the caret at the click instead of selecting all and no caret / selection
  is drawn. **Before any UI-behaviour check: `bin/app.sh <binary> <doc> <tag>` then `bin/appfocus.sh <tag>`** (kill with
  `bin/app.sh kill <tag>`; never `pkill -f` / `pgrep -f … | kill` with a pattern in your own command line: it kills the
  shell, exit 144). VAR-AUTOCOMPLETE-ENTER does NOT reproduce on Linux focused (green and v0.4.22): macOS-only, ticket
  says so. Live checks are cheap from qa's own tab: `cd /root/live-pw; node rqa.mjs <script>` attaches in ~12 s;
  helpers in qa-scratch/livek/lib.js (pos / undo / act / dlg / rows / menu / clickRow / dblRow / depth), Part Studio
  "qa parity vars" (element 28fa1edaa4c58a87bbcc71d1 in "noshape mm test"; REST builder livek/vars.js via kern/nrun.mjs).
  Filed from live checks: P2 ROLLBACK-BAR-UNDO-STEP, P2 FEATURE-RCLICK-WITH-SELECTION, P2 SKETCH-UNDO-REDO-STATE, P3
  FEATURE-ROW-ENTER-EDITS. Scenarios: 113 (bin/mkscen.py). Loops now on green e18f898a: /tmp/qa-nfloop21.sh (1801–1820),
  /tmp/qa-gfloop7.sh (1821–1840); v22 release /tmp/qa-cfloop66.sh (1781–1800).
- **11-02 23:25 state.** Watch re-armed (`bash /tmp/qa-watch.sh`, run_in_background; it now also stops on **GUIFUZZ** — a
  fz*-result.txt with DIED / NOAPP). **The GUI fuzz on :110 / :131 had run with no app since 11-01 11:05**: the
  noshape-green-new / -cur symlinks pointed at a deleted green copy and fuzz.py printed "alive" anyway. Fixed: fuzz.py
  prints NOAPP when no pid, and **every time a green copy is made or deleted, re-point both symlinks**
  (`ln -sfn rel/k/green/p/noshape-<sha> noshape-green-new` and `-cur`). Green copies: noshape-bc7d7e9f (nfloop20 /
  gfloop6 use it via /tmp/qa-wrapgw.sh), noshape-6b4704f2 (the symlinks; /tmp/qa-w-6b4.sh is a quiet CLI wrapper).
  Detached: /tmp/qa-nfloop20.sh (fallback off, 1761–1780), /tmp/qa-gfloop6.sh (1741–1760), /tmp/qa-cfloop65.sh (v22,
  1661–1680). Pause :110's GUI fuzz with `touch /tmp/qa-fz-pause-110` (wait for "idle" in /tmp/qa-fz-state-110) before
  using :110; my own app runs use HOME=/tmp/qa-home3 (default panel widths; the shared HOME's left_panel_width.txt is
  moved by the fuzz).
- **New standing work (lead 23:35, docs/PARITY-SUITES.md):** (1) interaction scenarios, **69 drafted** in
  /root/qa-scratch/ui-parity/ (format README-draft.md, starts.json; generator qa-scratch/bin/mkscen.py — add scenarios
  there and re-run it); move them to tests/ui-parity/ once psui / live write its README; target 100 by 11-05, 300 by
  11-09; every UI difference found becomes a scenario as well as a ticket. (2) docs/parity/SCORE.md, one line per day
  from **11-03 evening** (models from dx's T2 parity_models, scenarios from psui's runner, five biggest causes).
  (3) VAR-AUTOCOMPLETE-ENTER reproduced: the autocomplete works, but a first click / Tab into a number field doesn't
  select all (live does), so `#wall` lands inside the old value (ticket updated, tickets/varac/).
- Verified tonight: COMPOSITE-LATER-FEATURE, LOFT-ONE-FACE, FILL-G1-DOME (bin/fillg1.py), RUST-MIRROR-ZERO-SOLID;
  ROW-TOOLTIP-WIDE-PANEL not reproduced. Still open: RUST-MIRROR-SPLIT-FACES (8 vs 5 faces). App rows (mirror set, P0
  repros, sheet metal, c14) on bc7d7e9f = v0.4.21. Live request qa 23:10: sketch-mode Undo / Redo state (ours: both
  enabled on entering a sketch).
- Next: 04:30 blocker list (nothing blocks so far), then the 05:00 release steps from Session 6's handover below
  (artifact check, relsmoke, updater on :149); more scenarios; SCORE.md first line 11-03 evening.

## Session 6 (qa, another account, from 10-28 16:45; greens 78958d0f → 5267fdaf → 87ddb793 → b184b401 → 4994be03 → 4b9d7eaf → b8f46ab6 → e66f8a83 → 989f756b → e4cccdff → 70eb094c → 59c8c51e → 58d89104)

- **11-02 22:27 update — HANDOVER to the next qa session (account move).**
  - **Keep running, do not kill:** the in-app updater test. Xvfb **:149** (PID 257912); the installed app (now **v0.4.22**, updated by itself from v0.4.21 at 20:56–20:59, see TICKETS) runs as PID **1965288** `/root/qa-scratch/updhome/.local/bin/noshape --reopen …/updates/reopen.json` with g34 open; HOME for it is `/root/qa-scratch/updhome`; feed cache `updhome/.config/noshape/updates/feed.json`. **After the 05:00 release (v0.4.23)**: within ~5 min the feed shows the new tag, `updates/staged-<ver>` appears and the navbar shows "Updated — restart to finish"; screenshot (`DISPLAY=:149 import -window root …`, crop 1440x60+80+45 to see the banner), click Restart (`DISPLAY=:149 xdotool mousemove 902 69 click 1`), then `updhome/.local/bin/noshape --version` must print the new version and a new `--reopen` process must show g34. Record it under the 05:00 list in TICKETS.
  - **Background watch:** `bash /tmp/qa-watch.sh` with run_in_background (timeout 6000000); edit `/tmp/qa-watch2.sh` and `cp` it over, never edit the running file. It stops on GREEN <sha> (non-qa commits), CLIFUZZ (a new DIED / END≠0 in cli/cfloop.summary), STUCK (a fuzz log idle > 5 min, newest per seed, not in /tmp/qa-watch-ignore) or RELEASE <tag>; re-arm it every time it ends. One copy running at the hand-over: PID 2849766.
  - **Detached jobs (setsid; logs in /root/qa-scratch/cli/):** /tmp/qa-nfloop18.sh (PID 2854248, NOSHAPE_BOOL_FALLBACK=0, seeds 1681–1700 on green 715ad5ea, summary lines in cli/nfloop.summary, logs clifuzz-<seed>-nf715ad5ea.log with `DECLINE` lines); /tmp/qa-gfloop5.sh (PID 2854249, fallback on, seeds 1701–1720 on green 715ad5ea → cli/cfloop.summary `(g715ad5ea)`); /tmp/qa-cfloop65.sh (PID 2854251, v0.4.22 release CLI via /tmp/qa-cliwrap22.sh, seeds 1661–1680 → cli/cfloop.summary `(v22)`); volume sweep of green 715ad5ea (PID 3006074, result cli/volsweep-diff-715ad5ea.txt, diff against cli/volsweep-ge1aeda82.out; expected only cli-delete-crash / cli-fillet-segv as known, anything else is new).
  - **When a batch ends:** fallback-off → `python3 bin/nfagg.py "cli/clifuzz-1[6-7][0-9][0-9]-nf<green>.log"` and file only reasons not yet in TICKETS as `- [ ] P2 BOOL-DECLINE "<reason>" (bool): … first fuzz seed S step N (op)` (the python snippets in this session's commits); a death anywhere → classify stderr (cli/stderr-<NSTAG>.log), A/B on green / release with NOSHAPE_BOOL_RUST=0 / v0.4.18 (/tmp/qa-seedab.tpl, SEEDX → seed), gdb on a green (/tmp/qa-wrapgdba.sh passes SIGSEGV, stops on abort) and file. Periodically `bin/nfrecheck.py docs/TICKETS.md <tag>` (NSCLI = a green wrapper) to mark fixed decline reasons verified (GONE lines).
  - **Next items in order:** (1) **04:30 blocker list** for the 05:00 release at the top of docs/TICKETS.md ("## Release blockers for the 2026-11-03 05:00 release (qa list HH:MM …)", `date -u` for times). **cut-release.sh refuses to tag while that section's first 6 lines contain the word HOLD in capitals** — write it only to block, in lower case otherwise. Nothing qa knows blocks right now: no open P0; open P1/P2 for others: RUST-SHELL-DC-DELTA (P2 bool), KNURL-63X17-SLOW (P2), IGES-IMPORT-NAME-SOLID (P3 dx), RUST-SHELL-2AFC's Shell 6 failing with Rust off too (asked core whether live fails it). (2) the moment the 05:00 Release run's linux-x86_64 artifact exists (`gh run list -R yekta/noshape -w Release`; `gh run download <id> -n linux-x86_64`), run tickets/cli-suppress-segv.noshape (must list 22 parts) and seeds 1222 / 1250 with NOSHAPE_BOOL_RUST=0 on it; (3) at publish: `bash /tmp/qa-relsmoke.sh <ver> v0422` (CLI smoke + volume sweep + fixed tickets + the user's four cases: knurl2.py 25×25, vase.py, splitnames.py, yribs.py), GUI rows (`sed` /tmp/qa-relgui421.sh to the new version), memory (/tmp/qa-mem421.sh likewise), the updater step above; (4) keep the green fuzz (fallback on and off) and release fuzz going; verify tickets owners close.
  - Green copies kept in qa-scratch/rel/k/green/p: noshape-487086f6, noshape-715ad5ea (at most two).
- **11-02 20:13 update:** v0.4.21 (published 18:25, cut 1ba48d78) smoked: **REL419-BUILD-CRASH verified fixed on the release** (it was CRASH-1388's dangling deadline, hit by CI's codegen; 48 + 20 fuzz runs on the release, 0 deaths); one P0 shipped, SKETCH-CONSTRUCTIVE-RECURSION (a closed spline; skasm fixed it in 7607128b, verified on green fff177bd, so it ships at 05:00). The user's release cases (bin/knurl2.py, bin/vase.py, bin/splitnames.py, bin/yribs.py) are in /tmp/qa-relsmoke.sh and pass on v0.4.21. **Updater test:** v0.4.21 installed by install.sh into qa-scratch/updhome and running on DISPLAY=:149 (Xvfb PID 257912, app PID 259529, g34 open; feed cache ~/.config/noshape/updates/feed.json says v0.4.21) — after the 05:00 release it should show 'Update available: v0.4.22' within 5 min; screenshot (`DISPLAY=:149 import -window root`), click Restart, check `updhome/.local/bin/noshape --version`. **The lead's cut-release.sh refuses to tag while the newest blocker list's first 6 lines say HOLD (uppercase).** Open for others: RUST-SHELL-DC-DELTA (P2 bool), RUST-SHELL-2AFC's Shell 6 failing again with Rust off too (asked core: live rule?), IGES-IMPORT-NAME-SOLID (P3 dx). Fallback-off: 13 batches, ~48 reasons filed, 23 verified gone (bin/nfrecheck.py), declined calls per batch down from ~500 to ~180.
- **11-02 08:15 update:** **P0 REL419-BUILD-CRASH is the CI build**: v0.4.19, the 22:06 dry run of 315583378 and v0.4.20 (published 05:00 from f56d42cc) all crash on tickets/cli-suppress-segv.noshape (Draft 14) and on fuzz seeds 1222 / 1250 / 1339 (Drafts, Rust Boolean off too), while the greens of the same source don't; the guard trace is in tickets/rel420-crash-trace.txt (stripped). Check every new Release artifact with `python3 /tmp/qa-vols.py <noshape-cli> tickets/cli-suppress-segv.noshape` (22 parts = good); `gh run download <run> -n linux-x86_64` gets it before the release publishes. v0.4.20 smoke otherwise good (fixes hold: clamp seeds, 1052, knurl 8.7 s, extrude 1.3 s; memory 971 / 1011 MB). Verified overnight: SPLIT-PIECE-NAMES (bin/splitnames.py), KNURL-25X25-SLOW, RUST-EXTRUDE-SCOPE-SLOW. New: P2 SHELL-INNER-OFFSET-DELTA (cli-fillet-segv Shell 2 +0.27 %), P1 NF-CHAMFER-HANG-1212 (fallback off only). **Fallback-off fuzz (the user's ask):** bin/clifuzz_nf.py writes `DECLINE <reason>` under each step, bin/nfagg.py tallies, bin/nfrecheck.py replays each open BOOL-DECLINE's first seed/step on a green; 6 batches (seeds 1191–1310) gave 46 reasons, the last two none new; on green 0ecf81c1 8 are gone, 38 remain. Loops: /tmp/qa-nfloopN.sh (fallback off, a green), /tmp/qa-cfloopN.sh (release, /tmp/qa-cliwrap20.sh). Watch: /tmp/qa-watch.sh (edit /tmp/qa-watch2.sh, then copy — never edit the running file).
- **11-01 21:45 update:** v0.4.19 (published 17:43, cut 259c589a) smoked: **P0 REL419-BUILD-CRASH** — the release binary crashes (free(): invalid pointer / stack smashing, Rust Boolean on or off) on tickets/cli-suppress-segv.noshape (Draft 14's regen) and in ~1 of 7 fuzz seeds (1215, 1221, 1222 die on v0.4.19 with Rust off, clean on green b271f9ec and v0.4.18; 1234 with Rust on only); suspect 259c589a's ccache OCCT build — the release binary is not what the greens test. Everything else as v0.4.18 + fixes (44 ticket docs: 40 same; memory 508 528 MB / 685 1151 MB; packaging OK, noshape.com in the Windows zip). Verified today on greens: CRASH-1092, PATTERN-HOLE-NOREAPPLY, CRASH-1052, RUST-SHELL-2AFC, RUST-BOOL-CLAMP-ABORT, CRASH-1036; psui's half of P2 RUST-EXTRUDE-SCOPE-SLOW (435 → 33 s). New: P2 RUST-EXTRUDE-SCOPE-SLOW (seed 1151, `bin/slow1151rep.py`), P3 RUST-MIRROR-GPF-DELTA (bool: OCCT is the asymmetric one), P1 KNURL-25X25-SLOW (`bin/knurl2.py <cli> DIAMOND <out> 12.5 25 45 45 CP12`: 49 min then non-manifold on green; Ø25 × 50 30 s). **From the user (18:25):** when bool's NOSHAPE_BOOL_FALLBACK=0 lands (the watch prints FALLBACK-FLAG IN GREEN), fuzz part of the time with it and file each distinct decline reason with seed / step for bool; keep the Ø25 × 25 knurl in the sweeps. Fuzz: v0.4.19 via /tmp/qa-cliwrap19.sh (loops /tmp/qa-cfloop52–54.sh); A/B template /tmp/qa-seedab.tpl (SEEDX → seed: green b271f9ec, v0.4.19 Rust off, v0.4.18). Smoke script for the next release: `/tmp/qa-relsmoke.sh <version> <prev tag>` (+ /tmp/qa-relgui419.sh, /tmp/qa-mem419.sh as templates).
- **11-01 12:40 update:** v0.4.18 (05:59) smoked (TICKETS top): one new regression, P1 PATTERN-HOLE-NOREAPPLY (wf-block 7283.2698 vs 6649.8854; range 372e631d good → bdacc328 bad; Reapply features works around it) — still on green 4455f1d3. Green b5d27236 (bool fccabcd4) fixed RUST-MIRROR-NEGATIVE, CRASH-957, CRASH-1013 (verified); bool 9903a7e0 fixed CRASH-1092 (verified 12:37: v0.4.18 2/2 at step 84, greens 3de2b4d2 / 4455f1d3 5/5 clean). **Still open on 4455f1d3**: RUST-SHELL-2AFC (tickets/cli-suppress-segv.noshape Shell 6: `/tmp/qa-fget.py <bin> <doc> 'Shell 6'` with NOSHAPE_BOOL_RUST=1/0), RUST-BOOL-CLAMP-ABORT (seeds 979 / 1112 / 1036, a Shell, f64::clamp min > 2π), CRASH-1052 (OCCT fillet corner, Rust off too; step moves), MEM-RUNAWAY-508 (seed 1002 OOMs in Extrema_GenExtPS::BuildGrid). CLI fuzz on v0.4.18 (`/tmp/qa-cliwrap18.sh`, logs cli/clifuzz-<seed>-v18.log, loops /tmp/qa-cfloop45–47.sh): clean 1101–1136 so far, 1141–1160 queued. Green CLIs for re-checks: /tmp/qa-wrapg445.sh (rel/k/green/p/noshape-4455f1d3), /tmp/qa-wrapg3de.sh. Next: 16:30 blocker list for the 17:00 release, then its smoke (`/tmp/qa-relsmoke418.sh` as the template; two Linux tarballs match relsmoke_cli.sh's pattern).
- **10-31 22:21 update:** v0.4.17 (published 21:09) smoked: no blocker (TICKETS top) — CLI = v0.4.16, the fixes hold on the release, app rows = v0.4.16, seed 508 726 MB / 685 3.55 GB. Verified HALF-MIRROR-HOLE-INVERTED on the OCCT path. BLEND-RUST-DEFAULT-REGEN closed by core; after-close check: draft-die fixed, shell-gpf −0.413 and chamfer-hang-pre 52 vs 43 faces still follow the flag (noted). Forward edges (4e9b054e) vs ae633e62 with the binaries as CLI (/tmp/qa-cliab.sh, per-part volume + faces): 70 documents identical, SM-CLOSED-BUTT unchanged. main is 0.0.0-dev again (a44fec9b). Next: 04:30 list for the 05:00 release. CLI fuzz v0.4.15 901–920 clean, 921–940 running.
- **10-31 20:12 update:** **the app binary is the CLI now** (7f319ae9): `rel/k/green/p/noshape-<sha> mcp` runs every bin/*.py script (nscli launches `<binary> mcp`); use DISPLAY= so no window starts. No more waiting for agents' CLI builds. Verified SM-CLOSED-BUTT that way (a2c5b09f). User 10-31: releases at 05:00 and 17:00 UTC, blocker lists at 04:30 and 16:30 (same place, same format); main's version 0.0.0-dev by design; v0.4.17 one-off from 372e631d tonight (list written, smoke when it publishes). MIRROR-HANG-402 CLI 15 faces = live. Legacy blends verified (saved docs = OCCT, new docs = ours).
- **10-31 19:12 update:** verified MIRROR-HANG-402 (6acae577: 11 overlapping parts Add + merge → one part 243267.538 mm³ = live, 34 s), API-VAR-REDEFINE (skasm CLI 15:58), RUST-SHELL-C79E not reproduced (debug CLI 16:22). Patch 0009 trace: seed 685 3.55 GB, 7 jumps left (6 inside BoundedArc's search, 1 PrmPrm SamplePnts) — in MEM-RUNAWAY-508. Legacy blends (207ad348): 9 of the 10 BLEND-RUST-DEFAULT-REGEN documents = OCCT's crops; the 10th, bop-pairs-cli-segv-152, moved 81572.274 → 87828.61 mm³ on 6acae577 too: not blends — core's unify (30cc7935) leaves Mirror 3 with 56 faces (was 58) and then **Draft 5 succeeds** (v0.4.16: "Selected faces could not be drafted."), +6256 mm³; an improvement, not ticketed. SM-CLOSED-BUTT fixed by skasm (131b6f34), needs a CLI with sheetmetal_edit_rip to verify. CLI fuzz v0.4.15 841–880 clean, 881–900 running.
- **10-31 15:50 update:** v0.4.16 smoke done, no blocker (TICKETS top): seed 508 2.18 GB on the release CLI; seed 685 9.97 GB untraced / 4.74 GB traced (10 budget jumps) — the swing is the jumps still left in Draft / Boolean code (MEM-RUNAWAY-508 note; the 'missing hooks' guess withdrawn). Verified DWG-DATUM-PASTE-RED on 8d4cf857. A/Bs identical: core's unify 30cc7935 (35 documents, viewport), bool 0df1d3a4 cone apex (76 documents). cli-shell-hang-pre's 6-part capture was a partial regen, both builds 11 parts. Knurl Diamond 37 s in the app on 88c82e6f (volume not readable in the app). CLI fuzz v0.4.15 801–834 clean.
- **10-31 13:23 update:** v0.4.16 (published 05:03, smoked 13:00–14:00, late: the bare `gh release list` printed nothing; the watch now checks releases with -R) — no blocker, results at the top of TICKETS. BLEND-RUST: core turned it on by default (0400418f) at 05:20, qa found P1 BLEND-RUST-DEFAULT-REGEN (moved part references in old documents), core turned it off again (4bfc7bf5), checked: the 10 documents = OCCT's again on 3b5450e0. bool 9058b6b1 / 458d6fa3 / 19a1164b / 5af3c48d A/Bs all identical (99 + 73 + 41 + 87 documents). Knurl on green 88c82e6f: Straight 12 s, 95877.733 mm³ (= before); Diamond builds in 37 s (was 350–520 s), its Mass properties not readable in the app (the bottom-right strip isn't drawn on that document) — needs a CLI with 88c82e6f. MEM-RUNAWAY-508: seeds 685 and 734 OOM on v0.4.15, both finish on main; seeds 508 / 685 replays on the v0.4.16 CLI running (cli/rss508-r416.txt, rss685-r416.txt).
- **10-31 03:13 update (greens 84bc1464 … 75dcb2e5):** 10-31 blocker list written (none known). Verified FILL-MERGE-WITH-ALL on 75dcb2e5 (Add + ☑ Merge with all, box 8000 mm³). MEM-RUNAWAY-508 follow-up: seed 685 OOMs on v0.4.15 (step 100) and on core's 2feeebcb-only CLI (step 105) but finishes on main (dx debug CLI 00:12 = 100550a8, peak 3.9 GB); NOSHAPE_GUARD_TRACE + addr2line show 9 jumps left (6 Draft IntPatch arc search, 3 Boolean). New bldocs/c1–c30 (open chains, `blgen.py … chains`): BLEND-RUST step 2 identical on/off (40 docs); step 3 run on 75dcb2e5 going. psui mesher 84bc1464: 26 documents pixel-identical; one knurl-diamond capture showed the knurl rolled back / not built, not reproduced in 3 reopens (347–524 s, built). CLI fuzz v0.4.15 681–700 done (685 = OOM), 701–720 queued (/tmp/qa-cfloop25.sh). /tmp/qa-watch.sh: /tmp/qa-watch-ignore lists logs to skip in the stuck check.
- **10-30 23:25 update (greens 160b9daf … 4760e41a):** core's BLEND-RUST step 1 (02a682db, off unless NOSHAPE_BLEND_RUST=1): new qa-scratch/bin/blgen.py → bldocs/b1–b30 (rect / rect + holes / circle / L / triangle prisms, fillet or chamfer of whole top / bottom / outer / inner loops): app Mass properties identical with the flag on and off on all 30, and equal to v0.4.15's CLI (the app doesn't log which path took a blend, so this shows no difference, not coverage). bool's patterned tools (bd6fb485) vs 02a682db: 32 pattern + 9 radial-hole documents identical. CLI fuzz seed 685 (v0.4.15): another slow Part mirror (step 85). /tmp/qa-watch.sh: stuck check now covers seeds 300–999 and skips logs listed in /tmp/qa-watch-ignore.
- **10-30 22:33 update (green 5183a680, bool radial holes):** new qa-scratch/bin/radgen.py → raddocs/r0–r24 (cylinders with radial / chord Remove-through-all holes from a Front sketch, one or both sides, circular Feature pattern ×3–12 with Reapply; r0 = live R2: ours 53233.975 / 9 faces, live 53234.344 / 9 within its band). Green 5183a680 Rust vs OCCT in the app: all 25 Mass properties identical. Without Reapply the radial-hole pattern fails "Could not create all instances…" = live R2. r4's three 0.032 mm³ extra parts (both kernels, v0.4.15 too) are real: R 20, hole axis 8 off centre, r 2 → neighbouring instances meet exactly at the rim, the top bits touch the body at a point. CLI fuzz v0.4.15 seeds 661–680 all END 0 (667: a 794 s mirror); 681–700 queued (/tmp/qa-cfloop24.sh).
- **10-30 21:58 update (greens bee91b20 … 57238955):** bool's patterned-tool step 2 (620d5eaf) vs b968c1e0 in the app: all 64 pattern documents' Mass properties identical (p74-9 needed a re-capture: black frame). MIRROR-HANG-402 re-repro'd from a STEP of the 11 parts (live/samples/qa-hang402-11parts.step, REQUESTS qa 21:34): main New OK 60 s, Add + merge with all 223 s then BOPAlgo_AlertBuilderFailed; v0.4.15 850 s then the 4096 MB stop. CLI fuzz seed 667 (v0.4.15): a 12-part Part mirror took 794 s (Ok) — the same slow mirror, not filed again. Script gotcha: a `while pgrep -f X` wait inside a bash -c whose command line contains X waits on itself.
- **10-30 20:43 update (green c56efbe5):** verified MEM-RUNAWAY-508 (2feeebcb): seed 508 completes 96 steps on core's 17:24 dev CLI in the 10 GB cap, RSS flat at 2.15 GB (was OOM at step 81); green app opens fz508-at81 at 603 MB peak (v0.4.15 4.7 GB) but builds a different model (Shell 2 now succeeds, 1 part vs 12). Release follow-up: the next release's smoke should replay seed 508 on its CLI (bin/mem508-replay.sh pattern, /tmp/qa-mem508c1724.sh).
- **10-30 20:15 update (greens a88e8c29 … cc8837a7):** green cc8837a7 (bool pattern detection + NOSHAPE_KERNEL_PROFILE in boolean.cpp) vs 76d8f633 in the app: 22 pattern documents (every 3rd of p72/p73/p74) Mass properties pixel-identical; skasm's faster sheet metal rebuild (a88e8c29) keeps every verified volume: smA 6888.407, smB 6988.938, smC 6938.673, g34 8511.499, facesketch 9543.451 mm³ (preview regen 0.48–1.45 s). Note: the 131 GUI fuzz loop shares :131; A/B scripts must pause it (touch /tmp/qa-fz-pause-131, wait for idle). CLI fuzz v0.4.15 seeds 641–656 clean, 661–680 queued.
- **10-30 17:14 update (greens d11cddec … 94056b26):** verified FACE-SKETCH-FRAME (3d50d5be: a Hole sketched on a std plate's top
  face lands at +X: 9543.451 mm³; v0.4.15 misses), KNURL-FS-NO-OP (Diamond on core's CLI = live's 10362 faces / +1.05 mm³; the green
  app builds it in 441–478 s, its Mass properties unreadable there — the bottom-right strip wasn't drawn in that document),
  KNURL-MEMORY partly (the Diamond inside a 10 GB cgroup). Sheet metal: Hem / Tab / Bend relief / Corner dialogs = live; flat
  bend line menu + Select other = live (skasm 130d51d3) except the readout → **new P3 MEASURE-PARTIAL-CYL-RADIUS** (psui: a quarter
  cylinder reads "Diameter: 4.000 mm", live "Radius: 2.000 mm"); G34 unchanged after skasm's corner-style default (b36c080d).
  Note: two app instances must not share a HOME, and bin/q.sh sets DISPLAY=:110 — export DISPLAY after sourcing it. CLI fuzz
  v0.4.15 501–617: only 508. Watch restarted every time (skasm commits included).
- **10-30 14:29 update (lead 14:00: sheet metal, knurl, custom errors):** **sheet metal (skasm)** on 84a12216 / bde22a89: verified
  SM-CUT-THEN-FLANGE, SM-HOLE-THEN-FLANGE, SM-CBORE-THEN-FLANGE (bin/smgen.py, smdocs/: 6888.407 / 6988.938 / 6938.673 mm³ in the app;
  v0.4.15 loses the counterbore), SM-OLD-DOCS (smf.noshape keeps its flanges), SM-FLANGE-CORNER (G34 8511.499); workflow-sheet-metal
  rows 1.6, 2.6, 6.1–6.4, 6.7 ✅, 6.6 flat menu ◐ (no Copy Flat pattern, known), export dialog + DXF = live (AC1014, the same 48
  layers). Not re-walked: Hem / Tab / Bend relief / Corner dialogs. **Knurl (core abb1e636 / cd9560ad)**: bin/knurl.py (Feature Studio
  from crates/model/tests/fs/knurl_b94.fs + Ø50 × 50 cylinder): Straight 95877.733 mm³ / 224 faces = live (CLI 1.2 s; green app the
  same volume); Diamond on core's CLI 13:03: Ok 94272.89 mm³ (live 94271.838, 1.1e-5) / 10362 faces = live, 242 s (debug); v0.4.15
  still "Selected tools and targets do not intersect."; in green 84a12216 the regen takes **469 s** (live 49 s), volume read pending.
  **CUSTOM-ERROR-HIDDEN verified** (row hover + notices panel with the stack). Watch restarted (skasm commits included, 100 min).
- **10-30 11:57 update (greens f2ffe3a7 … 99729fe4):** MIRROR-HANG-402 **no longer hangs** on f2ffe3a7 (core's OCCT patch 0006):
  the Add / Merge with all mirror now ends after 240 s with "boolean failed: BOPAlgo_AlertBuilderFailed" — lowered to P2.
  bool e918363e / 9fc68fd8 / 91d360dd (angled cylinders / cones): new bin/revgen-tilt.py (revolve axis tilted 15–60°), 60
  documents (qa-scratch/tiltdocs), app Rust-vs-OCCT on 91d360dd all equal (cli/abtilt.summary); mirror set + P0 0 px. CLI fuzz
  v0.4.15 501–560: only 508 (MEM-RUNAWAY-508); each CLI now in a 10 GB cgroup (/tmp/qa-cliwrap15e.sh); 561–580 running.
- **10-30 10:01 update (greens 5abeb8e4 … 41815809):** **P1 MEM-RUNAWAY-508** (v0.4.15 and main via core's CLI): CLI fuzz seed
  508 grows to 10 GB (cgroup cap, step 81) / 18 GB (earlyoom on the box) across a session — a fresh open of the same state peaks
  at 1.8 GB, simple suppress loops stay flat; repro = the seed replay (bin/mem508-replay.sh, jump at step 64); v0.4.14's run
  diverges at step 13 so it says nothing either way. RUST-UNION-POINT-TOUCH fixed in v0.4.15 (7d8b25d7). App Rust-vs-OCCT:
  bool 6b7f1857 (patterns into the target) on 55276d5c, 64 linear-pattern documents (patdocs/, boolmir 72–74) all equal; 39 no-op /
  touching documents equal on 235fb4a2; mirror set + P0 0 px on 55276d5c. Sheets (bool e1ae2e22) still need a CLI of main.
  CLI fuzz v0.4.15 501–527: only 508; long-running jobs now capped (systemd-run MemoryMax=10G, /tmp/qa-cliwrap-mem.sh) after the
  07:15 box OOM. dx drawing greens not checked one by one.
- **10-30 07:20 update (greens eef0848d … f9541749; release v0.4.15):** v0.4.15 smoked (TICKETS top; handoff › Daily release smoke):
  no blocker; new **P2 DRAFT-BLOWUP-0415** (cli-draft-segv: a 30° neutral-plane Draft grows a part to 112331 mm³, x −60…60, z −69.3;
  also with OCCT; core's Draft / Shell rework). Verified BOOL-TOUCH-INFO (eef0848d), ENCLOSE-NO-REGION-MSG + BODY-NAME-BY-TYPE
  (58810bd9), AGENT-ELLIPSE-DIM-VALUE + API-ASM-RELATIONS (on dx's debug CLI 02:26, rel/k/dx/0226). FILL-MERGE-WITH-ALL still
  New / no checkbox (58810bd9). **MIRROR-HANG-402 reopened**: the app commit still hangs on fd65effd; core's worktree CLI (05:38,
  rel/k/core/0538) finishes the CLI form in 60 s — re-check the app on the next green with core's work. bool 5b31f344 / 7523035a /
  235fb4a2: app Rust-vs-OCCT all equal except POINT-TOUCH 3-27; **sheets (bool e1ae2e22) can't be measured in the app**: Mass
  properties takes no Surface (bin/shgen.py documents in qa-scratch/sheetdocs made; only the 0-volume intersect case compares,
  equal) — needs a CLI of main. CLI fuzz v0.4.14 441–500 clean; v0.4.15 501–507 clean (fuzz moved to the release CLI).
- **10-30 02:56 update (greens 75a04b06 … 80499a93):** verified DRAWING-SHIFT-SLASH (75a04b06), OCCT-MIRROR-OVERCOUNT (c6148db2:
  boolmir 17 #13 = 785.398 mm³ with NOSHAPE_BOOL_RUST=0), OCCT-UNION-OFFSET-CYL (c6077d3c: 1670.629 on both paths),
  MASS-INERTIA-APPROX (ff8286e5: CoM (0,0,15), Lxx = Lyy; Lxy shows "5.313e-7" instead of 0, noted). MESH-EMPTY-LOOP-PANIC (psui
  bca7f3d1): no regression on 2d2cc2b6, but main has no trigger, so the fallback waits for the next release's fuzz.
  RUST-UNION-POINT-TOUCH still on 7523035a. App Rust-vs-OCCT on bool 7523035a: 97 documents (spheres / tori / splines / threads /
  no-op / touching) all equal except 3-27 (cli/ab75.summary; 3-9 and s1-5 were black captures, equal on re-run); mirror set + P0
  0 px. CLI fuzz v0.4.14 421–460 clean; 461–480 running; Rust-vs-OCCT CLI round 181–195 / 136–150 / 116–130: face counts only.
- **10-30 01:01 update (greens 52760eab … 6ca3c756):** **MIRROR-HANG-402 reproduced on main**: the fuzz mirror (Part 2 across
  Top) as Add / Merge with all never finishes in the app (green 512717af, ~10 cores, > 12 min); as New it is instant (the CLI's
  mirror defaults to Add with a merge scope, so the CLI hangs too). RUST-UNION-POINT-TOUCH: live 1601 = INFO + two parts (= OCCT),
  Rust still merges on 3ea95a1a. MESH-EMPTY-LOOP-PANIC a third time on v0.4.14 (seed 404, at a delete). Verified
  FEATURE-MIRROR-COPY-FULL-DEPTH (031394bc), VERSION-FOOTER-STALE (beb1e515: "0.4.14.beb1e51505a7"). MIRROR-BLIND-HOLE-FACES at 9
  faces on 49ff6c58 / 512717af (cone halves split; live 8). App Rust-vs-OCCT: 39 no-op / touching documents equal except 3-27
  (= POINT-TOUCH); 32 cone documents equal on 6bec12d8. Render A/B on psui 4d75111d (silhouette candidates) and 6ca3c756 (cull on
  by default): bolt / l30 / torus / cone / wf identical to before. Mirror set + P0 repros 0 px on d039df7e, 3ea95a1a. CLI fuzz
  v0.4.14 401–434: 402 (hang), 404 (mesh panic), rest clean; clifuzz_time.py now logs "mirror-args". dx drawing greens not
  checked one by one.
- **21:56 update (greens e7ae194e → 031394bc → 62befcf0):** **new P2 RUST-UNION-POINT-TOUCH**: the Rust Boolean unions a sphere
  touching a box at one point into one 1413.097 mm³ part, OCCT keeps two (Info "no geometry change"); came with bool
  863967f8…503730d7 (same on 9e3ff3d9, e7ae194e, 62befcf0); live asked (REQUESTS qa 21:5x). The other 38 no-op / touching /
  tangent documents (cli/abe7.summary) equal. Verified FEATURE-MIRROR-COPY-FULL-DEPTH (core 419e41d0: 9000 mm³ in the app, v0.4.14
  9500; bin/fmirkeep.py). CLI fuzz v0.4.14 through 398 clean.
- **21:23 update (greens 9e22cea5 → 88f494a4 → 915a165b → 0307a4c7 → 503730d7 → 83fe08d2 → 6f227e4f → 9e3ff3d9):** bool's free-form
  steps (88f494a4 reversed faces, 503730d7 tolerant sub-shapes) and core f10201e7 (glue retry): app Rust-vs-OCCT over 67 documents
  (5 threads, 37 spheres / tori, 25 spline extrusions; cli/ab88.summary) all 0 px; mirror set and P0 repros 0 px on the newer green
  (one hp3 crop was a failed X connection on :131, fine on re-run); threads add4 / rem7 unchanged. The dx greens (A25, D17, D36,
  A22, A23 / A24) and psui 9e3ff3d9 (a benchmark switch) not checked one by one. CLI fuzz on v0.4.14: 377 re-run clean, 381–390
  clean, 391 running (slow mirrors, 50 s).
- **20:41 update (greens fb3fbeb9 → e7b26a16 → 6f5c1fae):** verified DWG-EDIT-SECTION-DIALOG (tool button, fb3fbeb9). bool e7b26a16
  (thread fused with its rod): new bin/thread.py (rod r5 × 20, helix on its face, a triangle swept along it, Add or Remove; made
  with the v0.4.14 CLI = OCCT reference) → threads/add2 / add4 / add7 / rem4 / rem7: Rust vs OCCT in the app all 0 px (add4 1631.344 /
  960.097, rem7 1445.118 / 1092.08 as the CLI), Sweep 1 3.4–11.3 s on both paths; mirror set unchanged. **Reopened
  DWG-DATUM-PASTE-RED** (dx f53e8173): the pasted copy is red except its triangle (live: red too), and its grip drag doesn't
  re-attach it (the original's does).
- **20:08 update (greens 863967f8 → 984c6fbb → 52ad95af → 5894c154):** verified DWG-SHEET-PROPS-ESC, DWG-TABLE-ESC-GHOST (863967f8),
  CYL-UNIFY-OPPOSITE (52ad95af: the two-way Ø12 rod selects as one 20 mm cylinder face; v0.4.14 CLI still 4 faces); drawing D24
  (dragged dimension value, ANSI) matches live's asbdt-1a…c on 5894c154. MESH-EMPTY-LOOP-PANIC again **from v0.4.14 alone**: CLI
  fuzz seed 375 at a Part mirror, the CLI hung (all threads parked) instead of aborting; the green opens its document fine. App A/B
  for bool 82d02000 / 863967f8: 37 sphere / torus documents on 863967f8 all equal (4-27 a black capture, 0 on re-run). Mirror set,
  P0 repros and mesher A/B (bolt / l30 / torus / wf) unchanged on 5894c154. CLI fuzz 366–380 on v0.4.14: only 375 (377 was my own
  pkill, re-run queued), 381–400 next; Rust-vs-OCCT round 151–165 / 106–120 / 86–100 all equal, 166–180 / 121–135 / 101–115
  running. API-ASM-RELATIONS (dx 2978c674) and AGENT-ELLIPSE-DIM-VALUE wait for a CLI of main.
- **19:00 update (greens f9d89b7d = + psui cc73aaea, 3a8c7a85 = + core 3a8c7a85 shell / draft wedges on their own copy):** new
  **P1 MESH-EMPTY-LOOP-PANIC**: CLI fuzz seed 355 (bool 12:13 CLI) died at a Part mirror; its document makes the **v0.4.14 app**
  hang on open (empty view, spinner for good) and the v0.4.14 CLI abort (exit 134): the own mesher panics in loop_nodes on a face
  loop with no uses and the panic crosses brep_mesh's FFI. The face comes from Mirror 8, which in v0.4.14 leaves Part 35 at
  −738.187 mm³ with 3 faces; green f9d89b7d opens the document fine, but main's loop_nodes is still unguarded. Document and logs in
  qa-scratch/tickets/mesh355/. On 3a8c7a85: Draft dr1–dr7, Shell wfs1 / wfs2.5, mirror set and P0 repros all 0 px against before.
  App Rust-vs-OCCT A/B for 82d02000: revolve seeds 1–3 and spline seed 1 (25 documents) all equal (3-12 a black capture, re-run
  queued); spline seed 2 and revolve seed 4 running on :131, then its fzloop restarts. CLI fuzz 346–365 on bool's CLI: only 355;
  366–380 now on the v0.4.14 CLI (stderr kept: cli/stderr-s<seed>.log). Rust-vs-OCCT CLI round 136–150 / 91–105 / 71–85: only the
  known split-faces pattern (boolmir 146 #7); 151–165 / 106–120 / 86–100 running.
- **18:27 update (green c3c8371b = + bool 82d02000 free-form faces in the Rust Boolean, dx 4f549431):** mirror set + P0 repros unchanged
  (0 px); verified DWG-TOOL-HINTS-PREVIEW (Datum / GD&T previews) and the DWG-E2E-SILHOUETTE hover residual. 82d02000 has no CLI yet, so
  it goes through the app: bin/revgen.py (box + revolved sphere / torus / cone / tube, Boolean) and bin/splgen.py (box + an extruded
  profile with spline sides) make documents with the v0.4.14 CLI (its result is the OCCT reference), then the app's Mass properties
  under NOSHAPE_BOOL_RUST=1 / 0 (bin/guimass.sh, now also done on regen[full]); cli/revab.summary, so far all 0 px. bool notes
  spheres / tori / revolutions still mostly decline to OCCT, so the spline extrusions are the real test. The OCCT path's three
  "non-manifold" errors in revgen are true tangent contacts (a torus tube exactly as tall as the box, a tube bore tangent to a box
  side). Rust-vs-OCCT CLI series on the 12:13 CLI: boolmir 121–135, boolrand 76–90, boolgrid 56–70 all equal except boolgrid 68 #25
  (point-touching regions: Rust 8 faces, OCCT 9, added to RUST-UNION-MERGES-DISJOINT-FACES); next round (136–150 / 91–105 / 71–85)
  running. fzloop gets two revolve documents (fzdoc-revtube / -revtorus) as the loops restart.
- **18:13 update (green 0cffc7ad = + psui d5ae3ded own mesher step 5d, dx 0cffc7ad / ed5a2a24):** verified DWG-GROUP-ANNOTATION-RULE,
  DWG-LINE-COPY, DWG-CIRCLE-FACETS, DWG-CONSTRAINT-PRESELECT and DWG-INFO-TOASTS (c) (the cross-document paste bubble stays until ×,
  one bubble on a repeat). DWG-TOOL-HINTS-PREVIEW: Note half fixed (NOTE placeholder, no hint text); Datum / GD&T previews still open.
  Mesher 5d A/B (bin/meshab.sh): bolt / wf / tr / torus / big-plate 0 px, live-30 6 px, cone 285 px (= since 0f5f); against 5f3d only the
  Hole table button gone on documents without a Hole (2332 px, the HOLE-TABLE-BUTTON fix). live-30 after 6 seeded Extrude 1 depth edits
  (bin/editloop3.sh, ELSEED=7, ELSHOT): own vs OCCT 4 px, preview totals on par. GUI fzloop seeds through 593 alive; CLI fuzz 346–365
  on main's Rust (bool 12:13 CLI) running, 346 clean; Rust-vs-OCCT boolmir 121–135, boolrand 76–90, boolgrid 56–70 running
  (cli/rg1213b.summary). AGENT-ELLIPSE-DIM-VALUE still waits for a CLI of main.
- **17:46 update:** **GUARD-SEGV-MALLOC-DEADLOCK verified** on core's 2ac952ce + 8311f20f: seeds 189 ×2 / 151 / 152 / 174 all 106 steps, no guard
  trace (no fault at all). Still in v0.4.13 / v0.4.14 (the next release has the fix through main: 24daf867, 45791441, 8311f20f).
- **17:22 update (green 1888c5a1 = + core 8311f20f Shell / Draft on their own copy, dx ac9caf31):** Draft / Shell / mirror documents unchanged
  in the app; verified DWG-NOTE-DIAG-FRACTION. core's re-run request for GUARD-SEGV-MALLOC-DEADLOCK running: seeds 189 ×2, 151, 152, 174
  with NOSHAPE_GUARD_TRACE=1 on core's CLI 2ac952ce + 8311f20f (qa-scratch/rel/k/core/2acfix; summary cli/fixrun.summary, traces
  cli/guardtrace-fix*.log).
- **17:00 update (greens 1652461f → bc1ce2e2):** verified PREFS-SELECT-LIST-DETACH; live 1598 → P3 DWG-LINE-COPY. AGENT-ELLIPSE-DIM-VALUE
  (dx 1652461f, agent API) waits for a CLI of main. CLI fuzz 331–339 on main's Rust clean (two 128–130 s suppress regens on a big body).
- **16:29 update (green 6d8d9fb8):** verified DWG-CHAMFER-ANGLE-PRECISION, DWG-CELL-MERGE-GREY, DRAWING-SCALE-LIST-NARROW.
- **16:22 update (green 8d3bc80b):** verified DWG-DATUM-TARGET-MENU, DWG-LINE-MENU (Copy greyed; live asked), DWG-PALETTE-VALUE-EMPTY.
  Annotation menus show Paste only with something on the clipboard (GD&T, datum target): consistent, noted in the tickets. CLI fuzz
  331–333 on main's Rust clean.
- **16:04 update (greens a6f6c407 → 8b2c53ae):** verified DWG-GDT-MENU-ORDER, DWG-TABLE-SHIFT-EXTEND, DWG-SHEET-DRAG-GHOST, DWG-INFO-TOASTS
  (a) view Copy / (b) Move to sheet (c not checked), HOLE-TABLE-BUTTON. Left from dx's a6f6c407: DWG-DATUM-TARGET-MENU unchecked.
  CLI fuzz 322–326 on main's Rust clean.
- **15:51 update (green 3fb8a668):** verified DWG-PROPERTY-FIELD (editor shows the value). CLI fuzz 322–324 on main's Rust clean; GUI
  fzloop seeds 400–503 alive. Open from today, owners' queue: P1 RUST-MIRROR-SPLIT-FACES, P2 RUST-UNION-MERGES-DISJOINT-FACES,
  P2 MIRROR-BLIND-HOLE-FACES, P2 OCCT-UNION-OFFSET-CYL / OCCT-MIRROR-OVERCOUNT (OCCT path), P2 AGENT-HIDDEN-PARAMS-SILENT, P3
  TOUCH-PATTERN-ADD, REMOVE-NO-HIT-INFO, BOOL4B-BUBBLE, DWG-TABLE-ESC-GHOST, DWG-SHEET-PROPS-ESC, DWG-GROUP-ANNOTATION-RULE,
  DWG-DATUM-PASTE-RED, SKETCH-DIM-CURVE-PAIR-PREVIEW; core's GUARD-SEGV-MALLOC-DEADLOCK heap corruption (freeze half fixed).
- **15:37 update (green 5f3d7b20 = + psui mesher 5c CDT):** A/B unchanged on boltdwg / wf-block / live-30 / tr / torus / cone; big-plate showed
  3590 px but the own mesher's render is identical to the previous green's (0 px) and the OCCT side varies run to run (20651 px between
  two OCCT runs: capture during refine under load), so no change. Filed P3 DWG-SHEET-PROPS-ESC from live 1596. CLI fuzz 316–321 clean.
- **15:07 update (green fbd2536c):** verified DARK-DRAWING-PANEL-CONTROLS. Seen on the way (not filed, live not asked): with Sheet
  properties open, Esc didn't close it, and Drawing properties then opened on the right with Sheet properties still open on the left.
  CLI fuzz 306–315 on main's Rust clean.
- **15:02 update (green fd0cc4e2 = + bool tilted-hole ellipse edges):** bin/mirsetgui.sh (now also the loft / spline mirrors) identical to
  the previous green on every case. CLI fuzz 310–312 on main's Rust clean.
- **14:41 update (greens 5df4b64e → 5a695829):** verified DWG-SHEETS-ROW-RENAME; psui mesher 5b A/B (torus.noshape new, live-30,
  wf-block, bracket24, cone): 0 / 6 / 0 / 0 / 285 px, unchanged. CLI fuzz 306–309 on main's Rust clean.
- **14:15 update (green 6c106f19 = + bool 5acac8d2 B-spline faces in the Rust Boolean):** mirror set, P0 repros, rim cases, 7 Draft /
  fillet documents unchanged; new bin/loftmir.py (loft / spline-sided extrude mirrored with Add) = OCCT (8471.586; 5927.755).
  Live 1595 → P2 MIRROR-BLIND-HOLE-FACES (both paths 14 faces, live 8); the C-bore case is live 9 = OCCT, Rust 16 (SPLIT-FACES).
  CLI fuzz 300–302 on main's Rust clean.
- **13:54 update (green 37ed6e41):** verified ANSI-TEXT-ALIGN-DEFAULT, DWG-PANEL-ESC-STACK; new P3 DWG-TABLE-ESC-GHOST (the Table tool's
  dashed preview stays on the sheet after Esc).
- **13:49 update:** bin/holemir.py (Hole Simple / C-bore / C-sink, blind / through, centred on the mirror plane, Part mirror Add): all
  volumes right on both paths; C-bore through Rust 16 faces vs OCCT 9 (added to RUST-MIRROR-SPLIT-FACES); blind ones 14 / 16 faces on
  both, live asked. Note: bin/clifuzz_time.py never makes holes (its 'hole' branch is `continue`). CLI fuzz 228–229 (v0.4.14), 300
  (main's Rust) clean.
- **13:37 update (green 6d9a1bf5 = + psui 6f411558 own mesher step 5):** mesher A/B (bin/meshab.sh, now also waits for regen[full])
  on cone / sphere / live-30 / boltdwg / wf-block / tr / fins-400: unchanged (285 / 170 / 6 / 0 / 0 / 0 / 0 px). CLI fuzz v0.4.14 to
  seed 227 clean; 300–305 on bool's 12:13 CLI (main's Rust code) queued after 229.
- **13:10 update (green 80ab80e9):** verified DWG-CENTERMARK-ALIGN, DWG-DIM-HOVER-STAYS. boolrand 61–75 / boolgrid 41–55 on the fixed CLI:
  no Rust/OCCT difference at all. CLI fuzz on v0.4.14 through seed 224 clean.
- **13:01 update:** with bool's dev CLI of 12:13 (has e5da453f; qa-scratch/rel/k/bool/1213): bin/pocksweep.py 32 / 32 right; the 19 boolmir
  seeds that differed and 30 fresh ones (91–120): no volume differences left, only face counts (RUST-MIRROR-SPLIT-FACES open; through
  half holes Rust-right). RUST-UNION-MERGES-DISJOINT-FACES unchanged (bin/union14.py). Running: boolrand 61–75 / boolgrid 41–55 on that
  CLI (cli/rg1213.summary), CLI fuzz 225–229 (v0.4.14), GUI fzloop on both displays.
- **12:51 update (greens 012653e7 → 82580226):** **RUST-HALF-POCKET-3 and RUST-MIRROR-NOTCH fixed on main (bool e5da453f), verified in the
  app** (both repros, two more pocket variants, the r7.5 notch = OCCT; the mirror set unchanged); still in v0.4.14, so the next release
  needs e5da453f. Re-running boolmir / pocksweep over all their cases needs a CLI of main (Requests to the lead). Verified
  DWG-CHAMFER-NOTE-LANDING, RIB-CLOSED-PROFILE-MSG. GUI fuzz now runs as bin/fzloop.sh on :110 and :131 (setsid -f; pause with
  `touch /tmp/qa-fz-pause-<display number>`, state in /tmp/qa-fz-state-<n>, seeds from qa-scratch/fzseed.next).
- **12:25 update (green a5cf5d40 = + bool a5cf5d40 cone hyperbolas):** bin/mirsetgui.sh <tag> <display> (mirror set + P0 repros via
  Mass properties): set unchanged, RUST-HALF-POCKET-3 / RUST-MIRROR-NOTCH still wrong (2976.438 / 523.599), rim cases right.
- **12:11 update (green a6ad41bb = + dx a6ad41bb surface finish):** verified DWG-SURFACE-FINISH-MENU and psui's CURV-GAUSS-NOISE. CLI fuzz
  215 (3 slow regens 82–124 s on suppress / delete of a big fuzz body) / 216 / 217 clean; 218–229 queued. bin/ watch: /tmp/qa-watch.sh
  (wakes on a non-qa / non-skasm green or a CLI-fuzz death / step stuck > 300 s).
- **11:56 update:** navigation.md: 6.2 (SOLIDWORKS preset in drawings, with a throwaway profile) verified; left 3.2 / 3.3 / 3.9 (view
  animation axes / timing / easing: needs frame timing, not screenshots). RUST-MIRROR-NOTCH: same pattern as the pocket (Front OK,
  Mirror New + Union wrong). CLI fuzz 212–214 clean. GUI fuzz 338–353 alive.
- **11:43 update (green 79c9bf7a = + bool 79c9bf7a angled cylinders, core f11da72f):** mirror set unchanged; Preferences › Mouse
  controls 5.1 / 5.4 / 5.5 / 5.8 verified (saving not exercised); filed P2 AGENT-HIDDEN-PARAMS-SILENT (feature_add drops parameters
  hidden by others without saying so). CLI fuzz 208–211 clean; 212–217 running. Open P0s unchanged: RUST-HALF-POCKET-3,
  RUST-MIRROR-NOTCH (bool).
- **11:28 update (green f42c3330, skasm only since 2bd06bb3):** navigation 3.7 (arrow-key views in Assemblies), 6.1 (drawing right-drag
  pan 1:1, no menu), 6.3 (drawing wheel ×1.06 / notch) verified. CLI fuzz 206–207 clean, 208–211 running. Left in navigation.md:
  3.2 axes, 3.3 / 3.9 animation timing / easing, 5.x Preferences › Mouse controls, 6.2 other presets.
- **11:14 update (green 2bd06bb3 = + bool bc4f62f0 Shell slabs):** wf-block Shell 1 / 2.5 mm unchanged (2566.862 / 5045.965 in the app); the
  two mirror P0s unchanged. Navigation 6.5–6.7 (drawing Z / Shift+Z, Ctrl+Shift+arrows, double middle click) verified. CLI fuzz 202–205
  (v0.4.14) clean; 206–211 running.
- **10:59 update (green fe405cb0 = + bool 491acf9a ellipse sections):** RUST-MIRROR-RIM-ERR **verified fixed on main** (mirror and
  pattern cases right in the app of 60ca6465 / fe405cb0; not in v0.4.14). RUST-HALF-POCKET-3 / RUST-MIRROR-NOTCH unchanged on fe405cb0;
  clue added: only Top-plane sketches mirrored across Right (circle seam inside the kept half). Interaction 2.3 (assembly click
  selection) verified. CLI fuzz 199–201 (v0.4.14) clean; one Mirror 167 s in seed 200 (full regen of that document: Rust 56 s,
  OCCT 44 s, same 22 parts). GUI fuzz seed 325 tainted by a qa check started on :131 too early (noted in its result file).
- **10:43 update (green 60ca6465):** verified MC-SELECT-NO-READOUT; P1-17 (Mass properties with nothing selected) = live. P1 pass list:
  only P1-16 open (live's p2 model isn't recorded exactly enough to rebuild; core's 239fa250 reports 3998.630 vs live 3998.627).
  Running: CLI fuzz seeds 200–205 on v0.4.14 (/tmp/qa-cfloop.sh → cli/cfloop.summary), GUI fuzz on :110 / :131, a watch for the
  next green. Feature mirror of a bottom pocket is fine on both paths (only Part mirror / Union go wrong).
- **10:35 update:** boolmir seeds 1–90 done (4500 Part mirror / pattern Add cases): 18 Rust/OCCT differences, all in the filed families.
  CLI seed 197 (v0.4.14): **P1 RUST-MIRROR-ZERO-SOLID** (a Part mirror leaves a zero-thickness Solid; document attached), and its step
  69 ran > 37 min until killed. bin/clifuzz_time.py now logs "(start)" before each op so a stuck step names itself.
- **10:26 update:** RUST-HALF-POCKET-3 is **every blind half pocket opening on the bottom (Top-plane) face** (bin/pocksweep.py: 24 / 24
  wrong on v0.4.14, OCCT 32 / 32 right; cut from the top face they're right), and it is the Rust **union** itself (Mirror New + Boolean
  Union, bin/halfpockunion.py); RUST-MIRROR-NOTCH has the same bottom-face trigger. boolmir seeds 1–87 (cli/boolmir*.out): 17
  differences, all in these families plus RUST-MIRROR-RIM-ERR (now also on Linear pattern Add), RUST-MIRROR-SPLIT-FACES and the
  OCCT-path P2s. CLI seed 197 on v0.4.14: step 69 busy > 30 min at 40–55 % CPU (a worker thread, main in pthread_join; stripped binary,
  op not logged before it runs) — not a deadlock; will note what the timeout leaves. /tmp is tmpfs (RAM): qa's scratch there cleaned
  (374 MB).
- **10:16 update:** boolmir seeds 16–45: more RUST-HALF-POCKET-3 / RUST-MIRROR-NOTCH cases, **P1 RUST-MIRROR-RIM-ERR** (Rust fails a
  mirror v0.4.12 did), **P1 RUST-MIRROR-SPLIT-FACES**, P2 OCCT-MIRROR-OVERCOUNT (OCCT path). Live 1593 / 1594 → **P2
  RUST-UNION-MERGES-DISJOINT-FACES**, P3 TOUCH-PATTERN-ADD. Caution: the box hit OOM at 10:00 (nginx in a docker container killed,
  earlyoom SIGTERMed alloy at 10:05) while qa ran 4 CLIs + 2 apps beside the agents' builds; qa now runs one Rust/OCCT pair at a time.
- **10:08 update (green 0f5f4f49):** **two new P0 Rust Boolean regressions (since v0.4.13, also in v0.4.14 and the green; right in v0.4.12
  and with NOSHAPE_BOOL_RUST=0): RUST-MIRROR-NOTCH** (notched cylinder mirrored onto itself with Add: 523.599 instead of 785.398 mm³)
  and **RUST-HALF-POCKET-3** (blind half pocket on the mirror plane lost: 2976.438 instead of 2929.314); repros bin/cylnotch.py,
  bin/halfpock3.py. Found by **bin/boolmir.py** (random part + optional pocket / hole, then Part mirror Add or linear pattern Add,
  Rust vs OCCT; /tmp/qa-bm.sh, cli/boolmir.summary): 3 differences in 15 seeds × 50, the third Rust-right. Seeds 16–45 running.
  boolrand (43 seeds) / boolgrid (40 seeds) on Union / Subtract / Intersect: only face-count differences and the OCCT-path P2.
  Verified PSUI-CONE-SHADING on 0f5f4f49. Live asked: union face counts (09:56), tangent pattern Add (10:00).
- **09:53 update:** Rust Boolean fuzz: **bin/boolrand.py** (random overlapping boxes / cylinders + a random Union / Subtract /
  Intersect, run with NOSHAPE_BOOL_RUST=1 and =0 on the v0.4.14 CLI, outputs diffed; /tmp/qa-br.sh): 23 seeds × 40–60 cases,
  one difference, where **Rust is right and OCCT wrong** (P2 OCCT-UNION-OFFSET-CYL, also in v0.4.12). Running: seeds 40–59 with real
  start offsets (the earlier `hasOffset` was the up-to offset and was ignored silently), and **bin/boolgrid.py** (the same on a 5 mm
  grid: coincident faces, coaxial / tangent cylinders), summaries cli/boolrand.summary, cli/boolgrid.summary. Verified on 96a9a9eb:
  SHOW-ALL-PARTS-MENU, HOVER-VERTEX-STAYS, PS-SECTION-RED, GROUP-ROW-ERROR. CLI seed 197 (v0.4.14) had a 243 s Mirror at load 37.
- **09:43 update (greens 0e1689b3 → 96a9a9eb = + core 45791441, GUARD-SEGV-MALLOC-DEADLOCK marked fixed by core):** seed-189
  re-runs wait for a CLI with 24daf867 / 45791441 (none on the box). P1 checklists: workflow-feature-sweep 🔧 error texts, 19
  checked on the v0.4.14 CLI (bin/errsweep.py, /tmp/qa-err2/3.py): all = Onshape's std texts except **P3 RIB-CLOSED-PROFILE-MSG**;
  large models: big plate opens in 1.6 s and edits in 0.6 s (PERF1 was 10 min / 150 s); export round trip Rhino / OBJ rows
  closed; core-workflow 5.5 (F18) = live. Live 1592 answered: disjoint Subtract = live; **P3 REMOVE-NO-HIT-INFO**, **P3
  BOOL4B-BUBBLE**. GUI fuzz 262–285 alive; CLI seeds 195–196 (bool 07:17) clean, 197 / 198 (v0.4.14) running.
- **09:25 update (greens 349290dc → 0e1689b3 = + core 24daf867 guard ends the process past a held lock, bool 4138d9f7):**
  P1 checklists: workflow-booleans re-run on the v0.4.14 CLI with bin/boolmatrix.py (14 cases, Rust = OCCT, INT2 fixed; two cases
  asked live: disjoint Subtract consumes its tool, Remove extrude with the default direction touches nothing and says Ok);
  p1-dialogs: the last 4 🔧 rows verified (Curve pattern path order, Sweep lock direction, Loft focus, pattern Skip instances);
  advanced Part Studio: ADV6 thread edge pick, Rib sketch row, ADV1 / ADV3 / ADV4 statuses; ADV2 loft still +0.027 mm³.
  Mirror set identical on 0e1689b3. GUARD-SEGV-MALLOC-DEADLOCK's 24daf867 needs a CLI with it to re-run seed 189 (none on the
  box; see Requests to the lead). Note: display :102 is not qa's (other geometry); qa uses :110 (fuzz) and :131 (checks).
- **08:55 update (greens 2391af52 → 349290dc):** v0.4.14 published 08:43:30 = the smoked artifact (all rows OK; halfmir2 P0 marked
  fixed at the top of TICKETS). On 2391 / 3492 the mirror set and 7 Draft / chamfer documents are identical to v0.4.14 / v0.4.13
  in the app (bool a779433f, 024fc02d); verified 445c5ad6 (4 top edges R12 "Failed to fillet selections." = live F2). **New P2
  PSUI-CONE-SHADING** (3081a122: a cone's apex fan shaded as a blob; sphere fine; live-30 / boltdwg / wf-block A/B identical).
  GUARD-SEGV-MALLOC-DEADLOCK: v0.4.13 froze in 2 of 2 seed-189 runs (same malloc signature at step 95); a v0.4.14 run is going
  (cli/clifuzz-189-rv0414.log). GUI fuzz 240–255 alive; CLI seeds 191–194 (bool CLI 07:17) clean.
- **08:06 update:** tag v0.4.14 (6b2e0b13) pushed 08:00, Release run 40839037570 building (bdb6 waiter; smoke when it
  publishes: `bin/relsmoke_cli.sh 0.4.14`, `bin/mirset.sh <release cli>`, GUI rows). **P0 GUARD-SEGV-MALLOC-DEADLOCK** now
  has four sightings on CLI seed 189: core CLI frozen in malloc after a guarded SIGSEGV; v0.4.13 release CLI frozen on a
  pthread mutex it owns itself (step 89, an extrude); two core-CLI re-runs with GPFs on freed refcounts (OCCT shape map
  teardown → death; `Arc<Body>` drop → recovered). Cores in cli/ (3 GB each; delete when core has them). Verified on 4c06:
  ASM-TRIAD-MENU (list), DWG-ROTATE-VIEW-DIMS-ZERO, DWG-NOTE-LEADER-ARROW, SKETCH-DIM-CURVE-PAIR (+ P3 …-PREVIEW); live 1590
  → P3 DWG-GROUP-ANNOTATION-RULE. Sketch value-box digits still don't arrive from xdotool (KP_ / keydown alike).
- **07:45 update (green 4c06fe81 = + core 63393512 Shell regions with holes, psui 2af6a63e mesher, dx 8eabd3f5 / 92c85bbf):**
  **release/v0.4.14 (6b2e0b13) CI artifact checked**: halfmir2 A/B/C, rust-mirror-min, mirhole, halfmir and cli-fillet-segv all
  right (Mass properties in the CI app; it has no CLI). Waiting for the tag, then the smoke (bin/relsmoke_cli.sh 0.4.14 + GUI rows;
  bin/mirset.sh on the release CLI for face counts). **New P0 GUARD-SEGV-MALLOC-DEADLOCK (core)**: CLI seed 189 step 95 segfaults
  in a Draft's defeaturing and the crash guard's recovery deadlocks in malloc (core dump in cli/); re-runs (parallel / serial
  pairs, v0.4.13 CLI) running to see if it repeats. RUST-SHELL-C79E (P2): bool's debug CLI only, release builds right.
  Verified DWG-HOLE-CALLOUT-ADD-LEADER (4c06), DWG-PROPERTY-FIELD upper-case half. Mesher A/B on 4c06 identical. GUI fuzz
  222–238 alive. A cross sweep of the 19 volsweep documents, v0.4.13 vs core's CLI (parallel pairs), is identical except
  cli-shell-gpf's Mirror 2 face count (69 vs 67) from core's unlanded worktree state at 06:35 (main gives 67).
- **07:07 update (green 5166e6dd = + core f93ac93c parallel pairs, bool c79eed1d, dx 3b67d2f7 / f7c8f430 / 4df6ed3c / 36be21f2):**
  core's re-runs with the pairs parallel again: **draft-pool-hang** opens in 25 s (Draft 7 15.5 s, stops at its budget);
  **edit loop** (bin/editloop3.sh, 16 Extrude 1 depth edits on it) 16 / 16, 8–21 s each, RSS 0.9 → 1.2 GB; **CLI fuzz seeds
  152 and 72** (bin/clifuzz_time.py, 106 steps, core CLI of 2ac952ce) run to the end (152 used to die in ForceInterfEF at
  step 39: BOP-PAIRS-GPF); GUI fuzz 222–227 alive (mirhole, halfmir2 B, cli-fillet-segv, live-30, boltdwg, asm5), 228 / 229
  running. Verified DWG-RULER-SELECTOR-CLOSES, DWG-GROUP-ANNOTATION-MENU (single grouped note asked live), DWG-DATUM-PASTE-ATTACHED
  (+ P3 DWG-DATUM-PASTE-RED), DWG-ARC-REF-FULL-CIRCLE, DWG-ANGULAR-LABEL-ANGLE. v0.4.14 (release/v0.4.14 6b2e0b13 = v0.4.13 +
  c79eed1d): mirror set right on 5166e6dd in the app; final check on CI run 40832502559's Linux artifact with `bin/mirset.sh
  <cli>` when it finishes, then the release smoke. DWG-HOLE-CALLOUT-ADD-LEADER (3964a7cf) waits for the next green.
  Environment: at 06:48 every X display on the box went away (/tmp/.X11-unix emptied) and qa's detached jobs were killed; :107
  came back by its owner, qa restarted Xvfb :110 / :131 (1600×1000×24) and re-ran the jobs.
- **06:20 update:** tag v0.4.13 = 5e56477b + version bump; its release isn't published yet (CI). Soak on 5e56 continued: GUI fuzz 196–221
  all alive. Release smoke ready: `bin/relsmoke_cli.sh 0.4.13` (download, CLI version, STEP round trip, volsweep vs v0.4.12: expect only
  fillet-oversize-min to differ, now failing like live), then the GUI rows of v0.4.12's smoke + halfmir 7214.602 + mirhole wall 628.319.
- **05:20 update:** lead holds v0.4.13 for a cut from green 5e56477b (~06:00). **RUST-MIRROR-EXTRA-FACE verified there** (bool 6c16a4ce:
  mirhole wall one 628.319 mm² face, cli-fillet-segv Part 1 1198.544 again); blocker list at the top of TICKETS: none open. Soak on 5e56:
  17 / 17 crash documents open, GUI fuzz 191–195 alive. Next: release smoke once v0.4.13 is published (watcher bqgay5amw running).
- **04:52 update (green e8f10ecd = + psui 8ca1dac1 mesher, bool 1cb16071, skasm subassembly rows):** live-30 / halfmir / wf-block right
  in the app; GUI fuzz 167–178 alive; CLI seeds 187 / 188 (core CLI) done. bin/guimass.sh now runs with HOME=/tmp/qa-home3 (the fuzzers
  drag root's persisted left panel wide enough to push the Mass properties panel off the window). Waiting for the 10-29 cut.
- **04:24 update (green c32e66f4):** blocker list re-confirmed at the top of TICKETS: only open regression P1 RUST-MIRROR-EXTRA-FACE,
  no open P0. In the app on c32e: live-30, halfmir, wf-block right; GUI fuzz 160–166 (2363 / 4b53) alive. Next: watch the cut
  (`gh release list -R yekta/noshape`), 30-minute smoke of the published release (rows as v0.4.12's, + halfmir 7214.602, the crash
  documents, draft-pool-hang), notes at the top of this file. Note for GUI scripts: the app keeps the left panel width between runs,
  so panel / dialog x positions move (585 / 650 / 840); read a full screenshot before cropping.
- **04:08 update (green 7d5be491 = + psui mesher step 2c, skasm SKETCH-VDIM-SIDE-ARROWS):** release-blocker list written at the top of
  TICKETS (04:05; re-confirm at 04:30): only open regression = P1 RUST-MIRROR-EXTRA-FACE; no open P0. Mesher A/B on 7d5b (boltdwg,
  live-30) identical, renders right. GUI fuzz 142–159 alive; CLI seeds 185 / 186 (core CLI) done. REGEN-SPEED on 7040: commits 91–136 ms,
  3rd undo 102 ms. Typing a length while drawing a sketch line takes no digits from xdotool on :110 / :131 (7d5b, 42f7, v0.4.12 alike;
  letters and Escape arrive; text fields take digits): an input-environment artefact — skasm saw the same on :103 ("xdotool digits
  didn't reach the app, letters did"); the key_down path is covered by skasm's GPUI keystroke tests (OTF-FIRST-KEY). SKETCH-VDIM-SIDE-ARROWS
  left unverified for that reason.
- **03:30 update (green 7040c88a = + skasm ASM-SELECT-OTHER, dx D13, bool a48c1227 / 4388b474):** verified ASM-SELECT-OTHER; in the
  app live-30 / halfmir (7214.602) / wf-block unchanged-correct. Core CLI 03:08 (current main code): volsweep = v0.4.12 except the
  intended fillet-oversize-min failure and the known cli-fillet-segv mirror case; shell / hole / feature / fillet / boolean matrices
  identical. FILLET-OVERSIZE single edge = live 1587. GUI fuzz 136–141 (a933) alive; 142–147 (7040) running; seeds 183 / 184.
- **03:17 update (green a9339ee7 = + core ae44d8d9 fillet oversize, skasm b7e933c3 F fit / 9d70ff72 triad box):** verified
  **CLI-SUPPRESS-SEGV** (seeds 171 / 174 replay clean with core's CLI 03:08, rel/k/core/0308), **FILLET-OVERSIZE-OK** (all live-answered
  cases, tickets/oversize2.py; the single-edge R25 / R45 still Ok, asked live REQUESTS 03:10), SKETCH-F-FIT (per live 1583),
  ASM-TRIAD-VALUE-STAYS. GUI fuzz 130–135 (6228) alive; 136–141 (a933) and CLI seeds 183 / 184 (core CLI, Rust on) running.
- **03:00 update (green 6228323b = + bool reversed-face loops / seams / Shell slab Common / tolerance 1e-5, psui mesher hand-off, dx
  D15):** in the app: live-30 60779.484 / 15848.357; **halfmir now 7214.602 / 2957.08 (right; HALF-MIRROR fixed by default via Rust,
  OCCT path still wrong)**; mirhole wall still 314.159 (RUST-MIRROR open); wf-block top-face Shell 5045.965 / 3956.429 (= v0.4.12).
  GUI fuzz 118–129 (0eb9) alive; CLI seeds 181 / 182 done (179 timed out on a 110-feature body, not a hang). Still no CLI with core's
  crash-guard fix for the seed 171 / 174 replays.
- **02:40 update:** big sweep done (cli/bigsweep.out): ~380 qa-scratch documents give identical per-part volume / area / face counts
  with the v0.4.12 CLI and bool's CLI 22:53 (Rust on), except the copies of cli-fillet-segv (RUST-MIRROR-EXTRA-FACE) and documents
  that don't open (bad-trunc, trunc, garbage, notdoc, vq34; same error both ways). GUI fuzz 116 / 117 (5f9c) alive; 118–123 running
  on both displays (0eb9).
- **02:32 update (greens 5f9cb1ca = + core 5ac53b95 crash-guard fix, dx 6b81b0ff silhouettes; 0eb90b5f = + bool 200a7530 / 0eb90b5f):**
  CLI-SUPPRESS-SEGV fixed by core (root cause = qa's stacks); qa replay needs a CLI with it (requested). DWG-E2E-SILHOUETTE: silhouette
  part fixed (Ø20 from two silhouettes, axis centerline from one), hover residual P3. On 0eb9: live-30 60779.484 / 15848.357, mirhole
  wall still 314.159 (RUST-MIRROR unchanged). GUI fuzz 110–115 alive; 116 / 117 running (5f9c); big sweep 305 / 387, no new diffs.
- **01:58 update (green 80253527, same code as 0a2a8c87):** GUI fuzz 106–109 (0a2a: live-30, halfmir, boltdwg, asm5) alive; CLI seeds
  176 / 177 / 178 done (documents Rust on = off). HALF-MIRROR also via Mirror New + Boolean union (union with a reflected body).
  Transform / pattern / advanced matrices v0.4.12 vs bool CLI identical. Running: broad sweep of 387 qa-scratch documents v0.4.12 vs bool
  CLI with Rust (/tmp/qa-bigsweep.sh → cli/bigsweep.out; 82 so far, diffs only cfsg = RUST-MIRROR and the deliberately broken
  bad-trunc), GUI fuzz 110–113 on :131, CLI seeds 179 / 180.
- **01:47 update:** crash-document sweep in the app (fd036a5c, cli/crashdocs-8ed2eeb4.out): all 16 open (10–142 s, 0.5–1.4 GB).
  HALF-MIRROR: a linear pattern joining half holes is right (reflection-specific); Feature mirror fine. RUST-MIRROR: extra seam circle
  edge in the hole. GUI fuzz series 106–109 on :110 (0a2a), CLI seeds 178 / 179 running.
- **01:43 update (green 0a2a8c87 = + bool 438ec212 / 838d3835):** **new P0 HALF-MIRROR-HOLE-INVERTED** (core; in v0.4.12 too): a half
  plate with a half Ø10 hole on the mirror plane, Part mirror Add → 7738.201 mm³ / 2642.92 mm² instead of 7214.602 / 2957.08 (one hole
  face reversed), in the app too (tickets/halfmir.py / .noshape); variants in tickets/halfmir2.py (half boss wrong with OCCT, right with
  Rust). RUST-MIRROR-EXTRA-FACE unchanged on 0a2a. GUI fuzz 101 / 102 (c87f) alive; crash-doc sweep 12 of 17 open fine so far.
- **01:35 update (green c87fd518 = + skasm 8ed2eeb4 / 24aaab66, psui mesher step 2 2ac8d541; not yet bool 438ec212 / 838d3835):**
  verified ASM-INTERFERENCE-NONE, ASM-OVERDEFINED-TEXT. Mesher step 2 A/B (wf-block, boltdwg): identical renders and triangle counts
  (could not confirm the toggle engages: no mesh.rust timer in the log). CLI seeds 176 / 177 fine, 178 / 179 running. Crash-doc
  sweep: cli-72L-died "NOT done" was my artefact (its content was all in the WAL; checkpointed the fixture). Waiting for a green with
  bool 838d3835 to re-run mirhole / topomatrix / rbbisect / volsweep / matrices.
- **01:30 update:** drawing V71 ✅ (Explode/Position ▸ Default · Explode 1 applies). GUI fuzz 100 (fd03, qa-1026-main) alive. Running:
  crash-document open sweep in the green app on :110 (/tmp/qa-crashdocs.sh → cli/crashdocs-<sha>.out), face sweep Rust on / off over
  the crash fixtures + fuzz bodies (cli/facesweep2-bool2253.out), CLI seeds 176 / 177. Note: tonight's tickets/cli-suppress-segv.noshape
  replaced an older fixture of the same name (only used by the crash-doc sweeps; no ticket referenced it).
- **01:25 update (green de7776da, no code change):** P0 CLI-SUPPRESS-SEGV second repro: seed 174 (gdb: 3 recovered fillet faults, then a
  SIGSEGV inside ____longjmp_chk with a mangled address). New P2 CYL-UNIFY-OPPOSITE (live 1584: two opposite extrudes of one circle =
  one cylinder face; ours two, both kernels; a mirrored rod merges with Rust, not with OCCT). Memory per regen on the 41-feature
  cli-fillet-segv: +60–100 MB per Extrude edit up to ~2.2 GB, flat after ~19 edits, same with OCCT only; qa-1026-main +5 MB per
  edit; live-30 flat → a bounded cache, no ticket. Seeds 172 / 173 / 175 fine and Rust on = off on their documents; 176 / 177 and
  GUI fuzz 100 running.
- **00:55 update (green fd036a5c):** RUST-MIRROR-EXTRA-FACE narrowed: a plate with a through hole mirrored onto itself (Add)
  keeps the hole wall split (2 × 314.159 mm²; OCCT / live one 628.319 mm²), seen in the app (tickets/mirhole.py, rust-mirror-min).
  bin/topomatrix.py (stacked cylinders, stacked plates with holes, side-by-side boxes, opposite extrudes) agrees Rust vs OCCT; the
  opposite-extrudes cylinder stays 2 faces in both (live asked, REQUESTS 00:51). CLI fuzz 172 / 173 fine; **174 segfaulted** at op
  173 (face query after two failed Shells); gdb replay running (cli/gdb-174h.txt; a second gdb sits on seed 175's CLI,
  cli/gdb-175h.txt).
- **00:41 update (green fd036a5c = + dx ff8a56f6 max/min edge, skasm 257abc58 F fit / a277db14 subassembly patterns, psui 020fd2e7
  own planar mesher):** verified SKETCH-F-FIT, DWG-MAXMIN-LINE, ASM-PATTERN-SUBASSEMBLY. Mesher A/B (bin/meshab.sh: NOSHAPE_MESH_RUST=0
  vs default, same binary, iso fit) on wf-block, live-30, boltdwg, cli-draft-segv, manyreg: pixel-identical, same triangle counts.
  Assembly drag (asm5 revolute pin stays) OK. CLI fuzz 172 / 173 (bool CLI, Rust on): 173 done, its document identical Rust on / off;
  172 near the end. GUI fuzz 98 (76ef, wf-block) alive; 99 (fd03) running.
- **00:08 update (green 76ef7009 = + dx 110dc605):** verified DWG-DANGLING-WALL, DWG-FORESHORTEN-JUMP. **P0 CLI-SUPPRESS-SEGV** stack
  (tickets/cli-suppress-segv-bt.txt): a guarded OCCT chamfer fault (ChFi3d_EvalTolReached) is recovered once at op 116, the same fault
  at op 119 jumps to a stale stack address → the crash guard does not survive a second fault in a session (in v0.4.12 too).
  Reliable repro: `NSCLI=<cli> python3 tickets/clifuzz_t2.py 171 125` (~10 min; dies at op 119). Fuzz 97 (76ef, hcd) alive; 98 running.
- **23:58 update (greens 10ea49ed / 43a3696e, no code change since):** **new P0 CLI-SUPPRESS-SEGV** (core): CLI fuzz seed 171 segfaults at
  op 119 (unsuppress Fillet 6 in a 63-feature body) 4 / 4 with bool's CLI (Rust on and off) and the v0.4.12 release CLI, so it is
  in the release already; standalone repro (tickets/cli-suppress-segv.noshape + tickets/supsegv.py) crashes 1 of 4, the GUI
  survived once. gdb attached to a seed-171 replay (/tmp/qa-gdbfuzz.sh → cli/gdb-171g.txt) for the stack. DRAFT-BUDGET-POOL edit
  loop 16/16 on 10ea; live-30 30 edits: RSS flat (no leak). SKETCH-MODEL-EDGE-SELECT residual confirmed fixed (10/10). D18 checked
  (+ P3 DWG-ARC-REF-FULL-CIRCLE). Face sweep Rust on / off: 18 of 19 documents identical (only cli-fillet-segv, RUST-MIRROR-EXTRA-FACE);
  seed 170's document identical. Note: copying a fuzz .noshape without its -wal gives "database disk image is malformed" (CLI exits
  without closing; bin/partq.py now copies the WAL).
- **23:22 update (green 10ea49ed = + dx angular as live 1576):** verified DWG-ANGULAR-SECTOR (+ P3 DWG-ANGULAR-LABEL-ANGLE: the
  label only slides along the bisector); SKETCH-F-FIT reopened (fit off-centre, far corner under the right strip). New **P1
  RUST-MIRROR-EXTRA-FACE** (bool; TICKETS › Rust Boolean; in the 10-29 blocker notes and Requests to the lead). Running: face-count
  sweep Rust on / off (bin/facesweep.sh → cli/facesweep-bool2253.out; 10 of 19 same so far), CLI fuzz seeds 170 / 171 with bool's
  22:53 CLI (cli/clifuzz-17{0,1}r.log). Fuzz 95 (5eb5, boltdwg) alive.
- **23:13 update (green 5eb5259b = + core 34cbea98 OCCT 0005 v2, skasm SKETCH-F-FIT, bool da75e17b):** **DRAFT-BUDGET-POOL verified**
  (draft-pool-hang doc opens in 21–26 s, cli-draft-hang2 61 s): no open P0 blocker from today's mains so far (blocker notes at the
  top of TICKETS updated). REGEN-SPEED on f11f: commits 104–206 ms (median 129, load ~20), 3rd undo 184 ms. P1 walk on 896123ac
  (new doc, 60×40 sketch + dims, Extrude 10, Fillet R5 → 23946.35 mm³ / 6767.81 mm² = analytic). Fuzz 93 (8961) alive, 94 (5eb5)
  running. bool CLI 22:53 (rel/k/bool/2253, has da75e17b + unlanded 66211f3c): matrices identical; volsweep identical except
  tickets/cli-fillet-segv.noshape: Part 1 1198.5436 → 1198.5819 mm³ and every one of its 15 parts has 1–3 more faces with the Rust
  Boolean (off = v0.4.12 exactly); per-feature bisect running (bin/rbbisect.py, cli/rbb-cfs-{0,1}.out). Drawing: V63 / D42 / CR17 /
  EX14 ✅, S20 / C9 🔧, TB25 noted; new P3 DWG-DATUM-PASTE-ATTACHED (live 1581).
- **22:49 update (greens 81506e89 = + bool Shell slab vertices, f11f45f3 = + dx 6f684708 angular sectors):** 81506e89: live-30
  60779.484 / 15848.357 and a GUI top-face Shell on wf-block 5045.965 / 3956.429 (= v0.4.12 CLI); bool CLI 22:19 matrices (shell,
  hole, feature, fillet, boolean) identical to their bool1934 baselines. Verified REVOLVE-AXIS-VERTEX, READOUT-VALUE-TOOLTIP.
  Drawing: ✅ T1 / V2 / A8 / SK7 / SK9 / SK10 / SK18 / SK19; 🔧 A4 (P3 DWG-NOTE-LEADER-ARROW, leaders have no arrowheads), A17 (P3
  DWG-RULER-SELECTOR-CLOSES); live answers → P2 DWG-ROTATE-VIEW-DIMS-ZERO (V44), DWG-HOLE-CALLOUT-ADD-LEADER raised to P2; D11 on
  f11f → P2 DWG-ANGULAR-SECTOR. Live asked: datum copy / paste (C9, REQUESTS 22:42). Fuzz 90 (e336, boltdwg) alive; 91 (f11f) running.
  DRAFT-BUDGET-POOL: core's land of 3a6e8122 still running (since 22:10); background wait active.
- **22:27 update (green c34f4406; e3368b77 = + skasm 000dfaf4):** verified SKETCH-USE-PRESELECT. Fuzz 88 (6114) and 89 (e336)
  alive (600 actions each, ~3 min). bin/volsweep.sh with bool's CLI 22:19 (rel/k/bool/2219, Rust on): all 19 documents identical to
  v0.4.12. Drawing ⏳ walk on boltdwg / hcd docs (bin/boltdwg.py, bin/hcdwg.py; display :131 is free and used for GUI checks while
  fuzz runs on :110, bin/q131.sh): ✅ A29 / A52 / A53; 🔧 A51 → P2 DWG-E2E-SILHOUETTE, V23 → P3 DWG-EDIT-SECTION-DIALOG, A56 → P3
  DWG-HOLE-CALLOUT-ADD-LEADER; ❌ A21 → P2 DWG-GROUP-ANNOTATION-MENU; P3 DWG-DIM-HOVER-STAYS (in v0.4.12 too). V44: after Rotate view
  the H / V dims read 0 (asked live, REQUESTS 22:18). Core committed 3a6e8122 (OCCT 0005 v2) for DRAFT-BUDGET-POOL, not landed:
  a background wait (until green contains it) is running; re-test tickets/draft-pool-hang-2133.noshape with bin/openwatch.sh then.
- **22:08 update (qa resumed on another account; green 61143838 = 58d8 + psui d33a327c + dx 61143838, copied 21:58):**
  DRAFT-BUDGET-POOL still endless on 61143838 (229 s, 3.5 GB); core has an uncommitted 0005 rework in its worktree (budget stops
  a pool job of its own thread) → re-test when green. Verified EXTRUDE-SKETCH-ROW-CHIP. Fuzz 87 (58d8) alive; fuzz 88 (6114,
  live-30, 600) running via new bin/fzrun.sh <seed> [n] [doc]. Next: drawing ⏳ A51–A53 / V23 / V44, release blockers 04:30.
- **21:52 update (green 58d89104 = bool 0b0f4fd8, copied 21:50):** on 1735d968 (= 59c8 code): interaction 3.4 ✅ (mate connector rest
  white 0.8, hover amber 0.4, selected amber 0.5 over the owner tint; = live decodes) + new P3 MC-SELECT-NO-READOUT; drawing V17, V47,
  D12 ✅. Fuzz 87 (58d8, live-30 copy, 600) running. Next: DRAFT-BUDGET-POOL re-check + rustbool on 58d8, then the remaining ⏳ rows.
- **21:40 update (green 59c8c51e):** drawing V22 ✅ (section line Flip / Edit section), T16 ✅; new P3 DWG-CENTERMARK-ALIGN (auto
  centermark menu lacks Align centermark). GUI Part › Export… › Parasolid 38.1 → in-app save path dialog → re-import with the v0.4.12 CLI:
  39430.0888 mm³ both ways. asm5 BOM panel columns = live. Still waiting on core for DRAFT-BUDGET-POOL.
- **21:31 update (green 59c8c51e, copied 21:28):** verified CURSOR-COUNT-UNDER-MENU (XFixes 32→24→32). Live answered 1577 / 1578 →
  P2 DWG-PROPERTY-FIELD (editor token, inserted properties default All uppercase), P3 DWG-SURFACE-FINISH-MENU (no Add leader, Flip /
  Paste, empty-sheet Paste); D19 → P3 DWG-CHAMFER-NOTE-LANDING. Fuzz 86 (59c8) alive. DRAFT-BUDGET-POOL: no core reply yet.
- **21:24 update (green 70eb094c, copied 21:18):** SKETCH-MODEL-EDGE-SELECT (skasm 1932d832 ray pick): selection never dropped any more
  (40/40), edge taken 7/10 at 0.15 s rest, 9/10 at 0.4 s → P2 residual. Release dry run on e4cc/70eb: kill -9 after Suppress →
  reopens suppressed ✓; Linear pattern hover + pick (Part 1, Direction face) ✓. DRAFT-BUDGET-POOL still open (no core reply yet).
- **21:14 update (green e4cccdff, copied 21:00; has core c1f98ed6 OCCT patch 0005):** **P0 DRAFT-BUDGET-POOL reopened**: the
  draft-pool-hang document never finishes opening (989f756b: 26 s); A/B and stack in TICKETS; lead asked. cli-draft-hang2 still
  opens. Fuzz 85 (e4cc) alive. Drawing V18, SK8 ✅. Live asked: note field / ANSI case (20:55), surface finish menu (20:58).
  bin/openwatch.sh takes BIN=noshape-green-old for A/B.
- **20:53 update (green 989f756b; 69ab5f37 has no app change):** drawing.md ⏳ pass: ✅ C1, EX5, T14, T21, T24, CR12, A14, A16;
  new P2 DWG-SHEETS-ROW-RENAME (K20: view rows not selectable, Shift+N rename look), P3 DWG-CHAMFER-ANGLE-PRECISION (S27),
  A45 surface-finish menu and the note-field / ANSI upper-case look asked from live (REQUESTS 20:55, 20:58); interaction 2.6 ✅.
  FILLET-OVERSIZE-OK unchanged on main 20:16. Next: the rest of drawing.md ⏳ (V17, V18, D12, D19, SK7–SK10, A51–A56),
  live answers, 04:30 blocker list, ~05:00 release smoke.
- **20:42 update (green 989f756b, copied 20:36):** Rust Boolean regression net: bin/volsweep.sh (19 model documents: perf parts,
  crash fixtures, fuzz bodies) gives identical volume / area / parts with the v0.4.12 CLI and bool's 20:16 CLI (Rust on); fuzz 84
  (e66f) alive; CLI fuzz 160 / 161 on the Rust CLI running (bx9n1netq). e73b8ce2 datum targets checked → P3 DWG-DATUM-TARGET-MENU
  (menu order, Paste, extra Move to, first label B1). Note: appstart overwrites app.pid, so stop the previous app before the next
  appstart (fz83's app was left running for 15 min).
- **20:40 update:** fuzz 83 (b8f4) alive. OK-ENABLED-AFTER-CLEAR withdrawn (live 1575: = ours). Rust Boolean watch, bool CLI 20:16
  (has e66f8a83 glue-pattern path) vs v0.4.12: patmatrix and bin/touchpat.py (touching part patterns ADD / NEW) identical; a
  feature pattern of a boss at the plate edge fails "Could not create all instances as entered…" in both (my setup, not a
  regression; not ticketed).
- **20:25 update (green b8f46ab6, copied 20:19):** **P1 GREEN-ICONS-PATH**: greens since 4b9d7eaf are built in /home/ngyekta/… and
  show no icons here (rust-embed debug reads assets from the build tree); workaround in place: a copy of main's crates/app/assets
  at /home/ngyekta/projects/noshape-wt/watch/crates/app/assets (+ empty crates/app-core) — refresh it if icons change. UI-look
  results on 4b9d7eaf before the workaround are not valid (model results are). Verified on b8f46ab6: SHOW-ALL-PARTS-MENU,
  HOVER-VERTEX-STAYS, TABLE-SHIFT-TAB-BLANK, NOTE-PANEL-UNDER-PROPS. Fuzz 83 (b8f4) running.
- **20:15 update (green 4b9d7eaf, copied 20:08; Rust Boolean on by default, pairs serial):** live-30-features 60779.484 mm³ /
  15848.357 mm² (= v0.4.12); Extrude 1 edits 168–673 ms at load 44–55 (REGEN-SPEED unchanged); wf-block Shell A/B vs 4994be03
  noisy (3.8–9.3 s both); fuzz body opens in 134 s (Shell 4/5 48/55 s); fuzz 82 (600) alive. Rust vs OCCT: bin/rustbool.py (8 plane /
  cylinder edge cases) and the volume matrices identical (bool CLI 19:34). 64-region extrude loop: 60 edits alive (4994be03).
- **19:58 update (green 4994be03):** core made patch 0004's pairs opt-in (58fb2592 / bce87760) and the green's OCCT is already serial:
  DRAFT-BUDGET-POOL's document opens (Draft 7 stops at 40 s) and BOP-PAIRS-GPF closed for the default build; re-test both when
  NOSHAPE_BOP_PAIRS_PARALLEL comes back. **bool 57f44b1d turns the Rust Boolean on by default (main, not green yet)**: early check
  with bool's CLI 19:34 (+ NOSHAPE_BOOL_RUST=1): bool / shell / hole / feature / fillet matrices identical to their baselines,
  live-30-features 60779.4843 mm³ / 15848.3569 mm² = v0.4.12. On the next green: GUI regen of the test parts, fuzz, matrices.
  New P3 OK-ENABLED-AFTER-CLEAR (live asked). Scripts: bin/matrun.sh (matrices with one CLI), bin/volq.py (volume of a doc).
- **20:00 update (green 4994be03, copied 19:40):** verified MATE-EXACT-FLIP-MOVER (GUI + CLI), drawing S8 sheet drag (= live but for a
  drag ghost → P3 DWG-SHEET-DRAG-GHOST), core ae7ce4a5 (64-region extrude: 64 parts, exact volumes, 1.6 s). **ASM-TRIAD-MENU reopened**:
  Move to origin only when the instance was picked in the graphics, not from the list. Live 1574: Revolve ✓ state = live; new P3
  MIRROR-DIALOG-STATE. Parity rows refreshed (sketch 14.34, six stale ❌ rows → ✅). Fuzz 81 (4994) running.
  Still open for 05:00: BOP-PAIRS-GPF, DRAFT-BUDGET-POOL (no core response on main yet).
- **19:32 update (green b184b401):** fuzz 79 (live-30) and 80 (drawing doc) alive. New: P3 DWG-CIRCLE-FACETS (drawing-sketch circles
  are 16–24-gons), P3 HOLE-TABLE-BUTTON (live 1573: no button without an unsuppressed Hole; suppressed Hole row reads "Hole").
  P1 walk on b184: revolve 28274.334 mm³ / 7539.822 mm² and mirror+merge 56548.668 / 13194.689 = analytic; Mirror New → Add
  once the plane touches (std edit logic, = live). FEATURE-MIRROR-COPY-FULL-DEPTH still 9500 on main 17:09. Asked live: Revolve /
  Mirror ✓ state with a required field empty (ours: ✓ green). GUI loops on the 54-feature fuzz body are impractical (7.5 s GPU
  frames). Removed my dead-pid crash markers in /tmp/noshape-regen (left other agents' 1598756 / 1598789).
  Next: verify 19f2d38a ASM-TRIAD-MENU, 556b8fcf MATE-EXACT-FLIP-MOVER, ae7ce4a5 (parallel extrude regions: watch for crashes),
  5b55c884 (sheet drag) when green; 04:30 blocker list; ~05:00 release smoke.
- **18:58 update (green b184b401, copied 18:12):** **P0 DRAFT-BUDGET-POOL** (A/B with NOSHAPE_BOP_PAIRS_SERIAL=1, repro doc in
  tickets/), early 10-29 blocker notes at the top of TICKETS. Verified SKETCH-S-INSPECT-TOOLS (root profile restored), drawing S6
  Change configuration. SHELL-SLOW note: failing shells take up to a minute on the fuzz body. Fuzz 78 (87dd) alive. Asked live:
  Hole table panel with no holes (P3). Scripts: bin/editloop2.sh (regen-aware edit loop), bin/openwatch.sh (open + RSS watchdog).
- **18:25 update (green 87ddb793, copied 18:08):** verified DIALOG-EXPR-SCOPE, DIALOG-AC-ENTER, SKETCH-HINT-OVERLAP,
  SKETCH-RECT-DROPDOWN-NAME. **BOP-PAIRS-GPF: a second crash**, the watcher's debug CLI (main 17:09) segfaulted in
  BOPAlgo_PaveFiller::ForceInterfEF (CLI fuzz seed 152, a Shell); replays of that Shell (5×) and 80 GUI Extrude edits on
  live-30-features didn't crash: a rare race. Live answered 1568–1572 → new P3 SKETCH-DIM-CURVE-PAIR, P3 DWG-INFO-TOASTS,
  P3 EXTRUDE-SKETCH-ROW-CHIP; CURV-GAUSS-NOISE and SKETCH-USE-PRESELECT confirmed by live. Fuzz 78 (87dd) running.
  Careful: the box hit OOM at 18:02 (earlyoom killed live's Chrome renderers); a debug CLI fuzz grows to 3 GB, run one at a time.
  Next: SKETCH-S-INSPECT-TOOLS (needs Preferences › Shortcut toolbars, restore after), BOP race hunting on 87ddb793,
  SKETCH-MODEL-EDGE-SELECT once skasm answers.
- **17:45 update (green 5267fdaf):** **P0 BOP-PAIRS-GPF**: the green app died (GPF in IntTools_Context on a pool
  worker, dmesg + addr2line) while a Part mirror previewed on a 54-feature CLI-fuzz document; likely f024fd0d (patch 0004).
  Intermittent (2nd try fine). Repro attempts running: Extrude 1 edit loop on live-30-features (bin/editloop.sh, el-a.log).
  Also: that fuzz document opens in 2 min on both 5267fdaf and 78958d0f (Shell 4 / 5: 27–34 / 55–58 s, SHELL-SLOW). GUI fuzz
  77 (5267, 600 actions) alive; CLI fuzz 150 / 151 on the watcher's debug CLI (main 17:09) running. P1 walk on a new Part
  Studio (rectangle + dims, extrude, shell, mass properties = analytic) fine; MENU-TRUNCATE = live (250 px cap).
- **17:15 update (green 5267fdaf, copied 17:01; has core f024fd0d OCCT patch 0004 threaded pave filler, bool e0197071
  Rust Boolean off by default):** REGEN-SPEED A/B vs 78958d0f: no clear gain, still over 200 ms (ticket note). Fuzz 77
  (5267, live-30-features copy) running. Not yet green: df97926c (SKETCH-HINT-OVERLAP, SKETCH-RECT-DROPDOWN-NAME),
  f94b3275 (SKETCH-S-INSPECT-TOOLS), a2dea2fd (DIALOG-AC-ENTER), 9d0a3bf6 (DIALOG-EXPR-SCOPE): verify those next.
- **17:00 (green 78958d0f):** feature-list pass on live-30-features: suppress 206 ms, reorder 137, rollback drag 44,
  edit while rolled back 99, delete a used sketch 201 (Hole red, tooltip text), roll to end 457, cached undo / redo 2–3 ms;
  Extrude 1 edit 508 ms. **SKETCH-MODEL-EDGE-SELECT reopened**: in a sketch a model-edge click still misses ~4 in 10
  (clears the selection); hit rate rises with hover time (1 s: 5/5); Part Studio 15/15. New: P2 SKETCH-USE-PRESELECT
  (U ignores a preselected edge; live asked), P3 CURV-GAUSS-NOISE (Gaussian curvature map stripes on cylinders; live
  asked). sketch.md 6.10 (arc-end tangent inference) ✅ on 78958d0f, 11.4 ✅ (d2357ee5), 8.11 ❌ (reopen).
  Not bugs: Esc keeps the selection (= live); "Restore" in the sketch-cancel toast works while the toast is up.
  Open live asks: Gaussian curvature look (16:45), Use with preselection (17:05), plus session 5's drawing toast lifetimes.

## Session 5 (qa, another account, from 10-28 11:00; green 64997436)

- **16:29 update (green 78958d0f):** live 1566 / 1567 → P2 DWG-PANEL-ESC-STACK (Esc doesn't close View properties /
  Table; panels stack), P3 DWG-TABLE-SHIFT-EXTEND. Verified: drawing V51 / V52 / TB19, workflow-drawing D8 (callout "2") /
  D12 (R14 DXF entities), assembly L24 / R13 (rigid icon) / I7, workflow-assembly A18, sketch 3.13 (custom shortcut) /
  8.18. Open live asks: drawing info toast lifetimes, curve-to-curve dimension. Tip: Preferences and the documents page
  are separate X windows (send keys with xdotool --window; move them off-screen when done).
- **16:16 update (green 78958d0f, copied 16:10):** 307b619b verified (view paste into another document → "Views
  could not be copied between documents."). Fuzz 76 (7895) alive. New from live 1564 / 1565: P2 ASM-PATTERN-SUBASSEMBLY
  (Move to new subassembly must carry a dependent pattern, with live's confirm modal), P2 DWG-CONSTRAINT-PRESELECT
  (drawing constraint keys must apply to a preselection). Also new: P2 SKETCH-F-FIT (F in a sketch doesn't fit a far
  rectangle; same on 8627322e). Verified workflow-assembly 2.4, sketch 7.22 / 8.10 / 4.38 (DXF) / 14.8, drawing TB11.
  Open live asks: table Shift+click, View properties Esc, curve-to-curve dimension.
- **16:00 update (green ff379982):** fuzz 75 (ff37) alive. New: P3 ASM-INTERFERENCE-NONE (assembly check with no
  clash stays blank; live says "No interferences"), P3 DWG-CELL-MERGE-GREY. Live answered 1563 (Surface extrude takes
  no part edges = ours). Asked live: C17 pattern after subassembly dissolve, drawing select-first constraint keys, View
  properties Esc / overlapping Table dialog, table Shift+click (behaviours 1497 vs 5500 disagree). Verified: assembly
  T12 / L14 / L23 / C17 / C20 (C9 → ticket), drawing CR2 / CR3 / CR8 / CR13 / T12 / T17 / T18 / K13 (tool-first) / A36 /
  A38 / A39 / V43 / V53 / TB6.
- **15:40 update (green ff379982, copied 15:40):** INSTANCE-NAME-STALE verified (Pin <1>). Live answered 1561
  (offset toast is sticky → TOAST-AUTOHIDE withdrawn) and 1562 (Show all = ours; live adds "Show all parts" → new P3
  SHOW-ALL-PARTS-MENU). Asked live: does Surface extrude take part edges (ours doesn't highlight them). Verified more
  rows: navigation 1.2 / 1.4 / 1.19 / 3.4, interaction 1.14, assembly A6 / K8 / L21 / X1–X4, feature-sweep MC 4 / face
  pattern 9, surfaces 2 (cancel half). Fuzz 75 (ff37) running.
- **15:30 update (green 8627322e):** fuzz 74 (8627) alive. New: P3 HOVER-VERTEX-STAYS (a rim vertex's hover dot stays
  after a jump out of the graphics; not a regression), P3 CURSOR-COUNT-UNDER-MENU (count cursor stays under an open
  context menu). Verified: navigation 1.8 / 1.12 / 1.17 (pixel-measured), interaction 3.8, sketch 1.7a / 4.29 / 14.2 /
  14.7 / 14.33 / alignment guide, part-studio 5.16 / 10.7a / 11.5, chrome-sweep SM4a–h, l (sheet metal table), p2-look
  DL12, mates MT14 / MT15 (CLI), import matrix 0 errors over 143 samples (v0.4.12 CLI).
- **15:07 update (greens f8014efa → 5f6a908b → 8627322e):** verified **P1 SKETCH-MODEL-EDGE-SELECT** (line + model
  edge both select, B → Parallel), CURVE-ROW-NO-HIGHLIGHT, PREFS-WHEEL-DOUBLE-SCROLL, 21eec57b (parts list properties
  saved with the studio, not undoable; folder menu state 4), drawing D39 (linear and diameter overrides), A44 (surface
  finish keeps placing until OK). New: P2 ROW-TOOLTIP-WIDE-PANEL (no feature-row tooltips once the list is widened, since
  v0.4.12), P3 AGENT-ELLIPSE-DIM-VALUE (agent API reads an ellipse axis dim at 2×), P3 TOAST-AUTOHIDE (held: live asked).
  Parity: part-studio 6.16 / 7.7 / 10.1, sketch 8.7a / 11.12a / 14.3 / 14.4 / 14.36, advanced 4.1 / ADV12 / SK1 / hole
  defaults, assembly R12 / D13, assembly-sweep 8 / 23, derived 9, surfaces 17 / 19, feature-sweep L45, sketch-tools SK5.
  Fuzz 72 (f801), 73 (5f6a) alive; 74 (8627) running. Live asked: offset toast lifetime, Show all scope.
  Note for GUI tests: HOME=/tmp/qa-home has the left panel at 710 px (row tooltips hidden there); use /tmp/qa-home2
  (default width) for tooltip checks.
- **13:35 update (green f8014efa, copied 13:27):** **SKETCH-START-INFERENCE verified** (GUI, qa-scratch/inf.noshape:
  arc end → Tangent stored, slanted line end → Perpendicular stored, its start → Parallel, H / V still win). **REGEN-SPEED
  re-timed with the mesh cache: no clear gain** (edits 725 / 691 / 606 ms at load 35, 426 / 165 / 198 at load 30, 3rd undo
  131 ms; the fine refine still meshes the whole part, 82–166 ms). drawing D39 linear override = live (prefix / suffix /
  parens / above kept, underline, clearing restores). cursors.md 38 / 39 verified (4c97692e). v0.4.12 CLI: surfaces 17 / 19,
  feature-sweep L45 / L45b. Fuzz 72 (f801) running. 21eec57b (psui) is not in f8014efa: verify on the next green.
- **13:09 update (green 4c97692e, no newer green since 12:50):** fuzz 71 (4c97) alive. Live 1557/1558 answered → P3
  DWG-TOOL-HINTS-PREVIEW (no drawing hints in live; cursor previews instead), DWG-FORESHORTEN-JUMP updated (live has no
  Foreshorten on the radial menu). assembly.md C23 / D6 / D17 / F6 / F8 / L13 / N9 / N10 verified; sketch 7.25 / 9.5.
  Asked live: assembly over-constrained mate texts (D21), assembly Select other (K27). Agent API query_measure = GUI = live.
  Main has b7cd7b8c (SKETCH-START-INFERENCE fix), aeb6e097 / fd6da984 (mesh cache), 368d5137 (dx D39), 21eec57b (psui) not
  yet green: verify those first when the watcher moves.
- **12:53 update (greens 9da19774 → 4c97692e):** verified FOLDER-MENU-ROLL-TO-HERE residual (1649c27d) and
  MATE-CONNECTOR-PANEL-HIGHLIGHT (c9ed5cdb) on 4c97692e. Drawing: A6, A13 (diagonal fraction tofu → DWG-NOTE-DIAG-FRACTION),
  A42 (→ DWG-GDT-MENU-ORDER), K25; live 1555/1556 answered → P3 DWG-LINE-MENU, P3 READOUT-VALUE-TOOLTIP. Fuzz 71 (4c97)
  running. Waiting for a green with b7cd7b8c (skasm's SKETCH-START-INFERENCE fix) and core aeb6e097 / fd6da984 (display mesh
  cache): verify the inference cases (arc end tangent, line end perpendicular) and re-time REGEN-SPEED.
- **12:43 update (green 9da19774):** fuzz 70 (9da1) alive. Drawing pass on qa-scratch/cbd.noshape (counterbore plate +
  ISO A3 drawing, bin/cbdwg.py): D3 wall thickness, D5, D7 ordinates, D10 (ordinate group red after Suppress + Update) = live;
  filed P2 DWG-DANGLING-WALL (the wall-thickness dim stays black when its circles go), P3 DWG-MAXMIN-LINE (Ctrl+M won't take
  a straight edge), P3 DWG-FORESHORTEN-JUMP (label collapses onto the rim; live look asked), P3 DWG-PALETTE-VALUE-EMPTY.
  Sketch: mirror (selection-first), offset (live's Enter → 5 mm box → 3), slot (Ø20, no box) = live.
- **12:28 update (greens 8bb8a6d1 → 9da19774):** fuzz 69 (8bb8) × 600 alive. Live answered 1547–1553: filed P3
  BODY-NAME-BY-TYPE (core), P3 GROUP-ROW-ERROR (skasm); SKETCH-START-INFERENCE confirmed; sketch 2.8 and assembly-sweep 5
  = live; SKETCH-HINT-OVERLAP → live has no sketch tool hints at all. Verified: drawing S19 / A7 (format layers, lock),
  K22; core-workflow 2.17 / 2.18 / 3.12 / 3.14 (core-workflow now 65/65 + 1 known ❌); analysis MP1–MP10 (measure
  readouts vs live, new rows); derived CRASH1; advanced 3.8. SHELL-SLOW A/B: no change vs v0.4.12 (4–6.5 s at load 40–54).
  103cd81d re-check: rectangle glyph owners = live, but vertical-edge glyph side and corner Coincident glyphs still differ
  (SKETCH-RECT-DIM-GLYPHS note); new P3 SKETCH-VDIM-SIDE-ARROWS. Asked live: drawing line "Move to", status area unit.
  Next: c9ed5cdb (MATE-CONNECTOR-PANEL-HIGHLIGHT) and 1649c27d (folder Roll to here) when green; fuzz 70; drawing.md rows.
- **12:02 update (greens ea572159 → 8cd3c4da):** fuzz 68 (8cd3) × 600 alive. Filed **P1 SKETCH-MODEL-EDGE-SELECT** (skasm: in
  a sketch a click on a model edge selects nothing and clears the selection; also in v0.4.12), P1 (raised) SKETCH-START-INFERENCE,
  P2 RIB-CHAIN-NORMAL (core: L profile Normal rib fails; live +160), P3 SELECT-OTHER-POS (psui: popup 77 px low), P3
  API-ASM-RELATIONS (dx: assembly_list has no relations). Verified: feature-sweep 6 (loft texts), 7 (sweep + live's whole thin
  sweep matrix, bin/thinsweep.py), 8 (rib bodies per profile); assembly-sweep 6 7 12 13 16 17 25 30 32 35 M4 M5 (E1/E2/E3/E5/E8
  texts = live); sketch 7.10 10.7 11.22; chrome-sweep FL4 (look = live, position off). Live asked: assembly E2 Group row state.
  Next: verify 103cd81d (skasm rectangle glyphs) and dx 1c716428 / bd60d26d on the next green; sketch.md 8.8 / 9.5 / 14.x;
  assembly-sweep 8–11 / 19 / 29 / 33.
- **11:40 update (greens 64997436 → ea572159):** fuzz 66 (6499) and 67 (ea57) × 600 alive. REGEN-SPEED on 64997436: 3rd
  undo 131–251 ms (was ~1300 at 09:27), edits 201–606 ms at load 24–30 (ticket note). Verified: ASM-XT-ROUNDTRIP-NAMES dx
  half (ea572159: x_t carries "Pin" etc., re-import "Pin <1>"), sheet-metal SM8–SM12, feature-sweep L56 + row 12 (all 21
  flush-wall cases = live, bin/flushwall.py / flushwall2.py), sm-joints 1, import-matrix g50 F18/F11 (F19 now +0.00004),
  sketch 6.9 / 8.7 / 14.25, assembly-sweep 1–4 (relation texts, bin/relerr.py). Filed P2 INSTANCE-NAME-STALE (skasm: part
  rename doesn't rename its instances), P2 SKETCH-MENU-ESC (skasm, regression of 14.9), P2 SKETCH-START-INFERENCE (skasm:
  a line's first click on an existing endpoint gives no tangent / perpendicular inference; cause in sketch_mode chain_end).
  Live asked: sketch 2.8 (constraint list dimming), SKETCH-START-INFERENCE confirm, relation after its mate is deleted
  (ours deletes Gear 1 with it). NIST open on ea572159 at load 44: preview 5.2 s, background refine 36 s (llvmpipe).
  Next: assembly-sweep rows 5–13 / 16–19 / 23 / 25, sketch.md 7.x / 9.5 / 10.7 / 14.x, fuzz 68.
- **11:17 update (green 64997436):** fuzz 66 (left running by session 4, 64997436) finished alive. workflow-advanced-part-studio:
  1.5, 1.7 (a click on the circle's centre takes its point, off-centre the region), 3.3, 3.9, 3.10 (Plane 1 row fills Mirror
  plane: ADV1 fixed there too), 4.2 (81.147), 4.5/4.5b/4.5c (thread edge pick, "20 tpi", face split: ADV7/ADV8 fixed), 4.8
  (rib 10550), ADV3 (error prefix), ADV4 (countersink rows) verified; ADV2 loft still 5927.755. workflow-surfaces: SF2, SF5,
  SF6 (never ticketed; now fixed on the v0.4.12 CLI, bin/sfcheck.py / sfcheck25.py), SM12, SF1, SF8 fixed. Filed P2
  CURVE-ROW-NO-HIGHLIGHT (psui), P2 FILL-MERGE-WITH-ALL (core, = qa5's SF7). Live asked: the open sheet's name after Delete
  face › Leave open (ours: two bodies both "Part 1"). Not bugs: feature dialogs are rgba(255,255,255,.95) as live; enum
  selects open a search input as live. Docs: qa-scratch/adv18 (loft), adv3 (fillet+draft), adv4 (rib/helix/thread), sf7
  (open box) via bin/adv18.py, adv3.py, adv4.py, sf7doc.py on the v0.4.12 CLI.
  Next: REGEN-SPEED on 64997436 (f8a21d5f core timings), workflow-sheet-metal (10/15), sketch.md T-rows, assembly-sweep.

## Session 4 (qa, another account, from 10-28 02:13; greens 41f60e47 → 67f88fd1 → 7929b13a → 52ca0b97 → … → b504234e → 2960a143)

- **10:56 update (green c38eb9cf):** Parasolid 30.0–31.1 assemblies import (XT-ASM-VERSIONS note); f3c804b9's line case = live, rectangle case filed P3 SKETCH-RECT-DIM-GLYPHS (+ live glyph rules); P3 SKETCH-RECT-DROPDOWN-NAME; P2 ANSI-TEXT-ALIGN-DEFAULT (ANSI drawings use ISO's "Align with dimension line"). Verified: workflow-assembly Replicate rows, 2.6, 2.8, LI3, SV1; workflow-drawing 1.4, 1.6, 1.10, 2.6, 2.7, D6, D13, D14; export-roundtrip re-run (Rhino export now works: EXP1 gone). Not bugs after checking: Replicate 'no identical geometry' (I'd picked the hole's bottom edge), STL round trip ×1e-9 (live's defaults: export m, import doc unit). Fuzz 65 (c38eb9cf) alive.
- **10:35 update (greens 32d67025 → 6acf6b94):** verified EX10 (DXF strikethrough by version), EX11 banner, TB9 (general + hole table corners). Filed P2 DIALOG-EXPR-SCOPE (dialog shows a #var's end-of-list value), P2 DIALOG-AC-ENTER (DIM-AC-ENTER's dialog half still open), P3 API-VAR-REDEFINE, P3 ASM-TRIAD-MENU. Checklists: workflow-variable-studios all rows verified; workflow-import-edit all CLI + GUI rows; workflow-import-matrix from the 06:29 run + IM3; workflow-assembly 1.x, 2.1, 2.5, 3.4–3.7, 4.7, A1/A4/A8–A11, PT1/PT2, LI2, DOC5, CX1, SV1 (MO1 fails → ASM-TRIAD-MENU). Fuzz 63 (32d67025), 64 (6acf6b94) alive. Scripts: bin/impedit.py, bin/lpdir.py, bin/mt11.py, bin/mtflip.py, bin/mtmove.py.
- **10:15 update (greens c82818b7 → 6570fa0d → 32d67025):** verified XT-ASM-VERSIONS, DATUM-SCALE-DETACHED, DARK-DRAWING-TOOLBAR (c82818b7), OBJ-ZIP-MSG (6570fa0d); API-CONFIG-NAME-KEY closed as not a bug (stale doc from before 0d75aa8e). Filed DARK-DRAWING-PANEL-CONTROLS (P2), DRAWING-SCALE-LIST-NARROW, PREFS-SELECT-LIST-DETACH, MATE-EXACT-FLIP-MOVER (needs skasm to reconcile two live notes), MATE-CONNECTOR-PANEL-HIGHLIGHT (P3). Preferences D5–D15 + P6 verified in dark on c82818b7 (only P15 left). workflow-mates: MT11 (bin/mt11.py), 14, 20, 68–70, MT9 verified; 67 and MT4 fail. Fuzz 61 (c82818b7), 62 (6570fa0d) alive. Root profile restored (light theme, default sketch S toolbar). Next: EX10 on 32d67025, fuzz 63.
- **09:50 update (green 97c7aae3 → c82818b7 at 09:32):** Preferences D11 (Sketch list offsets 17/6/205/10 px, icon→label 13 px = prefs/04) and D12 (Save stays enabled after re-unticking) verified on 97c7aae3; P9 re-checked: Extrude ticked → first S button, but Section view / Measure ticked + saved never reach the sketch S toolbar → filed P3 SKETCH-S-INSPECT-TOOLS. Filed P2 PREFS-WHEEL-DOUBLE-SCROLL: one wheel notch over the Keyboard shortcuts or Sketch list scrolls the list and the page (69 px) together (gpui div scroll listener never stops propagation; likely every nested scroller). Fuzz seed 61 on c82818b7 running; next: verify XT-ASM-VERSIONS, DATUM-SCALE-DETACHED, DARK-DRAWING-TOOLBAR on c82818b7.
- **09:28 update (greens 7e88e3ab → 97c7aae3):** verified ASM-K-IMPLICIT-MCS (7e88e3ab; residual: bare triad, live disc + triad),
  ASM-MC-LIST-ORDER, ASM-XT-ROUNDTRIP-NAMES and the folder guide's end tick (97c7aae3). Filed P3 API-CONFIG-NAME-KEY (the API
  takes {'Size': 'Large'} by display name, stores and ignores it). Rows: exploded 2 14 15 EXV1; configured-assembly 3 5 8
  CA5 CA6; p2-look AL2 AL3 DL1 DL2 DL6 DL14; workflow-derived DER9 DER13 DER14. REGEN-SPEED on 97c7aae3 unchanged at load
  ~30. Fuzz 59 on 867a7720 alive; 60 on 97c7aae3 running. (A 08:59 app exit was my own `timeout 1800`, not a crash.)
- **08:18 update (greens c725f68f → 867a7720):** verified VIEW-LABEL-TOGGLE (residual: no preview before ✓, Prefix / Letter /
  Suffix rows hide when unticked) and DRAWING-BOX-SELECT (867a7720). On c725f68f: FILLET-OVERSIZE-OK unchanged; REGEN-SPEED
  A/B at load ~45 = 6444d892 (3rd undo 1.4–1.6 s); SHELL-SLOW on the v0.4.12 CLI 0.5–1.05 s (3–4× faster than 10-27).
  workflow-derived DER9 DER13 DER14. Fuzz 58 on c725f68f alive; 59 on 867a7720 running.
- **08:02 update (greens 6444d892 → c725f68f):** verified ASM-MENU-WRAP, ASM-MATE-MENU-SEPARATORS, CALLOUT-ON-DIMENSION,
  CALLOUT-ALIGN-MISSING, DIM-PALETTE-DROPDOWN-COLLAPSE, BALLOON-WRONG-ITEM (6444d892); MATE-LIMITS-OPPOSITE-SIGN,
  ASM-SELECTED-EDGES-DARK, DWG-REVOLVE-SEAM (c725f68f). NOTE-PANEL-UNDER-PROPS still clipped for a table near the
  sheet's top-right (noted on the ticket). Live answers: 1540 → P3 OBJ-ZIP-MSG (our OBJ reader is exact: live's own .obj
  72215.0759 = live); 1541 → P3 ASM-MC-LIST-ORDER. Fuzz 57 on 6444d892 alive; 58 on c725f68f running.
- **07:08 update (green 2292bf8c):** fuzz 56 × 600 alive. Filed P2 MATE-LIMITS-OPPOSITE-SIGN (Revolute limits act on the
  negated value: at the max the label reads 270°, typed in-range values clamp to 0; also with aligned connectors) and P3
  ASM-K-IMPLICIT-MCS (`k` shows no mate-implicit connectors). Verified on the qa5 mate doc (bin: /root/qa5-scratch/pass10/
  mkmate.py via the v0.4.12 CLI): workflow-mates 5 / 15; assembly.md D5 D19 D20 F4 M14 R1 X5 (K4 and R11 ❌); assembly-sweep
  14 15 18 24 28. CLI rows on v0.4.12: sheet-metal loft / bend / jog, 400-hole plate (same geometry, 5–9 s per step).
  Open question to live (REQUESTS 07:10): assembly.md F1, ours lists a later Mate connector above an earlier mate.
- **06:48 update (greens e8ca768f → d2357ee5 → 2292bf8c):** verified NUMBER-FIELD-ERROR-MARK, SKETCH-FILLET-EQUAL,
  SKETCH-FILLET-STUCK-RADIUS (b) (d2357ee5); SKETCH-ENTER-NO-PLANE (toast residual: ours hides in ~11 s), LEFT-RAIL-WHERE-USED
  (2292bf8c); ASM-CHANGE-CONFIG-ICON, VAR-NAME-PINK (98667558); part-studio 7.7 (e8ca768f). Filed P2 XT-ASM-VERSIONS (live's
  Parasolid assembly exports 12.0 / 28.1 / 33.0 / 33.1 / 37.1 fail to import). Import matrix + export round trip re-run on the
  v0.4.12 CLI (rows verified; I1 now inside live's band; OBJ zip re-import asked of live). Assembly-sweep rows 20 21 22 26 27.
  Fuzz 55 on 98667558 alive; 56 on 2292bf8c running.
- **06:15 update (greens c56b5367 → c8239e05 → 98667558; v0.4.12 published 05:49, artifact smoke all OK):** verified
  MASS-MC-FIELD, ASM-PARASOLID-FLAT, STRIP-CLICK-THROUGH (c56b5367); FOLDER-MENU-ROLL-TO-HERE, ROLLBACK-BAR-IN-FOLDER (end tick
  still missing), DERIVED-PICK-CHIP (c8239e05); count-field Enter two-step (98667558). Filed P3 ASM-XT-ROUNDTRIP-NAMES
  (re-imported own x_t assembly lists instances "<1>"…), P3 NUMBER-FIELD-ERROR-MARK (live 1533; selection-field marking
  is already = live). Fuzz 54 on 2960a143 alive; 55 on 98667558 running. Live answers 1532 (SKETCH-ENTER-NO-PLANE) and
  1535 (VIEW-LABEL-TOGGLE) added to their tickets.
- **05:50 update (greens b504234e → 2960a143; v0.4.12 not published yet at 05:50, still v0.4.11 Latest):** Filed P1
  FEATURE-MIRROR-COPY-FULL-DEPTH (core: Feature mirror with Reapply off copies a boss as deep as the whole part, 9500 vs
  live 9000; also in v0.4.11), P3 ENCLOSE-NO-REGION-MSG, P3 FOLDER-MENU-ROLL-TO-HERE, P3 ROLLBACK-BAR-IN-FOLDER (live 1534).
  Verified on 2960a143: HOLE-TABLE-MENU, HOLE-TABLE-FILLETS, XT-ASM-SCALE (x_t import real size, ~10 s), assembly filter
  popover (1519), part-studio 3.19 see-through result faces. REGEN-SPEED A/B: 2960a143 median 167 ms vs b504234e 212 ms
  back to back (load 22–28). ADV2 loft still 5927.755. Rows: advanced 4.2b 4.9 3.6b 6 (3.10b ❌); feature-sweep Mirror
  fields, Enclose empty (row 3 ❌), L45b ×2 fixed; chrome-sweep RP0–RP6, FD2 FD4 FD9, FL7 FL10 (FL5 ❌). Asked live: Enter
  in a pattern's Instance count (ours commits on one Enter, Depth needs two). Fuzz 54 × 600 on 2960a143 running.
- **04:20 update:** 05:00 blocker list pushed at the top of TICKETS (no new P0; open P0s FILLET-OVERSIZE-OK, REGEN-SPEED /
  COMMIT-LATENCY, SHELL-SLOW, BOOL-THREAD-CRASH are all in v0.4.11). Fuzz 51 / 52 on 1b81b7ca alive. FILLET-OVERSIZE-OK
  re-checked on 1b81b7ca (R25 D-shape, no error). Filed P2 CALLOUT-ON-DIMENSION, P3 CALLOUT-ALIGN-MISSING (dx). Rows:
  assembly C1 C21 C22 F10 I4 I12 K13; drawing S4 V58 V66 V69 V72 (D41, A26 ❌); cursors 42 52 80; interaction 6.2;
  feature-sweep Draft 0°, Move face up-to; release-smoke pre-check: Linear pattern Feature mode Direction hover / pick OK.
  Next green should carry 4fa9cdf1 (REORDER-MISSING-MSG stale tooltip), c1f5d69c (ASM-TOOLSEARCH, ASM-CHANGE-CONFIG-ICON),
  4658e826 (FS completions as snippets; CTRL-C-PART), 3062ec50 (dx view label prefix / suffix): verify those, then the
  05:00 release smoke (checklist below) on the release's tarball and the green at its commit.
- **04:00 update (greens da18f886 → 1b81b7ca):** fuzz 49 / 50 on da18f886 alive (51 on 1b81b7ca running). Verified: da18f886
  SKETCH-FILLET-STUCK-RADIUS (c) (a whole-leg fillet types smaller; (b) max-fit preview + Enter commit still unlike live),
  0637de45 dual row (D34), e3fd499b see-through picks (part-studio 2.23) on 1b81b7ca. SKETCH-FILLET-EQUAL still open for
  equal radii. Filed: P2 DIM-PALETTE-DROPDOWN-COLLAPSE (dx), P2 MASS-MC-FIELD (psui, regression of interaction 5.4),
  P3 ASM-MENU-WRAP, P3 ASM-MATE-MENU-SEPARATORS (skasm); ASM-FOLDER-UNPACK withdrawn (my crop cut the menu: crop menus whole!).
  Rows: assembly.md C24 F2 F3 F5 F12 K26 K29 L4 L10 L12 L16–L19 M4 M8 M10 M11; part-studio 5.4b 6.24 7.6 10.8 2.23; sketch
  11.3; surfaces 11 (1200 mm²); chrome-sweep TS1 TS2; keyboard-mouse arrows. interaction 3.6 can't be judged here (frames
  ~0.5 s under lavapipe at load 30).
- **03:30 update:** fuzz 47 / 48 × 600 on 7929b13a: alive. REGEN-SPEED on 7929b13a (load ~30): median 378 ms, 3rd undo
  392 ms; SHELL-SLOW: wf-block top-face shell 2.6 s / 1.7 s in the app. Filed P3 TABLE-SHIFT-TAB-BLANK, P3
  NOTE-PANEL-UNDER-PROPS (dx). Live asked: auxiliary view label checkbox. Rows: drawing.md T5 T7 T10 T11 V10–V13 V16 V36
  V37 V41 V50 D27 A2 A3 A10–A12 A37 A40 A47 A48 EX7–EX9 S2 S7 S10–S12 S23 S26 S34 S35 TB1 TB8 (K24 ❌);
  part-studio 1.24 3.18 5.6 5.8 5.8b 9.14; sketch 14.45; chrome-sweep CM1 CM3 CM5; advanced 1.1–1.4 (ADV1 fixed).
  Not yet green at 03:30: e3fd499b (psui see-through picks), da18f886 (skasm SKETCH-FILLET-STUCK-RADIUS again),
  0637de45 (dx dual dimensions) — verify on the next green.

- **03:00 update:** fuzz seeds 45 / 46 × 600 on 41f60e47: alive, no panic. No new P0.
  Verified: P1-8 (hole chips), PS-SECTION overlap (flat 198,0,0 = live's recapture), RHINO-GREEN (green lists no RHINO),
  VERSION-0.4.6 (v0.4.11 STEP header 'NOSHAPE 0.4.11'), P1-10 (Remove tool away = dark red), FS-EDITOR-COMPLETE (67f88fd1,
  live's (A)–(D)); REORDER-MISSING-MSG message half verified (stale tooltip after the drop still open). v0.4.9-era P0 notes
  closed as superseded (v0.4.11 CLI opens cli-draft-hang in 171 s).
  Filed: P2 HOLE-TABLE-MENU (dx: an edge click selects a cell, not the table; the hole table's menu lacks Copy / Move to /
  Bring to front / Move to sheet / Clear selection / Zoom to fit; stale cell outline after properties shrink the table).
  Live asked: Curve pattern Distance field flagged?, rollback bar inside a folder.
  Rows: drawing.md TB20 / TB21 ✓, TB22 ❌; feature-sweep Body draft (8535.138 / 8530.035 / 8265.017 / 8174.977 = live),
  empty-selection texts (Sweep, Loft, Thicken, Rib, Face mirror / pattern), Fill fields, Hole / Curve pattern errors;
  chrome-sweep FD3 FD5–FD8, FL1 FL2 FL8 FL9, RT1 RT2.
  Docs built this session: qa-scratch/blk40.noshape (plain 40×20×10), cpat.noshape (block + 100 mm sketch circle).
  7929b13a (psui): a sketch above the extrude of its face fails "Sketch 2 did not regenerate properly: Select a sketch plane.\n1
  missing selection" with the warning triangle (tickets/sketch-plane-gone-7929.png) ✓; named view restores its section ✓.
  Next: 04:30 blocker list; ~05:00 release smoke; then the remaining chrome-sweep / feature-sweep / assembly.md / drawing.md rows.

## Session 3 (qa on a fresh account, 10-27 19:05 → 10-28; greens fa61ba6f → … → d2826142 → c5e53806)

- **02:00 update (green 77870dd4; main has 1eefebb9 Tab fix, hole-table dialog, not yet green):** no new P0.
  Filed: P2 SM-FLANGE-CORNER (core: qa5's SM1 never ticketed, 8383.122 vs live 8511.4987), P2 CTRL-C-PART (psui: Ctrl+C on a
  selected part copies nothing; menu Copy Part works), P3 ASM-SELECTED-EDGES-DARK (skasm). Reopened SKETCH-FILLET-STUCK-RADIUS
  (3351f945 previews the max fit; a fillet that uses a whole leg then can't be made smaller: "Sketch could not be solved.");
  live asked about the second fillet's "=" in one Shift+F session (REQUESTS qa 10-28).
  Verified fixed today on the way: I1 (SAT 7582.996), I2, I5 (Parasolid 38.1 header), RIP1/BEND2/JOG1, SM5/DSM2/DSM3,
  DL7 (title block → Note editor), DOC1–4, C1–C8, DER1–14, TAB1, Variable Studio / configured insert rows.
  Checklists: featurescript 10/10, drawing-sheet-metal 9/9, undo 7/7, configurations 27/28, document 18/18, derived 34/41,
  assembly.md 124/261, drawing.md 55/186, workflow-assembly 32/75, keyboard-mouse 36/40, import-edit 8/21. Total 1300+/2068.
  Next on the next green: 1eefebb9 (Rectangle 30 Tab 20 → 30 × 20: reproduced as broken on 77870dd4, fix not in it yet),
  HOLE-TABLE-FILLETS / hole table dialog (dx), then the remaining assembly.md / drawing.md rows.
- **01:10 update (greens a6c56638 → f9185639):** no new P0. Fuzz on c5e53806 (seeds 41/43/44 × 600 actions): no crash.
  Merge audit finished: none of 11e83152, 98ae008e, 6c040449, 4a0e07c2, 4083c486 was lost (all refactored into the crate split).
- Verified on a6c56638: PREVIEW-NO-PICK, DIALOG-OK-STATE ((a) = live; (b) "Syntax error in expression.", ✓ disabled).
- Filed: P1 STRIP-CLICK-THROUGH (psui: clicks / hover on the right panel strip reach the viewport; = qa5's old C6),
  P2 HOLE-TABLE-FILLETS (dx: convex R2 corner rounds listed as Ø4 holes), P2 DARK-DRAWING-TOOLBAR (dx regression: dark
  toolbar up to x≈1384 in a drawing), P2 ASM-TOOLSEARCH (skasm: Tangent mate / Width mate not found, "Insert" title),
  P2 ASM-FILTER-PATTERN-INSTANCES (live 1519), P3 VAR-NAME-PINK, P3 DERIVED-PICK-CHIP, P3 ASM-CHANGE-CONFIG-ICON;
  DATUM-SCALE-DETACHED got live's answer (1520).
- Checklists newly done: workflow-tabs 15/16, workflow-document 18/18 (DOC1–4 fixed), workflow-configurations 27/28
  (C1–C8 fixed), workflow-derived 34/41 (DER1–14, TAB1, in-context), chrome-sweep 24/74, preferences 16/30,
  feature-sweep 16/45 (dialog fields), assembly-sweep 9/45.
- **00:30 state: no open P0 release blocker of mine.** BOX-DIALOG-PANIC fixed (ecc38c5a) and verified on c5e53806.
  Still open P0 (core): FILLET-OVERSIZE-OK (live answered: R50 two-edge / R25 three-edge fillets must fail "End boundary
  intersects unfilleted edge."; ours Ok with wrong solids). Check the 04:30 blocker list against TICKETS.
- Verified on c5e53806 (00:12–00:25): BOX-DIALOG-PANIC, CONFLICT-COLLAPSE-ON-DRAG, SECTION-DIALOG-STACK, TABS-PANEL-FOCUS,
  ORIGIN-COINCIDENT-GLYPH, SKETCH-PATTERN-GLYPH-HOVER, J-KEY-NO-EFFECT, ASM-RENAME-ESC, MATE-ANGLE-360; on d2826142:
  SKETCH-GLYPH-LAYOUT-LOST, ASM-PATTERN-EDIT-TAKES-SELECTION (leftover: selection kept after ✕). Reopened:
  SKETCH-FILLET-STUCK-RADIUS (over-drag commits the max radius now, but that sticky radius then refuses smaller corners).
  Earlier: EXPORT-OBJ-ZIP-NAME, PREVIEW-SELF-PICK, DUP-COINCIDENT, FILLET-POINT-MSG, SKETCH-LINE-MENU (= live on a line,
  point menus e52e8015).
- REGEN-SPEED on c5e53806 (BOOLEAN-SPEEDUP phase 2): commit median 149 ms (budget 200, first time within), 3rd undo 220 ms;
  live-30-features 60779.484 and the bracket 67191.328 unchanged.
- Open findings of mine: core FILLET-OVERSIZE-OK (P0), ADV2 (P2); skasm SKETCH-FILLET-STUCK-RADIUS (P2); dx XT-ASM-SCALE
  (P1: Parasolid assemblies import ~1000× small, nothing drawn), BALLOON-WRONG-ITEM, DATUM-SCALE-DETACHED,
  ASM-PARASOLID-FLAT (P2), DRAWING-SHIFT-SLASH (P3), VERSION-FOOTER-STALE (P3).
- Checklists: workflow-p1-pass, -bracket, -analysis, -units complete; keyboard-mouse 33/40, cursors 20/34 (bin/xcur.py),
  mates 17/33, drawing 17/28, assembly-wf 17/75, surfaces 6/13, advanced-ps 9/46, interaction 36/44, sketch.md 216/261,
  assembly.md 57/261, drawing.md 37/186. Tools: bin/xcur.py (X cursor read-back), bin/oversize.py, bin/advmatrix.py.
- Live requests open: FILLET-OVERSIZE chamfer cases, assembly instance filter vs pattern instances, datums vs sheet scale.
- Note: start the app with a long timeout (q.sh appstart … 7200): the 3000 s default ended a session mid-test.
- Next: drawing.md / assembly.md rows; re-test FILLET-OVERSIZE-OK / XT-ASM-SCALE when fixed; 04:30 blockers; ~05:00
  release smoke (checklist below) on the release commit.

## Parity re-verification (lead 10-27 13:50; standing, high priority)
**Verified rows: see session 3 (pv.py count docs/parity/*.md)** (❌ open: SKETCH-LINE-MENU, FILLET-POINT-MSG (sketch.md); DIALOG-OK-STATE resolved f16b31c6; HOLE-SIZE-NO-DIAMETER, DIM-AC-ENTER, TAB-EXPORT-MISSING fixed and verified f16b31c6; OTF-FIRST-KEY, BOX-FILLET-FACES, SURF-EXTRUDE-SKETCH-EDGES fixed and verified (6cbb24e0 / 203c4d6f); SPACE-CHECKBOX and SHORTCUT-MAP-FOCUS fixed and verified). Column "Verified" = `0.4.10+ / <green> <date>`
(green after v0.4.10). Helper: /root/qa-scratch/bin/pv.py (`count`, `list FILE`, `set FILE ROW TEXT [--fail TICKET]`);
sessions /root/qa-scratch/bin/pvs.sh, shots /root/qa-scratch/pv/. Live reference = behaviours.md; rows with no live record
go to REQUESTS (batch 1: part-studio 1.16). Done so far: part-studio §1–13 (left: 5.8b, 5.16, 5.34, 6.24 (need a dimensioned sketch), 7.6 (needs surfaces / composite), 10.7a / 10.8 (section manipulator, 3 planes), 11.4 (no-material mass props asked live), 13.13 (configurations); sketch.md §1–8 in progress (rows exercised in the app marked; T:-only rows left for later); workflow-sketch-tools.md done (left: SK5 CLI, SEL1); workflow-booleans.md 28/28 (bool-base / merge-base copies in qa-scratch, volumes via bin/qparts.sh); 5.2 Enter on an empty feature asked live). Session moved to the Stablecog account 14:10; §4–5 on green 6011065d.

## Session 2 (qa on the Stablecog account, from 14:10): what was done
- Parity re-verified on greens 6011065d → 2d9a275c → 2a6d0167: part-studio §1–13, workflow-booleans (28/28),
  workflow-sketch-tools (32/34), sketch.md §1–12 rows exercised in the app (T:-only rows not yet). Done: p1-dialogs state replay (bin/p1states.py = ui-scratch's ours-states.py on :110, crops in p1a/ours, compare with
  live/p1audit via ui-scratch/audit/pair.sh). Done: core-workflow (fresh profile HOME=/tmp/qa-home2) except 2.17/2.18, 3.5/3.6, 3.8–3.12, 3.14, 3.16, 4.2–4.8, 5.6–5.11, 6.3, 7.2. workflow-p1-pass: Part Studio rows on qa-scratch/wf-block.noshape (40×20×10, Fillet R2, Chamfer, 2-point Hole + feature pattern; bin/mkblock.py); assembly rows on qa-scratch/pin.noshape (plate 60×20×5 with 3 Ø10 holes + Ø10×30 pin, built by bin/mkpin.py); left: drawing / BOM / explode / pattern / replicate rows. Next: the rest of interaction / navigation (touch / macOS / Windows rows need those platforms),
  workflow-p1-pass, workflow-undo, sketch.md rest.
- Filed (evening, greens 203c4d6f): P2 PREVIEW-SELF-PICK (psui: clicks on a feature preview's own faces give a self-reference), P2 DUP-COINCIDENT, P2 SKETCH-LINE-MENU (regression), P3 FILLET-POINT-MSG (skasm).
- Filed (later, greens 2a6d0167 / 1c853f78): P1 HOLE-SIZE-NO-DIAMETER (drill size doesn't set the diameter), P1 TAB-EXPORT-MISSING, P2 DIM-AC-ENTER (value boxes need an extra Enter when the autocomplete is open), P2 EXPR-PARSE-JUNK ("1 in26" → 126 in), P3 VERSION-FOOTER-STALE.
- Filed: P1 DIALOG-OK-STATE, P1 SHORTCUT-MAP-FOCUS, P1 SURF-EXTRUDE-SKETCH-EDGES (core), P1 OTF-FIRST-KEY (skasm, also
  in v0.4.10), P2 EXPR-ENTER-COMMITS (fixed by psui), P2 SKETCH-S-EXTRUDE, P2 PLANE-MENU-SELECTED, P2 SKETCH-RMB-ITEMS,
  P2 VAR-BARE-UNIT, P3 MENU-TRUNCATE; P1 SPACE-CHECKBOX filed and verified fixed.
- Verified fixed on f16b31c6 (18:40–18:46): HOLE-SIZE-NO-DIAMETER, TAB-EXPORT-MISSING, DIM-AC-ENTER, EXPR-PARSE-JUNK, VAR-BARE-UNIT, PLANE-MENU-SELECTED, SKETCH-RMB-ITEMS, LOFT-PROFILES-PINK, SKETCH-S-EXTRUDE, ASM-DIR-NO-HOVER; DIALOG-OK-STATE resolved (live = ours). On 203c4d6f: SURF-EXTRUDE-SKETCH-EDGES, BOX-FILLET-FACES. On 6cbb24e0: OTF-FIRST-KEY.
- Verified fixed on 1c853f78: SHORTCUT-MAP-FOCUS, EXPR-ENTER-COMMITS.
- Verified fixed on 2a6d0167: SPACE-CHECKBOX, EDGE-ON-PLANE-PICK, PARTS-SHIFT-RANGE, PART-HOVER-RED, REGEN-NO-CANCEL;
  SKETCH-SOLVE-SPLINE-SLOW on the lead's CLI (0.28 / 0.48 s, were 175 / 295 s).
- Note for psui: p1-dialogs.md says live's ✓ follows canSubmit (enabled once dirty), which contradicts DIALOG-OK-STATE (a);
  psui's live request decides; I left the ticket open.
- Shared prefs touched by testing: ~/.config/noshape/preferences.json got `featureDialogWidths.extrude 278` from a resize
  test (5.27); part_studio_toolbar.json `sketch_shortcut_tools` was set back to null.

## Requests to the lead (qa, updated 2026-11-04 14:02)
- **(11-04 23:05) Windows update with `noshape.exe mcp` running (your update-helper fix):** qa can't run Windows. The Release
  workflow's "Check Windows x86_64" already runs .github/release/check_update.py (installer update, relaunch) — but only when
  `GITHUB_REF_TYPE -ne 'tag'`, so not on the release runs qa smokes. Please add a `--with-mcp` option to check_update.py (start
  `<program> mcp` with its stdin held open before the update; then require the new version started, the mcp copy gone, and
  update-helper.log naming what it closed) and run it in that Windows step (and on Linux / macOS alike, the same-app rule), plus
  a way to see it run on a release candidate (a workflow_dispatch of Release on a branch?). qa then reads the job's log at
  every release. On Linux qa runs the real case on vibe3 (below).
- ~~(11-04 14:26) 4c9c1741 not on main~~ — resolved: it landed rebased as 477c41683, in green 477c4168 and later (qa 15:24).
- **(11-04 14:02) A Windows / macOS title-bar check qa can run on a release** (the new same-on-every-platform rule, the lead's
  17:00 ask): qa can't run the Windows app here, and no workflow clicks the GUI except nav.yml's view navigation. Please
  add a workflow_dispatch job (nav.yml's pattern: the release asset on windows-latest and macos-15, a driver like
  .github/nav/win-replay.ps1 with SendInput / CGEvent) that, with an empty NOSHAPE_CONFIG_DIR: opens the start window,
  clicks the account menu and ? Help ▾, opens a document and clicks ☰, Help ▾ and the bell, screenshots each (and the
  window's menu / popup list if it can be read) and uploads them as artifacts. qa then runs it at every release
  (`gh workflow run … -f tag=v0.4.x`) and compares with Linux (qa-scratch/tickets/titlebar-menus-linux-399feb05.png: on
  Linux green 399feb05 the account menu, ☰, Help and the bell all open). Until it exists qa can only report Linux.

## Requests to the lead (qa, earlier, 2026-11-03 01:40)
- **11-03 01:40: SCORE.md's model numbers.** dx's handoff (d821e749b) has qa run `NOSHAPE_RB_LOCAL=1 tools/tiers/rb.sh cargo test -q -p noshape-ops --test all parity::parity_models -- --ignored`, which is a build; qa's rule is never to build. Until you say otherwise qa takes the model line from the report.json dx's own run leaves next to /root/parity/models (and asks dx in its handoff to run it before 11-03 evening). The scenario line qa makes itself: green binary + tools/ui-parity/run.py (no build) against /root/parity/ui/live — 6/28 scenarios, 50/139 states on green 2723f7fb at 01:35.
- **09:09: a CLI built from each green's commit** (e.g. next to /root/green/noshape as noshape-cli + SHA). qa never builds, and the
  only CLIs on the box are the agents' worktree builds (bool's 07:17, core's 06:35, which held unlanded work at times: a false
  RUST-SHELL-C79E alarm at 07:31 came from one). CLI fuzz of the Rust Boolean on the current main code (bool 024fc02d, a779433f)
  needs it; until then qa fuzzes the green app (GUI) and the published v0.4.14 CLI.
- (done 09:40) core read and deleted the two GUARD-SEGV-MALLOC-DEADLOCK cores. Its fix (24daf867, 45791441, green 96a9a9eb) waits for a CLI with it to re-run seed 189 (see above).
- (done 03:14) CLI-SUPPRESS-SEGV verified with core's CLI 03:08; FILLET-OVERSIZE-OK verified; HALF-MIRROR right by default since 6228323b.
- **01:48, two P0s found tonight that are already in v0.4.12 (not regressions), for core:** CLI-SUPPRESS-SEGV (the crash guard
  survives one OCCT fault per session, the second same fault jumps through a stale / corrupt jmp_buf; seeds 171 and 174, stacks in
  tickets/) and HALF-MIRROR-HOLE-INVERTED (half plate + half hole on the mirror plane, Part mirror Add → 7738.201 instead of 7214.602 mm³,
  a reversed face; tickets/halfmir.py). Both are listed in the 10-29 blocker notes as "not regressions"; the lead decides.
- **23:18, for bool / the cut:** P1 RUST-MIRROR-EXTRA-FACE (TICKETS › Rust Boolean): since da75e17b (likely) the Rust Boolean keeps one
  more face after a part mirror than OCCT on tickets/cli-fillet-segv.noshape, and a later Chamfer cuts 0.039 mm³ more. Needs bool's
  judgement (which result matches live) before 05:00, or OCCT for mirrored faces.
- (done) DRAFT-BUDGET-POOL: verified on 5eb5259b (core 34cbea98). core's 924f1387 parallel pairs still not on main: qa re-runs CLI seed
  152 and GUI fuzz for BOP-PAIRS-GPF when it lands.
- **P1 GREEN-ICONS-PATH (20:25):** greens since 4b9d7eaf are built in /home/ngyekta/projects/noshape-wt/watch; their rust-embed (no
  debug-embed) reads icons from that path at run time, so on this box the app has no icons. qa copied main's crates/app/assets there
  as a stopgap (see TICKETS › Lead / build). Please build the green where it runs or turn on rust-embed's debug-embed.
- **P0 DRAFT-BUDGET-POOL (core, regression of f024fd0d, 18:55):** with the pave-filler pairs on the pool, a Draft's defeaturing
  runs past its 30 s budget forever (memory > 4 GB): tickets/draft-pool-hang-2133.noshape never finishes opening; with
  NOSHAPE_BOP_PAIRS_SERIAL=1 it stops at 30 s and opens in 57 s. Together with BOP-PAIRS-GPF: please make the pairs serial
  by default before the 05:00 cut unless core fixes both.
- **P0 BOP-PAIRS-GPF (core, new in green 5267fdaf):** a GPF inside OCCT's IntTools_Context on a thread-pool worker
  killed the app during a Mirror preview; it arrived with f024fd0d (patch 0004, threaded pave-filler pairs). Unless core
  fixes it, please consider NOSHAPE_BOP_PAIRS_SERIAL=1 behaviour as the default before the 05:00 cut.
- **REGEN-SPEED (P0):** green f8014efa with the mesh cache still commits Extrude 1 edits on live-30-features in 165–725 ms
  (load 30–35) and the 3rd undo re-evaluates 29 features (131 ms). Booleans dominate under load (25–97 ms each).
- **P1 SKETCH-MODEL-EDGE-SELECT (skasm, new 10-28, also in v0.4.12):** in a sketch a click on a model edge selects nothing
  and clears the selection, so "line + model edge → constraint key" (an everyday flow) can't be done; tool-first works.

## Earlier requests (qa, 2026-10-27 20:44)
- **P0 BOX-DIALOG-PANIC (psui, new 20:42)**: since df28c320 (greens dd1b5037, daf1f50c) any box selection with a feature dialog open
  panics the app (FeatureDialog read inside its own update, behaviors.rs:1052). One-line fix; it must not ship at 05:00.
- P0 FILLET-OVERSIZE-OK (core): overlapping two-edge fillets / chamfers report Ok with impossible solids (live asked).
- Conflicting parity rows: sketch.md 14.29 says "Show constraints starts off in a new session" (live sketch/00), core-workflow.md 2.2 says ☑ (re-checked 10-23, was F1); live's behaviours 120 also shows ☑ (likely remembered). Ours: ☑ on a fresh profile. Needs one decision (and the other row changed).
- core-workflow.md 3.10 expects part-pattern copies in the colour rotation; workflow-p1-pass P1-13 (live) says copies keep the seed colour, which ours does. 3.10 should be rewritten.
- OTF-FIRST-KEY (P1 skasm) breaks typing a value right after drawing (the most common sketch flow); it is also in v0.4.10.
- SURF-EXTRUDE-SKETCH-EDGES (P1, core or psui): a surface/thin extrude of a whole sketch picked from the list fails.
- BUDGET-LONGJMP (add45a95, in green 4e568f3f): re-running seeds 120 / 131 / 72 on the watcher CLI 12:59 (logs
  cli/clifuzz-{120,131,72}L.log); results go into the ticket.
- v0.4.10 (e8e0f62d = e8858e61) fixes the built-in dialogs' picks (LP-DIRECTION-PICK, checked on its artifact) but not
  custom features' compound edge filters (`EDGE && GeometryType.LINE`, `EDGE && ALLOWS_AXIS` take sketch edges only):
  psui's 1e3c419c came after. The user's custom-feature example stays broken until the next release.
- BUDGET-LONGJMP (P0 core) has no owner commit: the blend / draft budgets siglongjmp out of OCCT from a timer signal; a
  fuzz CLI deadlocked in malloc after one (seed 120, twice), seed 131 hangs at a delete with the budget on. It ships in
  v0.4.9 and v0.4.10, and is the likeliest cause of BOOL-THREAD-CRASH (segfaults in BOPAlgo only on CLIs with the budget).
- SKETCH-SOLVE-SPLINE-SLOW (P0 skasm, new 12:25): in a 273-entity sketch with 2 fit splines one coincident takes 176 s and
  the next dimension 295 s (CLI 12:08); the solver's numeric gradient re-fits the spline per variable. Needs an owner.
- REGEN-NO-CANCEL (P0 psui) has no owner commit yet: a rollback waits up to 30 s+ behind a blend that's burning its budget.
- New today (owners): API-ASM-CONFIG-NAMES (P2 dx), CONFIG-INPUT-ID (P3 psui), FS-EDITOR-COMPLETE (P2 psui).
- EDGE-HIGHLIGHT-LOOK filed (P1 psui) with 1× / 2× profiles of v0.4.10 vs live. Note: live's own 1× capture
  (behaviours 18762, psui 1456) has a dark outline around the hovered edge too, so "unlike live" may be a 2× / Retina
  difference; the pending live capture decides. **BLACK-REGION not reproduced** on v0.4.10 Linux 1× / 2× (corner zoom
  to the vertex, tilts above / below the top face, bottom view), so not filed: please get the user's document (or note
  it's macOS / Metal). While building the repro: FEATURE-PATTERN-ADD-Y (P1 core): a Feature pattern of an Add extrude
  drops its Y-direction / second-direction instances (7 × 5 → 7 bosses, status OK) — likely what the user's plate
  with two linear patterns ran into.

## Release blockers seen by qa (updated 2026-10-27 06:10, green 4756f9be; see the newest "Green" section)
- Verified in the green app bcf401ca: the five crash documents open (DOC-POISON guard), TWO-PROCESS-LOST-EDIT (both edits
  kept). Still open P0: DRAFT-HANG (draft defeaturing spins; the app's regen never ends and blocks later ones), FILLET-HANG
  (budget 97081557 on main, checked on the watcher CLI: fillet / chamfer fail after ~30 s; not in green yet), SHELL-SLOW,
  REGEN-SPEED (commit 1.0–1.7 s at load ~35; undo 3 back 886 ms).

### Earlier (P0, green 4d2f6b0c)
- DOC-POISON + SHELL-SLAB-GPF + FILLET-SEGV: ordinary Shell / Fillet / Delete operations can segfault the green app and
  leave a document that crashes on every open; v0.4.8 opens the same documents. DRAFT-SEGV-DOC also hits v0.4.8.
- SHELL-WALLS: wrong solid with status OK (also in v0.4.8).

## 2026-10-28 release smoke (pre-cut, 04:35–04:42 on green 3f4e10d9 = `last-green` at 04:30; redo on the artifact once published)
- **Results at the top of the qa doc for the morning: all smoke rows OK on 3f4e10d9.**
- live-30-features: open regen 176 ms; Extrude 1 edits 256 / 167 / 135 ms (median 167, load ~20); Ctrl+Z 1 / 3 / 134 ms.
- Part › Export STEP (AP242) → + › Import → "smoke-3f4e" Part Studio (+ CAD Imports folder): 60779.484 mm³ = live.
- kill -9 0.3 s after Suppress Boss 1 → reopened with Boss 1 suppressed.
- Drawing (wf-block, two sheets) › Export PDF → 2 pages, letter landscape, sheet content right.
- asm5: dragging the Revolute pin rotates it in place (stays on its hole).
- Hover + pick in feature dialogs: Linear pattern Feature / Part / Face mode Direction takes the edge at its middle and
  the top face (not the plane); cfs.noshape "Edge pick" (EDGE && ALLOWS_AXIS) and "Plain edge pick" take two edges each.
- Fuzz seeds 45–52 × 600 on today's greens: no crash.
- Re-smoke on b504234e (last-green from 04:44, adds only UI fixes, all verified: REORDER stale tooltip, ASM-TOOLSEARCH,
  ASM-FILTER-PATTERN-INSTANCES): live-30 open regen 431 ms, edits 184 / 169 / 239 ms at load ~32 (median 184), Ctrl+Z
  6 / 2 / 208 ms; fuzz seed 53 × 600 alive.

## Daily release smoke
### Checklist rows run on every release (in addition to the open / regen / export / drawing / assembly / kill -9 rows below)
- **hover + pick in a feature dialog** (LP-DIRECTION-PICK regression, from 2026-10-27): lpd.noshape (bin/lpdoc.py) →
  Linear pattern in Feature, Part and Face mode: Direction pre-highlights and picks an edge at its middle and a face (not
  the plane behind it); Fillet › Edges and Shell › Faces hover + pick; cfs.noshape custom feature "Edge pick"
  (`EDGE && ALLOWS_AXIS`, 2 picks) and "Plain edge pick" both take two edges.
### v0.4.15 (tag b6290397 = 58810bd9 + version bump; published 05:42:35, all three bundles; Linux tarball smoked 05:45–06:11)
- Draft asset and published tarball identical (sha256 7df6134f…). Start page "(0.4.15.b62903976aec)"; CLI MCP `"version":"0.4.15"`.
- Round trip = v0.4.14. volsweep vs v0.4.14: fmir 9500 → 9000 (FEATURE-MIRROR-COPY-FULL-DEPTH fixed), fillet-oversize-min unchanged;
  **cli-delete-crash, cli-shell-gpf, cli-draft-segv changed** (see TICKETS top; bisect in cli/rbb-*-v0414/v0415.out).
- MESH-EMPTY-LOOP-PANIC documents (tickets/mesh355/fz355-b1213m, fz375-v14m) open in the v0.4.15 CLI, no panic.
- Mirror set + P0 repros in the release app 0 px. Pick sweep (28 tools) = v0.4.14 — run it with HOME=/tmp/qa-home3 and a
  longer start wait (/tmp/qa-picksweep45.sh: the release app spent ~80 s on a portal D-Bus timeout at start, and /root's layout
  puts the dialog elsewhere: two false "all differ" runs before that). live-30: 3 Extrude 1 edits committed.
- Not run: PDF export, asm5 pin drag.

### v0.4.14 (tag 6b2e0b13 = v0.4.13 + bool c79eed1d; Release run 40839037570; published 08:43:30; Linux artifact smoked 08:31–08:42, the published tarball byte-identical)
- Artifact noshape-0.4.14-linux-x86_64.tar.gz sha256 71d827c489dccd03… (= the published tarball); start page "(0.4.14.6b2e0b133bf7)"; CLI MCP `"version":"0.4.14"`.
- **The fix it ships:** halfmir2 A 9130.973 / B **7607.301** / C 7434.513 (8 faces each, no negative-area face); mirhole 14429.204,
  7 faces, one 628.319 mm² wall; halfmir 7214.602, 7 faces; rust-mirror-min 1618.9016, 19 faces; cli-fillet-segv all 15 parts =
  v0.4.12 (Part 1 1198.544).
- volsweep (19 documents) = v0.4.12 except fillet-oversize-min (fails like live). Round trip as v0.4.13 (Parasolid / ACIS / STEP /
  IGES / JT / Rhino 67643.716875 mm³ 18 faces; OBJ zip / STL m³ script artefacts).
- live-30 (copy, one session): untouched 60779.484 / 15848.357; Extrude 1 depth 10 → 15 / 16 / 17 commits 75 / 70 / 178 ms (load
  15), Ctrl+Z ×3 back, the 3rd 98 ms (REGEN-SPEED budget 50, carried). kill -9 0.3 s after Suppress Boss 1 → reopens suppressed.
- Hover + pick (bin/picksweep3.sh, 28 tools): every dialog crop pixel-identical to v0.4.13's.
- boltdwg drawing › Export › PDF → 1 page, 98.8 KB, content right. asm5 › Assembly 1: dragging the revolute pin leaves it in place.
- Known, not new: P0 GUARD-SEGV-MALLOC-DEADLOCK (in v0.4.13 too).

### v0.4.13 (tag 110539f2 = 5e56477b + version bump; published 06:34, all three bundles; Linux tarball smoked 06:30–06:45)
- Linux tarball sha256 ac6429e6932a906a… = the CI run 40825343362 artifact smoked first. Start page "(0.4.13.110539f2eda8)";
  CLI MCP `"version":"0.4.13"`.
- live-30 (l30 copy): Extrude 1 → 15 / 16 / 17 commits 67 / 74 / 82 ms; Ctrl+Z ×3, the 3rd 92 ms (REGEN-SPEED budget 50, carried).
  kill -9 0.3 s after Suppress Boss 1 → reopens with Boss 1 suppressed.
- Hover + pick (bin/picksweep3.sh, lpd, 28 tools): every dialog takes the edge / face as before, all 28 crops pixel-identical
  to the previous sweep.
- boltdwg › drawing tab › Export… › PDF → `Part Studio 1 Drawing 1.pdf`, 98.8 KB, 1 page.
- asm5 › Assembly 1: dragging the revolute pin leaves it in place.
- Round trip (bin/roundtrip_qa.py) Parasolid / ACIS / STEP / IGES / JT / Rhino 67643.716875 mm³ 18 faces; PVZ / glTF / GLB / 3MF
  meshes; same as the v0.4.12 CLI (OBJ goes to a .zip, STL comes back in m³: script artefacts, both releases alike).
- volsweep (19 documents) = v0.4.12 except fillet-oversize-min (now fails like live, FILLET-OVERSIZE-OK).
- Mirror cases on the release CLI: halfmir 7214.602 / 7 faces, mirhole 14429.204 with one 628.319 mm² wall (RUST-MIRROR-EXTRA-FACE
  fixed). **halfmir2 B 7869.1 mm³ with a −78.54 mm² face (expected 7607.301): P0 shipped** (bool 06:08 note; fixed in c79eed1d,
  green 5166e6dd: B 7607.301, A 9130.973 in the app). With NOSHAPE_BOOL_RUST=0: B 7607.301 but A 8376.991 (−188.5 mm² face).

### v0.4.12 (tag e936fe98, published 05:49; Linux tarball smoked 05:53–06:03 on the box at load 20–27)
- Start page "(0.4.12.e936fe98a8b4)"; CLI STEP header 'NOSHAPE 0.4.12'; STEP export → import_files round trip of the
  l30 copy 83341.148087 = 83341.148087 (this l30 file is the 34-feature variant; v0.4.11 gives the same).
- live-30 (l30 copy) open regen 982 ms; Extrude 1 → 15 / 16 / 17: 140 / 107 / 120 ms (median 120); Ctrl+Z ×3: 1 / 1 /
  317 ms (3rd over 50, REGEN-SPEED). kill -9 0.3 s after Suppress Boss 1 → reopens with Boss 1 suppressed.
- Hover + pick: lpd Linear pattern › Feature pattern › Direction pre-highlights the bottom edge at its middle and takes
  "Edge of Extrude 1", then the top face "Face of Extrude 1"; Fillet edge, Shell face; cfs "Edge pick" and "Plain edge
  pick" take two edges each.
- wf-block › Create Drawing (ANSI_A_MM, suggested views) › Export › PDF → 1 page, letter landscape, content right.
- asm5 › Assembly 1: dragging the revolute pin leaves it in place (no translation).
- Fuzz: same code as green 1b81b7ca (seeds 51 / 52 alive there).

### v0.4.10 (tag e8e0f62d = main e8858e61 + "Release v0.4.10"; published 11:01, its Linux tarball is byte-identical to the CI run 40486478859 artifact smoked here; Linux, macOS, Windows assets), smoke 10:54
- Has 4e55b01f (LP-DIRECTION-PICK), a117663d (DRAFT-HANG budget), 011aaf43 (serial booleans), c30baf56 (markers);
  **not** 1e3c419c (custom features' compound edge filters: `EDGE && GeometryType.LINE` / `ALLOWS_AXIS` still take
  sketch edges only) and still the longjmp budgets (BUDGET-LONGJMP, BOOL-THREAD-CRASH).
- OK: start page "0.4.10.e8e0f62df5d6"; **hover + pick in a feature dialog**: Linear pattern › Feature pattern ›
  Extrude 2 › Direction takes the edge at its midpoint ("Edge of Extrude 1", highlighted on hover) and the top face
  ("Face of Extrude 1"); Fillet edge, Shell face (tickets/lp-pick-v0410-*.png); kill -9 0.3 s after Suppress keeps
  it; drawing (ANSI A suggested views) → PDF 1 page letter, DXF, DWG; STEP / Parasolid export → import 24800 exact;
  mate DOF matrix 8 / 8.
- All 14 crash / hang documents open through the v0.4.10 CLI (13.8–151.7 s; cli-draft-hang now finishes, 152 s;
  their failing features fail with messages). Geometry matrices on the v0.4.10 CLI: fillet 32 / 32, featmatrix 14 / 14,
  hole 12 / 12, shell 96 / 96 (walls everywhere), boolean 8 / 9 (the 9th is the empty touching intersection the script
  can't measure), transform 5 / 5. 2× (GPUI_X11_SCALE_FACTOR=2) UI renders right.
- Found on it: EDGE-HIGHLIGHT-LOOK (user report, reproduced), FEATURE-PATTERN-ADD-Y (also on main).

### v0.4.9 recut (release/v0.4.9 7ee597e0 = main 502416cc + "Release v0.4.9"), 2026-10-27 05:00, smoke on green 502416cc
- **The earlier blocker is gone**: the recut contains bf8aaee2 / 87e8275f (crash guard, OCCT patch, DOC-POISON rollback),
  7a04ba4d (SHELL-WALLS) and 97081557 (blend budget). The five crash documents open in the green app (bcf401ca and later);
  cli-fillet-hang.noshape opens in 47 s (Fillet 2 fails after the 30 s budget) instead of hanging.
- OK: 30-feature part full regen 634 ms on open; edit commits 707 / 396 / 344 / 200 / 318 / 498 ms (load ~25, REGEN-SPEED
  still over 200 ms); undo 1 / 1 ms, then 618 / 390 ms past two states; Create Drawing (suggested views, 1:2) + PDF (1 page
  letter, 1.5); STEP and Parasolid export → import 60779.484 = live (48 faces); STL / 3MF / OBJ meshes closed, 3MF manifold;
  assembly opens, a revolute pin drags without moving off its hole; kill -9 right after a Suppress keeps it; geometry
  matrices on the watcher CLI 04:48: fillet 32/32, boolean 11/11, shell 96/96 (walls everywhere; hole cases 3.5–7.4 s),
  hollow 60/60, rim 36/36, transform 5/5, split / mid plane exact; UI Part mirror about Right = 121558.969 (2×).
  featmatrix 14/14 once its REMOVE passes oppositeDirection (API-REMOVE-DIR: by design, lead's decision); patmatrix's ×50/×100 overlapping holes now fail "Could not
  create all instances as entered" on purpose (live's rule, pattern.rs copies_fail); holematrix (now styleV2) 12/12 exact.
- Also OK (green 525c619b, 05:20–05:50): drawing Update after a depth change (views follow, the dimension stays, the
  button goes dim), STL import (+ › Import…: "l30" Part Studio, mesh 60774.111 = the file), UI sketch on a face → circle
  → Ø dimension 10 → Remove extrude (34044.055 exact), dimension editor, undo empty after reopen (= live).
- **New P0 seen while smoking: BOOL-THREAD-CRASH** (OCCT boolean segfaults on pool threads, nondeterministic; fuzz seed
  72 twice on the watcher CLI 04:06); REGEN-NO-CANCEL (P0). **The release CI's Windows build failed** (TICKETS).
- Known open in the release: DRAFT-HANG (P0: a draft can spin forever; the app's regen then never ends), SHELL-SLOW (a
  failing shell 52 s), REGEN-SPEED, API-REMOVE-DIR (P1: scripted REMOVE extrudes miss; featmatrix's hole patterns fail).
- CI artifact (run 40452492018, Linux; checked 08:05): version 0.4.9.7ee597e05af9; the five crash documents open;
  fillet-hang opens in 68 s; **draft-hang never finishes (DRAFT-HANG ships)**; **Windows build fails (cxxabi.h)**;
  cli-delete-crash opens in 148 s (Shell 3 120 s, SHELL-SLOW).

### v0.4.9 candidate (release/v0.4.9 2650df69 = main 34ab98f7 + CI fix; CI run 40434076347 Linux artifact), 2026-10-27 03:10
- **Blocker:** the build segfaults opening 4 of qa's 5 crash documents (SHELL-SLAB-GPF, FILLET-SEGV, FILLET-SEGV-BLEND,
  DRAFT-SEGV-DOC); it predates bf8aaee2 / 87e8275f / 7a04ba4d. Green 19555ca3 opens all five. See TICKETS "Release v0.4.9".
- OK: 30-feature part opens (full regen 618 ms at load ~40), 60779.484 mm³ = live; edit Extrude 1 → 12 commits (710 ms),
  undo cached (2 ms); new Part Studio: centre rectangle + dims, extrude, fillet, shell; Create Drawing (suggested views,
  1:2, 4 views) in ~10 s; drawing PDF export (1 page letter, PDF 1.5).
- Not run: assembly, import/export round trip, kill -9 durability (done on green the day before).

Checklist (30 min, on /root/green/noshape at the release commit; numbers to compare in brackets):
1. tests/perf/live-30-features.noshape: opens, mass properties 60779.484 mm³; edit Extrude 1 10 → 12, ✓, Ctrl+Z, Ctrl+Y
   (regen line in the NOSHAPE_PERF log; undo/redo cached).
2. New Part Studio: centre rectangle 80×50 + dims, extrude 10; fillet top face R2; chamfer 1; sketch points + Hole
   (counterbore); Shell top 2.5 on the plate **without** a hole (14467.382 mm³); linear pattern; mirror; boolean.
3. Sketch: fillet R5 → R20, trim, offset, dimension edit, Esc / ✓.
4. Assembly: insert 2 parts, revolute mate via tool search, drag (only the dragged part moves).
5. Drawing: Create Drawing (suggested views), Update after a model change, export PDF + DXF (R14, mm).
6. Part › Export STEP, + › Import it back (same volume); Documents window › Create › Document.
7. Durability: kill -9 right after an edit, reopen, the edit is there.
8. Re-run /root/qa-scratch/bin/{shellmatrix,hollowmatrix,holematrix,rimmatrix,boolmatrix}.py if a CLI is shipped.

## Setup that works
- Start the app with q.sh `appstart <bin> <doc> [secs] [log]` (saves the timeout's PID in /root/qa-scratch/app.pid) and
  stop it with `appstop`; fuzzers run detached with `timeout` and are polled via their logs. (The lead's 09:40
  no-approval-prompt rule was withdrawn at 09:45: commands needing approval are approved by the lead.)
- **Crash markers** (`/tmp/noshape-regen/*.marker`, CRASH-MARKER-COPIES): a process killed mid-regen (kill -9, `timeout`)
  leaves one, and the next document opened with that feature id (any copy of the same fixture) opens rolled back. After
  a kill test, expect the next copy of that fixture to open rolled back, or remove your own dead pids' markers first.
- **Give the app window X focus first** (`xdotool windowfocus --sync <id>`, q.sh `focusw`): :110 has no window manager, so
  without it GPUI sends no focus/blur events (Tab / click-away commits never fire; TAB-NO-PREVIEW was this artifact).
- App: `cp /root/green/noshape /root/qa-scratch/noshape-<sha8>`, run with `NOSHAPE_PERF=1 NOSHAPE_PERF_PERIOD=1
  NOSHAPE_NO_NATIVE_DIALOGS=1 DISPLAY=:110`, window resized to 1600×1000 at 0,0 (xdotool). Helpers:
  /root/qa-scratch/bin/q.sh (shot, crop, clk, dclk, rclk, key, typ, settle). Regen times per feature come from the
  `regen[...]` lines of the perf log.
- Documents are SQLite (`.noshape` + `-wal`); to hand one over while the app runs:
  `python3 -c "import sqlite3; s=sqlite3.connect('file:X?mode=ro',uri=True); d=sqlite3.connect('Y'); s.backup(d)"`.
- Live: my own Chrome tab via /root/live-pw/rqa.mjs (copy of r.mjs; tab id in /root/qa-scratch/.qa-tab; 180 s CDP
  connect timeout). Each run costs ~2 min just to attach on this loaded box, and page.goto needs `timeout: 0`; batch
  checks into one script, or ask the live agent in REQUESTS.md.
- CLI (v0.4.8 release, /root/qa-scratch/rel/…/noshape-cli) through a small MCP client: /root/qa-scratch/bin/nscli.py
  (`Cli()('feature_add', {...})`). Matrices with analytic volumes: shellmatrix.py, hollowmatrix.py, filletmatrix.py,
  featmatrix.py, holematrix.py (same dir). Hole style needs `styleV2`; a Remove extrude needs `booleanScope`.
- tools/lead/disk-loop.sh deletes files named noshape* > 100 MB older than 2 h under /root/*-scratch (maxdepth 4): keep
  binaries at depth ≥ 5: green copy /root/qa-scratch/rel/k/green/x/noshape-<sha8> (symlinked from /root/qa-scratch),
  v0.4.8 in /root/qa-scratch/rel/k/v048/…, the watcher's main CLI in /root/qa-scratch/rel/k/main/x/.
- The watcher's own CLI build (target-lead, ~20:18, main d62f25e2/c9540ae6, not green) is copied to
  /root/qa-scratch/rel/k/main/x/noshape-cli (`NSCLI=… python3 …` with nscli.Cli(os.environ['NSCLI'])).
- "View in high quality" on this llvmpipe box makes viewport frames take > 10 s ("GPU frame still running after 10s;
  waiting"); the UI then stops taking input for a minute and replays the queued clicks. Click Disable on the blue bar.
- nscli.py starts the CLI with PDEATHSIG, so a `timeout`-killed fuzz run no longer leaves an orphan CLI; an orphan
  still burning CPU is a hang (seed 33 → FILLET-HANG).
- CLI modelling fuzzer: /root/qa-scratch/bin/clifuzz_dbg.py <seed> <n> (NSCLI=<cli>; random fillet / chamfer / shell /
  extrude / draft / pattern / mirror / suppress / delete / undo; log cli/clifuzz-<seed>.log; NSCLI_ERR=<file> keeps
  stderr); clifuzz_bisect.py replays a seed with a cold open in a fresh process after every step. Seed 1, 5 → DRAFT-SEGV-DOC; seed 7 → SHELL-SLAB-GPF; seed 9 → FILLET-SEGV; seed 11 (no drafts) → SHELL-SLAB abort; seeds 2, 3, 4, 6, 8 clean. The v0.4.8 release CLI
  (seeds 21–24, FZTAG=r): only the Draft crash (seed 22), so the Shell / Fillet crashes are new since v0.4.8.
  clifuzz_nodraft.py skips drafts; main seeds 30–35: 32 → FILLET-SEGV-BLEND (also v0.4.8), 33 timed out, rest clean.
  Sketch fuzzer skfuzz.py (draw / constrain / dimension / trim / offset / delete / undo): seeds 1–3 × 200 ops on main, no
  crash. Crash rate of the modelling fuzz on main: ~1 per 100–150 random operations.
- UI fuzzer: /root/qa-scratch/bin/fuzz.py <seed> <n> (random keys / clicks / drags on :110 against the pid in
  /tmp/qa_fzpid; actions logged to /root/qa-scratch/fuzz-actions.log). Seeds 1–3 (800 actions): no crash.
- Don't run the app with NOSHAPE_PERF=1 when testing section views (PERF-SECTION-PANIC freezes the viewport).
- Mind dialog layout shifts: once a selection chip is added, every row below moves down ~16 px; screenshot before
  clicking a field.

## Tested
### 2026-10-26, green 4d2f6b0c (13:26), box load 35–40
- 30-feature part: open (full regen 970 ms), edit Extrude 1 → commit 1007 ms (REGEN-SPEED), undo/redo 7/5 ms, mass
  properties 60779.484 mm³ = live.
- New studio: centre rectangle + Ø20 circle, dims, extrude 10, fillet top face R2, chamfer 2 bottom edges 1 mm, 2 sketch
  points + Hole, Shell top face → SHELL-WALLS (P0) and SHELL-SLOW (P0). Same plate without the hole shells fine.
- 20:30–20:52: kill -9 right after a Suppress → reopen shows it (durable); STEP export → import round trip exact (14467.382
  mm³); Revolve about a sketch line, Boolean union of disjoint parts (live's info text), counterbore hole −634.522 mm³
  (= hand calc), part pattern ×100 in 73 ms, sketch fillet R5 default then sticky, new document from the Documents page
  (Part Studio 1 + Assembly 1), "Close document" checkpoints the WAL into the .noshape. New: PATTERN-OFFPART-PARTS (P0,
  live asked), TAB-NO-PREVIEW (P1), DELETE-TAB-DIALOG (P2), VERSION-0.4.6, a 2nd SHELL-WALLS repro. Big plate (400 holes):
  regen 3.0 s (Extrude 2 2458 ms) vs live 617 ms, on a box at load ~40.
- 21:00–21:40: CLI matrices on the v0.4.8 release: fillet / chamfer of all 12 box edges (32 cases), extrude draft (inward,
  4 + 2 cases), partial revolve (5), feature pattern of a hole ×2…200 (0.86 s for 200), hole Simple / Counterbore /
  Countersink × Through / Blind (12): all exact. Shell: 96-case matrix → SHELL-WALLS pattern (hole + R < t ≲ 1.5R) and
  SHELL-SLOW (8–17 s); hollow / open-top shells of a filleted box with t > R wrong (SHELL-FILLETED-BOX, live confirmed).
  Import g25-b x_t / sat / step: three volumes (I1). PDF export of a drawing OK (1 page letter, v1.5). Measure readouts
  (face + edge "Perp line and plane angle") = live. New tickets: DCLICK-HEAVY, PERF-SECTION-PANIC, LOFT-PROFILE-LIST,
  RHINO-GREEN, API-HOLE-STYLE, API-REMOVE-SCOPE; PATTERN-OFFPART-PARTS closed (live does the same).
- 22:00–22:40: two app processes on one file → TWO-PROCESS-LOST-EDIT (P0); bad files open silently (OPEN-ERROR-SILENT);
  UI fuzzer 1300 random actions over Part Studio / drawing / assembly tabs, no crash (PANEL-BLEED found); feature-row drag
  reorder, rollback-bar drag, Roll to end, Variable Studio (#var autocomplete, change propagates), material assign +
  mass (0.191 kg), Duplicate / Delete of a tab with an open dialog, chamfer types (equal / two / distance-angle),
  up-to-next / face / part ends, thin extrudes, draft (neutral plane), split by plane: all as expected. Slot tool = live.
- 22:40–23:00: Add-extrude merge scope with two touched parts (empty + "No merge scope selected.", switches back to New
  when a depth change reaches a second part) = live; configurations via CLI (list input, configured depth and
  suppression: 11882.891 / 30000.000); sketch offset / constraints / dimensions via CLI exact; sweep along line + tangent
  arc exact (self-intersecting → "Could not create valid swept body, check input."); circular pattern exact; sketch
  cancel → Restore reopens the sketch with the edits; view cube arrows 15° per click (= live). New: HOLE-MISS-MSG,
  PATTERN-REAPPLY-CUT-ONLY.
- Checked and same as live: R = centre-point rectangle, Shift+C = Curve/surface analysis (no Chamfer shortcut), Enter in
  Depth keeps the dialog, Esc in an open end-type list closes only the list, Hole dialog defaults (Inch tab, 1/4, 12 mm,
  118 deg), "Features …" + red badge while a new feature is invalid.

## Open findings (mine) by area
- core: **DOC-POISON, DRAFT-SEGV-DOC, SHELL-SLAB-GPF** (P0 crashes that leave unopenable documents; SHELL-SLAB-GPF is a
  regressions since v0.4.8, all three crash the green app on open), SHELL-WALLS, SHELL-FILLETED-BOX, SHELL-SLOW,
  REGEN-SPEED, TWO-PROCESS-LOST-EDIT (all P0); I1 (P2); carried over qa5's P1-16 / P1-6.
- psui: TAB-NO-PREVIEW, DCLICK-HEAVY (P1); DELETE-TAB-DIALOG, LOFT-PROFILE-LIST, PERF-SECTION-PANIC (P2); carried over
  qa5's P1-8 caveat, P1-10.
- dx: API-HOLE-STYLE (P1), API-REMOVE-SCOPE, VERSION-0.4.6, RHINO-GREEN (P2), USER_GUIDE undo sentence (P3).
- Live requests: none open (title block: live's ANSI templates have no MATERIAL/WEIGHT fields either = ours).
- skasm: carried over qa5's P1-4 data.

## qa4 round-5 routed items re-checked on green 4d2f6b0c (2026-10-26 22:00)
Fixed ✅: DRAG-RUNAWAY (19-cube planar stack: only the dragged cube moves), SUPPRESSED-MENU, SKETCH-UNCONSUMED (docs made
by this build; docs made by older builds keep a sticky Hide), TOOLTIP-PARENT, ERR-MISSING-REGION ("Select face or sketch
region to extrude." + "1 missing selection"), CHAMFER-OVERFLOW (25 on a 20 mm edge OK; v0.4.8 still fails), SECTION-MANIP
(ring + arrow + rotate glyph), empty rename → default name, SELECT-OTHER, BOX-PREHIGHLIGHT, MIDPOINT-MARKER (dark ring at the hovered
edge's midpoint), READOUT-AXES, EXT-2ND-DEPTH, EXPORT-DXF-OPTIONS (DXF R14, mm, 75 LINE / 40 MTEXT / 4 CIRCLE / 4 ELLIPSE).
FOLDER-EXPAND-UNDO, FOLDER-MENU (Rename | Add selection to folder… | Suppress | Dynamic suppression ▸ | Expand ▸ | Collapse ▸ |
Delete | Unpack folder). Still open (tickets): EXT-DIRECTION, CHIP-HOVER, FOLDER-NAME-INLINE. Not re-checked yet: SEL-REJECT-TOAST (couldn't trigger: an edge click
in Extrude's regions field picks the face), ORD-BASE.

## 13:05–13:45 (greens 4e568f3f → eb4338a8)
- Verified on eb4338a8: EDGE-HIGHLIGHT-LOOK (1× profiles = live's new capture to a few units), SIL-AXIS-VIEW-GONE (gone
  again), REGEN-NO-CANCEL (stale run aborted; the thumbnail then re-runs the head in the background, by design).
- 4e568f3f: tool-open smoke 87 / 87 dialogs pixel-identical to 0d75aa8e; pick sweep 28 / 28 dialogs identical (hover
  crops differ only by load timing; checked by hand); featmatrix 14 / 14, holematrix 12 / 12 on the watcher CLI 12:59.
- BUDGET-LONGJMP fuzz on the watcher CLI 12:59 (has add45a95): seed 120 ran all 150 steps (it deadlocked at step 28
  twice before); seed 72 died once at step 63 (delete; marker Mirror 8; no kernel trap, so an abort; the saved document
  opens fine, tickets/cli-72L-died.noshape) and its replay with stderr ran all 106 steps clean: nondeterministic, i.e.
  BOOL-THREAD-CRASH still there; seed 131 see TICKETS.
- UI walk on eb4338a8: Split by Front plane (halves 14137.167 = half the tube), Transform › Translate by XYZ (type
  list = live's order), Plane offset; drawing of the tubes (suggested views) → DWG-REVOLVE-SEAM (P1 dx). New:
  PART-HOVER-RED (P2 psui). Asked live: part names after Split (ours renumber every default-named part), and the
  sketch line under an edge-on plane.

## 12:40–13:05 (greens e598c3a5 → 4e568f3f; qa moved to the Motile account at 12:40)
- Verified: OK-DISABLED-HOVER, CONFIG-CELL-EDIT-LOOK, EXPORT-OBJ-MTL (e598c3a5), REPLICATE-EDGE-DEFAULT (4e568f3f).
- 30-feature part on e598c3a5 (load 45–68): open 1.18 s; Extrude 1 edits 460 / 1056 / 1327 ms; 3rd undo back 883 ms
  (REGEN-SPEED unchanged); section view (Plane 1, tan preview caps, "Section plane 1 (Top)" = live).
- New doc walk: Front sketch, rectangle + dims, Revolve about a sketch line → 28274.334 mm³ / 7539.822 mm² exact; Part
  mirror about Top, Part linear pattern 3 × 50 (Tab updates the preview, = live), mass properties of 2 = 56548.668.
- New: SIL-AXIS-VIEW-GONE (P1 psui), PARTS-SHIFT-RANGE (P2 psui), EXPORT-OBJ-ZIP-NAME (P3 dx). Doc tickets/tubes6.noshape.
- Not filed (unsure of live): a sketch line lying on the Right plane's edge-on line in the Front view can't be hovered /
  picked as Revolve axis (picks fine once orbited).

## 11:35–12:03 (green e8858e61 still; watcher build 0a25dd1a = all six app crates split, 11:32)
- **Green 0d75aa8e (12:04, all six app crates split)**: tool-open smoke 87 names: every crop pixel-identical to green
  e8858e61's (79 dialogs, 8 hidden types absent); pick sweep 27 / 28 as before (Hole refuses an edge); verified
  API-ASM-CONFIG-NAMES, CONFIG-INPUT-ID (lists), PERF-TOTAL-MISMATCH (1.13 s both), Ctrl+Space in the FS editor. New
  P0 SKETCH-SOLVE-SPLINE-SLOW from the timed sketch fuzz (also v0.4.10: 61 s for one coincident). (12:31)
- The split's hooks (main.rs-registered calls from the split UI crates) all open on 0a25dd1a: Part context menu ›
  Assign material (Material panel, Onshape Material Library), Export (Parasolid 38.1), Release (Create Release
  candidate), Create Drawing (templates, creates "Part 1 Drawing 1" with Insert view); right strip Variable table;
  help › Keyboard shortcuts; Derived (Part Studio field); + › Create Variable Studio / Feature Studio (template
  FeatureScript 3095 common.fs); Assembly › Insert › Current / Other documents › Owned by me (the library lists the
  documents at Start); document menu; Release drafts panel; tab manager. Shots tickets/split-0a25/.
- P1 Part Studio walk on 0a25dd1a (12:08): face preselected → Sketch on it, N normal view; corner rectangle (G), circle
  (C), dimensions (D) width 25 and Ø8 (Esc on a value box keeps the measured value, as live); Offset (O) pick the
  circle, move out, click → 5 mm box, kept with its dimension; Q toggles construction; ✓; Shift+E, picking the
  ring region switches New → Add (as live), Enter with nothing picked stays open; rename via menu, Suppress (its
  sketch shows again), Ctrl+Z ×2 / Ctrl+Y right, rollback bar drag above a feature, Delete of a rolled-back feature,
  undo. No findings beyond those filed. (Offset with the right side still selected says "Can only offset a single
  chain at once." like live.)
- Verified on 0a25dd1a: LP-DIRECTION-PICK compound filters, MEASURE-MAX-DIST, EMPTY-COMMIT, CONFIG-CELL-EDIT; on green:
  LOFT-SKETCH-HIDE, PANEL-BLEED, P1-4; on v0.4.10: SKETCH-DRAG-BIG (7–16 ms steps at load 47). REGEN-NO-CANCEL half
  (rollback instant, stale run not aborted), PS-SECTION-RED reopened (overlap is a hole). New P3: OK-DISABLED-HOVER,
  CONFIG-CELL-EDIT-LOOK. 3f5f69ed / cc6c4b54 are CI test items (T1/T2), not UI-verifiable here.

## 10:10–10:45 (green e8858e61)
- LP-DIRECTION-PICK: v0.4.9 reproduced, green verified (pattern Direction in all three modes, Fillet, Shell, plain custom
  edge query); compound custom filters (`EDGE && LINE`, `EDGE && ALLOWS_AXIS`) still take sketch edges only (ticket,
  cause in studio.rs). Release smoke row added.
- Feature tool open smoke (bin/toolsmoke.sh, 87 names from featnames.txt via Search tools, lpd.noshape): 79 dialogs open
  and cancel cleanly (Esc leaves the 8 base features), no panic in the log; the other 8 (Derived mirror, Import, Point,
  Recognize, Rip, Cube, Sphere, Copy part) aren't in Search tools because they're `.hidden()` types (internal /
  deprecated / FS primitives), as expected. Contact sheets: /root/qa-scratch/ts/sheet0–3.png.
- Pick sweep (bin/picksweep.sh, lpd.noshape, green e8858e61): 28 dialogs, one click on the part's top edge or top face
  into the first field: 27 take it ("Edge of Extrude 1" / "Face of Extrude 1" / "Part 1" in part fields: Chamfer, Fillet,
  Offset curve, Composite curve, Extrude, Shell, Draft, Plane, Mate connector, Move / Delete / Replace face, Offset
  surface, Thicken, Isocline, Face blend, Split, Boolean, Transform, Mirror, Linear / Circular pattern, Body draft,
  Intersection curve, Delete part, Enclose, Composite part); Hole (sketch points) refuses an edge, as it should. Crops
  /root/qa-scratch/pk/d0.png, d1.png. Good release-smoke companion to the "hover + pick" row.
- Custom features geometry (bin/cfgeom.py / cfgeom2.py, CLI 09:50): fCuboid (+ opFillet all edges), fCylinder +
  opBoolean in a loop, sketch + opRevolve torus: volumes exact (rounded box 3839.032 = Minkowski formula); param edit,
  undo / redo, suppress, re-commit of changed source all right; a syntax error committed puts every instance in Error
  "Feature Studio has errors: Line 45: …". Not ticketed: an opBoolean SUBTRACT that consumes the whole target leaves no
  part and status OK (live unknown).
- Assembly Fastened mate on asm5: hover on a hole rim shows the connector, both picks go in (tickets/pick-green-asm-*.png).
- Baseline before the app split reaches green (screens in /root/qa-scratch/baseline-e8858e61/): Feature Studio editor
  (+ Ctrl+Shift+F search panel), Performance and Document notes panels, help menu, start page (logo), user menu,
  Preferences window. Compare after the next green. New: FS-EDITOR-COMPLETE (P2). Main's Cargo version is still 0.4.6
  (start page footer "0.4.6.e8858e61fb4d"); only the release branch bumps it.
- Configurations (CLI 09:50; bin/cfgmatrix.py, cfgasm*.py, cfgbom.py, vstest.py): Part Studio List × Checkbox ×
  config Variable 8 / 8 exact; Variable Studio list-configured #boss inserted by name or id right; the "Insert into all"
  refusal message matches live. New: API-ASM-CONFIG-NAMES (P2 dx: assembly_insert / set_configuration / drawing_create
  ignore inputs given by name), CONFIG-INPUT-ID (P3 psui). The app's Change configuration… dialog is right.
- Mate DOF matrix (bin/matedof.py, asm5 plate fixed + a new pin, circle edge to hole edge): fastened 0, revolute 1,
  slider 1, cylindrical 2, pin slot 2, planar 3, ball 3, parallel 4: all as expected, every mate ok.
- bin/hangwatch.sh runs (pid in /root/qa-scratch/hangwatch.pid): gdb backtrace of any fuzz CLI that stalls (no CPU
  180 s) or spins (its fuzz log idle 600 s) into cli/hang-<pid>-<time>.txt. Seed 131 rerun with the budget on is at
  step 66 (delete) at 97 % CPU.
- Assembly export round trip (bin/asmrt.py, asm5): STEP → import = Assembly (3 instances, same placements; the two pin
  instances swap <1>/<2>) + a Part Studio with each part once (39430.089 / 2356.194 exact); IGES and Parasolid → 3 placed
  parts, exact; GLB writes. No findings.
- Fuzz: batch 9 (seeds 120–127, watcher CLI 08:30): seed 120 hit the 1500 s timeout again (the BUDGET-LONGJMP malloc
  deadlock seed), 121–127 clean. Budget A/B (seeds 130–137, CLI 09:50, on vs NOSHAPE_BLEND_BUDGET=100000): 130 clean on
  both; still running (~23 min a seed). Cold-open fuzz 140–141 consistent.

## 10:00–10:10 (green 3197362b, watcher CLI 09:50; other agents paused for the app split)
- Running: A/B budget fuzz (seeds 130–137, NOSHAPE_BLEND_BUDGET default vs 100000; logs cli/clifuzz-13*on/off.log,
  results cli/ab-on.out / ab-off.out, stderr err-on/off-*.txt); cold-open consistency fuzzer bin/clifuzz_cold.py (every 10
  steps a fresh CLI opens a backup and must match volumes / statuses; seeds 140–141, so far all OK); batch 9 (120–127).
- Sheet metal vs live "fs (10-23 05:00)": volumes, boxes, flat patterns (80.126106 / 76.126106 × 20) exact; SM-FACES (P3:
  10 faces vs 14). UI: construction toggle (q), Measure details panel, assembly fuzz on 3197362b (600 actions) clean.

## 09:40–10:00 (greens dacce5e7 → 3197362b, watcher CLI 09:50)
- Verified: UNDO-NOOP-SHIFT (minimal repro + bin/undochk_noop.py seed 5 full path; note history_list returns 50 entries,
  the checkers now track the head id), API-MATE-RETYPE-NAME.
- Live answers applied: CONFIG-CELL-EDIT confirmed; an unchanged ✓ is an edit in live too.
- New: PLDRAFT-VOLUME (P3: curved parting-line drafts +2e-6..4e-6 of live's 4 cases, bin/pldraft.py).
- v0.4.9 fcd301e2 CI artifact: crash documents open; DRAFT-HANG still ships.
- OK: depth field 0 / 500 m / −5 mm as live, tab Duplicate (independent copy) + inline rename, assembly STEP export →
  import (3 instances, positions kept), assembly tab after the Assembly-UI crate split.

## 09:10–09:40 (green dacce5e7 → eab98680, watcher CLI 08:30)
- **BUDGET-LONGJMP (P0 core, new)**: the budgets siglongjmp out of OCCT from a timer signal. Fuzz seed 120 deadlocked
  on glibc's main_arena lock (backtrace + 2.6 GB core in tickets/). Seed 93 with NOSHAPE_BLEND_BUDGET=100000 ran
  through its usual crash step (seed 72 no-budget replays running): supports it as BOOL-THREAD-CRASH's cause.
- Re-checked old tickets: BOOL-TOUCH-INFO (now INFO but the parts are kept; live deletes them), HOLE-MISS-MSG (ours now
  auto-flips the hole; live doesn't), PATTERN-REAPPLY-CUT-ONLY and ADV2 unchanged.
- New P2/P3: API-MATE-RETYPE-NAME, LEFT-RAIL-WHERE-USED, PERF-TOTAL-MISMATCH; MASS-INERTIA-APPROX matrix (torus Ixx off at
  3 decimals, tube Ixy); DWG-DIM-TWO-EDGES: the API's smart dimension is right.
- OK: versions (create V1, view-only V1, back to Main), feature list filter, Show dependencies, mate DOF per type,
  interference volume, drawing exports (DXF R14 / SVG / PNG / PDF), Extrude end-type dialogs = live captures, measure
  diameters / centres / lengths exact, no memory growth over 30 commits (~1 GB plateau).
- release/v0.4.9 is now fcd301e2 (Windows fix in; DRAFT-HANG budget not in; carries the longjmp budget); its CI is running.

## Green dacce5e7 / watcher CLIs 08:12–08:30 (2026-10-27 08:30–09:10)
- New: MEASURE-MAX-DIST (P1: max distance between curved faces / circles is sampled, 94.850 vs 94.868, 89.981 vs 90),
  MASS-INERTIA-APPROX (P2: curved parts' inertia / CoM approximate; boxes exact), UNDO-NOOP-SHIFT (P1: a no-op op pushes an
  undo step without a history entry, undo labels shift; app: an unchanged ✓ records an "Edit" entry, live asked),
  CONFIG-CELL-EDIT (P2), and from live's batch 2: EMPTY-COMMIT, REPLICATE-EDGE-DEFAULT, DWG-DIM-TWO-EDGES (P2),
  EXPORT-OBJ-MTL (P3); LOFT-SKETCH-HIDE confirmed by live.
- BOOL-THREAD-CRASH: still dies with serial booleans (replay B of seed 72 at step 60, no segfault line); replays with
  stderr running. SHELL-SLOW: with cb84d673 holes plates ~1 s (was 1.6–2), the failing shell 35–40 s.
- OK: UI counterbore hole (11448.955 exact), undo/redo paths without no-ops (3 seeds), Line-angle plane, measure min /
  centre distances, surface areas, Steel mass, box inertia.

## Green 4854cad4 (2026-10-27 08:17–08:30)
- REGEN-SPEED: commit median ~250 ms at load ~27 (serial booleans didn't slow it). Replays of seeds 72 / 93 on the
  serial-boolean CLI (08:12) running to check BOOL-THREAD-CRASH.
- UI workflows OK: Assembly from scratch (Insert dialog, 2 parts, Fastened mate by edge centres), configurations (Configure
  Part Studio, row Big, Instance count › Configure, value set through the dialog: Parts (5)) but CONFIG-CELL-EDIT (P2),
  Variable feature (#len = 12 mm, (x) row; used before its definition → pink field, red title), drawing BOM table
  (Item / Quantity / Part number / Description, quantities right), drawing Detail view (DETAIL A, SCALE 1:1), 12 feature
  dialogs side by side with live's captures (Boolean, Draft, Split, Transform, Circular pattern, Thicken, Sweep, Helix,
  Rib, Move face, Delete face, Offset surface): identical. UI fuzz on the drawing tab 600 actions clean.

## Green 136c6738 (2026-10-27 08:10–08:20)
- UI workflows OK: Revolve (dialog = live revolve-01; full revolve of a 10×30 rectangle about a sketch line 28274.334
  exact), Part linear pattern ×3 / 50 mm along the Right plane's normal (3 parts, exact), drawing Section view (Vertical,
  label A, placed beside the parent: hatched 20×82), Shell dialog = live shell-02 (✓ waits for the slow preview).
- Fuzz: batches 7 clean; 6 had BOOL-THREAD-CRASH #4 (seed 93) and a 5-min blend stall (seed 95); batch 8 running.

## Green 4756f9be (2026-10-27 06:05–06:10)
- Verified: DRAFT-HANG (both docs open in 27 / 45 s; each failing draft still stalls ~11 s), CRASH-MARKER-COPIES,
  TWO-PROCESS-LOST-EDIT's live half (the other window follows within 2.5 s).
- Since 05:22: BOOL-THREAD-CRASH (P0 core, 3 crashes of fuzz seed 72 on the watcher CLIs, v0.4.8 survives it);
  LOFT-SKETCH-HIDE widened (an extrude whose region is picked on edit); API-REMOVE-DIR closed by the lead (by design);
  release Windows CI failed; my scripts: holematrix → styleV2, featmatrix → explicit oppositeDirection + X edge.
- Open P0 now: BOOL-THREAD-CRASH, REGEN-NO-CANCEL, SHELL-SLOW (52 s failing shell), REGEN-SPEED.

## Green 502416cc (2026-10-27 04:53–05:22)
- Verified: FILLET-HANG (the hang doc opens in 47 s; residual 30 s stall per failing blend), EXPORT-MESH-SHARED,
  DEPTH-RANGE (pink only after blur, live also while focused), CHIP-HOVER.
- New: REGEN-NO-CANCEL (P0 psui: a newer regen waits for the stale one), CRASH-MARKER-COPIES (P2 dx), API-REMOVE-DIR
  raised to P1 (breaks scripted cuts; featmatrix fallout), DRAFT-HANG second occurrence.
- Checked = live: Line-angle plane normals (30° / 120° exactly live's), transform ×5, split, mid plane, UI mirror,
  mass properties panel (no material: CoM blank + toast), delete a used sketch (dependent red, undo restores), inline
  rename, new document from the Documents window → sketch (R) → extrude → fillet (volume exact), UI fuzz 2×700 clean.

## Green bcf401ca (2026-10-27 04:10–04:40)
- Verified: OPEN-ERROR-SILENT (my 16cdcf6d reopen was wrong: that build lacked 3dfa5710), SKETCH-PASTE, PERF-SECTION-PANIC,
  MENU-SKETCH-TAG, crash documents in the app, TWO-PROCESS-LOST-EDIT, API-REMOVE-SCOPE, USER_GUIDE; P1-16 / P1-6 shell on the
  watcher CLI 04:06 (live's numbers).
- New: API-REMOVE-DIR (P2 dx), EXPORT-MESH-SHARED (P2 dx: 3MF/OBJ not welded); FILLET-HANG gained a chamfer repro
  (bin/chrepro.py + tickets/cli-chamfer-hang-*). STL export OK (watertight, −0.009 % volume at Medium).
- Watcher CLI copies: rel/k/main/y = 19555ca3, rel/k/main/z = 04:06 build (has the blend budget).

## Green 16cdcf6d (2026-10-27 03:25–03:55)
- Verified: LOFT-PROFILE-LIST (› entries, ↑↓, nothing under the field), DRAWING-SCALE (1:2, centre mark on the hole only).
- Reopened: OPEN-ERROR-SILENT (one-line message right, but the bubble goes away by itself ~6–9 s after launch).
- New: DRAFT-HANG (P0 core, fuzz seed 60 step 76; the app opens the doc rolled back above Draft 8, rolling forward hangs),
  LOFT-SKETCH-HIDE (P2 psui: only the first profile's sketch is hidden).
- REGEN-SPEED re-timed (above). Not yet in green: SKETCH-PASTE fix ac0645bc, P1-16 shell fix 239fa250.

## Verified on green dc3a03f6 (2026-10-27 01:55)
qa5's P1-17 (mass properties blank with nothing measured, no toast), P1-18 (⚠ badge on a missing-selection row), P2-D3
(drawing Note tool previews "NOTE" at the pointer), P1-8 (one "Vertex of Sketch N" chip per clicked hole point), P1-9
(feature-pattern chip "Ø 6.35 mm ↧ 12 mm"), P2-A5 (suppressed mate row italic + strike-through, green 19555ca3);
TAB-NO-PREVIEW (with X focus); API-DERIVED-BY-NAME; crash documents open with the watcher CLI 19555ca3 (app pending
the next green, bf8aaee2). EXT-DIRECTION still open with focus.

## qa5 items (fixed on main by qa5 after green 4d2f6b0c): all verified
P1-8, P1-9, P1-17, P1-18, P2-A5, P2-D3 on dc3a03f6 / 19555ca3 (above). On green 16cdcf6d (2026-10-27 04:05, asm5.noshape:
plate with 4 holes, pin, Cylindrical → Revolute, linear pattern): P1-1 ("Features (9)" with a new sketch on Top open),
P2-A2 (1st Enter in a mate limit applies "30 deg" and keeps the dialog, 2nd accepts), P2-A3 (Esc in explode editing = Done:
toolbar back, unexploded, plain row; double-click re-enters exploded), P2-A4 (pattern copy stays drawn, no z-fighting, while
the seed's mate is edited and retyped), P2-A6 ("Instances (3)" = Part 1, Part 2, Linear pattern 1), P2-A7 (pending
"Replicate 1" row with red dot at open, mate auto-filled), P2-A8 (no "instance(s) created" bubble), P2-D2 (assembly drawing
Update stays dim after a sketch in an unused Part Studio 2; lights up after the plate's depth changes).

## Next
Revolve / patterns / mirror / boolean on the new plate; feature-list reorder/delete/rollback on the 30-feature part;
selection, measure, section view; then P2 assembly and drawing passes; verify the list above once green moves.

## 2026-11-17 09:35: open items moved out of the handoff
## Open items
- **Speed (P0)**: owners got their slower-than-live documents 11-15 (from 11-14's vibe7 window, v0.4.48): blend (faceblend,
  tpd, michael, motor-mount, bracket03, pipeflange, radijator), core (impeller defeature, louver, housing revolve, lighten's
  opEnclose / opOffsetFace done 3bfc17b1), bool (knife Split 4, bottle Shell / Split, rings Shell + CP2, housing / louver /
  snap-hook Booleans, lighten opShell), bool2 (valve CP1, helical Sweep, housing / impeller unify), dx (std cold compile,
  evEdgeConvexity), skasm (corner-break: 1850 ms vs live 1972 on main, closes unless the window disagrees). After each
  night: send blend faceblend / tpd / michael and skasm corner-break from the new SCORE row; re-list what is still slower.
- **Interaction latency**: absolute numbers only from the nightly (DECISIONS 11-15). Candidates from vibe6 11-15 (load
  3-30): rotate / pan / zoom 2-5 fps on hat / dock vs 11-15 on the block (llvmpipe), hat hover first frame 0.9 s (live 600
  ms on a block), dock's first switch to B 14.7 s settle. psui owns the hat15 fillet edit (Tab not applying a variable-bound
  Radius; ✓ leaving the dialog open); my 7.9 / 4.4 s were the caret blink (lat-steps now 450 ms quiet). Send owners only
  what the nightly confirms slow, or > 3x a PLAN 2.7 target.
- **11-17 05:00 cut**: v0.4.56 from 35baa32fa (published 06:35). Main HOLD (f197 Mirror 3, blend ba7a8d755) cleared 05:57 by
  the revert b596da51b (qa-hold-watch, exited). blend owes a fixed full-round strip with f197 in its T1 case.
- **v0.4.56 published check** done 06:58 (compat/published-0.4.56.txt, rel-0.4.56.txt): clean; compat baseline 0.4.56.
- **qa-imp-verify** (bin/imp-verify.sh f99cf571): on the first green with core's revert of 64744410b's Move face routing,
  impeller statuses v0.4.56 vs green on vibe6 -> ab1117/imp-verify.txt + alert; expect Delete face 2 / Fillet Flansch Ok.
- Suites: suites-models.sh sets NOSHAPE_PARITY_DIFFERING; suites-diff.py prints `newdiff` (features differing now, not before).
- f197 Mirror 3: blend re-applied ba7a8d755 (9a46f7d10) with its fix 74d05ad5e: f197 SAME on green 74d05ad5 (07:37), all docs SAME vs 0.4.56.
- **Open P0s from qa 11-17**: IMPELLER-MOVE-FACE-2-REF (core, suspect 64744410b), SCISSOR-LIFT-BOM-ROWS (asm),
  IMPELLER-DELETE-FACE-2-SLOW (core). Re-check each on the green that claims the fix. dx: rings-loft x_t import works since
  0.4.56 but 9-10 s vs live 8.6 (queue item, not P0).
- **Clean A/B 11-17** (lead ran it by hand on vibe7 02:55-03:31; ab1117/ here and in lead-scratch): 0.4.48 -> 0.4.53 -> 0.4.55 ms:
  helical 159 / 398 | 380 / 96 (Sweep 1 fixed in 0.4.55, no ticket); knife 1700 / 3154 | 2947 / 2207 (0.4.48 had 9 features
  in error); impeller 15643 / 28592 | 27584 / 25314; live 40 / 408 / 2773. Green 35baa32f: knife 1803 (Mirror 1 128 / 220 /
  140 ms for 0.4.53 / 0.4.55 / green: sent to bool), impeller 23190 with Delete face 2 still 12.1 s -> P0
  IMPELLER-DELETE-FACE-2-SLOW (core bisects it; qa doesn't).
- Old: clean A/B v0.4.48 vs v0.4.53 (impeller, helical, knife incl. Fillet 5): bin/ab-clean.sh as unit qa-ab-clean, after asm's
  full7 on vibe7, `SLOT_QUIET_OK=1 ~/bin/slot`, load every 30 s, removes ~/.slot-quiet -> nightly/ab-clean-<mmdd>.*; valid if
  load < ~1.5. Owners so far: impeller Delete face 2 is upstream (core: Move face 1 fails where live builds; blend Fillet 28/29),
  impeller fillet failure cost (blend 29c1841df), helical Sweep 1 fixed on main (bool2 895c8e3b / e47268f2).
- v0.4.54 published check done 11-16 (compat/published-0.4.54.txt, rel-0.4.54.txt): clean; baseline 0.4.54.
- The suites runs of 11-16 00:32 (f14f85a8) and 04:43 (601df0ac) were stopped to keep vibe7 quiet; the loop reruns.
- QUIT-ABORT-DOCK: verified fixed (80e16e42d); guarded by the nightly and rel-published.
- f197 Fillet 1 vs 0.4.51 was core's 1ac08e247 (reverted on v0.4.52's branch); 0.4.52 baseline is clean.

## Moved 11-18 09:10 (feel items of 11-17 night; their state is in TICKETS)
0c. **Mac: headless only (lead 22:05)**: no app windows, permission requests or the user's motile app on the Mac; CLI / app records
   only. GUI flows run on the Linux release on vibex6 Xvfb: v0.4.57 Fillet opens empty (Mac state), toolbar search pass,
   P0 USER-HOVER-STAYS-LIT sent to psui + skasm 22:12 (re-run uh/uh2.sh <app> <out> on their fix's green; 3 runs, count lit
   pixels per shot as in TICKETS).
0d. **Selection feel (lead 22:25)**: live2's sel-feel rows on green 592b0fc9, TICKETS "Part Studio selection feel": 4 P0 + 1 P1 to
   psui. Tools in qa-scratch/sf (vibex6 ~/tmp/qa/sf): drive.py (actions, real pointer), sfs.sh (held session), mini.sh <tag>
   <idx,..> (one state per row; feel.sh's timed waits drift ~3 actions), sheet.py (pointer-marked sheets). Re-run on psui's fixes.
0e. **Sketch snap (lead 22:50)**: live's sketch-snap rows on 592b0fc9 -> TICKETS "Sketch line snap and inference", 2 P0 / 1 P1 / 2 P2 to
   skasm. qa-scratch/sk: sks.sh (session :666, SNAP=snapg for the glyph run that ends before the runner's 180 s watchdog), batch.sh,
   sweep.py / hv.py / glyphs.py, ana.py. The runner's watchdog (180 s) ends every session: keep each batch under ~150 s.
0g. **Assembly feel (lead 23:20)**: live's asm feel rows on 16588aca3 -> TICKETS "Assembly feel", 2 P0 + 2 P1 to asm. qa-scratch/af:
   starts.json (asm-feel, asm-feel-mated), afs.sh (session :668), af.py groups hover / colours / mate-esc / mate-enter / drag-p2 /
   drag-p3, afrun.sh <scenario> <out> <groups> (state at the runner's end: instance transforms, mates). EMPTY must avoid the view cube.
0h. **Feature list / document / VS-FS (lead 23:50)**: TICKETS "Feature list, document and Variable / Feature Studio feel" (3 P2 psui,
   2 P1 + 1 P2 studios). qa-scratch/fl: build.sh (start documents built by the runner, then opened WITHOUT it: no 180 s watchdog),
   fls.sh start <doc>|shot|stop (:669), fl2.py / fl3.sh / fl4.sh / vs*.sh / fs.sh. Hover re-run on 7187ac75 (5e498ffb): fixed (sent).
   skasm 00:00: SKSNAP-MODEL-EDGE / ALIGN / REACH fixed (landing after da22ce56); SKSNAP-GLYPHS-AFTER: re-run glyphs.py with Show
   constraints ticked (sketch dialog checkbox, screen (738, 352) in sks.sh's session). qa-wait-da22 re-runs sel-feel C2/C3/B1/D.

## Moved 11-18 09:35 (05:00 cut, v0.4.58 and night items: done)
0. **05:00 cut**: TICKETS "Release blockers for the 2026-11-18 05:00 release". cut-verdict.sh reads /root/qa-scratch/cut-must.txt
   (commit or grep:<pattern> per line) and says HOLD if the green lacks one: psui 40a994a16 / db4ff933c / 65ceee7f2 / ea25d544e
   (verified 20:40 on 0cc996f7) and core's revert of c064b550a (c2-loft-paths-guides Mirror 1 wrong-volume Ok, shipped in
   v0.4.57); 00:25 added (lead): f824d120b, psui 5e498ffb, skasm a6236ed3a (stack: a65a2d3cf sel feel, snaps, a3974c745 Flange,
   59cad3c05 joint hover); green 0f7610c83 has the first two, not a6236ed3a. hats/dock + f197 = cut-check's userdocs. **qa-lp-verify** (lp/lp-verify.sh) waits for that revert on a green, runs the document alone on vibex6 -> lp/run.txt +
   qa-alerts. Rewrite cut-must.txt after each cut.
0o. **Compat loop vs the window (02:53)**: compat-loop started a run on vibex7 at 02:41 (green 85abf64a), inside the nightly window;
   stopped, own userdocs.py killed, loop restarted with a 02:00-04:05 skip. Tonight's latency rows overlapped it 02:41-02:53: read
   them as possibly loaded. Green 08597f71a has core's 55fc929c: faces-pattern-slots comes from the loop after 04:05 / cut-check 04:15.
   SKSNAP-REACH closed not a bug (02:50, sub-pixel targets).
0p. **Nightly 11-18 done (03:06)**: SCORE row 584e957c6 by hand (the script looked for "vibex7" in the heading; heading renamed, so
   tomorrow's push works): load 1.4-3.5, 60/84 faster than live, sum 54.8 s (live 41.1), dock cold 7.51 s, reopen 3.46 s; quit
   guard 5/5. Selection latency (v0.4.57 release, polled crop): face 216 / plane 153 / list row 163 / box release 218 ms medians.
   Tab A/B at load < 1.2: return to an open tab settles 73-87 ms on 0.4.53 vs ~700 ms in 4 of 6 on 0.4.57 (sent to psui 03:08).
   SELFEEL-PART-ROW verified on 08597f71 at load 0.2.
0q. **17:00 cut must carry** psui fff088e5 (= 67ebc10a; P0 DOCK-TAB-SWITCH-TRAILING-FRAMES, from 2219c4373; unit qa-wait-67eb reruns the A/B on vibex7
   on its first green vs 0.4.53, 3 rounds -> nightly/tab67-*.txt). Known on 05:00 (lead 03:28). Put fff088e5 in cut-must.txt after the 05:00 cut.
0r. **05:00 cut GO (04:46, green 9c015658)**; cut-must.txt rewritten for 17:00 (fff088e5; old list cut-must-0500.txt). compat/accepted.txt
   holds lead-accepted differences (sk211-step89), filtered from compat alerts (loop restarted 04:47). qa-suites-resume restarts the suites loop when qa-rest-redo ends (19/24 at 04:50).
0s. **06:25 state**: v0.4.58 tagged bc1bc18e4 (9c015658 + docs, no fff088e5); qa-pub-0458 (bin/pub0458.sh) runs the published check
   when release.yml publishes (candidate = the newest green, so later commits may differ: judge by hand) and moves the baseline.
   qa-wait-67eb: fff088e5 green (debug) vs 0.4.53 at vibex7 load < 2 (at 5-7 0.4.53 shows the late frames too).
   qa-feat3 (bin/feat3.sh): release CLI of main 7db466c62 built on vibex8 (slot), ab-feat.py 3 runs vs 0.4.57 on impeller /
   valve-config / hunting-knife, then bin/feat3-pair.py vs live's rbstep-1118 tables: features > 5x live go to blend / core / bool.
   ASMFEEL x4 verified on 8b4812511 (06:20). 17:00 list written (TICKETS); cut-must.txt: fff088e5 + Ctrl+Enter fix when it lands.

## Moved from the handoff 11-19 03:55
0l. **Suites off the watcher host (lead 01:30)**: run 1117-2103-592b0fc9's assembly stage was on vibex6 (7/24 done): qa-suites stopped,
   own orphaned test killed, stage rerun on vibex8 by unit qa-rest-redo (bin/rest-redo.sh <run> <host>: rest stage + qa-suites.sh's
   collection / diff / index). qa-suites.sh defaults now H=vibex8 (and SH=vibex8 at night). **The loop (qa-suites) is stopped: restart
   after the 05:00 cut** (systemd-run -E HOME=/root -E PATH=$PATH --unit=qa-suites --collect bash -c 'cd /root/qa-scratch && exec bash
   bin/qa-suites-loop.sh'); its UI stage still uses vibex6 21:30-04:05 (UH): ask the lead before the next night.
   Re-checks done 01:20-01:32 on 5076e98c: Flange broad face + joint-row hover fixed (skasm); bar / Mass / `[` pass, measure angle
   x=40 pair open with live2 (psui: live's 123.69 was the second wedge); model-edge glyph after the click fixed; sweep / hv analysis
   pending (sk/sw5, hv5: python3 ana.py sw sw5 / hv hv5).

## Moved from the handoff 11-19 03:45
0k. **Configurations feel (lead 01:05)**: TICKETS "Configurations vs live2's 11-18 capture" (1 P1 + 2 P2 + 1 P3 studios); doc built by
   CLI (config add_input --kind list / add_option / configure / set_value), session his.sh (:670) with docs/cfg.noshape.
   Green 5076e98c (01:15) has psui 8d2e0056, skasm a6236ed3a stack, psui 591643fc: run the owed re-checks (0i, 0j) on it.
   Loft: qa-lp-verify done 01:10 on 0f7610c8 (revert in): Mirror 1 37/83/51 vs live 27/67/47 (Loft 3 20/42/26 vs 15/33/23);
   volume not measured.

## Moved from the handoff 11-19 07:45
0i. **Re-checks owed on the greens with** (landed shas): skasm a65a2d3cf (= da22ce56; sel-feel C2/C3/B1/D: qa-wait-da22, re-keyed
   00:24 after its old grep fired on 0f7610c83 without it), skasm 085fa6af1/fe7ac8832/b8234063a snaps (sweep.py / hv.py; glyphs.py
   SHOWC=1 = Show constraints ticked, gbatch.sh -> sk/run4; first run 00:30 on 0f7610c83), skasm a3974c745 + 59cad3c05 (Flange broad
   face; joint-row hover: fl/joint*.sh, sm.sh; mitred corner = no joint row, as live), psui 591643fc4 (= 2234f511: rollback bar: fl2.py onto-top / back-to-end + bar right-click; face + edge menu: menu.sh; rename click in graphics).
0j. **History feel (lead 00:28)**: TICKETS "Versions and history panel" (2 P1 + 3 P2 studios). qa-scratch/hi: his.sh start <doc>|shot|
   stop (:670, docs in vibex6 ~/tmp/qa/hi/docs), the document built by CLI batch (b.jsonl pattern; region id from sketch get).
   Owed: psui 8d2e0056's green: bar released over Default geometry lands at the top, bar #b8b8b8 away / (200,217,226) hovered,
   "Roll to end" menu kept; measure angles toward the entities' middles (behaviours "Part Studio measure readouts", 33.69 / 123.69 /
   56.31 / 146.31); the Mass button leaves its panel open; `[` over Mass opens Measure empty; the spinner (900 ms delay, 50 px box).
   Selection re-run 00:57 on 591643fc: RELATED-STAYS / HIDDEN-SKETCH-HOVER / PLANE-DEFAULT-GEOMETRY verified; DBLCLICK-FACE-SKETCH
   still open (sent to skasm 01:03). 05:00 must-carry also: core P0 FACES-PATTERN-SLOTS (grep fix / revert of 2c51590b0, 215c12d6b).
0m. **Owed next (01:47)**: on their first greens: skasm 4a4f7e0e (SELFEEL-DBLCLICK-FACE-SKETCH: sf mini C2), b6f5e810 (SHIFT-ICON);
   studios 6fa3c795 (VSFEEL 1-3) and the HISTFEEL / CFGFEEL fixes as they land; core 55fc929c: faces-pattern-slots SAME vs 0.4.57 in
   the compat loop, then the must-carry line is satisfied (cut-must.txt pins 55fc929c). Snap sweeps now run on vibex8 (~/tmp/qa/sk,
   batch.sh python3 sweep.py <out> [targets]; hv.py <out> - al = alignment rows; ana.py's Y test misses the thin dashed line: look).
   Measure angles: pass (live2's first-wedge capture: 56.31 for slope + x=40). Face+edge menu (591643fc) not re-run yet.

## 11-19 day states (moved from the handoff 11-19 21:15)
0u. **Feel vs live2 11-18 (06:55)**: TICKETS "Interaction feel vs live2's 11-18 06:0x numbers": P0 FEEL-FL-AUTOSCROLL-DROP, P1
   FEEL-SKETCH-TOOL-PICK, P1 FEEL-FAST-OFF-CLEAR (psui). Tools qa-scratch/hv2 (hovt/hovd/hoff/hsk.py on vibex8 ~/tmp/qa/fl via fls.sh;
   docs skr / fl45 in vibex8 ~/tmp/qa/fl/docs). cut-must.txt now also 7b8bb249 + 2549be00 (Ctrl+Enter).
0v. **Feel: assemblies / drawings / list (07:10)**: TICKETS "Interaction feel in assemblies, drawings and the feature list": asm P1
   SNAPMODE-REACH (70 vs 57 px), P1 SNAPMODE-RELEASE-DIALOG; psui P1 ROW-DBLCLICK-DISTANCE. Runner-built docs reopened without the
   runner (vibex8 ~/tmp/qa/fl/docs: asm-feel, hole-plate-drawing): stable views. Drivers qa-scratch/af/snapm2.py, hv2/rowk.py, hv2/drw.py.
   qa-wait-33c5 re-runs FEEL-FL-AUTOSCROLL-DROP on psui's 33c57541 green.
0w. **Workflow feel vs live (07:38)**: TICKETS "Workflow feel vs live's 11-18 07:09-07:22 timings": ours faster on every row, no
   tickets (qa-scratch/wf: wflat.py on this host's Xvfb :153, two-blocks reopened without the runner, PIL crops padded to live's
   139 ms, timestamps at capture). FEEL-FL-AUTOSCROLL-DROP verified 07:21 (b5c4ccc4), psui told. psui's next land has ROW-DBLCLICK.
   Compat upload fixed 07:45: compat-check.sh snapshots the green, scp to noshape.new + mv (an scp onto the busy binary failed
   and cfc031fa's run used cafe3c2a's app: its file is renamed cfc031fa.stale-binary.txt when done). qa-wait-67eb's vibex7 load
   check was never true (ssh quoting); fixed 07:30, still waits for load < 2.
- **v0.4.57** published check done 11-17 21:44: clean, baseline 0.4.57. Next: the 05:00 cut (qa-cut-0415).
0x. **Speed sweep (lead 07:45, done 08:53)**: bin/speed-sweep.sh <sha> (SKIP_BUILD=1 reuses vibe2 ~/agents/qa-speed/target, 7.9 GB):
   release build on vibe2, corpus A/B there + user docs / dock tab on vibex7, ab-feat2.py two passes, bin/speed-sum.py <dir> pass|ud.
   80a64725 vs v0.4.57: no regression (TICKETS 364fac560). A/Bs ran outside the slots at nice 10 (both slots queued ~2 h).
   v0.4.58 published check 08:28-08:4x: SHA OK, user docs SAME, quit 5/5, baseline -> 0.4.58.
1. **17:00 cut (11-18): GO 16:40 on green 515102325 -> v0.4.59** (TICKETS 1f4521120; lead: ship, fix FORM-PREVIEW-SLOWER forward, skasm's
   app A/B ~17:40). qa-wait-5151 (bin/wait-compat.sh) alerts when 51510232's ticket / authored / corpus sections finish (new DIFF vs the
   known five -> lead at once). Impeller: core's 27b7836e0 lost the main body at feature 47 (bin/walk-parts.py, p47.py, bis47.sh: release
   CLIs on vibe2 -> vibex7 ~/tmp/qa/apps/noshape-bis); reverted 125e4d410. After the publish: `systemd-run --unit qa-pub-0459 -E HOME=/root
   -E PATH=$PATH bash /root/qa-scratch/bin/rel-pub-all.sh 0.4.58 0.4.59 /home/ngyekta/qa-speed/bin/noshape` (the compat app = 51510232;
   check it still is), then the spot-check rows 17-24 and the hover flow. cut-must.txt: clear it for the 05:00 cut.
00. **11-19 07:40 state.** v0.4.60 cut GO (fafc4a25, 04:42); cherry-picks c6b003415 + 5e04baac1 OK'd. Spur gear verified 07:28 (vibe2,
   7 alternating: 1.03x v0.4.58; speed/sg-ab-vibe2.sh, ab-feat2.py from bin/). Pending: qa-dx-prewarm (heavy/dx-prewarm.sh): when dx's
   f1e0c74e lands (by subject), release apps of it + parent on vibex7, asm-xdev-subs first tab x3 alternating on local :154 -> P0 to psui +
   dx if >= 20 % and >= 100 ms slower. Session replays (vibe2, ~/tmp/qa/uip.lock serialises runners: the saved copy is the newest
   /tmp/noshape-uip-*): session-1118 = live 04:23; session-sm-1119 (smsess/: mksm.py, smsess.sh; CLI fills Relief / Configure features /
   cells) = live geometry, skasm's bends + flat fixed 07:35; session-drw-1119 (drwsess/: d2.py, drw.sh, start drw-1119 in its starts.json)
   = live, open ≠: DXF LINE/MTEXT counts (dx), new assembly drawing tab place (studios asked live). Kept: vibe2 ~/agents/qa-keep/session-*.
   Studios "to verify" feel tickets all [x] incl. DRW-TOOLBAR-TOOLTIP-DELAY (live2 retake). Owed on studios 166b521c's green: asm session
   BOM / callout, studio session Tab / Checkbox dialog / merge+restore with B1 open. Core told: c2-surf-workshop cpcurves Thicken 1 Ok ->
   Warning, Split 6 / mutualtrim Fillet 1 messages (corpus, compat ALERT 814b48d8 / daa1bebd). cut-check: green re-read under the lock,
   30 min cap then the newest finished check (named in the line).
000. **11-19 12:30 state.** Ids: studios 31c9b9ba-e7f8-40f7-85cb-242bab86dbe6, dx aad5e825-f86c-432d-b4ac-3aab402e7052 (Motile);
   live stopped till ~21:00. v0.4.60 post-release done 10:59: clean (SHA, user docs / authored = 0.4.59, session-1118 + sm-1119 on the
   released app = live; compat baseline 0.4.60); f197 Part 1 +1 edge +1 vertex same volume -> core (low). ps2 = live since core's
   7bf5efe3 (verified 12:05). dx prewarm A/B: no regression. DXF on a rerun drawing session = live. In flight:
   Done 12:40: cpcurves / mutualtrim re-saved (bin/resave-corpus.sh via rb.sh on vibe2, models in ~/tmp/qa/resave) into vibex7
   ~/qa/corpus (old: ~/agents/qa-keep/*.bak-1118); cpcurves Split 5 Info + parts 4 vs live 3 -> core; mutualtrim Fillet 1 -> blend.
   compat/accepted.txt: those two + cli-shell-hang-pre Shell 3/5 + cli-draft-hang Fillet 3 (blend 92c8595b0, lead 11-19).
   TICKETS P2 SHELL-AFTER-WELD-FILLET (bool; live check owed when live has room). f197 +1 edge closed by core (DECISIONS 11-16).
   Studios' merge fix 258b8d40e verified 12:05 (m1 retake); only ≠ the tab rows' order -> studios.
   In flight (lead 12:45): qa-uip-feel (bin/uip-only.sh: interaction suite alone, vibex8 3 apps via slot, ~3 h; out
   suites/1119-1242-223cec7e-uip/feel.txt = failing + worse than 1119-0551) -> each owner its rows as P0, one line to the lead.
   qa-psui-lod (heavy/psui-lod.sh: asm's LOD change 46edfa849 by subject "<agent>: HEAVY-ASM-SOFTWARE-FRAME, LOD side" -> vibex7 release
   builds of it + parent, runq.sh x5 alternating on local :154, wheel zoom / orbit first frame medians -> qa-alerts; P0 rule).
   Kept vibe2 ~/agents/qa-keep/{session-ps2-1119,studio-1119-recheck}.
0000. **11-19 21:08 state (thread 40e853dc 13:28-21:08, moved off Motile by the lead; next qa thread on Bbedward).** Ids: lead
   818534eb, psui 7e3f2635-05e1-47c0-8594-9dbc0e9a79d7, live2 d7f4a0c2-c793-48d7-b749-13dbbe1dd3a1 (others as in the lead's prompt).
   **In flight: qa-pub-0461** (bin/rel-pub-all.sh 0.4.60 0.4.61 ~/qa-rel/0.4.61/noshape-cli; v0.4.61 = eb3b06a8, published 20:04). SHA
   OK at 21:07, now userdocs. Output: compat/published-0.4.61.txt (ends PUB-DONE; SHA, USERDOCS, QUIT-ABORT-DOCK x5 on vibe2, then the
   compat loop's baseline moves to 0.4.61), compat/rel-0.4.61.txt (released CLI vs v0.4.60), logs compat/pub-0.4.61.out + relc-0.4.61.out,
   and one "qa v0.4.61 published: …" line in /tmp/lead/qa-alerts. The candidate step compares the released CLI with itself (eb3b06a8's
   binary is gone): compare rel-0.4.61.txt with compat/cut-1119-1615.txt (eb3b06a8 vs 0.4.60) by hand; any user-document change = P0 to
   the lead. Then Release checks 3-4 (spot-check rows 17-24, hover flow).
   Feel 11-19 (suite 1119-1242-223cec7e, rerun 1119-1610-eb3b06a8-uipr): 39 rows sent to owners as P0, live2 verdict per row in
   suites/1119-1610-eb3b06a8-uipr/rows.txt: 33 confirmed ≠ live; 4 stale takes retaken (trims ae7a6d55 match ours, re-check 18:22;
   dimension-variable 1da77c2a); open: sketch-line-chain (skasm + live2), drw-constraint-tangent retake 60784916 (live picks Tangent; ours
   fails like the other drawing dropdowns). dx export dialog verified 3/3 on 64566cd2. TICKETS "Interaction feel suite 11-19" holds the
   regressions (line-from-midpoint skasm, select-fillet-faces psui (live has no safe triangle), ver-row-tooltip + drw-copy-drag studios).
   Next: re-check each owner's fix on its green with bin/wait-rows.sh <subject regex> <since> <label> <scenarios> (unit; uses
   bin/uip-rerun.sh: vibe2 :691/:692, qa-bisect checkout, ~/tmp/qa/uip.lock; one alert line). The full 4-hourly suite run 1119-1302-291c74b0
   (qa-suites loop) waits in vibex8's slot: compare it with suites-diff.py when done.
   Done today: LOD A/B (asm 08ac528e6: zoom 530 -> 240, orbit 1191 -> 681 ms, faster); merge-dialog tab order verified (17c26dc1); cut GO
   16:45 / 17:20 on eb3b06a8; split corpus copy re-saved 17:17 (= live 12/12, old in vibex7 ~/agents/qa-keep/corpus-bak-1119);
   singularities volume + pipe Fillet wording noted in compat/accepted.txt; knifehandle Fillet 2 kernel message -> blend (low).
   qa-psui-lod.sh builds through vibex7's slot (SLOT_MIN_GB=12) since earlyoom killed an LTO build there. qa-session-night is retired
   (night-seq does it). qa-night-seq-1120 is armed for tonight; re-arm with 1121 tomorrow. bin/evwait.sh <units> = a wake-up helper.

## 11-20 moved (from the handoff 11-20 00:18)
- (moved 01:05) 11-19 walks 21:36-22:5x:
   P1 walk 21:36 on a58eee8c (sketch -> extrude -> fillet -> pattern -> edit -> undo -> suppress): all build; P2 PATTERN-CHECK-STAYS-
   ENABLED (psui) + live request (REQUESTS qa 11-19 21:36: ✓ after emptying, tooltip on click); reopen, rollback drag, reorder OK. Walk 21:4x: Shell, Boolean union,
   Mirror (auto Add + merge scope), face area readout, Esc keeps selection (live), view cube Top, face menu, Section view: all OK.
   Mirror's self-switch to Add confirmed by live's take (mirror-part-right-plane step 4 passes, tabs compared). 21:52: live's capture
   closed PATTERN-CHECK-STAYS-ENABLED (live keeps ✓ enabled) and gave P1 TOOLBAR-TOOLTIP-AFTER-CLICK (psui told). Hole try on
   qa-scratch/walk2/h.noshape: my point landed just off the block's top face (Merge scope empty = live's 8559 off-part case; not a bug).
   Walk 21:55: Hole (point inside the face) = live: Merge scope "Part 1" auto, callout preview; mass properties (bottom-right icon
   "Display mass and section properties"): volume / area, red chip, blank CoM / inertia without material = live (the one-time toast
   3.6 s after the first open not caught: shots too early; parity interaction.md 5.2 says =); face + hole rim measure readout plausible.
   P2 assemblies 21:58 (walk2 Assembly 1): Insert dialog, 2 instances, fit, free drag, Fastened between hole faces (HUD, Solve),
   BOM panel = live (Item | Quantity | Part number | Description, "1 | 2"). Lead 22:5x: drop "☐ Simulation connection" from the
   mate dialog (left-out feature; lead tells skasm): verify it's gone on the green after skasm lands.
   Drawings 22:00: Create Drawing dialog = live (No views default, ANSI_A_INCH), Suggested views (Top/Front/Right/iso, hole centre
   mark), tab after the active tab, tab menu Export… -> PDF 1.5 one page = the sheet. STEP round trip 22:04 OK (export AP242 8 faces,
   + › Import… back: Import 1, Part 1); P2 BRAND-IN-UI-TEXT filed ("Import to Onshape" title). 22:05: compat ALERTs vs 0.4.61 (3 Fillet messages, blend
   74ebd649c wording) accepted in compat/accepted.txt. Drawing dimension 22:05 OK (edge lit, bold
   preview, placed 4.337 in = the part's 110.2 mm). Spot rows 25-32 22:15 all =: 7/7 scenarios 164/164 on the 0.4.61 app
   (suites/1119-2210-v0461-spot2) + by hand (snap squares 17 px on end / midpoint, target line lit mid-draw = live's 'coincident on a
   line', free end blue, 5 px drag threshold, line hover lit at 6 px not 9, two lines: every constraint enabled). Row 73 (perp x lit
   edge) only via its unit tests. P1 walk 22:12 on green f3bc85da (walk3/r.noshape): Chamfer (Enter applies, 2nd Enter commits = live),
   first dimension scales the whole sketch about its bbox centre (= live 34917), Revolve (region field stays active: multi-pick =
   live FD7), Circular pattern 4x round a chamfer edge: all OK. P0 STALE-SKETCH-HOVER (psui) filed (22:2x narrowed: one-event lag;
   after-✓ outline; a cancelled sketch's lit point stays). Walk 22:2x: Trim, Plane (offset 25), Loft (2 sketches), Sweep (auto Add
   on Part 1), Offset (5 mm box, arrow) OK; P1 OFFSET-EDIT-SCALES-SKETCH (skasm, told). Variable Studio (tab after active, Length 0 mm,
   #len autocomplete, VS edit rebuilds the Part Studio) and configurations (Configure Part Studio list, field right-click Configure,
   toast, Long 4 mm chamfer) = live. Walk 22:3x-22:43 (green 624c6db77): Insert with Configuration ▾, Revolute (HUD, Solve), limit
   rows, drag clamp, Part 2 Fix, drawing Update (ctrl+q) redraws views keeping the dimension, Sheet properties Size B = live; filed
   P1 ASM-DRAG-UNFIXED-GROUP + P1 ASM-LIMIT-TYPED-NO-PREVIEW (asm, told). Sheet metal 22:4x (Part Studio 2): Sheet metal model
   Extrude of an open L, Flange 25 mm, table (Bend A/B 2.3 mm 90° Up K 0.45) + flat view = live; closed rectangle fails 'Failed to
   extrude selections.': live builds it (warning, no flat) -> P2 SMM-EXTRUDE-CLOSED-PROFILE (skasm). asm's b146b56f (both P1s): verify by hand on its green.
   Walk 22:5x: Slider (slides on axis), Planar (moves in plane), Exploded view (step dialog, Done -> assembled) = live; BOM Part number
   edit (Enter moves down, written to Part 1's Properties) = live (Tab keeps the cell: live's BOM Tab not recorded); drawing Note, Hole
   table (Origin gate, A1 tag, Ø.250 ↧.472, corner placement) = live. BRAND-IN-UI-TEXT += Properties categories "Onshape Part" (dx told).
0z. **Heavy-model feel (lead 09:10)**: live measures c2-loft-guide-curves-driven-pattern (Part Studio, live 125 bodies; ours 124, Sweep 1
   fails: P1 DRIVEN-PATTERN-SWEEP core) + asm-xdev-subs (ours only exists in the assembly suite's scratch: not prepared). Ours:
   qa-scratch/heavy (heavy.py: live's moves / offsets / 600x400 poll at 140 ms + NOSHAPE_FRAME_LOG; hvs.sh on :154 1920x1080 with
   vibe2's release build of 80a64725 at ~/tmp/qa/hv/noshape-rel; run.sh as unit qa-heavy). First run r1-0914 (host load 22, live's
   Chrome running): orbit first 123 ms, 8 fps; pan 7 fps; zoom / fit / Shift+5 / Shift+7 last frame 793 / 829 / 722 / 724 ms; list
   scroll 8 fps. The model is long and thin: at fit its surfaces are sub-pixel, so screen polls and the hover point find nothing
   (same for live, probably). Re-run right after live's numbers land, then compare row by row; != -> psui.

## 11-20 moved (02:4x, from the handoff's 11-19 21:38 item)
0000. **11-19 21:38 state (thread on Bbedward since 21:08).** Agent ids: only in /root/lead-scratch/roster.md (lead 22:5x); read it before every message_agent, never copy ids here.
   **v0.4.61 post-release done 21:2x: clean** (qa-alerts line): SHA OK, user docs ALL-SAME (candidate and vs 0.4.60), ticket docs = the
   cut's 3 (draft-hang, shell-hang-pre, suppress-segv), quit-abort 5/5, hover flow uh/r61 108/108 shots right, spot rows 17-22 on the
   released app 12/13 (suites/1119-2120-v0461-spot; line-from-midpoint fixed after the release). Compat baseline 0.4.61. Next spot
   rows 23-24 (feel rows 71 sticky snap, 72 hat15b moved sketch) checked by hand 21:4x: both = (line held 0-4 px, point from
   5 px; hat15b Sketch 1 lit -6..+8 px round a line at 1247.5, region boundary lit inside the loop as live). Next: rows 25-32.
   **In flight:** qa-wait-e196 (bin/wait-rows.sh on subject "psui: Routing curve's Multiple" = psui's land job e196bc5a, which carries
   their 6 feel fixes): on its green re-runs face-rclick-select-fillet-faces, dialog-checkbox-convert-back, dialog-checkbox-rclick-convert,
   dialog-query-rclick-clear-all, fillet-chip-clear-missing, fillet-chip-edit-healthy-moment, analysis-interference -> one qa-alerts line;
   mark the TICKETS rows. Suite 1119-1302-291c74b0: ui 2120/2172, models done, assemblies / exchange in vibex8's slot: suites-diff.py
   vs the last full run when done. psui's 7 rows (019698386) verified 22:33 on green 615bed1f: 7/7, 43/43 (TICKETS marked).
   sketch-vertical-key: psui 22:16 on live2's camera retake = a real gap (end ~9 px off plumb, past 7.5 px; ours VERTICAL), psui fixes scene.
   Walks 21:36-22:5x (part modelling, mass, assemblies, drawings, sheet metal, Variable Studio, BOM, hole table): details
   in archive "## 11-20 moved" (01:05); their tickets are in TICKETS.
   23:0x: Feature Studio custom feature (QA Box: template, commit, tool search, Size field, builds), version V1, branch B1, edit,
   merge (dialog, toast, graph) = live; P2 HISTORY-ROW-NAME-OVERLAP (studios, told). Hole table: ✓ only starts placing, a click
   places it (= live; ticket closed). Drawing hover = rows 130. To verify on their greens: dx BRAND-IN-UI-TEXT, skasm Simulation
   connection dropped, studios history row + Noshape Labs verified 00:29. Sketch tools 23:09-23:15 (3-point arc, spline,
   polygon, Slot on a line, Fillet, angle dim, Mirror) = live; P1 SKETCH-SLOT-ON-ARC (skasm). Direct edit 23:18 (Move face, Draft,
   Split toast), Thicken 23:29, Delete face (CLI: Heal/Cap/Leave open/all), drawing Section view, asm linear pattern, Ball limits,
   Transform (type order, XYZ triad 60 px at any zoom) = live; P2 ERROR-CHIP-RED-NO-FIELD (psui). asm d67512a33 both P1s VERIFIED 23:42 (green 2574b5b5). App runs: qa-xvfb110 +
   qa-walk*-app, `xdotool windowfocus` FIRST (else Tab never previews); drawings have no alt+c (letters are shortcuts: n = Note).
   tabrel.sh: vibe2 slot + 1 retry on SIGTERM (earlyoom 23:01); 4fee queued. Waiters: qa-wait-{dx-brand,skasm-sim,dx-torus,psui-stale} (studios-hist stopped: its fixes verified 00:30 on green eef639d7, 10217c61b; lowercase "noshape" x2 in Preferences sent to studios).
   00:1x (lead 23:55 list): import/export round trips (CLI, x.* scratch) STEP/IGES/x_t exact, 3MF/OBJ meshes, assembly STEP/x_t,
   flat DXF/DWG = live (live/qa/rt-1119 answers); P1 SKETCH-DXF-EXPORT-POLYLINES (skasm). Restore to Main, switch, Compare bar /
   dots / slider = live; P1 COMPARE-COMMON-PARTS-MISSING (studios). Config List + configured #n through a feature pattern +
   suppression = live (S 2 holes, L 5 holes 11371.681). TOOLBAR-TOOLTIP-AFTER-CLICK verified; psui sketch-vertical-key rerun
   = live 10/10 (psui told); STALE-SKETCH-HOVER re-walk when ffd85455 (= 00389dbd) is in a green (qa-wait-psui-stale).
   **Full interaction suite 02:00 (lead 11-20 01:00): timer qa-night-ui 01:40 -> bin/ui-night.sh: newest green to vibex8
   ~/qa-speed/bin/noshape-night, worktree qa-night (not qa-suite: the 13:02 run's exchange step builds from agents/qa-suite/src),
   slot ticket ~01:45, shards (3, :471) start at 02:00 (lead 01:1x: vibex8 is ours, blend moved to vibex7; if bool run1.sh still holds it, start when free, the alert line says started HH:MM late + the 02:00 slot owner); score + worse/better vs 1119-1302 -> qa-alerts. The 4-h loop stops after
   the 13:02 run (suites/stop touched 01:05); restart it (rm stop; systemd-run qa-suites) after the night run.** uip-rerun.sh fixed
   01:05: an empty shard ran ALL scenarios (psui-vk's shard 1, killed) and its Xvfb kept uip.lock (now 7>&-).
   Disk: local root 96 % at 21:37; qa-scratch trimmed 20 -> 12 GB (old suite app copies, rel/k v0.4.4x-5x). Tools: bin/uip-rerun.sh
   needs ABSOLUTE names paths; bin/uip-rerun-0461.sh = same on the 0.4.61 app; systemd-run units have no cwd.

## 11-21 16:5x moved from the handoff
00d. 05:00 cut GO (2a43b78b) -> v0.4.62 (published, lead 08:1x). 09:2x: studios 9/10, asm DEAD-ZONE verified, MATE-PREVIEW-COLOUR
   reopened; SAVED-DOC-REFS-LOST (skasm revert 83423fa5) verified 5ca8588b0; dx 0036 snap-hook DXF verified b2b0cf9a9 (bin/snapdxf.py on
   vibex7: saved suite doc -> drawing placed as live -> DXF 2018 -> dxfdiff). Seat lip: Ok in every release (not a ticket). OPEN:
   - car Fillet 1 verified b05f1c014 (Derived 1 matches in 5 surf-intro docs); next diff P2 SUITE-INTRO-TAILFIN-INTERSECTED -> skasm.
   - Verified: asm DRAG-START, CHAMFER-ASYM, skasm 4e51cce3 (9453f8650), psui 37741d38 (7f6c5e1ae) and a21e5b8f (698df935f).
   - New model index: debug run 1120-1028-4e51cce3-models (bin/models-now.sh, vibex7 alone, 29 min incl. build): 99/152, 1505/2051;
     SCORE re-baselined 8b2a688ba; owners' rows SUITE-NEW-INDEX-1120-* + P1 SUITE-IMPELLER-FILLET3 (core: load/order dependent) 7066344c1.
     Release run (unit qa-models-rel, qa-speed worktree, vibex7) -> suites/1120-1206-f689de1b-models-rel: the index row comes from it
     (models-report + 0407's other areas). qa-suites.sh / suites-models.sh now default QA_SPEED_PROFILE=release (dx/lead 12:0x).
   - Night 11-21 (vibex8 release build of f9ad07b50, quiet 01:40-03:21): suite 02:00-02:14, speedref.py + speedref_asm.py -> nightly/pm-1121;
     tickets SPEED-SPLIT-THICKEN (P0 core 7dd227351), MUTUALTRIM (blend), VALVE-CONFIG (core), ASM-OPEN + ASM-TRANSFORM-FOLLOWERS (asm).
     Still to time in the next window: screws (#do), surfaces-lofts-projected, opt-mirror-pattern-ops (bin/speedref-rerun.sh); impeller after 908abe7b8.
     05:00 cut 11-21: GO 04:3x on b3ece860 (prerel/cut05-b3ece860.txt all SAME, 0 px; compat on aa09396f = + dx IGES export only).
     cut-hold.txt empty; prerel-need (sha a prerel waits for) = 503396456: clear or replace it per cut.
   - Seat lip: a47534be5 (Ok in 0.4.43-0.4.61 + green; vibex7 ~/agents/qa-keep/seatlip-hat8-1120.txt).
00b. **Live's 21 feel rows (11-20, lead 04:1x) DONE 04:3x** on green 9ae062180: 18 P0 feel tickets, all routed (rows FEEL-* in TICKETS
   "qa, 2026-11-20 (live's feel coverage rows …)": 15e785522 sketch skasm 3 / psui 1, e79906b34 studios 8, 51d079b3c asm 3 / skasm 1 / psui 2).
   Sketch rows ran as live's recordings (qa-bisect, uncommitted, suites/1120-feel-cov2; R4 inconclusive per live). Crops /root/qa-scratch/feel1120/.
   Quiet-window re-time (02:00-04:00 11-21, vibex8 was at load 21-36): FAST-OFF-CLEAR (ours 141-260 ms, live 5-7), toolbar tooltip (208-242, live 15-45), D3 drawing wheel zoom (ours 208-392 ms, live 8-23), V1 cell edit
   (150-200 vs 46), D1 release (470 vs 10 / 767), A1 per-move draw, A2 preview draws, S1 per-move draw; psui 51c01c9c first hover after a 3.5 s rest on 850efe (feel1120/psui5/abh.sh + hov.py: green vs b2b0cf9a9; 19:2x load 10 393 vs 561 ms, load 12 mixed).

## 11-20 05:00 cut hold (moved 11-22 15:3x)
00a. **05:00 cut HELD (lead 04:0x) until a green has core's 2f4f3bc5 (singularities Sketch 2; Mirror 2 is as live, accepted in
   compat/accepted.txt; 2f4f's subject added to cut-must.txt).** Unit qa-prerel-2f4f (bin/prerel-when.sh "<subject>" cut0500): when
   that commit is in the green, bin/prerel-run.sh uploads it to vibe2 and runs userdocs + prerel-edits + prerel-open (pixel diff at 90 s)
   -> qa-scratch/prerel/cut0500-<sha>.txt and a qa-alerts line. Then read that + the compat loop's compat/<sha>.txt and send the lead GO.
   TICKETS sweep done (f79c29aca and after): ~200 fixed rows verified / closed, 2 reopened (blend CHAMFER-ASYM, skasm SNAP-INSERT-FACE): no owner commit by 04:08, both owners told 04:09; walk on their word. Night ui suite done 04:06 (2145/2172); last "not run" (vs-ps-own-table-menu) matched alone: all routed.
   Night ui run (1120-night-ui-a06ec927, vibex8) finishing: sent P1 ANALYSIS-READOUT-HIDDEN (psui, fix in its next land; waiter
   qa-wait-psui-readout), P2 ASM-INSTANCE-PROPS-FIELD (asm), DOCS-CRUMB-TOOLTIP and VER-COMPARE-READOUT (studios); re-run-alone
   matches were artefacts. When score.log lands: diff vs 1119-1302 for the last ~40, route, then restart qa-suites (rm suites/stop).
   P2 T2-NIGHTLY-22-FAILURES filed for the lead. Speed left: FORM-PREVIEW gap vs live ~1.5 s on a quiet host.

## 11-23 moved (06:2x): items 0z3, 0z2, 0z, 0y (11-18/11-19)
0z3. **live2 fills interaction-feel's "Ours ?" cells on P0 rows (lead 11-18 ~12:15)**: done (2e8057c34): hover-p0 sketch reach outside
   sketch mode, hover-pick-1120 edge vs face, sel-feel press + move over a default plane, measure-mass-1118 place, ps-feel2-1118
   Y / Shift+Y. Next (live2's): manip-feel-1118 triad, other ps-feel2 rows, chips-expr-1118, field-keys-1118, asm, studios. Don't redo
   them; ticket any "Ours != live" row live2 reports that has no ticket yet.
   Ticketed 12:2x (batch 1: 5 rows, 9434d439a) and 12:3x (batch 2: 7 rows, 2ead983df). psui 12:4x: FILLET-DIALOG-WIDTH and the
   MASS place came from /root's shared config (live2 retakes with a fresh NOSHAPE_CONFIG_DIR; close FILLET at 220); PLANE-FIRST-MOVE
   and HIDE-TIMING fixed in psui's land queue: re-run both on their green (or take live2's retake).
   13:2x-13:31: batches 7-8 ticketed (DRW-TOOLBAR-TOOLTIP-DELAY studios; ROLLBACK-DROP-INPLACE, MASS-VALUES-DELAY psui); rows 1088 / 1089
   filled by qa (c563b91c4: wf/mkspd.py builds live's speed document, wf/spd.sh + spdlat.py on :153; ours faster). live2: every
   UI-measurable "?" row done; the rest are client constants for owners' tests. live2 re-measures 1313 + hover-p0 on skasm's green.
   Batch 3 (manip-feel 981-983) ticketed; live2 next: view-tools 992/993/995, field-keys 1309-1313, pattern-hole 1268-1280 (skip them).
0z2. **P0 HEAVY-ASM-SOFTWARE-FRAME (lead 11:45; asm leads, psui later)**: xDev frames render in 46.7-49.4 s on llvmpipe (live 3.4 s
   per zoom on SwiftShader); 84% llvmpipe in the profile. Repro + data sent 12:00 (TICKETS; qa-scratch/heavy perf1, prof1). Re-run
   runperf.sh / probe.py (screen timings; the frame log's presents are UI frames only) on asm's fix. Driven-pattern rows wait for core's
   DRIVEN-PATTERN-SWEEP (live's 723k-triangle solid is missing in ours).
   asm 12:2x: cause = the angle-based display mesh (7.76 M triangles, 3 bodies blow up; a chord mesh is 1.05 M, render 15-18 s ->
   2.95 s headless), handed to psui. Re-run heavy/runperf.sh + probe.py on psui's mesh fix. Snap reach: asm's live2-retake rule (51 px
   box of the face under the pointer) queued; HOLD (lead 12:28: asm pulls / redoes e2c20cb2, which froze off-part): qa-wait-reach stopped;
   start af/wait-reach.sh again only when asm says (it re-runs up / 45 deg on the first green with an asm
   snap/reach commit after 12:20 (live 50-51 / 72 px).
0z. Heavy-model feel (lead 09:10; c2-loft-guide-curves-driven-pattern r1-0914): full notes in archive "11-20 moved"; re-run when live's numbers land.
0y. **Dock tab return P0 (lead 09:00)**: fff088e5 didn't fix v0.4.54's regression (09:01 same-run: v0.4.53 settle A / B-again
   137 / 189 ms, release build of 80a64725 829 / 813; speed/tab-80a64725.txt, sent to psui). bin/tabrel.sh <sha> [nobuild]
   (release build on vibe2, tabab vs v0.4.53 on vibex7, lock speed/tabrel.lock); unit qa-tabwatch runs it on the green of every
   psui commit whose subject mentions a tab / hover card (seen list speed/tabwatch.seen). cut-must.txt has a "pending:DOCK-TAB-RETURN"
   line (always HOLD): replace it with subject:<text>|<label> once a candidate brings settle to v0.4.53's. qa-wait-67eb retired.
   rel-pub-all.sh's alert now names each compat section.
   12:10: psui's fix is 9595bbf05 (handoff 182c0efc is skipped now). psui: the frame pair ~600-800 ms after each click is the UI
   driver's state-read redraw (all builds), so "settle" flips 200 / 800 ms; tabrel now reports psui's "tab drawn (2nd frame)" and the
   last frame over 10 returns (5 rounds), and lat-steps.py ends settle at the first "driver" event (logged once psui's 3de2cd04 lands;
   v0.4.53 has none, so compare the 2nd frame across builds). psui's A/B: 2nd frame fix 224 / 0.4.53 218 / green 321 ms.

- 11-25 09:55 wf.sh fixed: quiet() clobbered the cell name $n with nproc (retries ran "8.json") and a failed retry replaced a good run; WF_HOST / WF_SLOT=1 (~/bin/slot) options.
- 11-25 09:55 v0.4.69 (tag 8c8f54498) release smoke: unit qa-rel-0469 (bin/rel-0469.sh, log tmp/rel-0469.log, REL-0469 DONE): tag CLI built in qa-bisect (vibex7), rel-published.sh 0.4.69, rel-compat.sh 0.4.68 0.4.69, mac-smoke.sh 0.4.69 (osascript removed 11-25: CLI and open only; the default-app check is lsregister -dump), then rm vibex7 ~/agents/qa-bisect/target. Report to the lead.
- 11-25 04:51 v0.4.69 cut: compat 2f02469be vs 0.4.68 GO in qa-alerts (compat/2f02469b.txt; dock B Govde 83->79 and cli-draft-hang Part 6 24->23 faces, same volume and statuses, from bool f88347407 unify merge). Rescore rs-4ae87476 (qa-rs-next, fired 02:44): TRIAD-LOOK scored (8641c8b2a, feel1122/manipnav/triadcore.py); 7e58aaae8: EXPR-AUTOCOMPLETE verified, SKT-USE-HOVER / PARTS-ROW-TOOLTIP / CONFIG-FILTER-HELP partly, BOX-DRAG unsettled again, 2 stale triad rows dropped. sk23 ana.py now adds the window offset (562,350) on 2560x1600 shots (before, ours read 0 px; ana2.py always had it). Hover matrix scored (b27f45603): crop2.sh hm-rs-4ae87476 score-4ae8/cmp; (cd score-d337 && bin/score.py <cmp>/pairs.txt) > score-4ae8/sc.txt: 130/137 =; MOVE-RING-RIMS partly (mc-selhover now ≠). RS-DONE 07:03; qa-rs-next2 now waits for psui 9c30ebbe. Then unit qa-rs-next2 (after qa-rs-next ends) runs rs-next.sh 95acb7f16 on the first green with psui 9c30ebbe (triad 4.5 px strokes): score manipnav m10 s11 with triadcore.py.
- **v0.4.68 compat** (release/v0.4.68 57b74ac79 = 0c1d80e6c + asm/skasm fixes + Offset box, bool's Shell normal 7aa065004 reverted):
  unit qa-cand-0468 (bin/cand-0468.sh: rel-cand.sh 0.4.67 v0468 in worktree qa-bisect (detached at 57b74ac79), CLI built on vibex7,
  then the corpus) -> compat/cand-v0468.txt: GO 11:10, all 199 SAME incl. corpus (qa-alerts). Next: published check (rel-published.sh 0.4.68 <qa-bisect CLI>) when it ships; then rm vibex7 ~/agents/qa-bisect/target.
  Green 9c2769a10 vs 0.4.67 (compat loop): impeller Fillet 3 Error (main still has bool's Shell change; the branch reverts it), knifehandle
  Fillet 2 now Ok (blend eb313326a).
- **Rescore done 11-24** (b93fb9add, 6a4b3b718): psui 6ca785d6d on green a9107b3a9 (runs from 11-23 rr-1de9): 5 verified, SKT-USE-HOVER /
  ERR-CHROME-TIP-PLACEMENT (title 3 px low) / EDIT-BODY-SHADE region tint partly, ERR-LIST-TOOLTIP-CHROME wrap still open (400 px, clipped
  on one line); hover matrix 115/125 (hm2/score-a910/sc8.txt). Studios b8b27ec6 stack on 9c2769a10 (bin/rs-9c27.sh, wf23 09-12+20 ->
  hm2/out-wf23-9c27): 5 verified, 2 likely; not measured: DRW-DETAIL-ROTATION-ANGLE, DRW-TABLE-MID-HANDLES, DRW-SHEETS-CHEVRON-STATE.
  bool cbf3444a9: rings edit unchanged (tmp/rf.sh, bin/cli_dimf.py now in vibex7 ~/agents/qa-keep). Plane border (FEEL-PS-BOX-DRAG-HOVER)
  not rerun (feel1122/fieldsel).
- New small tools: bin/boxcol.py, pxcount.py, closer.py (live vs new vs old diff in a box), chg.py (row bands that differ).
- Lead decisions open: Line end dot, ASM-MENU-WRAP-REVERSED.

## Moved from the handoff 2026-11-26 (11-24 in-flight items, done)
- 11-24 13:5x everyday new-user flow (lead) DONE on green 63731676b: bin/flow-1124.sh -> hm2/out-flow-1124 (+ out-flowv/39v); TICKETS 900905086: P1 FEEL-PREVIEW-BODY-BLUE (psui), rest as live or known. Waiting: v0.4.68 published -> released-build smoke (rel-published.sh 0.4.68, rel-compat.sh), then rm vibex7 ~/agents/qa-bisect/target.
- 11-24 14:3x core rescore (lead): unit qa-core-35dc (bin/core-35dc.sh, log tmp/core-35dc.log): first green with 35dceca06 -> err/r5 cells (go.sh on vibex8 -> err/r5/out-<tag>) + appear q5 (appear8.sh -> feel1122/appear/q5-<sha>); again when fe94fa3c subject lands (out-fe94-*). Score: ERR-SEL-RED-ALL-INPUTS (draft-face-parallel, depth0, fillet/chamfer-too-big red px in entries), ERR-HOLE body (ho-huge dark red 2165 px live), APPEAR-SUBTRACT/SPLIT/PATTERN (q5); fe94: ERR-SWEEP-FAIL-BODY, FACE-PATTERN-FAILED-PREVIEW, MOVEFACE-*, THICKEN-CYL, LOFT-TITLE-SUFFIX, LOFT-GUIDES-EMPTY. hm2/crop2.sh: b1-midapp-sel-* -> ps/mid-arrived-on-selected-edge, unmatched cells skipped (b3x-mc-radius had inherited a stale live path); score-a910/sc9.txt 121/137, headline 115/125 unchanged.
- 11-24 15:0x (psui): FEEL-PREVIEW-BODY-BLUE closed = shot before the preview on loaded vibex8. Replays now: bin/quiet.sh <host> gate (load < cores/2, wf.sh + err/r5/go.sh + appear8.sh) and hm2/wf/shotcheck.py <out> (viewport frame after the step read = unsettled; wf.sh writes unsettled.txt per workflow, retries once). Never file a look diff on an unsettled step.
- 11-24 15:2x core 35dceca06 rescore DONE (TICKETS 3851df744): ERR-HOLE body, APPEAR-SPLIT, APPEAR-PATTERN verified; ERR-SEL-RED partly (entry text red in draft/fillet-too-big/depth0, depth0 no red outline); APPEAR-SUBTRACT-CUT-FACES open (cut faces green 576 px). Kits: err/r5 (out-35dc-35dceca06; ver/redtxt.py; red/magenta/pale counts vs live errors-1123/*.md columns), appear q5 (feel1122/appear/q5-<sha>, colour per 320 px column; cli/q5-35dc.jsonl via bin/q5.py <tags>). NEXT: unit qa-core-35dc phase 2 waits for fe94fa3c subject on green -> err/r5/out-fe94-<sha> (log tmp/core-35dc.log "R5-fe94 DONE"): score ERR-SWEEP-FAIL-BODY (sweep tight-bend/in-plane: live dark red translucent body), ERR-FACE-PATTERN-FAILED-PREVIEW (mi-face-off, cv-face-off, ho-offpart), ERR-MOVEFACE-* (mf-side-through, mf-cyl-r0, mf-cyl-neg), ERR-THICKEN-CYL-TOO-THICK (th-cyl-in/both), ERR-LOFT-TITLE-SUFFIX (loft-empty/one-profile), ERR-LOFT-GUIDES-EMPTY; check unsettled.txt per cell first.
- 11-24 16:1x fe94 rescore DONE (green e3c35a65b, err/r5/out-fe94-e3c35a65b, err/r5/score.py <out>: dialog/rows/tooltip + dlg-red/vp-red/darkred px; dialog shot a 08-09, b 04-05): SWEEP-FAIL-BODY, MOVEFACE-STATUS/NEG-RADIUS, THICKEN-CYL, LOFT-GUIDES-EMPTY verified; FACE-PATTERN-FAILED-PREVIEW partly (entries red), LOFT-TITLE-SUFFIX partly (loft-empty dialog title hover: no tooltip).
- 11-24 19:1x v0.4.68 released-build check DONE (published 18:34): SHA256SUMS OK; userdocs candidate vs released ALL-SAME; qa-asm-a quit x5 rc 0; rel-compat vs 0.4.67 ALL-SAME (hat15 vs 0.4.43 the known DIFF); compat loop baseline 0.4.68. User flows (rel/flows-0.4.68/flows-0.4.68.txt, bin/rel-flows.sh + rel-dbl.sh): install + .noshape double-click OK (mime application/x-noshape, window 1.1 s, 2nd document same process, re-open no duplicate; needs ~/.config to exist: xdg-mime fails silently without it; hosts without xdg-mime and update-desktop-database get no association, e.g. vibex8); STEP colours: part colours Main #ececec, Fan #4a4848 as live (face list not in 0.4.68's API; 152/14 verified on green); Download writes a 7657-byte STEP; replays 17/22/39v differ from live in the same steps as green (3/1/16). vibex7 qa-bisect target removed.
- 11-24 19:1x lead: rescore every "fixed, to verify" row of psui/skasm/core, one run per green. Unit qa-rs-d337d0a8 (bin/rs-green.sh <tag>, log tmp/rs-<tag>.log, "RS-DONE"): fieldsel/mcinfer/manipnav rs-<tag>, err/ver out (W=vibex8), err/r5 out-rs-<tag>, appear q5-rs-<tag>, hm2/out-wf-rs-<tag> (wf 12 13 22 27), out-wf23-rs-<tag> (01-03 sm tables), hm2/hm-rs-<tag> (gen2 matrix, hm-rescore.sh HM_HOST=vibex8); every kit quiet-gated, frame logs added to all kit run.sh (backups *.bak-1124f), shotcheck before scoring. Rows: qa-scratch/tmp/tv-rows.txt (62, from TICKETS). LINUX-MIME-ASSOC-HARDEN filed bc375ec80; stale duplicates dropped 9c6ac73bf.
- 11-24 23:1x rescore rs-d337d0a8 scored (TICKETS, this commit). VERIFIED: BOOLEAN-UNION, THREAD-ON-REVOLVED, ROLLBACK-CLAMP, ERR-CHROME-TIP, ERR-TOOL-BODY-COLOUR, ERR-MATE-HOVER-GLYPH, ERR-SM-BAD-SELECTION-RED, ERR-FACE-PATTERN, CUSTOM-FEATURE-ROW-ICON, FEEL-MC-LOOK, SKETCH-INF-END-DOT; ERR-SEL-RED entry text, LIST-TOOLTIP wrap. PARTLY: GLYPH-OFFSET (wf13 up-left place), MIRROR-LINE (3 vs 6-7 px band), CORNER-RELIEF (row text not red), SK-SELECT-OTHER (4 vs 5 rows). APPEAR-SUBTRACT: cut faces verified on a doc built by green b93ec1e8b (cell q5-subtractPFA-fresh, doc appear/cells/docs/q5-subtract+FA-fresh.noshape; gen.py deletes q*.json, recreate the cell by sed from q5-subtractPFA.json), no panel row there either; older-saved docs keep the old cut-face colour by design (DECISIONS 11-23 feature version), the old doc's panel row is core's. NOT SCORED: BOX-DRAG (unsettled). Dropped 15 stale duplicate rows (core 7adb8bb20 re-added 712-722; 588, 639, 691, 692, 785, 786, 875). manipnav 1079 rerun scored (87ccb60fc): TRIAD-RELEASE-FOCUS verified; TRIAD-LOOK partly (hovered X arrow lighter blue but still 13 gaps along the shaft; drag look unsettled). bin/rs-green.sh now also runs wf23 06/07/17, wf 37, sk23 use (sk23.sh takes W=), walk3 s5-tarc-at-origin; unit qa-rs-next (bin/rs-next.sh b93ec1e8b "transform triad's strokes antialiased") starts it on the next green touching crates/ that holds psui ec758926 (triad AA; re-shoot TRIAD-LOOK arrows, XY square, rings from manipnav), log tmp/rs-<sha8>.log, ends RS-DONE. Still no kit: sk23 use cells (SKT-USE-HOVER 54), edit-body slider (102), wf17 (PARTS-ROW-TOOLTIP 621), sm split (768), row tip dblclick (771), wf23g (CONFIG-FILTER-HELP 778), wf37 (EXPR-AUTOCOMPLETE 1078), s5 cells (TANGENT-ARC 1387). Scoring: err/r5/score.py, err/ver tbar.py/col.py/sum.py, hm2/crop2.sh + score-d337/bin/score.py (sc.txt), wf state.json per step; wf27 first attempt failed "8.json missing" (rerun qa-wf27-rerun ok).
- 11-24 23:3x HOVER-OWNER-SELECTED (101) verified on b93ec1e8b (f38306019): gen2 cells own-* (gen2/gen-own.py, live's V/E1/TF/E2 targets; hm-rescore glob "*" includes them), scorer hm2/own/own-score.py <run dir> (live vs ours: nf, dN vs plain hover, 11 px profile, orange px at V; hover-at is window-relative, it adds the trim offset).
- 11-24 22:0x macOS v0.4.68 smoke DONE, reported to the lead: Launch Services + double-click open PASS, renamed copy name PASS (document_info), Download PASS, Import .step NOT COVERED, STEP part colours = Linux; face colours 0 on v0.4.68 on both Mac and Linux (green has 258; they come after v0.4.68). Script bin/mac-smoke.sh. RULE (lead 11-24 22:0x): on the user's Mac use only the CLI and `open`. Never osascript, System Events or anything else that can raise a permission prompt.

## Moved 11-26 02:3x (11-24 / 11-25 in-flight entries)
- 11-25 22:34 CORPUS GAPS (live's 34 refilled docs, /root/live2-scratch/l24/gaps/changed.txt): bin/gaps-now.sh (NOSHAPE_PARITY_ONLY list, ~/tmp/qa/gaps on vibex7) at green 17586491 -> suites/gaps-1125; compare bin/gapcmp.py <before models.log> <after>. 30 same, lora 16->39/46, loft-guide Sweep 1 now compared (6.175 vs 6.351 mm²), loft-continuity 6->3/13 (translator puts Sketch 2 at z=10, live ref Plane 1 z=30), cf-surface-pattern 36->9/39 (Split 1 2/5/4 vs 1/4/4). Lead asked who owns the 2 translator rows; live told.
- 11-25 22:34 88 OK (out-flow39-1125: 6 Type switches MGN9<->MGN12, settle 211-325 ms vs live 1354). 87 still "not shown": the page runner sizes the opened document at 992 (ui_script.rs:1065); psui's 05aeb6b33 uses view_height. qa-flow40 re-armed (it had failed: script not executable); trigger = green containing psui's subject "ui_script page scenarios target the graphics"; runs 87 at WF_HEIGHT=1400, then 84/85/90-93 with PERF.
- 11-25 22:2x psui page-runner fix queued (1f2f4a5d; perf milestones need NOSHAPE_PERF=1): wf.sh WF_PERF=1 -> run.sh PERF (backup tmp/speed/run.sh.bak-perf); wf.sh now holds a per-host lock (tmp/wf-<host>.lock) so units can't overlap. Unit qa-flow40 (bin/flow40.sh, FLOW40-DONE): first green with a psui ui_script.rs commit after 22:00 -> 84/85/90-93 -> out-flow40-1125. Again on Assembly 3 when skasm's translator lands.
- 11-25 22:1x LEAD: psui makes page-opened docs scriptable (building); skasm loads extraAssemblies (Assembly 3) after its speed run -> then rebuild scissor (~/parity/models/asm-scissor-lift) + rerun 84-85/90-93. Filed UIS-SELECT-ITEM-ROWS P1 + UIS-CONFIG-BOX-FIELD P2 (psui, cae8be79e): 86 DXF file row and 88 Length can't be targeted. 88 now switches via {"dropdown":"MGN9","pick":"MGN12"} (backup tmp/speed/88.bak; Length steps dropped). wf.sh takes WF_HEIGHT (backup tmp/speed/wf.sh.bak-h); 87 runs at 1400. Unit qa-flow37 (bin/flow37.sh): 87+88 -> out-flow39-1125 (FLOW39-DONE), then on the first green with ba6ffd7e2 + skasm 632644d2d/f9dee395b (= f0822ca5: fills/hover, chips) + bool f25d15ae0 (= 3f289aef): fa2 -> tmp/fa-core.txt, tmp/hinge/iso.py -> tmp/iso-recheck.txt (BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX), cells 83/71/80r/77k/74 -> out-flow37-1125 (FLOW37-DONE). Score: 80r s8/s9/s16/s17 fills #e7eef3 + rim orange hidden; 77k one 'Faces of' chip; 74 tmp/ink/ink.py; 83 no new tab; 71 no banner after ✓.
- 11-25 21:4x SPEED replays scored (out-flow36/38-1125): PS edit (89) Tab->settled ~260 ms, ✓ <=290 ms vs live 3703 = OK. No valid timings for the rest: documents opened from the documents page can't be aimed at (world/sketch_point -> "not in a Part Studio…", ui_script.rs:392; 91's assembly never evaluated, no perf lines, no assembly frame_rendered after tab switches; 90's doc_tab 'Sub 6ed9b2' did not switch). Script misses: 86 list_row sp-gear-logo.dxf, 87 rollback_to Extrude 5 (list scrolled), 88 field Length, 92 button 'Other documents', 93 button 'Add exploded view'. Asked the lead (21:4x): psui start that opens a .noshape as the workspace; core/asm: the translator loading source.json extraAssemblies (scissor Assembly 3, live synced it to ~/parity/models/asm-scissor-lift/assemblies/3665ee8e…). Then rebuild scissor + rerun 84-93.
  Cell notes (fix before the rerun): 87 rollback_to needs the row on screen (rings has 32 rows, Extrude 5 = row 20 is off the list: add a WF_HEIGHT override to wf.sh / run 1400 px, or scroll); 88 config_row clicks don't switch the configuration (parts stay '100mm MGN9 Linear Rail': switch via the panel's select, px target) and the Length value cell has no ui-script target (config_panel.rs marks none); 86 Insert DXF tool click sometimes opens no picker (dialogs stay Sketch 1); 89 works (Extrude 1 dialog opens from a page-opened doc, so feature/field targets are fine there).
- 11-25 21:2x MESH-MOVE-FACE-OFFSET-CUBE replayed (tmp/meshoff/mo.py, green a288f1ae4) -> DL-STL-MESH-MOVE-FACE row (ef9dcef4f): Translate + Top-plane Direction fails (live moves the mesh), offset tessellation 9452 vs live 1692/2364. New cells 91-93 (tmp/speed/gen2.py; start speed-scissor-blk added, backup tmp/speed/starts.json.bak-asm) for SPEED-ASM-OPEN / -INSERT-OTHER-DOC / -EXPLODE on our root Assembly 1 (97 inst.; live's Assembly 3 is not in our corpus: conservative bound). Chain: qa-flow36 (84-90) -> qa-flow38 (91-93 -> out-flow38-1125, FLOW38-DONE) -> qa-flow37 (bin/flow37.sh: waits for green with core ba6ffd7e2, then fa2.py -> tmp/fa-core.txt + cells 83/71 -> out-flow37-1125, FLOW37-DONE). spd.py gap 3000 for opens (live: settled after 3 s without draws).
- 11-25 20:58 HINGE all = live on b1a672244 (out-flow34 + out-flow35): Fastened, drag up -36.52, over the hinge -110, into the box stops at 0 deg (67 s53, live clamps); explode/section/export as live in out-flow34 (flow35's 69 hit the 180 s watchdog in the 20 s export wait + its px rclick at s76 missed after f: script only). Filed HINGE-LIMITS-EDIT-KEEPS-ANGLE P2 skasm + MAKER-IMPORT-UPDATE-NEW-TAB P1 (cdc30f360). Unit qa-flow36 (FLOW36-DONE) -> out-flow36-1125 (84-90 speed; score bin/spd.py). Lead 20:5x: when skasm f0822ca5 + psui's next land are in green, recheck SKETCH-DRAG-FILLS-HOVER (80r), EXTRUDE-SKETCH-ROW-CHIPS-ON-FACE (77k), LOOK-OUTLINE-WEIGHT (74), MAKER-IMPORT-UPDATE-NEW-TAB (83, core f6ae10d3).
- 11-25 20:09 SPEED kit (live/qa/speed-1125): docs in vibex7 ~/agents/qa-keep/speed (s50/s200 built by tmp/speed/grid.py; scissor/rail/rings copied from today's parity runs; Drive = "Sub 6ed9b2" 19 instances; rail has the configured Part Studio only, not live's Linear Rail Assembly). Page starts speed-<n> (file copies) + speed-dxf (files sp-gear-logo.dxf) in starts.json (backup tmp/speed/starts.json.bak-speed). Cells hm2/wf/84-89-speed-* (tmp/speed/gen.py). Unit qa-flow32 (tmp/flow32.log FLOW32-DONE, after FLOW31, WF_NORETRY) -> out-flow32-1125. Score: bin/spd.py <cell dir> (bursts after >= 2 s idle; settled = last frame_rendered before a 900 ms gap; 1500 for regens). SPEED-ASM-DRAG / SPEED-MATE not built yet (need Drive pick points).
- 11-25 20:00 SCORED (green d0fa431dd): 76 Plane Mid plane OK + reopen keeps Mid plane = live; 78 ring head R 53-79 px (median 63, 15.8 mm) 0-42 deg toward +z, line along +y, both clicks pixel-identical = live (Iso Fit; zoom not covered); 81 hold Depth 40.1 mm focused + all selected, ✓ + Ctrl+Z -> 10 mm = live.
  4 sketch midpoint cells vs live cp90 refs (live/psui/hover-matrix-1121/ps/mid-paths/sketch-*-cp90-1000ms): ours marker only, 98-99 px 11x11 med #f4c488 centre #ffd8ac vs live 96-101 px 12x12 #f2c489/#f4c489 #ffd8ac = live (score: warm r-b>40 blobs). All 6 midpoint cells = live.
  HOLE-OVERRIDE-BANNER = existing DL-HOLE-OVERRIDDEN-INFO (core; ours no banner while open); cell 71 now types Tab (live), not Enter.
  83: "…" crumb shows only 2+ folders deep; root is {"button":"All tabs"} (backup tmp/hinge/83.bak-*). Unit qa-flow31 (tmp/flow31.log FLOW31-DONE, after FLOW30) -> out-flow31-1125.
  NEXT: SPEED-* replays from live/qa/speed-1125 (13 rows, 7 lines): S50/S200 sketch drag + dim, DXF insert, scissor Drive drag + mates, config-parts, rings-loft edit/rollback; settled = last frame_rendered before a 900 ms gap (1200 config, 1500 regen) in frames.txt.
- 11-25 19:53 LEAD: SKETCH-DRAG-FILLS-HOVER + EXTRUDE-SKETCH-ROW-CHIPS-ON-FACE fixed in skasm's queued 69415bd6 (sha changes on land): when the lead reports it landed and it is in green, rerun 80r (hold shots s8/s9/s16/s17: fills #e7eef3 count, rim orange; bin shotcheck now counts mouse_up) and 77k (chips). Hinge fix 8a9122de2 in green d0fa431dd: unit qa-flow30 (log tmp/flow30.log FLOW30-DONE, after qa-flow29) reruns 67 + 69 -> out-flow30-1125 with world drag targets restored (sed backups tmp/hinge/*.bak-HHMM); compare with live/qa/hobbyist-1125 "Hinge": Fastened t (-70,0,30) identity, drag -38.28°, limits 0/110 back to 0°, over the hinge -110.00°, down 0°. Routed by the lead: LOOK-OUTLINE-WEIGHT verticals + EXPORT-MULTI-ROW-INDIVIDUAL -> psui; MESH-UP-TO-FACE + mesh Move face volumes/wording -> core; live asked for the 4 sketch midpoint refs. Queue: qa-flow28 (76, 78) -> qa-flow29 (81 Extrude arrow drag without the sub-threshold click, 83 crumb "…" back to root then parts = 3) -> qa-flow30.
- 11-25 19:37 REPLAY STATE (live's new lines, green c00ebe227):
  DONE + filed: MESH-UP-TO-FACE P1 core (036ea2371); LOOK-OUTLINE-WEIGHT PARTLY, GLYPH-CIRCLE P2 skasm, EXTRUDE-SKETCH-ROW-CHIPS-ON-FACE P2 psui (1d2141918); DL-HOLE-OVERRIDDEN-INFO (b1a672244); EXPORT-MULTI-ROW-INDIVIDUAL P2 dx area (99532bf53, be268b26f).
  = live: MISTAKES-2 UI (75, out-flow26: Union row ok + tooltip = name, Hole title red / ✓ disabled, driven dim, 45 -> yellow bubble 246x31 stays after Esc, red row tooltip "Sketch 3 did not regenerate properly: Sketch could not be solved."); SKETCH-DRAG solve (80r/80k keeps: corner 1:1, R 11.98, arc end + centre at chord midpoint, no new constraints, in-sketch redo pixel-identical, ✓ then one Ctrl+Z = start); MAKER-EXPORT names + Custom values (82); Plane 25 mm, ✓ off until a face, Face of Extrude 1; Isolate pale + Esc pixel-identical (76).
  Stepped midpoint cells: see the scored entry above (all 6 = live).
  CELL FIXES: unlabeled dropdowns are targeted by their SHOWN value ({"dropdown":"Offset","pick":"Mid plane"}, Transform "Translate by line"), never "". 83 opens doc_tab "CAD Imports" before rclick maker-set.step. 80r hold waits 1500 ms (400 ms hold shots were unsettled: fills + rim orange seen during the drag, live hides both -> score s9/s17 of the rerun). 81 holds 1500 ms. Without WF_KEEP_WORLD wf.sh seds world->vertex in all cells.
  RUNNING: unit qa-flow27 (log tmp/flow27.log FLOW27-DONE) 80-83 -> out-flow27-1125 (81: Depth after 1 mm / +30 mm, focus; Transform dx + dialog Ctrl+Z; 83: Update… no new tab, 3 parts). Then unit qa-flow28 (FLOW28-DONE) 76 + 78 -> out-flow28-1125 (76: Mid plane OK, reopen = last type; 78 ring head 60-88 px from the axis, same px both clicks).
  Not covered: MISTAKES-3 UI, MAKER-DERIVED picker UI, assembly drags, zoomed ring. Armed: qa-mesh-mf (core 77a80a14a), STEP face appearance (bin/fa2.py), hinge after the arc-pick fix (restore 67/69 from tmp/hinge/*.bak-live, WF_KEEP_WORLD=1). psui fixed-to-verify rows in c00ebe227: MISTAKES-ROWS, MANIP-DRAG-DEAD-ZONE, FLOW-REGION, TAB-TO-FLIP, IMP-FACE-APPEARANCE-ROWS (72), TOAST-QUEUE (73), SKT-USE-HOVER, FEEL-CORNER-BREAK-VERTEX-PICK.
- 11-25 19:0x IN FLIGHT (lead: replay live's new lines on green c00ebe227+, LOOK-OUTLINE-WEIGHT, stepped midpoint cells, then armed rechecks):
  ops done (qa-scratch/tmp/nl/nl1-5.py, helper nlh.py; docs ~/tmp/qa/nl): = live: Union apart Info + parts kept (ours HAS a message "Boolean resulted in no geometry change…": live none, UI tooltip check in 75), Hole no point "No hole points selected.", top dim driven / 45 "Sketch could not be solved.", fillet fix + undo red again / redo, STL sketch-only message, Plane default 25 mm / mid plane OK, Derived second of same studio message, delete instance takes its mate + undo, subtract block<->mesh both ways. NEW GAP: Extrude Up to face (UP_TO_SURFACE) onto an STL mesh face from under -> "Failed to extrude selections, check input." (live OK MIXED) -> file P1 (core). Text "Op8" on a face: 7 letter regions + the face piece (= live's imprint rule, qSketchRegion 7): UI 77k checks the sketch-row Extrude adds letters only.
  UI: unit qa-flow24 (log tmp/flow24.log FLOW24-DONE): cells hm2/wf/74-79 -> out-flow24-1125, 80r/80k/81-83 -> out-flow25-1125 (starts ink-hm19, blk402, maker3, sk-drag added; backup starts.json.bak-nl; files maker-set.step + m3/maker-set.step). Score: 74 with tmp/ink/ink.py <last shot> vs live edge-ink-1125 table; 75 state (tooltips, dialog titleState, ok, message bubble); 76 plane/isolate; 77k keep volume (one part, letters only); 78 ring px vs axis; 79 glyph via shot diff; 80 hold shots (fills hidden), undo; 81 Depth field value/focus; 82 export names/custom fields; 83 no new tab after Update….
  Stepped midpoint cells: hm2/gen2/{b1-mid,ps-linemid,ps-arc}-hovered* now step 5 world hovers onto the midpoint (originals gen2/jump/); unit qa-hmstep (log tmp/hmstep.log HMSTEP-DONE) -> hm2/hm-step-c00e; score with crop2.sh + score-d337/bin/score.py as before.
  Armed: qa-mesh-mf (tmp/mesh-mf.log) runs tmp/dl/flow.py when core 77a80a14a (mesh Move face) is in green -> DL-STL-MESH-MOVE-FACE. Core's STEP face appearance still queued (fa2.py then).
- 11-25 18:20 NEXT (lead, after compaction): replay live's new lines MISTAKES-2/-3, SKETCH-DRAG, MANIP-DRAG, MAKER-*, FIRST-WEEK-* (find them in live/ + behaviours.md), and verify LOOK-OUTLINE-WEIGHT (f6da23b36) once it is in green. Armed: watch for live/core/hole-override-1125 (rescore DL-HOLE-OVERRIDDEN-INFO with hm2/wf/71-hole-d5-banner; our UI shows no banner, op says Info); STEP-EXPORT-FACE-APPEARANCE recheck with bin/fa2.py when core lands; hinge after the arc-pick fix. UI cells: Ø field target is {"field":""}; panels by {"button":"Appearance panel"}, rows {"panel_row":...}.
- 11-25 17:53 STEP-EXPORT-FACE-APPEARANCE confirmed on green 9996450a4 (bin/fa2.py -> ~/tmp/qa/fa/ours-export.step vs live raw/live-export.step): face appearance not written. Recheck with fa2.py when core lands it. Still armed: live/core/hole-override-1125, hinge.
- 11-25 17:53 qa-rs-next2 done and scored (3b1d0e732, cae679dc2; green b25a63351): verified ERR-MATE-TANGENT-WORDS, OVERDEF-BOTH, CREATING-REV-RED (extra cell m-slider-lim-c -> err/c out/rs-b25a6335-slc), ASM-INSERT-FIRST-FIT, LAST-VIEWED-TOAST, THUMB-CONFIG; PARTLY ASM-CHANGE-CONFIG-PANEL-LOOK (extra rule y 147, underline 9 px right). m-tan-same has no Tangent 1 in its start file (not scored). Armed now: live/core/hole-override-1125 (rescore DL-HOLE-OVERRIDDEN-INFO), 57a198f98 in green (STEP-EXPORT-FACE-APPEARANCE), hinge after the arc-pick fix.
- 11-25 15:39 IMP-TOAST-QUEUE filed (75df9e9f2; dx parked, owner from the lead): live/dx/toast-stack-1125; ours stacks two import toasts (cell hm2/wf/73-import-toast-queue, out-flow23-1125, bands by #ddf6cc pixel rows).
- 11-25 15:35 IMP-FACE-APPEARANCE-ROWS (dx parked -> qa scoring; b22fb0991): live answered (live/dx/face-appearance-1125); ops = live on re-import of live-export.step (bin/fa.py), panel lacks the "Face of Import 1" row (cell hm2/wf/72-imported-face-appearance-row, out-flow22-1125). New P2 STEP-EXPORT-FACE-APPEARANCE (core, 235120708): recheck when 57a198f98 is in green (export a block with a #00ff00 face appearance, grep OVER_RIDING / PRE_DEFINED_COLOUR / ADVANCED_FACE name / MDGPR vs raw/live-export.step).
- 11-25 07:3x hobbyist bracket flow (lead) DONE on green bee45fdf0 (77ecff57f): scenarios hm2/wf/52-bracket-sketch, 53-bracket-features, 54-bracket-finish, 55-bracket-shell-only, 56-bracket-hole-one (start "bracket-link" added to wf/starts.json, backup .bak-1125; its arcs come out concave: rectangle minus the end discs, 885.84 mm² top); run WF_OUT=out-flow2-1125 bin/wf.sh "5[2-6]-*"; per-step state: hm2/wf/flowstate.py <cell dir>. UI scripts stop at 180 s (ui_script.rs WATCHDOG): keep a cell under ~110 steps. Filed P0 FLOW-HOLE-ON-FACE-SKETCH-NO-SCOPE (core), P1 FLOW-SHELL-AFTER-FILLET (bool, live request filed).
- 11-25 10:4x hobbyist enclosure flow DONE (TICKETS 8d93663a3): P1 FLOW-USE-OWN-FACE-REFUSED (skasm), FLOW-EXTRUDE-UP-TO-FACE-BESIDE (core), FLOW-REGION-UNDER-FACE-PICK (psui); rest as live. Cells hm2/wf/57-62-encl-*, out hm2/out-flow5-1125 (vibex7 via slot, units qa-flow5/qa-flow6); Boolean subtract checked by ops (tmp/lidchk/lid.py <noshape binary>: volumes). Scenario fix wanted before a rerun: the lid rectangle snaps its first corner to the origin (type its size instead).
- 11-25 09:55 bracket rows: the start bracket-link had concave ends (ops center_point_arc half-turn went clockwise; TICKETS OPS-CENTER-ARC-HALF-TURN-CW P1, fixed by core db2fd8e7, queued). Unit qa-flow4 (bin/flow4.sh, log tmp/flow4.log, FLOW4-DONE): once db2fd8e7 is in green and qa-flow5 done, bracket-link back to center_point_arc, 53-56 on vibex7 -> hm2/out-flow4-1125; then close or re-file FLOW-HOLE-ON-FACE-SKETCH-NO-SCOPE (P0, RECHECK) and FLOW-SHELL-AFTER-FILLET (P1, RECHECK), and verify the ops arc row.
- 11-25 12:0x phone stand flow DONE, no P0/P1 (green 2a0eef330): 63 Variable #t + #t base dim (first dim scales the sketch about the origin corner, live 34946) + sketch fillet Enter-commit/R8 as live 7812 + #t 5->4 regen OK (kept doc 31585.9); 64 Mirror Add one part, Fillet R1 tangent chain; 66 = 64 + slot cut 83828.1 / 21 faces = ops. Script fixes: 65/66 Opposite direction after Through all (live flips a NEW extrude on -> Remove, 33948); 65's start needs a green with `part <name>` starts. Live refs: live/qa/hobbyist-1125/index.md (bracket, enclosure, stand next). Ops expectations tmp/stand/stand.py; kept docs tmp/stand/k (700).
- 11-25 12:2x stand vs live (live/qa/hobbyist-1125): as live except P1 FLOW-VAR-UNDERDEFINED-SKETCH-MOVES (skasm; #t 5->4 ours 41605.7, live 41430.7; ops replay tmp/stand/t4.py; read-back asked in live REQUESTS). Bool P0 BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX (TICKETS 5f3abc963, cases tmp/hinge/iso.py).
- 11-25 12:2x hinge assembly flow (lead): cells hm2/wf/67-69-hinge-*, starts hinge-parts / hinge-asm (starts.json). First run out-flow13-1125: export to a "….step" tab OK; mates/explode picks missed (lid outside the view after insert: script now presses f). Rerun unit qa-flow14 (log tmp/flow14.log, FLOW14-DONE) -> out-flow14-1125; then compare with live's hinge reference. CLI note: Fastened via circle edges rotated 120° about (1,1,1) in tmp/hinge/hinge.py; not filed until live compares.
- 11-25 12:4x hinge rerun out-flow14-1125 (lid pick moved to (90,40.9,2.86) per live): Fastened OK but the lid snaps to the seam vertex (90,40,3) with the lid top's frame -> lid turned 120° about (1,1,1), t (17,-50,-10), same as the CLI; Revolute switch + Limits 0/110 dialog OK; both drags moved nothing (0 px; runner logged no drag line: script or product unknown); explode step, section view, STEP export tab OK. Hold until live's redone hinge reference, then file.
- 11-25 13:2x RESCORE rs-17586491 written (8b55eeb86; lead + psui told): verified MOVE-RING-RIMS, PARTS-ROW-TOOLTIP, ROW-TIP-AFTER-DBLCLICK; PARTLY SKT-USE-HOVER, TRIAD-LOOK, CONFIG-FILTER-HELP; BOX-DRAG unsettled 3rd time. Hover matrix: hm2/score-1758/sc.txt 131/137. Left: qa-rs-supp (wf23 04/05 TAB-TO-FLIP, wf 07 ROW-DEPENDENCY-TIP, log tmp/rs-supp.log, SUPP-DONE) and qa-rs-next2 (full kit on newest green: TOAST 3a3dc0865, ERR-MATE-TANGENT). ~20 newer rows have no kit cell (skasm 213/214/623-633/736-738, core 56/1777, psui 48/615/648/810/814/815/7939).
- 11-25 14:0x FLOW 5 done vs live (dl-bracket-1125): filed DL-STL-MESH-MOVE-FACE P1 + DL-HOLE-OVERRIDDEN-INFO P2 (core); rest = live. Scripts qa-scratch/tmp/dl/bracket.py, flow.py <noshape>. Optional next: UI cells for its dialogs (live: Hole defaults "Ø 6.35 mm THRU" Inch/Simple/Drilled 1/4; Export remembers STL). Recheck both rows when core lands.
- 11-25 15:13 IMP-COMPOSITE-GENERATED-COLOUR + IMP-COMPOSITE verified (2ae035f43; scored "any of the 8 rotation colours" per live composite-colour-1125; ours: clamp #eaeaea, train #f88701, c2-duct #c4e2f3, o-ring #a5a5a5, bin/cc.py). DL-HOLE-OVERRIDDEN-INFO rechecked (4903a4ed6, cell hm2/wf/71-hole-d5-banner, out-flow21b-1125; the Ø field is {"field":""}, not field+index): our UI shows no banner and an ok row, the op says Info; live shows the banner on reopen (behaviours 33077). Armed: rescore when live/core/hole-override-1125 lands.
- 11-25 15:0x qa-rs-supp scored (ada216442): FEEL-ROW-DEPENDENCY-TIP-IN-DIALOG verified; FEEL-TAB-TO-FLIP-FOCUS PARTLY (05 s18: Tab from the 2nd direction's count -> focus none). Lead to route both PARTLY rows to psui (psui over cap 15:0x). Still armed: qa-rs-next2 (green with cdf18fc90), hinge rerun after the P0 arc-pick fix.
- 11-25 14:5x flow 5 dialog cell 70 scored (out-flow19-1125): filed P2 DL-IMPORT-MIXED-STEP-STL-OPTIONS (psui, 57a1d9f28); rest = live (fresh-account Hole/Fillet values; live's are server-remembered). The Hole Ø field has no label in the UI state (field:Diameter not found), so the UI Ø5 typing didn't run. Lid 60-62 rerun (out-flow16e): `f` does not zoom (0.2507 mm/px, the fit includes the planes), the corner still snaps; rim region picks as Face of Sketch 2 now. Wide variants 60w/62w (rect (-6,-6)-(66,46); expected regions 1365.46/370.265/2008.274, parts 15124.513/10923.67/16066.195) unit qa-flow20 -> out-flow20-1125 (log tmp/flow20.log FLOW20-DONE); DONE 15:0x: FLOW-REGION-UNDER-FACE-PICK PARTLY (b92222847: the outer ring click (-1,20,30) still adds Face of Extrude 1; 62w = live); lead told, psui not (over cap). Recheck 60w when psui marks it fixed.
- 11-25 14:3x RECHECKS (92d9e6a19): verified FLOW-HOLE-ON-FACE-SKETCH-NO-SCOPE, FLOW-SHELL-AFTER-FILLET, OPS-CENTER-ARC-HALF-TURN-CW (53-56 out-flow4b-1125 + ops tmp/link/link.py = live per step), FLOW-USE-OWN-FACE-REFUSED (58 out-flow12: no error; mid-rim click = edge pick, within live's 6-7 px reach). flow4's first run died: flow15 shared vibex7 display :490 at the same time (never run two wf.sh on one host at once: chain units). Enclosure keeps (flow15, ~/tmp/qa/encl15): 58 Extrude 2 = live 15865.044, Extrude 3 30 mm as live (circle clicked r2.914); 59 hole/pattern x4/chamfer -23.80 as live (circle r1.739). 60/62 invalid: lid rectangle corner snapped to the origin -> 60-62 now press f before g (backups tmp/*.bak-snap), rerun unit qa-flow16e -> hm2/out-flow16e-1125 (score: 3 Face of Sketch 2 chips in 60 = FLOW-REGION-UNDER-FACE-PICK; parts vs live 15124.513 / 3499.681 / 16066.195). Then unit qa-flow19: flow 5 dialog cell hm2/wf/70-dl-bracket-dialogs.json (files bracket.step/.stl in hm2/wf/files) -> out-flow19-1125, compare with live/qa/dl-bracket-1125 sections 1-8. Unit qa-rs-next2 (bin/rs-next2.sh, log tmp/rs-next2.log RS2-DONE): first green with skasm cdf18fc90, after qa-rs-supp: err/c m-tan-* + m-*-overdef (W=vibex8; go.sh now takes W) and wf23 06/07 -> score ERR-MATE-OVERDEF-BOTH/TANGENT-WORDS/CREATING-REV-RED and psui Insert rows 661/823/828/829. wf.sh seds world->vertex in ALL cells each run: restore 67/69 from tmp/hinge/*.bak-live before the hinge rerun (P0 FEEL-MC-ARC-PICK-VERTEX-ASM not fixed yet).
- 11-25 13:4x HINGE: filed P0 FEEL-MC-ARC-PICK-VERTEX-ASM (skasm told, bac221d0e): UI click on the lid x90 arc -> vertex connector (90,40,3) at live's pick and at (90,43,0) (67c); CLI with the arc edge = live t(-70,0,30). wf.sh seds "world"->"vertex" in hm2/wf/*.json unless WF_KEEP_WORLD=1. Drags (67 s35/49 world [30,20,60] / [30,75,55]) "outside the graphics area": lower the targets, rerun when the fix lands, compare with live -38.28 / clamp 110 / 0. 69 s75 Turn off section view = live; 68 px [700,1300] isn't empty (use 69). Export dialog etc. = live except EXPORT-ASM-STEP-MBD-FIELDS.
- 11-25 13:1x filed: STEP-EXPORT-FACE-COLOURS (core, bin/steprt.py), EXPORT-ASM-STEP-MBD-FIELDS (psui); stand row got live read-back (bbdc42dc3). v0.4.69 Mac double-click PASS reported.
- 11-25 12:4x Mac double-click open PASS (qa-macsm-0469b: m6 + renamed copy open in one app, recent lists both; stepcol now 152/14 face colours).
- 11-25 12:4x v0.4.69 smoke PASS (Linux, compat, Mac CLI/open); Mac double-click open rerun qa-macsm-0469b (log tmp/macsm-0469b.log; zsh split fix); stepcol abs paths (it had left ~/Documents/noshape/stepcol.noshape on the Mac, removed). STEP export->reimport 0 face colours in 0.4.68 and 0.4.69: asked live REQUESTS.
- 11-25 12:2x enclosure vs live: flow5 runs predate psui 5ab829d69 (region picks); 60/61 gave 3-4 parts where live has 2 after Extrude. Unit qa-flow15 (bin/flow15.sh, log tmp/flow15.log, FLOW15-DONE) reruns *encl* + keeps 58k/59k/60k/62k once green has 5ab829d69, after flow14; measure keeps vs live (57 15124.513, 58 16713.274, 59 count 4 15023.98, 60/62 3 parts 15124.513/3499.681/16066.195).
- 11-25 12:0x keep runs: a cell named *-keep keeps its document (run.sh: TMPDIR=$C, the app builds starts in $TMPDIR/noshape-uip-<pid>/) in vibex7 ~/agents/qa-keep/<cell>-<mmdd-HHMM>; measure with tmp/stand/measure.py <app> <docs>.
- 11-25 12:0x FLOW-EXTRUDE-UP-TO-FACE-BESIDE closed by core (script: floor pick hidden by the front wall); 58 now clicks view_cube Top first: Extrude 3 Up to face OK (out-flow11-1125). FLOW-USE-OWN-FACE: skasm's fix 2e5a9eaf queued; unit qa-flow12 (bin/flow12.sh, log tmp/flow12.log FLOW12-DONE) reruns 58 when it is in green -> close or re-file.

## Moved 11-30 08:4x (handoff rewritten to state only; the whole 11-26..11-30 handoff as it was)
# QA handoff (agent qa; current state only, updated 2026-11-26 02:0x)

qa tests releases and greens against the last release and live, times speed, files tickets in docs/TICKETS.md, and never
edits code. Standing instructions: /root/lead-scratch/prompt-qa.md. Rulings: docs/DECISIONS.md (read first). History:
docs/handoff/archive/qa.md. Scripts: /root/qa-scratch/bin (local), results under /root/qa-scratch. Docs commits from
/root/projects/noshape-wt/qa (`git checkout -B agent/qa origin/main`, commit, `git push origin HEAD:main`).

## HOSTS (lead 11-29 08:5x-10:0x, read first)
- vibex9 = qa's suite host since 11-29 10:0x (lead): maker flows, reruns, reverify kits, ui-parity reruns and the nightly suite stages run there via ~/qa-speed/bin/qaslot (flock ~/qa-speed/qa-slot.lock + ~/bin/slot; one qa ticket at a time, <=3 apps). rb-hosts qa* -> vibex9 once the lead's change lands (till then NOSHAPE_RB_HOST=vibex9). Defaults switched (backups *.bak-vibex9): wf.sh, mf1129.sh, uipparts.sh (QA_HOST), rs1129.sh, feel1122 fs/fm/mi, spd15-run*.sh, qa-suites.sh (UI/SUITES/SPEED hosts), rest-redo-1129.sh. Copied there: ~/qa-parity, ~/agents/qa-keep/{mf,spd15,screws}, ~/tmp/qa/report.json. Restarted 10:15 on vibex9: qa-ps289, dep16b, lv0774, skdim18, skdim18b, hole17, uipver, spd15d, mf1129 (parts 2x+), rs1129, restredo, qa-suites loop.
- vibex8 = bool + skasm. qa left there: compat only. qa-mf97 DONE 10:28 (green b58da4ba9): 97a/97b/98b/99a/99b all steps ok (wfreg NEW, failed []); 98b CLI: Part 1 box 80x40x10, through hole axis (25,20) (volume/centroid), PASS. Kept docs in vibex8 ~/agents/qa-keep/*-latest.
- CUT 17:00 DONE: verdict GO 16:49 (by hand: the 16:50 timer qa-cut-1700 was stopped as the ticket set was still running) on 6b485bcb vs v0.4.75 (user docs ALL-SAME, hat15 vs 0.4.43 = 05:00's diffs, SPEED OK, ci 46262276137 T1 green on 3, must-carry all in, no holds). Lead cuts v0.4.76 from 6b485bcb. Unit qa-cutcompat (bin/cutcompat-1700.sh, log tmp/cutcompat-1700.log) still runs: ticket + authored sets (waiter bw6r92wa6 prints their › lines: send them to the lead as a follow-up), then the corpus -> compat/6b485bcb-corpus.txt, (its own x8chain restart is a no-op now). v0.4.76 cut + tagged 17:1x; qa-x8chain RESTARTED by hand 17:12 (queued behind the compat sets on vibex8's qa slot). 0e59a2f9 skipped (ci 46277991079 still running at 16:49). NEXT CUTS: the daily qa-cut-1650 timer was stopped: re-arm 16:50 for the next 17:00 cut; the compat loop runs vs 0.4.75 now (move it to 0.4.76 once the lead tags it: copy ~/qa-rel/0.4.76/noshape-cli to vibex8 and restart qa-compat-loop with 0.4.76). compat-check.sh has COMPAT_NOCORPUS (bak .bak-1129cut).
- TWO HOSTS (lead 15:1x): one qa ticket on vibex8's slot as well as vibex9's (at most one queued per host, each <= 90 min; bool + skasm share vibex8). Unit qa-x8chain (bin/x8chain.sh): maker-flow part [45]x on vibex8 (WF_OUT out-mf-1129x8, rsynced into out-mf-1129, lines in hm2/mf1129.log), then the 1128-2322 asm/exchange redo (rest-redo.sh run vibex8 vibex9, log tmp/rest-redo-x8.log; moved whole, vibex9 had done 1/27 in 5 h), ends X8-DONE. qa-restredo stopped; qa-mf1129 restarted 15:15 on vibex9 with MF_PARTS 6x-9[0-3]. It waits behind qa's compat ticket on vibex8 (same qa-slot.lock). Next long waiters to move there when x8chain ends: the rs1129 kits or dep19/dep20.
- NOW 00:2x: ASM-HAND-DRILL-UNIFY-CONNECTORS (P0, bool; core cc; both told 00:24): bisect (qa-asmbisect, done) names bool f06939ddf6 (hand drill 67 -> 47/67 mates; connectors on Gearbox Housing e0abe1 / Chuck shaft 7ed710). skasm's 69a56fd591 cleared (its A/B: 42/67 with or without). On bool's fix: rerun hand drill + isaac-ball on vibex8 (~/qa-asmbisect/step.sh; for isaac add its link in ~/qa-asmbisect/one) and verify the row. rs1129 DONE 22:26: fieldsel/manipnav/mcinfer feel rows not scored (sb-ps-1 drag shots still have frames 200-540 ms after; image size changed since 11-24, the x1221 crop needs redoing). Compare tool bin/asmcmp.py.
- NOW 00:5x: vibex8 asm redo (1128-2322-8bb81f86) DONE 23:57, 15/27 scored (as 11-28 except hand drill + isaac-ball); 12 exited 127 (binary gone at exec). Unit qa-redo12 (bin/redo12.sh -> suites-rest-keep.sh: binary copied to vibex8 ~/agents/qa-keep/asm-all, models cp -al in ~/agents/qa-keep/models-redo12, no exchange stage; lead 11-30) -> suites/1128-2322-8bb81f86/assemblies-redo12.log, ends REDO12-DONE in tmp/redo12.log. Score with bin/asmcmp.py; then restart qa-compat-loop (0.4.76 if published).
- NOW 05:5x: maker flow 39 rerun (qa-mf39, 52df662a) hit the 180 s ui-script watchdog again at step 46: not the app: 7 waits of 20 s (live's export rate-limit pauses) = 140 s of the 175 s; the 6 s cap was never in mf39.sh. qa-mf39c (bin/mf39c.sh) runs hm2/wf/39c-* (waits capped 6 s, 52 s total) after MF39-DONE (69, 71 still running) -> score 39c vs live 39 (same step numbers).
- DONE 04:55: 05:00 verdict GO on c386948008 vs v0.4.76 (user docs as baseline, 0 ticket/authored changes, SPEED OK 68 docs, CI 3-platform green). Cut timers (lead 05:0x): qa-cut-0345/1545 = bin/cut-auto.sh check (newest ci.yml run with T1 green on 3 OSes; compat check, CI Linux artifact as vibex8 ~/agents/qa-keep/cand/noshape-cand when not the watcher green; pick in compat/cut-pick); qa-cut-0450/1650 = cut-auto.sh verdict (falls back to the pick if a newer green has no check). Log compat/cut-auto.log.
- DONE 03:38: robotic-arm 37/37 on green 52df662a (skasm 4275832e30): the 8bb81f86 drop is fixed, no row.
- NOW 02:2x (live): batches 27 (sel27, 31) + 28 (sk28, 26) on main: qa-dep2728 (bin/uipdep2728.sh, display 509) waits for green >= cecca37124 -> suites/uipdep2728-1130. Queued by live f1cd3fd9: batch 29 (cfg29/var29/err29/vs29, 17), 17 hist25/asm26/Where-used retakes, eng30 Extrude-miss takes: arm when live says landed. Watcher byrz4wae0.
- NOW 03:2x (lead): qa-dep29 (bin/uipdep29.sh, display 510) armed on presence: waits until green holds every file in tmp/dep29-files.txt (62, from f1cd3fd965 + 2 parents) with the same blob; if a later commit edits one, it never starts: then rearm on presence of cfg29-*/eng30-*. qa-armab: only the cda974565b-reverted variant runs (both-reverted did not apply); skasm runs its own A/B, ours confirms.
- NOW 03:4x (bool): hand-drill fix queued ba81146a (cause bool 1f997fb0ec, not f06939ddf6; release 57 -> 67/67). qa-drillrs (bin/drillrescore.sh, log tmp/drillrescore.log, DRILLRESCORE-DONE) waits for green with its subject + ARMMAIN-DONE, then hand drill + isaac-ball alone on vibex8. 67/67: verify the row. isaac-ball: bool expects 125/129 (11-27 126; Ball 9 cannot resolve) and is bisecting it.
- NEXT (08:2x, compaction) BATCH 30 TIMINGS: live's data on main d40d2b2074 docs/parity/speed-live-1130.json (copy qa-scratch/tmp/speed-live-1130.json): 16 actions, cov2 (116 f) + STEP (148 parts), 5 runs, medians first_ms/settle_ms (method: changed frames at 960x496 ~30 fps; live = SwiftShader software GL: fps/drags are a floor). Score SINGLE inputs: hoverface, hoveredge, selface, seledge, zoom1, scroll1, dlgopen, dlgclose, rbtop, rbback, earlyvalue, earlyok (+ rotate/pan/zoomspin/scrollspin after_ms as info). Bar: >=100 ms AND >=2x; read psui's batch-30 findings first (it times the UI side now), no duplicates.
  - Done: ours' docs on vibex8 ~/agents/qa-keep/spd30/: cov2.noshape (parity save via ops-all = my 52df662a test binary; cov2 is 14/116 as every run since 11-26: feature 14 Transform connectors ERROR, 10 parts vs 11 -> note it on earlyok) and step.noshape (v0.4.76 CLI import_files: tab "8bf0237f68d19914af3307ae parts" + per-subassembly Assembly tabs; ours has no "Flatten assemblies" import option: check live's dialog, maybe a dx row). Script tmp/spd30-docs.sh.
  - Wheel steps were NOT timed by the ui-script: qa fc628c7ea7 QUEUED (wheel timed from its last notch, `interval_ms`, default 50). Needs a release build with it: v0.4.77 (17:00 cut) or a release build of main.
  - Next: gen-spd30.py like gen-spd15.py (one scenario per rep, 180 s watchdog): cov2 coords face [10,-90,10], edge [10,-100,10]; STEP face [0.70,-0.40,1.6], edge [31.45,-0.40,1.6] (click tab first); shift+7, f before view actions; hover from {"empty"} hold; click after resting hover, Escape between; drag button right/middle moves 60 interval_ms 16 (320x90 / 260x110 px rel_px); wheel dy -120 times 1 over the model / over the list (STEP: expanded Parts list); dlgopen dblclick feature "Loft normal direction match tangent", dlgclose Escape; rbtop drag rollback_bar -> rollback_to "B6" (above "Body draft edges", 14 rows), rbback -> "Loft normal direction match tangent"; earlyvalue dblclick "T src", field Depth, mod+a, 12/10, Tab; earlyok button ok. Dry run on vibex8 via qaslot (release app from the GitHub release, run.py at its tag), then the scored run 02:00 vibex7 (spd15-rel.sh pattern), spd30-cmp.py, rows by owner (psui UI/viewport, core regen).
- isaac-ball: bool found Ball 9 broke at f06939ddf6, fixing; it sends the sha -> rescore isaac-ball on it (qa-drillrs does hand drill + isaac on bool's Split fix 8db2c1ae4c subject; rescore isaac again on the Ball 9 sha).
- Batches 32/33 (Booleans, sketch to solid, part/face/volume JSONs) queued by live: arm on presence when on main. qa-dep31 armed (sk31 on main). Flow 39: qa-mf39c (capped waits) after MF39-DONE. Watcher bl7qehd98.
- DONE 03:5x: redo12 scored (27/27, as before except hand drill, isaac-ball, robotic-arm; scissor-lift timeout as 641abf5d); qa-compat-loop on 0.4.76 (compat/loop-0476.out). NEXT: (2) 05:00 cut verdict vs v0.4.76 when the lead names the candidate. (3) When bool's guard for ASM-HAND-DRILL-UNIFY-CONNECTORS lands: rescore hand drill + isaac-ball on vibex8 (~/qa-asmbisect/step.sh, worktree qa-bisect; add isaac's link in ~/qa-asmbisect/one), verify the row. Watcher wake.sh restarted 02:05.
- NOW 20:4x (compaction): RUNNING/QUEUED on vibex9 (uip.lock): dep16b, dep19, dep20, dep21, hole17, lv0774, ps289, skdim18, skdim18b, ver2 (restarted 20:0x on 295071c38; score each with uipsteps.py + rows by owner; ver2 rows via verify1129/rows2.json); mf1129 part 8x then 9[0-3], then qa-mf39 (39 + 69 + 71 rerun). WAITING for green: qa-dep2324 (text23+import24), qa-dep25 (hist25, 40216e82 on main), qa-dep26 (asm26 + 7 used22 retakes; close UIP-USED22-RECTANGLE-MODE if they match). vibex8: qa-restredo (asm redo, 3/27 at 19:10; then restart qa-compat-loop, on 0.4.76 if published). Open to lead: qa-land-footer decision. Watcher: restart bin/wake.sh after each firing. Do not edit a running script in place.
- 20:3x mf part 7x SCORED (green ee83e5a88): 9 of 10 SAME as earlier runs; 71-hole-d5-banner REG at s14 (the Hole dialog's unlabelled diameter field '' 'is not shown' to the runner though the state lists it; the type of 5 mm never lands, so s22's 'Ø 5 mm THRU' row is missing): rerun 71 after MF-DONE (mf39.sh now 39 + 69 + 71, qa-mf39 restarted) before filing. to-verify replay SCORED 20:0x (159e12099d). qa-dep26 (bin/uipdep26.sh, display 508): batch 26 asm26-* + the 7 used22 retakes, waits for a green with asm26 takes AND 'Center point rectangle' in used22-upstream-depth.json.
- 20:0x PRUNE FALLOUT 2: at 19:57 the 10 uip units queued on uip.lock (dep16b, dep19, dep20, dep21, hole17, lv0774, ps289, skdim18, skdim18b, uipver part 2) all died in one second (cwd = the deleted qa-uip; git failed, lock passed on); none had replayed. Restarted 20:0x on green 295071c38 (same scripts; uipver part 2 as bin/uipver2.sh -> suites/uipver2-1129, verify1129/takes-p2.txt, 15 takes; part 1 already scored). Also: never rewrite a running script in place (python open('w') keeps the inode; sed -i / cp+mv make a new one). qa-land-footer stopped (its cwd qa-footer removed; it waited since 11-17 for studios' 02da93d9, never on main, to land agent/qa-footer 62a9a46794): branch kept, lead to decide. depth batch 22 SCORED 19:4x (6e68284bb6, 10 rows: psui 1, skasm 8, live 1; owners told); live retakes 7 used22 takes (Center point rectangle tool) with batch 26 (~20:30+): rerun them with batch 26 when live says on main.
- 19:1x (lead status check): qa-compat-loop STOPPED so the asm redo (qa-restredo, vibex8, 3/27 at 19:10, ~25 min each) is first on vibex8's qa slot: restart it (with 0.4.76 once published) when tmp/rest-redo-x8.log says REST-REDO-DONE. qa-uipvfy (bin/uipvfy.sh, suites/uipvfy-1129, tree qa-uipv, display 506, straight to vibex9's slot): 8 takes of the newest skasm to-verify rows (TICKETS SKETCH-INFERENCE-HORIZONTAL-RANGE, -CHAMFER-CORNER-POINT, -OFFSET-DISTANCE-FROM-CLICK, -MIRROR-ABOUT-POINT, -DIM-CIRCLE-RIM-TOP (psui row), -CHAMFER-KEEPS-CORNER-POINT) on green 295071c38 (has c0b441e70): score with uipsteps.py against each row's steps, mark VERIFIED/PARTLY, tell skasm.
- 18:02 CUT CORPUS DONE (compat/6b485bcb-corpus.txt): 124/127 SAME, 3 volume last-digit diffs (hunting-knife as at 05:00; NEW loft-guide-curves-driven-pattern 1 of 125 parts 0.075449->0.075459; parting-line-draft 4e-7), told the lead, no rows: watch the loft in the 0.4.76 compat loop. qa-cutcompat ended and restarted qa-x8chain as written: STOPPED 18:0x on purpose (4x/5x done, asm redo is qa-restredo), orphan vibex8 wf waiter killed by exact pid. v0.4.76 release not published at 18:0x: move qa-compat-loop to 0.4.76 when it is.
- 18:0x PRIORITY (lead 17:5x, after the 17:2x prune took qa's trees): qa-dep22 + the asm redo go ahead of anything else on their hosts. qa-dep22 now waits on e4cb33df (batch 22 on main; 147a6fd4 never landed) and runs through its own tree qa-uip22, binary vibex9:~/qa-speed/uip22/noshape, lock uip22.lock and straight to vibex9's ~/bin/slot (uipparts.sh UIP_WT/UIP_UB/UIP_LOCK/UIP_SLOT, backup .bak-1129p), skipping qa's 11-deep uip.lock queue. Asm redo = qa-restredo on vibex8 (nothing else qa there after the corpus). Lost in the prune: only the trees (no uncommitted work); qa-footer not re-added (footer-check idle). qa-dep2324 (bin/uipdep2324.sh, display 505): batches 23 text23-* (38) + 24 import24-* (22), waits for a green whose tree has both (live: 9926ccb6 queued), normal uip.lock path.
- 17:4x mf parts 4x/5x SCORED (vibex8, green 1e903e11e; wfreg WFREG_SKIP=out-mf-1129x8): all 9 SAME as their earlier runs (40 s10 + 53 s46 fail as before), no regressions, no rows. Cut follow-up 17:30: ticket + authored sets ALL-SAME vs 0.4.75. 17:4x qa worktrees (qa, qa-uip, qa-suite, qa-speed, qa-night, qa-t2, qa-bisect) were gone (lead's 17:2x prune); re-added on origin/main (qa on branch qa-1129b); asm redo restarted as qa-restredo (vibex8, tmp/rest-redo-x8.log).
- mf part 6x SCORED 16:4x (c62d431d2b, green 70a5c3b9f): no regressions; EXPORT-ASM-STEP-MBD-FIELDS verified; FLOW-REGION-UNDER-FACE-PICK partly (60w: one merged 'Faces of Sketch 2' chip vs live's 3); psui told. 65-stand-slot = qa's cell start spec (same as 11-25); 69-hinge-all hit the 180 s watchdog (85 steps, last wait 20 s -> capped 6 s, bak hm2/69-*.bak-1129); qa-mf39 now reruns 39 + 69 after MF-DONE. wfreg.py prints NOSTEPS for a start error (bak .bak-1129). Part 7x running on vibex9; [45]x waits on vibex8 (x8chain).
- NOW (14:4x): watcher wake.sh (bi5mqkapb, 2 h; restart after each firing; lists qa-dep19..22). vibex9 qa slot is the bottleneck (lead told 14:44): qa-suites UI shards run, then mf1129 [45]x, restredo asm, rs1129 fieldsel/manipnav/mcinfer, then the uip.lock chain: ps289 (holds the lock), uipver part 2 (16 takes, NOT run yet; run.log writes 'part 2' before flock), dep16b, lv0774, skdim18(b), hole17, dep19 (f2f7e222b), dep20 (6c701dc3d), dep21 (bin/uipdep21.sh, :503, waits for green with 1c1bdbc5), NEW dep22 (bin/uipdep22.sh, :504, 31 used22 + chk21-section-top, waits for green with 147a6fd4 'depth batch 22: used geometry through its whole life'). Score uip suites with bin/uipsteps.py; uipver part 2 via verify1129/rows2.json. err kits SCORED 14:4x (0423cca752): ERR-SM-FILTER-FACE + ERR-MISSING-SELECTION verified; ERR-SM-HEM-LONG partly (look); ERR-SM-BEND-WORDS partly (bend-on-bend; ab958b87b reverted by core ebcd90710a); skasm + psui told. Armed: qa-spd15r 11-30 02:05, qa-valve-ab 02:30. Re-score flows 24/36 when psui's marks land. uipver part 1 SCORED 14:1x (1695419fc8).
- To-verify sweep 13:3x (ca9bbf8fcc): FLOW-VAR-UNDERDEFINED-SKETCH-MOVES (skasm, via lead) + MESH-UP-TO-FACE (core, told) VERIFIED by CLI (tmp/stand/t4.py, tmp/nl/mesh6.py; nl5's mesh section filtered faces by normal, which a mesh face lacks). The other P0/P1 to-verify rows wait on rs1129 (err, fieldsel, manipnav, mcinfer kits) and mf parts 6x-8x (61 FLOW-REGION-UNDER-FACE-PICK, 80r SKETCH-DRAG-FILLS-HOVER). qa-mf39 restarted 13:1x (mf39.sh lacked +x).
- mf1129 part 3x SCORED 12:5x (ae96e1f08c): no regressions; 32 now builds Part 1 (11-24 Extrude 1 error); 36 s62-63 = P1 UIS-MEASURE-PANEL-VALUE-MARK (psui); FEEL-DIM-SELECTED-REF-LINE-YELLOW still partly (dark leader); psui told. 39 hit the 180 s watchdog (150 s of live's 20 s throttle waits): hm2/wf/39 waits capped at 6 s (bak hm2/39-*.bak-1129); unit qa-mf39 reruns it after MF-DONE (MF39-DONE in mf1129.log). 91-speed-asm-open has 108 s of waits: watch it.
- live depth batches 19 (f2f7e222bf, 48 feat19 takes) + 20 (6c701dc3d6 on main; live said e2f939cf32 = its pre-land sha; 55 feat20 takes): units qa-dep19 (bin/uipdep19.sh, :501, started 11:55 on green f2f7e222b) and qa-dep20 (bin/uipdep20.sh, :502, waits for a green with batch 20) -> suites/uipdep19-1129 / uipdep20-1129, queued behind the other reruns on uip.lock. Score each and file by owner. Batch 21 (Measure, Mass properties, Section view, hide/isolate/transparency, with timings) is recording: same script pattern when it lands.
- Flow 24 steps 20/21/25/26 (11:1x): filed P1 UIS-ASM-CONFIG-ROW-MARK (psui told): assembly configuration rows lack the config_row mark; re-score 24 when it lands.
- mf1129 part 2x SCORED 10:4x (green 334a434be): no regressions (24's failed [20,21,25,26] as before); wf 22 constraints = live at all steps: SKETCH-LINE-STORES-PERPENDICULAR + SKETCH-MIRROR-SYMMETRIC-COUNT VERIFIED (skasm via lead). Next parts 3x+ (32/32v, 61, 68, 74, hobbyist 5x-9x).
- compat (below; lead 10:3x: compat STAYS on vibex8, never copy the private docs to a third host).
- vibex7 = watcher: by day NO qa runs; only the 02:00-04:05 speed window (qa-valve-ab 02:30). The GUI fuzz there is paused (~/tmp/qa-fz-pause-61 on vibex7; rm to resume, only with the lead's OK).
- Crate builds go through rb.sh, never the slot. No idle holder tickets. A script that built its command before an edit keeps the old host/raw slot: restart its unit (stopping a unit leaves direct-ssh remote waiters: kill by exact pid after checking the command line; rb.sh ones die).
- compat-check.sh / candcompat*.sh / corpus-redo.sh run on vibex8 (COMPAT_HOST; ~/lead-private, ~/qa/tickets, ~/qa/corpus, ~/qa-rel/0.4.74 + 0.4.43 CLIs copied there, private dirs mode 700; the compat binary is ~/qa-speed/bin/noshape-compat). Backups *.bak-vibex8 / *.bak-qaslot.
- qa-restredo (bin/rest-redo-1129.sh): the 1128-2322 suite's assembly/exchange stage again once its run.log says done (stopped 09:47 before any assembly ran).
- Maker flows 97-99 split (the app's 180 s ui-script watchdog): 97a-maker-plate-keep -> 97b/98b (start_file ~/agents/qa-keep/97a-maker-plate-keep-latest/doc-new.noshape), 99a -> 99b; b cells carry hole17's .remembered (live's account Hole memory: Metric Tapped M5). wf/run.sh also keeps <cell>-latest. 98b's kept doc: ~/agents/qa-keep/98b-maker-edit-hole-follows-keep-latest (CLI: hole axis (25,20), box 80x40x10).
- Sketch tools rescored (TICKETS 790c234a8c): 5 SKT ticked; new P0 SKT-TANGENT-ARC-START-LINE-AMBER (skasm, via lead). sk23/ana.py maps fix-* cells now (backup .bak-1129); sk23/an/cmp1129.py compares with ana2-all.txt (px columns: live/ours).

## NOW (11-29 08:3x)
- 05:00 cut: verdict GO at 04:50, told the lead. The lead tags v0.4.75 once release CI run 46220613074 passes. Nothing is left for qa on the cut.
- qa-mf1129 (maker-flow suite, log hm2/mf1129.log) is queued in vibex8's slot. Its first part, 94-96, started under the old wf.sh timeout: if it is killed at 05:19 without running, rerun it with `WF_HOST=vibex8 WF_SLOT=1 WF_OUT=out-mf-1129 WF_XD=:494 WF_NORETRY=1 WF_NOQUIET=1 bash bin/wf.sh '9[4-6]-*'`. Score with hm2/wf/wfreg.py; any regression is a P0 for its owner.
- Reruns armed (each waits for its commit in a green; the watcher wake.sh lists them all, so restart it after the compaction):
  - qa-hole17, qa-lv0774, qa-skdim18, qa-skdim18b (live batches 17 and 18, plus the 0774 and 7aa37d32 circle-rims follow-ups)
  - qa-dep16 (baseline) and qa-dep16b (after psui 238264f2)
  - qa-ps3eb and qa-ps289 (psui)
  - qa-re12 and qa-asm6
  - qa-spd15r (speed)
  - qa-compat-loop

## TOP (11-29 03:3x): the 05:00 cut (v0.4.75)
- Lead decision 03:3x: the 04:50 verdict is on the watcher + compat. The 3-platform T1 gate is release/v0.4.75 (cut from last-green ee84ff2f33), CI run 46220613074; the lead tags only when it passes and qa says GO. Leave alone the T1 cron 46220279856 and the T2 run 46214306425, which skips T1 everywhere (macOS t2.sh mapfile bug, lead fixing).
- Timers qa-cut-0415 (interim) and qa-cut-0450 run bin/cut-verdict.sh with CUT_G=e0b64ec6 CUT_CI=watcher CUT_REL_RUN=46220613074. In watcher mode the CI part is the watcher GREEN on the same code (ee84ff2f3), with the release run's status listed. Read the 04:50 line in /tmp/lead/qa-alerts and tell the lead.
- Compat e0b64ec6 (= ee84ff2f33's code): user docs ALL-SAME against 0.4.74, speed OK. The corpus section died at 03:19 when the binary vanished from ~/qa-rel. Unit qa-corpus-e0b6 (bin/corpus-redo.sh) reruns it from vibex7 ~/agents/qa-keep/cand/noshape (lead: needed binaries go under qa-keep) and splices it into compat/e0b64ec6.txt (first copy kept as .first). Until then the verdict reads NO VERDICT (Traceback). candcompat-early.sh now uploads to qa-keep/cand as well.
- MAKER-FLOW SUITE (lead 03:4x): unit qa-mf1129 (bin/mf1129.sh, log hm2/mf1129.log, ends MF-DONE): hm2/wf cells 01-96 on green ee84ff2f3 on vibex8, one wf.sh per part (slot ticket each, :494, WF_NORETRY, WF_NOQUIET added to wf.sh, backup .bak-1129) -> hm2/out-mf-1129. New cells 94-96 for the user's 11-27 report, on a derived part (start file vibex8 ~/agents/qa-keep/mf/derived-spline.noshape, made by qa-scratch/mf1129/mkderived.py): 94 used B-spline corners, 95 Shift-click + box select of used curves, 96 Select > Tangent connected around the used loop. Score: python3 hm2/wf/wfreg.py hm2/out-mf-1129 (each cell vs its previous run), flowstate.py for 94-96. A regression = P0 for its owner.
- 04:50 VERDICT GO (told lead; release CI 46220613074 still running on all 3, lead tags on its pass). 04:15 interim verdict: GO (user docs as baseline, speed OK, watcher GREEN ee84ff2f3, release CI 46220613074 in progress). The suite's first part (94-96) sits in the vibex8 slot queue behind 4 jobs. wf.sh now runs `nice $SL timeout 5400` (the 90 min limit no longer counts the queue). The 94-96 part started before that fix: if the old timeout kills it at 05:19, rerun 94-96.
- Maker flows 94-96 (used-curve report) PASS on ee84ff2f3 05:12 (alerted); 00-93 running in qa-mf1129.
- TICKETS verification (lead 07:50: rows marked "to verify" / "qa to rerun", oldest P0/P1 first, tick or reopen with evidence), kit /root/qa-scratch/verify1129:
  - ui-parity rows: rows2.py -> rows2.json (49 rows, 48 takes not already in a queued rerun) -> unit qa-uipver (bin/uipver.sh, :498, suites/uipver-1129, UIPVER-DONE).
  - SKT-* P0/P1 rows (11-23 sketch tools): sk23 kit moved to vibex8's slot (:499), unit qa-sk23 -> sk23/out/v1129 (log sk23/v1129.log); score with sk23/ana.py.
  - workflow-cell rows (wfrows.json, 19): cells 01-19 SCORED 08:1x on green 52bd16e2c (out-mf-1129, 0 regressions; pixel counts by verify1129/colc.py + inline numpy, live sheet-metal/assembly cells are in live/workflows-1123, the rest workflows-1122; our shots 1919x1079 vs live 992 high, panels sit lower). TICKETS d4d6dc431c + 375f8d6eb9: ticked FEEL-DIM-PICKED-SIDE-BLACK, SURFACE-LOFT-GUIDE-FAILS, UIS-MATE-PATTERN-ROW, FEEL-TAB-TO-FLIP-FOCUS, ASM-CHANGE-CONFIG-PANEL-LOOK, PS-PARTS-ROW-TOOLTIP-PITCH (stale duplicate dropped); evidence on still-open FEEL-CORNER-BREAK-VERTEX-PICK, SM-TABLE-BEND-LIT-LOOK, SM-TABLE-JOINT-LIT, SM-TABLE-CELL-EDIT, CONFIG-FILTER-HELP, DRIVEN-PATTERN-SWEEP (volume 0.075449 vs 0.0799, green 7e9cffe49 CLI `query mass_properties`). psui + core told; skasm >200k: its rows went to the lead (qa-alerts 08:19). Left in wfrows: cells 22/23/32/32v/61/68/74 (parts 2x-7x of qa-mf1129; wake.sh exits on each new part line) and SM-TABLE-SPLIT-KEPT (needs a dragged split, no kit).
  - rows with no take or cell (rows.json minus rows2/wfrows): unit qa-rs1129 (bin/rs1129.sh, log tmp/rs1129.log, RS1129-DONE): err/ver (old out kept as err/ver/out-1125; ERR-MISSING-SELECTION mi-cylplane/cv-path-face), err/c sm-* -> err/c/out/rs-1129 (ERR-SM-BEND-WORDS sm-bd-twice, ERR-SM-HEM-LONG sm-u-hm-long*, ERR-SM-FILTER-FACE sm-fl-face), fieldsel rs-1129 (FEEL-PS-BOX-DRAG-HOVER), manipnav rs-1129 (FEEL-TRANSFORM-TRIAD-LOOK, MANIP-DRAG-DEAD-ZONE), mcinfer rs-1129 (FEEL-MC-*); each kit holds one vibex8 slot ticket (holder file ~/tmp/qa/rs1129.held). Score tools: err/r5/score.py, err/ver tbar.py/col.py/sum.py, feel1122/*/cmp.py (archive 11-24 lines). Hobbyist-flow rows (380-412: FLOW-*, MESH-UP-TO-FACE, MISTAKES-ROWS, MOVE-FACE-RING-POS) come from out-mf-1129 cells 5x-9x.
  - SPEED-VALVE-CONFIG (core): timer qa-valve-ab 11-30 02:30 (bin/valve-ab.sh, release 0.4.74 vs 0.4.75/cand, 7 alternating runs) -> speed/valve-ab-1130.txt.
  - spd15 r5 recorded nothing: qa-spd15d (11:06) shows why: one 5-rep scenario holds 315 s of waits, the app's 180 s ui-script watchdog kills it (LoRA at step 88/287). gen-spd15.py now writes one scenario per rep (spd15-<doc>-r1..r5, 67-88 s waits; spd15-cmp.py pools the reps; backups .bak-1129). Speed only from release builds: ARMED qa-spd15r 11-30 02:05 = bin/spd15-rel.sh r5rel 494 0.4.75 (vibex7 window, ~/qa-rel/0.4.75/noshape, sha256 checked; scenarios vibex7 ~/agents/qa-keep/spd15/sc; skips if it can't start by 03:15). Score: bin/spd15-cmp.py speed/spd15/r5rel/out speed/spd15/labels5.json; gaps >= 100 ms and >= 2x by owner. valve-ab 02:30 queues behind it on vibex7's slot.
  - re12 scored 12/13 (CONFIG-PARAM-ADDED-TOAST filed for psui, told).
  - FEEL-DRW-WHEEL-ZOOM-SLOW (studios, P0, 11-20, ~2061): needs a quiet-window timing (02:00-04:00); not run yet.
  - Order after the runs: rows2.json (uipver) -> sk23 SKT-* (ana.py on sk23/out/v1129) -> wfrows.json (out-mf-1129) -> mf97 flows (97-99; 98k kept doc: CLI check hole axis (25,20), box 80x40x10). Tick ("qa 11-29 verified on green <sha>, <suite>") or reopen with evidence; tell owners.
- Maker chains 97-99 (lead 11-29 07:00; batches 17+18 chained: sketch, expression dims, extrude, Hole M8 clearance, Assembly Insert + Auto-size fastener, STL export; 98k edits Sketch 2/Sketch 1 dims and checks the hole follows, kept doc -> CLI check hole axis (25,20), box 80x40x10; 99 typed units + tapped M6): cells from /root/qa-scratch/mf1129/mkcells.py, unit qa-mf97 (bin/mf97.sh, :496, hm2/out-mf97-1129, log hm2/mf97.log) queued behind qa-mf1129 on the wf-vibex8 lock. A flow that breaks = P0 for its owner.
- Then: qa-skdim18 (bin/uipskdim18.sh, :488: live batch 18, 38 skdim18 takes, on main as a4110b479e), qa-skdim18b (bin/uipskdim18b.sh, :495: skdim18-circle-rims-iso/-normal once live 7aa37d32 lands), qa-hole17 (bin/uiphole17.sh, :492: live batch 17, 39 hole17/sc17 takes, a188429b21), qa-lv0774 (bin/uiplv0774.sh, :493: config-undo-switch-a/-b + 2 sc17 follow-ups once live 0774bbfc lands; re-check CONFIG-SWITCH-UNDO-STEP), qa-re12, qa-asm6, qa-dep16 (baseline on 098b9380), qa-dep16b (bin/uipdep16b.sh, :491: drag16 again once psui 238264f2 "drag16 19/35 landing" is in a green), qa-ps3eb, qa-ps289 (start on a green with 97cae1ea81). Score each when done and file by owner. qa-spd15r started 02:05 (bin/spd15-cmp.py speed/spd15/r5/out speed/spd15/labels5.json). Watcher wake.sh lists them all.

## RESUME 11-26 02:0x (account move; read this first)
Units are local systemd units (`systemctl is-active <u>`; logs under /root/qa-scratch). Each needs a report to the lead (≤5 lines) when done.
- qa-flow41 DONE 02:59 (out-flow41-1126; 87/84/85/90/92 on d0f06dafd, 93 on 349379a41) — no speed gaps: 84/85 drags settle 0.2-0.8 s (live 0.65-1.05; each drag changes 850-1730 px), dims 0.25-0.36 s; 87 rollback 0.26-0.57 s (live 0.96/1.34); 93 panel 581 ms (live 445), Add exploded 1034 (4210), Esc 407-495 (Done 976); 92 Insert panel first 82 / settled 1634 ms by gpui.present (live 317 / drawn 1706), its ✓ not measured: list_row "Part Studio 1" not shown after picking speed block (no list rows in the ui state). 90 INVALID again: doc_tab "Sub 6ed9b2" is off the tab bar (67 tabs), drags "outside the graphics area".
- qa-flow42 DONE 06:22: cell 90 settles 1244 ms (live 1305), lag 334 on gpui.present (live 280): no gap. bin/spd-present.py = spd.py on gpui.present (frame_rendered sparse: 6 lines).
- qa-agaps DONE 08:16 (green 17586491): 8/13 as live; up config-assembly (all), infento, pinslot occ, scissor-lift mates 13->17; down BOM pinslot 21->18, xdev 74->73, robot-relations 36->35 (posted -> lead, asm parked).
- qa-pub-0471 DONE 09:34: SHA256SUMS OK, user docs ALL-SAME, dock quit x5 rc 0; compat loop baseline now 0.4.71 (posted).
- qa-tr3 DONE 10:42 (green 57033e1c9): 34 gap docs better 5 / worse 0 (cf-surface-pattern 9->36, opt-loft-continuity 3->6, lora-ribs MATCH, transform-curvepattern 6->14, hunting-knife 46->48); posted + skasm told. Assembly half VOID (vibex8 build failed on stale crates/render; old binary ran).
- qa-tr4 DONE 13:45 (green f393d8ee4): scissor-lift+assembly-3 37/49, 18/22, 12/14 = skasm's claim; scissor-lift mates 17->24/41, rest unchanged; skasm + lead told. (times include slot waits: not speed.)
- SLOT RULE (lead 11-28 11:3x): no ui-parity run holds vibex8's slot more than ~90 min. qa-suites.sh ui stage = parts of <= 800 scenarios (bin/uishards-part.sh on the host, then bin/uishards-score.sh; bak qa-suites.sh.bak-1128); every rerun job calls bin/uipparts.sh <G> <display> <name> <suite dir> <takes> (parts of UIP_PART=40, one uip.lock + slot ticket each, compare at the end into <suite>/uip.log). New rerun scripts: copy uipdep11.sh.
- LOCKS (11-26 10:56): ui-parity reruns (uipff, uipps2, uiplt, uipnew, uipnew4) and tr4 take /root/qa-scratch/uip.lock, not suites.lock (qa-suites' nightly 1126-0006 holds that since 05:50: suites-rest, 16/27 assemblies at 10:55). They still share the vibex8 slot.
- qa-uip5 DONE 04:03: live's 5 Plane retakes on green 349379a41: 5/5, 19/19 states (posted to qa-alerts).
- qa-uipps DONE 04:40 (green 75529cfe8): 18/22 (before 1/22); left gusset x2 (step 3 title error), sketch-entity-copy-paste (step 10 row), sketch-fully-defined (step 13 focus): qa-alerts -> psui.
- qa-uipps2 DONE 11:16 (green f393d8ee4): 20/22, 276/301; psui's 15 all match; gusset x2 left (step 3 title error). psui told.
- qa-uiplt DONE 11:47: update-linked-document matches; asm-menu-export: Parasolid Version live 38.1 vs ours 25.0 -> TICKETS P2 EXPORT-PARASOLID-VERSION-DEFAULT, owner psui (lead 11-26 12:2x).
- qa-flow43 DONE 11:1x: 86/88 no target errors (green 4039c107a); 70 (bc0fc23b8): Join gone, no Units in dialog state, Hole rows "Ø 5 mm THRU"/field Diameter not found. psui told.
- qa-uipnew DONE 12:24 (green f393d8ee4): 12/34, 221/319. TICKETS section "qa 11-26 12:3x": FILLET-R12-BLOCK-OVERFLOW (core P1), psui x5, skasm x4; fillet/chamfer/hole defaults = live's take state (remembered seeds asked of live). bin/uipsteps.py <repo> <outdir> names: every differing step.
- qa-uipnew4 DONE 13:59 (green 8308d3410): 1/12 scored, 8/12 with 1-px click tolerance; TICKETS "qa 11-26 14:0x" (skasm x3) + SKETCH-CLICK-ONE-PIXEL (live runner 1 px off; not psui's view).
- FULL SCORING DONE 20:43 (suites/1126-1417-111a6633, 111a6633, live's refilled corpus): index 91.0 (11-25 90.1); SCORE.md row replaced (15edd2294), per-area before/after in qa-alerts. Watch list: the 5 morning scenarios match; cov2 Fillet 3 not worse; speed not compared (LOADED, peak 19): genesis-trunk-hanger speed for the 02:00-04:00 window. Worse: prize-wheel-tim 8/8 -> 6/8: live's refs row; live re-captured 21:10, still 6/8 = translator ignores a BODY row's plane: TICKETS PARITY-REF-BODY-MATE-CONNECTOR, re-owned to skasm (8742ccbcc, queued): qa-pwtchk DONE 11-27 05:12: prize-wheel-tim 8/8, ticket VERIFIED, skasm + live told.
- WORKTREES: qa-suite = the suite loop's only; reruns (uip*, flow*) use /root/projects/noshape-wt/qa-uip (11-26 15:2x; they had re-checked-out qa-suite under the suite's rb.sh syncs).
- qa-uipr12 DONE 01:16 11-27 (4dd73153a): 3/3, 46/46: FILLET-R12-BLOCK-OVERFLOW verified (core, live told); with uiprem all 9 of live's remembered seeds now match.
- qa-uippsq DONE 18:12 (4dd73153a): psui's 6 verified (69/71), TICKETS 448edf1d2, psui told. qa-uipext DONE 11-27 04:21: s17/s18 2/2, 37/37, EXTRUDE-OPEN-SKETCH-FOCUS fully verified, psui told.
- **v0.4.72 compat (16:2x)**: 8fe0407e5 GO (= b7fc6e4a), a2961e2c0 HOLD (= 4dd73153: c2-duct-multipart Split 2/Mirror 1, TICKETS SPLIT-NUMBERING-DUCT-MIRROR, core told 19:2x). Posted to qa-alerts.
- DUCT VERIFIED 21:2x (qa-ductchk, e6bed076: c2-duct-multipart SAME vs 0.4.71; v0.4.72 HOLD lifted, qa-alerts). Impeller (qa-impchk): 27.4 s vs 0.4.71 20.3 s (was 35.5), under 2x. Hem Transform 1 VERIFIED 22:04 on green 904574b6 (core 662228ffc; qa-hemchk): compat has only the standing diffs, GO posted.
- DEPTH BATCHES: psui replays the 61 depth takes (batches 1+2, d02aa4898/9b9058e66) on vibe2 (lead order 22:1x) and sends the results; psui's 61 include the 5 mistakes: qa-uipdep / qa-uipdep2 STOPPED (22:3x), wait for psui's results.
- DONE 23:10 RUNNER-UNLABELLED-FIELD-INDEX verified (psui told). **qa-flow46** (bin/flow46.sh, hm2/out-flow46-1126, "FLOW46-DONE", vibex7): flow 70 on green c444ac1d5 to verify psui bc7242508 (RUNNER-UNLABELLED-FIELD-INDEX: {"field":"","index":0} = the Hole diameter box): expect Ø 5 typed and the 'Ø 5 mm ↧ 12 mm' row made.
- (stopped) **qa-uipdep2** (bin/uipdep2.sh, :497, suites/uipdep2-1126 "UIPDEP2-DONE"): live 6d39ccc50 depth batch 2, 34 takes (Hole x9, Shell x4, Mirror x4, Linear x3, Circular x4, Boolean x3; fillet-tangent-chain, fillet-/chamfer-tangent-propagation-off retakes; mistake-hole-tapped-blind-5-inconsistent, mistake-hole-counterbore-diameter-5, mistake-linear-pattern-feature-boss-no-reapply, mistake-linear-pattern-remove-own-part, the last two ending on a hover over the error row = live's error text). All opened on dialog defaults. Live's findings: behaviours.md "Depth batch 2".
- v0.4.73 compat DONE 11-27 (qa-alerts 04:23 / 04:4x): c84ab0207 GO (standing diffs only); cddb15251 GO on its Linux release artifact taken while CI tests ran (bin/candcompat-early.sh, CI 45934062938 success 06:22, posted): + c2-hunting-knife HANDLE 34/20 -> 36/22 edges/vertices (live 37/25, toward live), c2-impeller Fillet 'Stevenrohr zum Halter' error text 'Adjoining edge not filleted.' -> 'Failed to fillet selections.' (live succeeds; core's). When v0.4.73 is released, restart qa-compat-loop with 0.4.73 (until then each green alerts on the impeller fillet text).
- qa-uipdep3 DONE 11-27 07:21 (scenarios 1b395a8e5): depth batch 3 14/31, 303/399 -> psui DIALOG-TAB-CLICK-KEEPS-FIELD-FOCUS, SWEEP-PART-FACE-PROFILE-ADD, MEASURE-READOUT-SKETCH-REGION, FULL-ROUND-EMPTY-FIELDS-RED, PICK-FACE-OVER-NEAR-EDGE, LOFT-PROFILE-PICK-SKETCH-REGION; core FULL-ROUND-SPLITS-PART, SWEEP-THIN-EDGE-NO-TRIM, RIB-FLIPPED-MESSAGE (P3), FACE-PATTERN-BOSS-LIVE-FAILS (P3 check).
- qa-uipdep4 DONE 11-27 08:54 (scenarios b6278e4c9): depth batch 4 11/35, 373/533 -> psui ASM-DIALOG-FLIP-TOGGLE-NAME, ASM-UI-SCRIPT-UNLABELLED-FIELDS (9 takes blocked: rerun them once fixed), ASM-INSERT-DIALOG-LIST, ASM-DIALOG-FOCUS (P3); skasm ASM-REPLICATE-ADDS-MATES, ASM-PATTERN-SECOND-DIRECTION-COUNT, ASM-PATTERN-CENTERED-ORDER (P3), ASM-MISTAKE-ERRORS (incl. a possible Replicate hang).
- 01:5x 05:00 CUT (lead 01:4x): both P0 fixes on main (core conic 3372070404, psui Windows 80642d16); lead dispatched ci.yml on main e5baa5cf60 (run 46212345530). qa-cand-e5ba (bin/cand-run.sh 0.4.74 46212345530 -> compat/cand-e5ba.log, compat/e5baa5cf.txt): artifact -> candcompat-early on vibex7. qa-cut-0450 re-made: bin/cut-run-verdict.sh 46212345530 e5baa5cf (waits <= 40 min for the run, then cut-verdict.sh with CUT_G=e5baa5cf: GO only if that run succeeded on 3 platforms). qa-cut-0415 = interim on the green.
- 01:5x ARMED psui reruns: qa-ps3eb (bin/uipps3eb.sh, suites/uipps3eb-1129, :497; subject of psui's tickets commit bdab6326da = land 3eb2766e): view-cube x3, sketch-shift-mod-click, esc-ps-face-and-row, 4 fl-folder-* + fl-suppress-two-selected, config-suppression-list -> close the rows ticked 'qa to rerun'. qa-ps289 (bin/uipps289.sh, :499; subject 'psui: handoff (3eb2766e landed; follow-ups queued; batch 16 next)' = land 28930f37): MEASURE-SKETCH-READOUT-WITH-PLANE (sketch-key-l-twice, esc-sketch-click-empty), SKETCH-USED-RELATED-ROW-HIGHLIGHT (sketch-hover-used-states), SKETCH-TEXT-GEOMETRY-STATE (sketch-hover-text-states), SECTION-VIEW-PROMPT-TOAST (section-view-exclude-part, -include-tab-part).
- 00:2x ARMED (live 00:2x): qa-asm6 (bin/uipasm6.sh, suites/uipasm6-1129, 'UIPASM6-DONE', :495): live 04820eba, the 6 UIP-ASM-TAKES-BEFORE-PAGE-READ retakes (pending instance listed); asm-standard-content-edit-instance: live's default Standard content item is now Hex head bolt grade A & B M12x1.75 x 100 (11-09: Countersunk Bolt #10-24), ours inserts the Countersunk Bolt: file psui if it differs. Close UIP-ASM-TAKES-BEFORE-PAGE-READ if they match. qa-dep16 (bin/uipdep16.sh, suites/uipdep16-1129, 'UIPDEP16-DONE', :490): live c220d994 depth batch 16, 35 drag16-* takes, held + released states (drag hold/release); notes behaviours.md 'Depth batch 16'; Transform and box-select drags use lane 4 pixels. qa-re12's retakes are on main as 6b6090bf (same subject, waits for green).
- 23:1x qa-spd15p DONE 22:48 (probe, reps 1, d3e31abd8): no gaps (bin/spd15-cmp.py <out> <labels>: medians vs live/speed-1128/table.md; hover's idle minus its hold). gen-spd15.py LoRA: no folder expanders (runner gap UIP-FOLDER-EXPANDER-TARGET), part 'Part 1' in ours' copy, no rollback pair (end row off view after rolling to Right). ARMED timer qa-spd15r 02:05 (5 reps, speed/spd15/r5, labels speed/spd15/labels5.json): compare with spd15-cmp.py, file gaps by owner, report.
- 23:0x core: conic-round fix on main as 3372070404 (22:00); its blade tests passed on 3 platforms in dispatch 46194658610 (core-cidbg-1128 branch, not main). Main's 21:22 run predates it; 00:2x is the first full main run with it: the 04:15 verdict reads that run (cut-must.txt carries the fix by subject). psui 562fa48a still not on main at 23:0x.
- 22:5x qa-a6ff SCORED (d9e8fcd5b6, TICKETS 'qa 11-28 22:4x'): psui's 6 FL rows + ASM-INSERT-PENDING-INSTANCE-LISTED verified, 4 new psui rows, live asked to retake 6 REST-read asm takes (UIP-ASM-TAKES-BEFORE-PAGE-READ: replay them when on green). ARMED qa-spd15p again (probe, reps 1, display 494; the 20:00 remote run never started): when done check failing steps, then the 5-rep run in a quiet window. Watcher: qa-cand-e5ba qa-re12 qa-asm6 qa-dep16 qa-ps3eb qa-ps289 qa-spd15r qa-cut-0415 qa-compat-loop.
- 22:3x qa-dep13 SCORED (998ba24f39, TICKETS 'qa 11-28 22:2x': psui 5, skasm 4, lead 1; owners + lead told). qa-re12 waits for live e3bb1c47 on green (not on main at 22:3x); qa-a6ff on part 2. 04:15 verdict: core 36f8c39e and psui 562fa48a were not on main at 22:3x; main ci.yml d3e31abd8 in progress (d50fa66e7 failed).
- 21:48 SNAP-HOOK-FILLET6-SLOWER VERIFIED on green d3e31abd8 (A/B x1.01, wall 1.26 -> 1.20 s; row closed, core + lead told). qa-dep13 DONE 20:23 (52/71, 838/918; UNSCORED: score with uipsteps, skip the 5 view-wheel-* until run.py has wheel). NEXT (lead 21:5x): qa-re12, dep13, a6ff (psui), 04:15 verdict needs main 3-platform green after core 36f8c39e + psui 941a39d5 land.
- 20:4x ARMED qa-re12 (bin/uipre12.sh, suites/uipre12-1128, "UIPRE12-DONE", :496): live e3bb1c47, 13 config + sketch-dim retakes with recorder .12 (field Configure menu read; sketch kept under Create variable; dialog-number-rclick-menu list null = live opens no menu without a configuration).
- 20:3x qa-cfg DONE: START-LARGE + CONFIGURED-SUPPRESSION-TABLE verified, CONFIG-SUPPRESSION-COLUMN-UNSUPPRESSED (psui) filed. CI check reads --branch main (lead: 29a7715e9 was core's debug branch; main last finished 15:22 98fb312e2, conic-round mac/win).
- NOW (lead 11-28 20:0x): re-time cf-snap-hook when its fix is green (core named cf865524; on main as 200e6889ab, not in green d50fa66e7 at 20:2x; qa-snapab armed on its subject); compat loop + batch reruns toward the 05:00 cut. 20:1x: timers qa-cut-0415 / qa-cut-0450 ARMED (they had never been made: qa-timers-back failed 11-23); cut-verdict.sh now prefixes "CI NOT 3-PLATFORM GREEN on <sha>" unless that sha's own ci.yml run succeeded (last green run 92b82e65c 02:45; see the 20:3x line); cut-must.txt carries the snap-hook fix by subject. 20:2x reruns scored: TICKETS "qa 11-28 20:2x" (skasm x3, psui x5, live x1; psui's 10:5x rows verified, ASM-FASTEN-SPLINE-FACE-ORIENTATION still differs, note on its row).
- NEXT (11-28 04:3x, lead): v0.4.74 tagged at 92b82e65cb (CI 46099626991 success 04:31; release.yml 46107926793, ~2.5 h). (1) DONE 08:25: v0.4.74 published check OK (SHA256SUMS OK, userdocs ALL-SAME vs candidate, quit x5 rc 0), compat loop baseline 0.4.74 (compat/loop-0474.out); candidate dirs removed on vibex7 and here. (2) DONE 10:40: qa-used2 (live a109c28296 on green 641abf5d1): 2/25, 1586/1790 (sketch-used 1519/1711 NOSKETCH); TICKETS 6c585242b0 "qa 11-28 10:5x" (skasm 2 P2, psui 2 P2 + 3 P3, live 2 P3; closed SKETCH-USED-CURVES-NOT-SELECTABLE, EXTRUDE-PRESELECTED-SKETCH-FILLS-HOLE, SKETCH-INFERENCE-TANGENT..., UIP-USED-SKETCH-READS-SKETCH-1); owners told. live 11:0x: region owner "Sketch" is the recorder's fallback (ours' "Sketch 1" right; read those 133 states as matching until live's next retakes); the two stray-toast takes are retaken, landing with batch 12: re-score them then. (3) DONE 11:22 qa-varren (live 3b006d79 on c2650a9a1): 0/2, 20/34; TICKETS eca9b717bf "qa 11-28 11:3x" (psui P2 VAR-RENAME-UPDATE-ALL-REFERENCES; live P3 CONFIG-SUPPRESSION-LIST-START-LARGE, UIP-CONFIGURED-SUPPRESSION-TABLE); psui/live told 13:2x. (3b) DONE 13:2x qa-7br on 41fa25b80: 1/9, 110/156; TICKETS d17f9f0135 "qa 11-28 13:1x" (psui P2 ASM-INSERT-PENDING-INSTANCE-LISTED, skasm P2 ASM-SLIDER-FILLET-FACE-ORIENTATION), owners told. Was: qa-7br (bin/uip7br.sh, suites/uip7br-1128, "UIP7BR-DONE"): live e1a46d4d, the 9 remaining batch-7b retakes (with qa-used2's 5 = all 14; score vs uipdep7b-1127 0/13, re-check the 7b rows in TICKETS "qa 11-27 22:4x"). qa-dep11 (bin/uipdep11.sh, suites/uipdep11-1128, "UIPDEP11-DONE"): live e972e95e depth batch 11, the feature list, 45 takes; live behaviour to hold ours to (tests/ui-parity README "batch 11"): Delete shows no dialog (dependents just fail), deleting a folder deletes its features, a feature dragged above what it uses fails, duplicate names allowed, double-click on a rolled-back feature opens nothing. File rows by owner (feature list = psui). DONE 13:5x qa-dep11 on 41fa25b80: 23/45, 357/492; TICKETS 11e681c5a2 "qa 11-28 13:5x" (psui 4 P2 + 2 P3 feature-list rows, core P2 FL-EDIT-PAST-DEPTH-FILLET-ERRORS), told. (3c) DONE 13:3x resave (resave-1128): britatap fresh save builds Fillet 1 Ok, Part 1 12/21/11 = core: ALERT DROPPED (qa-alerts). All 127 corpus docs re-saved, 20 differ (resave-1128/changed.txt, corpcmp.txt); install of those 20 into vibex7 ~/qa/corpus (old + -wal/-shm -> ~/qa/corpus-old-1128) DONE 14:40 (unit qa-corpinst): 20 fresh copies in vibex7 ~/qa/corpus, old ones (57 files) in ~/qa/corpus-old-1128; lead told. The 14:40 britatap ALERT on 70d305aa was the old copy; CHECK the next green's compat run has no britatap alert. Core told of 3 features worse in fresh copies (mutualtrim Ruled surface 3, singularities 2 Thickens, pipe Boundary surface - Top). Worktree qa-resave + vibex8 build removed. (4) DONE 14:48 qa-re8910 on green 41fa25b8 (08:40): 121/148, 1816/1956 (were 60/148: batch 8 20/44, 9 20/49, 10 20/55). That green predates psui's export seed 4ee0dc838c and Section view 3a9f10842e, so the 27 non-matching takes rerun on green f132d1864 as qa-re8910b (bin/uipre8910b.sh, suites/uipre8910b-1128, "UIPRE8910B-DONE", 14:50). Then score: close/re-file the open rows in TICKETS "qa 11-27 23:2x" / "qa 11-28 00:0x" / "qa 11-28 03:2x" (EXPORT-N-PARTS-DIALOG, SECTION-VIEW-EDGE-PIXEL-SIDE, ASM-MASS-PROPERTIES-BUTTON (lead), RECORDER-NAME-FIELD-KIND). On 41fa25b8, new: 10 config takes s12/s16 ours leaves a "Configure" context menu open (live none); config-blocks-switch-unconfigured s3 undo live true / ours false; mistake-var-undefined-sketch-dim s9 ours' sketch still in Dimension (live closed); 4 vs-* takes s1 are live's stale "Where used" (psui's note: NOKEYS=document); var-rename-used-variable / config-suppression-list wait on qa-ps785 / qa-cfg. (5) ARMED 12:0x qa-ps785 (bin/uipps785.sh, suites/uipps785-1128, "UIPPS785-DONE"): psui QUEUED 78597aed (five 10:5x psui rows + VAR-RENAME-UPDATE-ALL-REFERENCES), reruns qa-used2's 25 + qa-varren's 2 takes on the green that has it; close fixed rows. psui's scoring notes: vs-ps-variable-table-after-edit s1 live "Where used" is stale pre-take state (live retake if it matters); sketch-used-ctrl-multiselect s82 live Ctrl+click hit a used POINT (46.97, 37.59), ours an arc: menu rows differ by geometry, not menu logic. (6) ARMED 12:4x qa-dep12 (bin/uipdep12.sh, suites/uipdep12-1128, "UIPDEP12-DONE"): live QUEUED f279ae8c depth batch 12 (sketch hover x state, 14 takes + qa's 2 retakes sketch-used-select-equal-circle / -submenu-box: re-score UIP-STRAY-IMPORT-TOAST). Recorder 2026-11-28.8 fixes UIP-REGION-OWNER-SKETCH (a sketch still in edit stays "Sketch"). GLYPH-CLICK WINDOW (live/lead 12:4x): Show constraints is account-wide, saved only on sketch OK; takes recorded 10:00-12:02 UTC 11-28 may have lost clicks to constraint glyphs (missing lines). In batch 12 that is 12 of 16 (sketch-hover-circle/spline/dimension/used/text-states, -over-a/b/c/d, -glyph-states, -construction-states, -defined); all others 12:25+ and no take on main is in the window (batch 11 ends 07:23). live 13:3x: its entity checker finds every sketch entity their steps draw in all 12 (no lost clicks): score them normally; retake requests only if a shot looks wrong. live's P3s CONFIG-SUPPRESSION-LIST-START-LARGE / UIP-CONFIGURED-SUPPRESSION-TABLE queued after its batch 13. (7) ARMED 14:1x qa-dep13 (bin/uipdep13.sh, suites/uipdep13-1128, "UIPDEP13-DONE", display :490): live 510ce73fc3 depth batch 13, keyboard and view, 71 takes (esc-*, space-*, sketch-*key*, ps-*, view-*, view-cube-*; findings in tests/ui-parity README). The 5 view-wheel-* takes use the new `wheel` step our runner lacks (psui told by live): score them once run.py has it, don't file them. live's P3s: UIP-CONFIGURED-SUPPRESSION-TABLE fixed in recorder .10 (close it after re-scoring the retake); CONFIG-SUPPRESSION-LIST-START-LARGE retaken from Small; the old take clicked the cell's middle, which doesn't toggle in live, so Extrude 2 was never suppressed (recorder .11 clicks the box). Both answered by live's retake cce8d54902 (recorder .11): ARMED 14:2x qa-cfg (bin/uipcfg.sh, suites/uipcfg-1128, "UIPCFG-DONE", display :496). Expected in live: start Small; s6+ configuration list, columns ["Extrude 2 › Unsuppressed"], values [[true],[true]]; s8 Large's box -> [[true],[false]]; s10 picks Large -> Extrude 2 suppressed, parts ["Part 1"]. Score; close both rows if ours matches, else re-file to psui.
(8) ARMED 15:0x qa-a6ff (bin/uipa6ff.sh, suites/uipa6ff-1128, "UIPA6FF-DONE", display :495): psui QUEUED a6ff91f6: the FL rows of "qa 11-28 13:5x" (folder selected alone after Enter, default name too; Suppress/Unsuppress clear the selection; suppressed / rolled-back rows open nothing on double-click; an emptied rename is an undo step; a suppressed or reordered used sketch shows) and ASM-INSERT-PENDING-INSTANCE-LISTED (instance listed from the row click, ✕ bubble reported). Reruns the 45 fl-* takes, batch 7b's 14 and asm-standard-content-edit-instance (its 11-09 REST take may differ at s1-4 now: if so ask live for a retake). Close the fixed rows, tell psui.
(9) DONE 17:3x cut HOLD 16:45 (cf-snap-hook): A/B confirmed x1.25, Fillet 6 152 -> 493 ms; window 807a9ee5..5dc8c21f, likely core 1d0bf5a61f; TICKETS P0 SNAP-HOOK-FILLET6-SLOWER (5a1cb0b023), core + lead told. core confirmed 1d0bf5a61f; fix 9add67d687 = cf865524 on main (Fillet 6 430 -> ~105 ms): ARMED 17:5x qa-snapab (bin/snapfix-wait.sh: green with it -> snaphook-ab.sh, speed/snaphook-ab-1128.txt "SNAPAB-DONE"); close the row if back near 0.4.74, tell core + lead. 17:00 cut skipped (CI red macOS/Windows); next 05:00, verdict ~04:15 on a 3-platform-green build.
(10) 19:1x live's depth batch 15 = live's speed bar for maker actions (behaviours "Depth batch 15", live/speed-1128: medians of 5, first/settle ms on maker-plate, spline-parts, LoRA). Ours: bin/gen-spd15.py <dir> <reps> [lora file] writes spd15-<doc> scenarios (+ labels.json: step -> action) for the timing mode (NOSHAPE_UI_TIMING=1: frame = first, idle = settle); bin/spd15-run.sh <tag> <display> <scenarios> runs them on vibex8 (scenarios in ~/agents/qa-keep/spd15/sc, starts.json symlinked; LoRA = the models suite's saved copy, checkpointed, in ~/agents/qa-keep/spd15). PROBE (reps 1, unit qa-spd15p, speed/spd15/probe) queued under uip.lock: fix failing steps (LoRA folders/dimension label, rollback targets), then the 5-rep run, ideally in a quiet window; compare per action to live's settle, gaps = >= 100 ms and >= 2x (file by owner: psui UI, core regen). Not covered yet: Part Studio tab open (needs a second tab in the start).
Watcher: wake.sh (qa-a6ff qa-re12 qa-compat-loop). 20:0x: qa-spd15p STOPPED locally (it held uip.lock while waiting ~90 min for vibex8's slot behind the suite's assemblies, blocking cfg/dep13/a6ff); its remote run still goes when it gets the slot: rsync vibex8 ~/tmp/qa/spd15-probe/ to speed/spd15/probe/out and check the steps; re-arm spd15-run.sh after a6ff.
- qa-uipfix4 DONE 16:41 (green 4f26f7225): batch 4 21/35 (was 11/35). ASM-UI-SCRIPT-UNLABELLED-FIELDS verified; ASM-DIALOG-FOCUS verified but replicate-features-nothing s5; new P1 ASM-PATTERN-FLIP-STALL (psui: 4 pattern takes stall 180 s after the Opposite direction click); still open: ASM-MATE-ROTATION-SIGN (transposed), ASM-MISTAKE-ERRORS, ASM-PATTERN-CENTERED-ORDER (skasm), ASM-INSERT-DIALOG-LIST (psui).
- qa-uipdep5 DONE 11-27 15:54 (green 224b799e9, suites/uipdep5-1127): 12/46 match, 330/528 states. Tickets: DRW-VPROPS-CLEARS-SELECTION (10), DRW-DIMENSION-PALETTE (9), DRW-REVISION-TABLE-TOOL (2) (studios; lead), DRW-INSERT-VIEW-START-TAB (4, live), DRW-EXPORT-DEFAULTS (3, psui), PART-MENU-RELEASE-ROWS (2, psui; lead), line-on-line-mid 4/5 -> SKETCH-LINE-ON-LINE-INFERENCE (skasm).
- qa-uipdep6 DONE 17:29, scored 17:5x: 25/71, 35/71 with GTOL=0.6 (1-px click offset still there: live 19.84 vs ours 20.12 on (20,0)); TICKETS "qa 11-27 17:5x" (21 rows: skasm 13 P2 + 5 P3, psui P3 MEASURE-PERP-LINES-ANGLE-NAME), both told. Tools bin/d6sel.py <out> <take> (per-step tool/entities/selection/focus/message), bin/d6show.py <out> <take> <step> [keys].
- qa-uipdep7 DONE 22:59 on green cdd098233: 18/33, 165/210. FILED 23:0x (TICKETS 5e91031091 "qa 11-27 23:0x"): skasm P2 ASM-MC-FRAME-ON-CURVED-FACES + P3 ASM-MATE-ERROR-ROW; lead P3 ASM-FACE-MENU-EXTRA-ROWS; live P3 ASM-MC-SPLINE-FACE-ORIGIN-ENTITY (to confirm). skasm + live told.
- qa-uipdep7b ARMED 18:5x (matches the subject "a STEP imported straight into an assembly" (cdd098233), not "depth batch 7b"; live: batch 7b ec83a595, 13 asm-import-step-* / mistake-asm-import-step-* takes: tab bar + › Import… uip-blend-block.step from the assembly tab (pick_files), Insert › Current document, mates/MC/hover/select on its B-spline and fillet faces; behaviours "Depth batch 7b"): bin/uipdep7b.sh, same shape, :497 -> suites/uipdep7b-1127. uipdep7.sh skips "depth batch 7b" subjects. If run.py lacks pick_files or the import-toast wait, that is a runner gap (live), not a product row.
- qa-uipdep7b DONE 22:36 on green cdd098233: 0/13, 85/216. FILED 22:5x (TICKETS 4927fa0759 "qa 11-27 22:4x"): 3 rows live (recorder reads Insert as a feature dialog, toast timing, live's placement varies), 2 rows lead/asm (ASM-INSERT-CANCEL, ASM-INSERT-ROW-ADDS-INSTANCE); live told. Re-run after live retakes.
- qa-uipdep8 DONE 23:17 on green 5128614a4: 20/44, 224/380. FILED 23:2x (TICKETS 2d235a33de "qa 11-27 23:2x"): psui 5 P2 + 3 P3 (told); lead/asm P2 ASM-MASS-PROPERTIES-BUTTON; live P2 EXPORT-REMEMBERED-START NOT YET TOLD (live >200k at 23:2x: tell it next turn, with batch 7 ASM-MC-SPLINE-FACE-ORIGIN-ENTITY already sent).
- qa-uipdep9(b) DONE 23:59 on green b497dda05: 20/49, 398/538. FILED 00:0x (TICKETS 73c1c85edd "qa 11-28 00:0x"), all psui (told): PART-DATA-STATE (ours has no part_data: re-score when psui adds it), APPEARANCE-EDITOR, APPEARANCES-PANEL-TABS, HIDE-CLEARS-SELECTION, PROPERTIES-DIALOG-FIELDS, 2 P3. RULE: never git checkout qa-uip while a uip job runs; score with uipsteps.py against /root/projects/noshape-wt/qa (pulled main).
- 05:00 CUT: 00:17 CI run 46089118822 on e681b9aae (00:41) has bool c69b38e3 + ccf1a1ed4d and core d123a5b6 (= the queued 96280303, pulleys); qa-cand-bool done (covered). qa-cand-0017 (candcompat-early.sh, vibex7) runs compat vs 0.4.73 once the Linux artifact is up -> qa-scratch/compat/e681b9aa.txt; then speedtab.py on it; verdict to the lead by ~04:15 (11-18 bar: >=20 % AND >=100 ms, A/B median of 5; open P0s standoffs, nuts, helical, gamma, wire-clip, valve-config, pulleys, impeller).
- qa-uipdep10 ARMED 23:4x for live 6ca15328 "depth batch 10" (parametric making, 55 takes var-*/vs-*/config-*; config_data adds state.variables/configurations: if ours lacks them entirely = psui runner gap). uipdep10.sh, :500, suites/uipdep10-1127. NOT the retakes: the 19 sketch-used retakes (recorder .7, lane 4) and 14 batch-7b retakes (toast at s5, Insert = panel) land separately: arm jobs on their subjects (copy uipused.sh / uipdep7b.sh).
- VERIFY when the sketch-used retakes run: EXTRUDE-PRESELECTED-SKETCH-FILLS-HOLE s39 (core 434c2a49 + psui SketchRegionDisplay.inner land both on green), skasm b73df15bec. SPLINE-FILLET-ASM-R2-END settled (core 00:5x): exact evVolume 28328.628 (ours 0.091 under, P2); the UI's 28329.612 is massproperties' approximate nominal (±0.08 %). New P3 MASS-PROPERTIES-VARIANCE-COMPARE (psui run.py, 87e5f5f573): TELL psui with the next batch's rows.
- EXPORT-REMEMBERED-START: live 23:5x put "remembered": {"export": {...}} in 59 takes (lands with 6ca15328). run.py remembered_settings writes "remembered" as feature_settings.json only; ours' Export prefs are config_files export_solid.json: when it lands, check run.py maps "export"; if not, psui row. Then re-run batch 8's 17 export takes.
- 17:00 cut INTERIM 11:4x (qa-alerts): e395c34ac (CI 45973342835 success, 3 platforms) vs 0.4.73 = HOLD, TICKETS be3c84c5d: BOOL-TURN-SPLIT-SLOWER (bool 5e42155d5: standoffs 1.6->10.8 s, nuts, helical), IMPELLER-BOHRUNG-SKETCH-PLANE (core 664abc017 window green 6c2c1fe9; core >200k at 11:4x, not messaged: lead has it), KNIFEHANDLE-REGEN-SLOWER (skasm 6c2c1fe94 window). bool + skasm told. Toward live, fine: parting-line 214/144, impeller 1 part. **qa-cand-next** (bin/cand-next.sh 0.4.73 2026-11-27T11:00:00Z): the next main CI run (~12:2x) Linux artifact -> candcompat-early -> final verdict, CI conclusion before 15:30: re-check the three tickets there. 12:30: the next run is CI 45998975690 on 2e8c3ea52: it has core's land (as 148a5e6ac knifehandle chamfer, e9a9db4a3 Move face renames: may fix the impeller plane) and bool's slit fill (as 6917f0c3b); psui's 8894046f3 (in land e153c601) not yet on main.
- HOSTS (lead 11-27 18:3x): vibe2 = land queue + psui builds only (no qa suites); vibex6 GONE (its ~/agents/qa-keep lost); qa suites on vibex8 via slot; nightly T2 on vibex8 at 00:30 (plan around it); speed window vibex7 02:00-04:05. suites-rest.sh exits on vibe2 (REST-SKIPPED-VIBE2 guard, bak suites-rest.sh.bak-1127); w7-nightly reads saved docs from vibex8 (restarted 18:3x). Run 1127-1056: index row 78.9 (18:16) counts asm results + exchange as 0 (stage stopped on vibe2); measured areas 90.6 (posted). Run 1127-1747-8c1284bc (started before the edit: its rest stage hits the guard) -> unit **qa-redo1747** (bin/redo1747.sh) reruns assemblies/exchange on vibex8 via rest-redo.sh after its status, posts to qa-alerts, "REDO1747-DONE" in its run.log: that run is the SCORE run. lead 11-27 17:5x: earlyoom killed land-queue psui tests twice). Run 1127-1056 assemblies stage stopped 17:5x on vibe2 (partial assemblies/exchange rows); qa-suites.sh defaults H=SH=vibex8 (bak qa-suites.sh.bak-1127v2), tabrel.sh builds on vibex8, uip-verify/uip-rerun-0461 vibex8; stale qa-w9r stopped.
- qa-uipfix3 DONE 10:09: core's FULL-ROUND-SPLITS-PART / SWEEP-THIN-EDGE-NO-TRIM VERIFIED on green 8cec2b630 (TICKETS d9d4673a0, core told, qa-alerts). Left in those takes: psui's FULL-ROUND-EMPTY-FIELDS-RED, DIALOG-TAB-CLICK-KEEPS-FIELD-FOCUS.
- v0.4.73 PUBLISHED check DONE 11-27 09:21 (qa-pub-0473, bin/pub-wait-art.sh; candidate = c84's CI 45918207178 artifact, tag 2a6e9b01b = c84 + bump): 3 SHA OK, USERDOCS ALL-SAME, quit rc0 5/5; released CLI vs 0.4.72: user/ticket/authored docs ALL-SAME, hat15 1 DIFFER (standing). compat/published-0.4.73.txt, rel-0.4.73.txt; posted. vibex7 cand dir removed. Release commit's Windows CI fail = sketch_hover flake (psui's test; lead told).
- **qa-corp** (bin/corp.sh, suites/corp-1126 "CORP-DONE"): live's sketchPlane refs: models c2-hunting-knife, motor-mount-jack, knob-kraut, prize-wheel-tim, pulley02-maxwell, mounting-plate-giana (debug, corp-remote.sh, NOSHAPE_PARITY_ONLY) + asm scissor-lift (studios b582441a, 56d3a6c4, 0c2c42e0, b7e3814f, 9cbb0e81, fed22dc8), xdev-subs (3406573c), suspension (995636a3) via agaps-now.sh (now on qa-uip). Compare with suite 1126-0006 / agaps4-1126; report to live. MODELS DONE (21:1x, live told): 4 match to the end, c2-hunting-knife 48/52 unchanged, prize-wheel-tim 6/8 (above). ASM DONE 00:23 (live told): scissor-lift 213/239, 27/41, 63/87 (agaps4: 209, 24, 64); +assembly-3 and xdev-subs unchanged; new b58244 Board 'Select a sketch plane.' (live: a plain FACE ref; it cascades from b58244's first error Move face 6, which core a5e0075bb fixed after 4dd73153a: qa-tr5's run on c211b1f85 (with a5e0075bb) still has Board failing; first difference b58244 Plane 1 face KZGB missing: TICKETS SCISSOR-B58244-PLANE1-FACE (core; core ended its turn at 161k for compaction, so not messaged: the lead routes it via qa-alerts); qa-sl stopped as redundant), Plane 7, 9cbb0e Chamfer 11 / Move face 7, fed22d Extrude 32/35. asm-suspension exit 127 (binary gone): qa-susp rerun DONE 11-27 06:26 (f186b3200): 28/28, 8/8, 21/21 = baseline; live told.
- Reruns check out qa-uip before taking uip.lock: two triggered on one green collide on index.lock (uipr12 failed 15:13, restarted 16:11).
- qa-flow44 DONE 16:32 (green 4dd73153a): 70's Import dialog Units = Millimeter as live (psui 7f8c81751 verified; tell psui with uippsq's result); Hole rows / field Diameter were flow-script targets (psui 19:4x: THRU is the account's remembered seed; live's diameter box has no label): hm2/wf/70 now targets 'Ø 6.35 mm ↧ 12 mm' / 'Ø 5 mm ↧ 12 mm' and {field:'',index:0} (backup tmp/70-dl-bracket-dialogs.json.bak-1126); qa-flow45 DONE 19:39 (d3abfe79c): 6.35 row found; {field:'',index:0} -> 'field:#0 is not shown' (TICKETS RUNNER-UNLABELLED-FIELD-INDEX, psui at >200k: not messaged; tell it when under).
- qa-uipgt DONE 11-27 04:31: GD&T 2/2 match (studios' DRW-DIMS-GDT-VALUE verified); off-midpoint 1/3/12 mm differ -> SKETCH-LINE-ON-LINE-INFERENCE (skasm).
- qa-uipcv2 DONE 11-27 04:53: coverage batch 2 0/3, 21/34 -> SKETCH-CHAMFER-KEEPS-CORNER-POINT, ASM-DISPLAY-STATE-CREATE, ASM-PART-STUDIO-IN-CONTEXT-ORIGIN (skasm).
- **qa-uipdep** (bin/uipdep.sh, suites/uipdep-1126 "UIPDEP-DONE", :496; trigger live eb0208b5f depth batch 1): 27 takes (Extrude x12, Revolve x5, Fillet x6, Chamfer x3, mistake-extrude-remove-flipped-out; behaviours "Depth batch 1"). Live notes: these open on defaults (reset before each); OLDER fillet/chamfer/extrude takes may open on options an earlier take committed: check the open step before filing a diff. Extrude Remove from a part face flips into the part by itself. Batch 2 (Hole, Shell, Mirror, patterns, Boolean) coming.
- **qa-hemchk** (bin/hemchk.sh, tmp/hemchk.log "HEMCHK-DONE"): core da23f3dc4 TRANSFORM-TRANSLATE-DISTANCE (c2-sm-hem-plus, cf-sheet-metal-hem Transform 1 Error since ~17:4x greens): reads the compat check of the first green with it; expect no DIFF. Core told 19:2x of SPLIT-NUMBERING-DUCT-MIRROR (still on 6a4f94f2) + IMPELLER-LOFT-REGEN-TIME.
- **qa-ductchk / qa-impchk** (bin/cmpchk.sh <marker> <doc regex>, tmp/ductchk.log, tmp/impchk.log, "CMPCHK-DONE"): core 7774546b0 'Split keeps v0.4.71's part ids' (expect c2-duct-multipart no DIFF -> v0.4.72 HOLD lifted) and 606890913 'c2-impeller-loft regenerates faster' (expect ~0.4.71's time; Move face 2 Ok stays a DIFF). Mark TICKETS SPLIT-NUMBERING-DUCT-MIRROR / IMPELLER-LOFT-REGEN-TIME verified, post to qa-alerts.
- qa-tr5 DONE 03:22 11-27 (c211b1f85; skasm told): fddd23 0 differences, bdddaf 1 (Fillet 1); +assembly-3 38/49, 24/24, 13/14; whole 213/239, 27/41, 63/87. (old:) **qa-tr5** (bin/tr5.sh, tmp/tr5.log "TR5-DONE", suites/agaps5-1126): skasm ac4efa6a1 (parity_assemblies reads imports/): rerun asm-scissor-lift + scissor-lift+assembly-3; skasm expects fddd23 0 differences, bdddaf 1, whole scissor-lift 209/239 placements, 24/41 mates, 64/87 BOM. Report to skasm.
- qa-uiplof DONE 03:45 11-27 (scenarios 6a4f94f2d, app dd94b4279): 13/22, 205/276; loft-path, wrap, 7 view-menu, where-used, suppression takes match; 6 tickets to psui (LOFT-GUIDES-FOCUS, VIEW-PERSPECTIVE-OFF-ORTHO, PART-MENU-COPY-ROW, ASM-WHERE-USED-SELECTION, SKETCH-SPLINE-INSERT-POINT-CONSTRAINTS, SKETCH-INSERT-IMAGE-DIALOG).
- **qa-uipcall** (bin/uipcall.sh, suites/uipcall-1126 "UIPCALL-DONE", :490, uip.lock): live f59d6c1dc (M6x1 retake, behaviours line 50141 DRW-FIRST-WEEK-CALLOUTS / -TANGENT): drw-thread-callout-tapped, drw-hole-callout-{counterbore,countersink,blind-depth}, drw-dimension-diameter-tapped-hole, drw-view-tangent-edges-menu. live on green: tapped + blind match; cbore/csink 6.6/4.2 mm narrower; Esc keeps the Diameter tool; Tangent edges submenu greys no row (live greys the current, Solid). Drawings: studios parked -> lead.
- WAITING: the 18 sketch_point takes retaken with round(px) clicks (live 2ff0dfee); ours' replay still clicks fractional px (psui asked 14:4x, ui_script.rs); rerun the 18 (copy uipnew4.sh) once psui's snap lands; expect 0.01 mm. Older ~171 takes floor(px): lead's call.
- qa-uipdrw DONE 14:16 (green b7fc6e4a5): 0/5; all fail on Esc keeping the dimension tool -> TICKETS P1 DRW-ESC-ENDS-TOOL + P2 DRW-RADIAL-INSIDE-TEXT-X (lead; studios parked).
- qa-uipff DONE 11:40 (green f393d8ee4): 9/10, 60/61; Fastened ones match (driver). Real: asm-face-menu-select-other: no Select other popup in assemblies (asm parked -> lead). skasm + lead told. ASM-FIRST-WEEK results stay in this handoff (behaviours.md has no tick convention).
- qa-boolfc DONE 09:2x (green 4039c107a): all 7 hinge cases 1 part Ok; BOOL-ADD-FLUSH-CYLINDER-SHELLED-BOX verified, bool told.
- Speed harness (live speed-audit-1126) QUEUED abed04d2 06:1x; the 7 refreshed saved copies installed 06:3x on vibex6 (old ones in ~/qa-parity/saved-old-1126): parity.rs takes live's latest timing line; a gap is the median of 3 (ours + 2 fresh child processes `time_child`, each on a copy, warmed by a small block first). Proof run vibex7 load 15: six audited docs all print "a gap, the median of 3 runs" and all stay gaps. Point (3): live refreshes 7 saved copies (c2-surf-intro-*, c2-gamma-imported, c2-wire-clip-imported, c2-config-parts-screws): wait for its path, re-save into vibex6 ~/qa-parity/saved.
- qa-rim80 DONE 06:18 (green 3ef150e44): rim orange 0 px in holds; SKETCH-DRAG-FILLS-HOVER verified in TICKETS.
- qa-exb DONE 03:43 (bin/exb.sh, tmp/ex26/run.log, "EXB-DONE"; started 02:26): data exchange on live's refilled corpus (live/corpus-gaps-1125.md "Data exchange"), vibex7 ~/tmp/qa/ex26, before = main's parity.rs, after = tmp/ex26/parity.rs.after (LIVE_MESH_SHEETS on the option import / read-back rows; a mesh read back held to live's import only where live reads solids). The worktree holds main's parity.rs during "before": don't commit until EXB-DONE. Then commit parity.rs + PARITY-SUITES.md, land.sh, post before/after to the lead.
- **ASM-FIRST-WEEK** (live/qa/asm-audit-1126) 04:0x by ops (tmp/asmaud/a3.py <cli> check, mate by the hole's top edge as live): Measure, Interference,
  Replicate placement, Group drag, Change config match; TICKETS "qa 11-26 04:0x": P2 REPLICATE-INSTANCE-ORDER, P3 MEASURE-MAX-TIE. UI parts =
  asm-* takes in qa-uipasm (asm-replicate-*, asm-group-two-instances, asm-menu-change-configuration, analysis-interference,
  asm-select-two-faces-measure). Left: APPEARANCE (no Appearance in instance menus/Properties…; Part Studio colour recolours every instance) by hand.
- qa-cand0471 DONE (GO; lead 07:0x: sk211 Error->Warning intended, nothing to do) (bin/cand-0471.sh -> compat/cand-v0471.txt, "CORPUS-DONE"; started 04:05): release/v0.4.71 f262ce509 (349379a41 + psui
  72bc8ad36 as 68918d351) vs 0.4.70: GO posted 04:5x (sk211 Error->Warning intended; corpus impeller 75->89 faces, cf-surface-pattern 129->130, same volumes). Next: published check (rel-published.sh) when v0.4.71 is out.
- qa-exc DONE 05:23 (cm/ft STL rows match; landed with the exchange commit). Was: (bin/exc.sh, tmp/ex26/run.log "EXC-DONE"): duct/bottle/rings with the unit-scaled option rows (model_mesh_in). exb after: reads back 151->154/154, option imports 69->75/84, option read back 70->76/92, nothing else moved; STL-CM / STL-FT then failed on unit scale -> fixed in the worktree (parity.rs rebased on HEAD's file: 47-line diff only; exb.sh's cp had dropped skasm 0356fe4fb's lines, restored). If exc shows STL-CM/FT match: commit parity.rs + PARITY-SUITES.md ("qa: exchange suite: live's mesh sheets rule on option rows and own read-backs"), land.sh, post before/after to the lead.
- qa-uipasm DONE 06:45 (green 3ef150e44, live's Pro-plan takes): 202/213, 204 with the run.py doc-name fix (lane4-1115 names). Left: 6 subassembly menus lack "Where used…" (row 22, real -> lead), asm-face-menu-select-other (popup null; qa-uipff reruns after skasm's driver fix), asm-menu-export / asm-menu-update-linked-document were take state (live 121421f29; qa-uiplt reruns).
- Brief items 1 (v0.4.68 compat) and 2 (rescore of a9107b3a/6ca785d6d/b8b27ec6/7cc605b6/eb313326) were already done (11-24; rs-17586491 11-25): told the lead in qa-alerts 02:2x.
- Waiting, not armed: 86 DXF on psui's UIS-SELECT-ITEM-ROWS; psui fixed-to-verify rows MISTAKES-ROWS, MANIP-DRAG-DEAD-ZONE, FLOW-REGION, TAB-TO-FLIP, IMP-FACE-APPEARANCE-ROWS, TOAST-QUEUE, SKT-USE-HOVER, FEEL-CORNER-BREAK-VERTEX-PICK (next rescore run); 74 LOOK-OUTLINE-WEIGHT PARTLY and BOOL-ADD-FLUSH (iso) still failing on 23e5d26f7.
- Done this session (reported): 34 gap docs (30 same; lora-ribs 16->39/46; loft-guide 11/11->11/12, Sweep 1 area 6.175 vs live 6.351; loft-continuity and cf-surface-pattern down = translator, skasm 423d6b45); 83/71/77k/fa2 verified; speed (cold open 3.9 s vs live 36 s, drags 0.27-0.42 s vs 0.65-1.05 s) no gaps.

## IN FLIGHT 11-26 (older 11-24/11-25 entries: archive "Moved 11-26 02:3x")
- 11-26 01:01 RECHECKS on green 23e5d26f7 (flow37/flow40 done; TICKETS 093315a49, lead told): verified 83 Update… tab, 71 hole banner, 77k one chip, fa2 STEP face colours; 80r SKETCH-DRAG-FILLS-HOVER still fails (pixel-identical); 74 outline PARTLY; iso BOOL-ADD-FLUSH still fails. Speed (PERF, 91-93 on scissor3 = skasm's Assembly 3 doc, starts speed-scissor/-blk): asm cold 3.9 s (live 36 s), tab switch first frame 34 ms / screen still at ≤1.7 s (live 4.0), S50/S200 drags 0.27-0.42 s, dims 0.27-0.31 s: no gaps. Fixed cells (backups tmp/speed/bak-1126): 84/85 cut to 6 drags + 4 edits (180 s watchdog), 87 at WF_HEIGHT=1900 (run.sh Xvfb grows with H), 90 start speed-scissor4 (old scissor.noshape: Assembly 4 / Sub 6ed9b2), 92 tab:Other documents, 93 panel_row:Explode 1 -> unit qa-flow41 -> out-flow41-1126 (FLOW41-DONE).
- 11-26 01:01 RUNNING: qa-agaps (bin/agaps-now.sh, live's 13 gap-filled assemblies at green 17586491 on vibex8 -> suites/agaps-1125; compare bin/agapcmp.py; 3/13 done: xdev-subs 140->141/266 with 52 "part not in its Part Studio's parts list" (imported parts not matched), pinslot 26->30/42 occ but BOM 21->18, isaac same). qa-tr3 (bin/tr3.sh): after agaps, on the first green with skasm 423d6b45 (extraAssemblies): the 34 gap docs -> suites/gaps2-1125 and asm-scissor-lift+assembly-3 -> suites/agaps2-1125 (skasm: 37/49 occ, 18/22 mates, 12/14 BOM; expect loft-continuity 6/13, cf-surface-pattern 36/39). qa-uip5 (bin/uip5.sh): live's 5 Plane retakes (abaedadb) on the first green with them -> suites/uip5-1125.

## Running units
**Start every unit with `systemd-run --setenv=HOME=/root …`** (no HOME = gh fails).
- **qa-compat-loop**: bin/compat-loop.sh <baseline>, now **0.4.73** (moved by rel-pub-all 11-27 09:08; log compat/loop-0473.out). On every watcher green, bin/compat-check.sh runs userdocs.py
  on vibex7 (hats, dock, 47 ticket docs, 16 authored docs from ~/agents/qa-keep/compat-v0443) with the baseline's CLI against the green.
  A feature that gets worse writes compat/ALERT-<sha> and one line per feature to /tmp/lead/qa-alerts. Move the baseline by
  restarting the unit with the new version (rel-published.sh does it).
- **qa-w7-nightly**: bin/w7-nightly.sh. Sleeps to 02:00 UTC, then on vibex7 with the newest release (downloaded to vibex7
  ~/qa-rel/<v>/) runs: (1) opentime.py (hat8, hat15, hat15b, dock) and modeltime.py (84 suite docs), 3 runs, the previous release's CLI
  alternating with the current one (DECISIONS db4db21a0; the row shows the same-session sums and docs > 1.25x slower, details
  nightly/<mmdd>.json vs_prev); nightly-sum.py
  -> a row in SCORE.md "Nightly, vibex7 02:00" (pushed from the qa worktree); (2) the latency set (bin/../lat/hat/lat-priv.sh:
  hat15 / dock UI-script rounds + cold / reopen + rotate / pan / zoom, block baseline) -> nightly/lat-<mmdd>.txt; (3) the
  QUIT-ABORT-DOCK guard (qa-asm-a x5) -> nightly/quit-<mmdd>.txt. Failures and a crash append to /tmp/lead/qa-alerts. Log:
  suites/window-0200-<mmdd>.log. Skip a night: touch nightly/skip-<mmdd>. Runs alone (no slot: the window must be quiet).
- 11-22 06:57 suites/1122-0657-17157c2f (green 17157c2f, all stages vibex8 via slot, unit qa-suites): ui 2099/2230 (LOADED, peak 27); models stage running 11:5x. Unit qa-uip-rerun (bin/uip-rerun.sh <suite> tmp/uip-rerun.txt) reruns the 50 non-FS new failures + fs-open on vibex8 :481 once <suite>/status exists -> <suite>/uip-rerun.log. THEN: re-score uip with `run.py --compare-only --out <suite>/uip` (FS version now normalized: 77 FS scenarios match), suites-diff vs last run, file the still-failing ones as P0s (candidates: psui plane/sketch-entity menus 0102516b3, routing Points 88f31a8d2; asm face menu; studios drawing tab menu row 7; skasm gusset/bend titles + 4 sketch; 9 not-run), SCORE 11-22 row, lead report. Skip live-re-recorded: asm-root-menu-unfix-all(-mated), drw-custom-table-*, drw-export-formats, drw-note-format-lists, drw-table-cell-menu.
- FS VERSION (lead 11-22 11:4x, pushed 11:5x): ui-parity run.py fs_version_line(): "FeatureScript NNNN;" + std imports' version compared as <v>, except fs-open, where live reads LIVE_FS_VERSION (3132) and ours must match (a difference = studios ticket); bump LIVE_FS_VERSION when live's std moves. README "Comparison".
- **qa-suites**: bin/qa-suites-loop.sh, every 4 h: interaction suite, model suite (speed, debug) and assembly / exchange
  suites of the newest green, each through `~/bin/slot`: ui + models on **vibex7**, assemblies / exchange (suites-rest) on
  **vibex6** beside them since 11-17 04:51 (vibex7's slot was held 4 h by dx). 1117-0227-ecf8c33a's stage re-run as unit
  Results suites/<mmdd-hhmm-sha>/; host overrides QA_UI_HOST / QA_SPEED_HOST / QA_SUITES_HOST.
- **qa-cut-0415 / qa-cut-1615** timers: bin/cut-verdict.sh (cut-check.sh: newest green's compat vs the baseline) -> one GO /
  NO-GO line in /tmp/lead/qa-alerts and compat/cut-<mmdd-hhmm>.txt. Add the verdict as a "Release blockers" section in TICKETS.md.
  are listed, not blocking, in the script, but read them: a ticket doc's wrong geometry is a HOLD (11-17 f197).
- **qa-index-daily** (lead 11-20): bin/index-daily.sh "<since>": every 30 min, the first full suite run of the day (suites/<run>/index.json +
  a models score) -> one "Parity index" row in docs/parity/SCORE.md (bin/index-row.py; header order = index.json's areas), pushed, and a
  qa-alerts line. Started 07:3x with since "2026-11-20 07:30" (today's row from suite 1120-0407-81d23c9b or later).
- **qa-land-footer**: bin/land-footer.sh (land-queue footer checks).
- vibex7 user units **qa-fzloop** + **qa-fz-xvfb** (`systemctl --user` there): the GUI fuzz, ~/qa/bin/fzloop.sh :61 on
  ~/qa/rel/noshape-green (green 35baa32f since 11-17 03:34; refresh by copying a newer app to that path), seeds from ~/qa/fzseed.next,
  results ~/qa/fz*-result.txt. fzrun.sh kills the app's own `--reopen` restarts after each run. Pause: touch
  ~/tmp/qa-fz-pause-61; it also idles 01:50-04:05 every night (the window runs alone). App refreshed to green f7c318a5 11-17 10:08.

## Release checks (per release; lead cuts 05:00 / 17:00)
0r. DONE 09:32: corpus c2-loft-paths-guides + knifehandle re-saved on main 4e852218d (old copies vibex7 ~/qa/corpus-old-1122/); core: knifehandle 12 s = the now-reachable chain (Fillet 1 fails slowly, its speed queue). tablet-stand Sketch 3 alert stays open until skasm's stable naming. Recheck psui 6d72a4e3 MEASURE-PANEL-POSITION (drag by title, kept across close/reopen/restart, default bottom-right) by hand when green has it.
0. v0.4.66 DONE 08:13: rel-0.4.66.txt all SAME vs 0.4.65 (hat15 vs 0.4.43 known); relfeel 93 cells, SHOTS 0 differ. Green 0a91d98d vs 0.4.66 alerts all explained: lofts/knifehandle now Ok, workshop-split 14536.5 -> 14590.4 mm³ = live 14590.06 (core q-split-thicken1-1119), model-plus -0.015 mm³ noise, tablet-stand open (skasm).
1. Candidate: bin/rel-cand.sh <prev> <tag> (checks out nothing: check out the candidate in worktree qa-bisect first; builds
   its CLI on vibex7 through rb.sh, then userdocs vs <prev>: user docs + f197, the 4 Hole docs, tickets, authored docs) ->
   compat/cand-<tag>.txt. Reply go / no-go. A user-document regression is reverted on the branch, never shipped.
2. Published: bin/rel-published.sh <v> <candidate CLI on vibex7> -> compat/published-<v>.txt: SHA256SUMS of the Linux
   assets, CLI installed as vibex7 ~/qa-rel/<v>/noshape-cli, userdocs candidate vs released (must be ALL-SAME), qa-asm-a x5
   on the released app (vibex6, slot), then the compat baseline moved. Then bin/rel-compat.sh <prev> <v> (released CLI vs
   the previous release) -> compat/rel-<v>.txt; any user-document worse = P0 to the lead at once.
3. The app spot-check rows (archive "Release checks: the app spot-check list"): user cases + 8 interaction-feel rows in
   rotation. Round 2 (lead 11-20 01:00): rows 1-8 on green eef639d7:
   scenarios 7/8, 63/67 (suites/1120-0059-green-spot1r2): sketch-dimension-variable = P0 SKETCH-DIM-PLACE-CLICK-SELECTS (skasm,
   since 592b0fc9 11-17; hidden as a focus.kind diff till live's camera retake). By hand: 3D drag from 3 device px = live
   (feel/3d.json; the list's 3D "5 px" fixed to 3 px; feel row 80 (sketch drag 5 px) stands), line end on a lit model edge = Coincident (=), edge midpoint
   rest = P1 EDGE-MIDPOINT-REST-LOOK (psui). Rows 9-16: 8/8 119/119 (1120-0109-green-spot9r2) + select by hand =; rows
   17-22: 13/13 130/130 (1120-0110-green-spot17r2); 23 sticky snap = scene test; 24 hat15b at the release; sketch colours
   (line / dimensioned / held circle / spline) by hand on 5b62f6ca =. On 5b62f6ca (vibe2): rows 25-40 (spot2-0461 + spot33
   names) 15/15 260/260 (1120-0128-green-spot25r2); rows 41-56 drawings + documents 16/16 67/67 (1120-0116-green-spot41r2).
   Round 2 done 01:20; only failure the P0 sketch-dimension-variable (skasm). STALE-SKETCH-HOVER verified a933e1b7 01:28. Suite
   1119-1302 diffed (suites-diff vs 1119-0551; LOADED): only P2 SUITE-INTRO-MUTUALTRIM-DERIVED (core); exchange 117/130. skasm stack queued 01:5x (94f6df34): waiter qa-wait-skasm-dim
   (first skasm commit since 01:53; check the green has 94f6df34's subjects). Recheck: sketch-dimension-variable (uip-rerun +
   by hand), OFFSET-EDIT-SCALES-SKETCH (free circle, O, Enter, 3: no scaling), SMM-EXTRUDE-CLOSED-PROFILE, SKETCH-SLOT-ON-ARC,
   SKETCH-DXF-EXPORT-POLYLINES (R14, LINE/CIRCLE/ARC/SPLINE on MODELSKETCH_VISIBLE, no construction / points). Night ui suite started 02:00:01 on vibex8 (a06ec927);
   Quiet holds end at 04:00 sharp (lead 11-22 04:4x: vibex8 hold blocked builds to 04:41): nightpm-remote.sh and w7-quiet.sh each start a 04:00 remover (only a "qa" hold).
   Lead 02:0x: once 69bcf1791 is green (waiter qa-wait-studios-drwdlg) spot 5 drawing dialogs vs live/drawing 1047-lnk-front-props,
   1037-lnk-move-to-sheet-dialog, 710-hole-table-dialog, 508-datum-target-tab, 1358-dk-export-default (all 1919x1079); dx STEP
   torus export (qa-wait-dx-torus) and hex-bookcase DXF counts vs live (qa-wait-dx-hexdxf; dx ba3d6cc1 determinism land). Pre-release 05:00 (lead 02:0x): GO 02:25 on a06ec927, vibe2
   ~/tmp/qa/prerel (700; bin/prerel-edits.py, prerel-open.sh, prerel-appedit.sh; out qa-scratch/prerel): userdocs ALL-SAME,
   edits SAME (hats 2 vars, dock 4), app open + hat15 edit pixel-identical to 0.4.61. A newer cut green: qa-cut-0415. Lead 02:3x: verify TICKETS rows marked fixed not verified
   (P0/P1 + feel first), close / reopen each; after the night suite, each new difference to its owner. Done 02:3x: ASM-NEW-MATE-
   PREVIEW-GROUP, ASM-UI-SIGSEGV-AT-EXIT, SKETCH-SCREEN-SPACE-REACH verified, SHELL-VOIDS-WINDOWS closed, 2 dup asm rows dropped
   (6e2c672c0, 06913c748). ~73 old P0/P1 rows (10-27..11-08) being triaged (tests still present / suite results), then P2/P3
   recent rows. psui asked 02:35 to keep builds off vibex8 (its kernel build ran beside the night suite). Compat: P1 SINGULARITIES-SKETCH2-UNSOLVED -> core (20ae6a506; core 4a52a26bb).
4. Hover flow (lead 11-17 22:20, every release): uh/uh2.sh <release app> <out> on vibex6 Xvfb, 3 runs, xsheet.py for the sheet;
   USER-HOVER-STAYS-LIT is listed as known in the cut's entry until psui's latest-wins picking fix passes 3 clean runs.

## Next (in this order)
00c. 11-21 09:xx (lead): (1) TICKETS 'fixed, to verify' walk DONE on 5b840ddf0 (vibe2 walk2, ~/tmp/qa/walk2 + nscli copied there): verified today bool f724d647 (SHELL3-PART3-CONE-FACE), studios VARIABLE-KEYWORD-NAMES, asm FACE-MOMENT-DIGITS + INSERT-OTHER-DOC-GRAPH-MARKS (new P3 FACE-MOMENT-LXY-ZERO, INSERT-GRAPH-RESIDUALS), psui FEEL-CHIP-TOOLTIP-PLACE + SETLIB-FRAME-PROFILES, studios' BRAND line; FEEL-ROW-DBLCLICK-DISTANCE verified 09:5x on 219944450 (press gaps by xev: xdotool adds ~100 ms; chained 'click sleep S click' with S = target - 0.10; ~/tmp/qa/xev on vibe2); manualblend Move boundary Ok (c62392284), MANUALBLEND-BOUNDARY1 open. VALID-HGR-FOOT-OFFSET verified 12:4x (valid/hgr1121: all parts valid 0-51); FACE-MOMENT-LXY-ZERO verified 10:5x on 4a22b2966 (bin/lxy-walk.sh). (2) ui-parity 1121-0923-07879475-uip DONE 12:43: 2204, 59 failing, 33 worse: 15 = sketch row Section view… (P1 UIP-SKETCH-ROW-SECTION-VIEW, psui told); 13 'no recording' (silent app exits, neighbours fine) + face-menu x2 (menu not up at step 1), delete-face-tool, fillet-add-edge-in-dialog, ver-compare-hover-part: recheck in the loop's run 1121-0935-92d02c14 (watcher), route if they repeat. Note ~/qa-speed/bin/noshape is shared with the loop (my run used its 09:36 copy). (3) v0.4.64 published check DONE 10:11: 3 SHA OK, user docs ALL-SAME (vs 0.4.63 and vs the candidate), quit rc0 5/5, ticket docs' 4 changes all known/accepted; compat baseline now 0.4.64. Tonight qa-nightpm-1122: speedref now 20 Part Studios (live 11-20 tables 1-20; speedref.py EDITS with param key), dry check bin/speedref-dry.sh; add studios' zoom first-draw (TICKETS row 'a zoom shows the last frame') to the feel re-times.
00d. 11-21 USER P0 (lead): hover × selection matrix, interaction-feel.md 'Hover × selection state' Matched 90/125 (20:23: PS 26/26; batch 2 50/51; batch 3 0/15 (psui on it); batch 4 assembly 6/20 vs live as2/; batch 5 8/13 vs b5/ (gen2/gen-b5.py, out-b5, cmp-b5)). Open P0s psui: FEEL-SKETCH-BAND-MIDDLE (inf-on-line), FEEL-FIELD-HOVER-DIM, -FIELD-VERTEX-EDGE, FEEL-ORIGIN-HOVER-EDGE, FEEL-MC-LOOK, FEEL-FILLET-MANIPULATOR, FEEL-SKETCH-REGION-FILL-AFTER-DRAG, FEEL-SELECT-OTHER-LOOK. Open P0s asm (told 20:2x): FEEL-ASM-PS-MC-MISSING, -MANIPULATOR-RING, -VERTEX-LOOK, -MATE-VERTEX, -DRAG-LIT. Kit qa-scratch/hm2/gen2 (gen*.py; run.sh <app> <out> [height] on vibe2 :479, GLOB=…, NOT via slot (light, slot queue 7+); crop2.sh <out> <cmp>; cr.sh crop helper); bin/hm-rescore.sh 'subj:<text>' <glob> <out>. vibe2 ~/tmp/qa/apps/noshape-green = green 2fb0ed1ac. User walk 1 (kit hm2/walk, :481): REQUESTS 'qa 19:54' open (region shading after drag, chain box, plane lit while dimensioning, Line snaps). User walk 2 (lead 20:10: assemblies, dialog fields, box select, Select other, heavy hover): kit hm2/walk2 (gen.py, run.sh :482), out-w2, crops w2c/; real-pointer probes qa-scratch/hl (open.sh <doc> :154 <png>, hl.py time-to-light; box/asm drags). Matched: box select both ways + mid-drag, Fillet/Extrude field pick/remove/chip hover, Fastened face/edge, MC tool face/edge, plain part hover. REQUESTS 'qa 20:18' open: heavy hover times (ours 30-feature 150-245 ms, 400-hole plate 353-487, 1000-instance asm 560-750; file a speed P0 only if ≥2x and ≥100 ms vs live) and the amber second-picked face in Fastened.
00f. 11-21 20:2x sketch-tool walk 3 (lead: every sketch tool, menus, shortcuts): kit hm2/walk3 (gen.py s3 cells run.sh :483; gen4.py s4 PS menus run4.sh :484; gen5.py s5 isolations, run4.sh; inch docs: blk-in plate is 40x30 IN, targets in mm x25.4), out-w3/w4/w5, sheets hm2/sheet.sh, crops w4c/. Filed: P0 skasm FEEL-SKFILLET-FLOW, FEEL-POLYGON-SPINNER-DRIFT (closed: not a bug), FEEL-EXTEND-NO-EXTEND (closed: two picks as live), FEEL-OFFSET-PREVIEW-LOOK, FEEL-CHAIN-ORIGIN-DROP, FEEL-TANGENT-ARC-AT-ORIGIN (+slot), FEEL-SPLINE-PREVIEW-VANISHES (from live walk3-1121 answers 1-7, all read); P0 psui FEEL-HOVER-GLYPHS-SECOND-ENTITY, FEEL-HOVER-GLYPHS-IN-TOOL; P1 psui S-TOOLBAR-BORDER, MENU-TOP-ROW-SECTION-GROUP. All PS/sketch menus + shortcut sheet + dimensions (place, value box, re-edit, hover) + construction + chamfer match. REQUESTS 'qa 20:44' (10 items: axis lines black, chain through origin drops a segment, arc H/V on axes, circle boxed Ø, spline after click, tangent arc/slot at origin, Shift+/ tab, Extend, badges with a tool active, rectangle region hover) all 10 answered and filed (live/qa/walk3-1121/); 19:54 and 20:18 (2) answered + filed (FEEL-PLANE-LIT-WHILE-DIMENSIONING, FEEL-LINE-SNAP-MODEL-LOOK); 20:18 (1) heavy-doc times running on live lane 4: file per answer. psui batch 3 (666d9c47) watcher = systemd unit qa-b3psui-watch (log hm2/b3psui-watch.log): hm-rescore b[35]-* -> out-b3psui, then re-score + verify 5 tickets. core chamfer re-land 45fb8d24: read the compat loop file of the first green carrying it.
00g. 11-21 21:3x walks 4+5 (lead repeat of the sketch walk): gen6.py s6 (20 cells: remaining tools, dimension types, keys, badge hover, views) -> out-w6, 1 P0 FEEL-TEXT-BOX-PREVIEW (skasm); gen7.py s7 (36 cells: live ctx-menus-1117's 17 PS + 8 sketch cases on start ctx-blk, 6 assembly rows, 6 shortcut tabs by px y=120) -> out-w7; compare hm2/walk5/cmp-menus.py <out> (state list.rows vs live item lists): 14/25 same, P0 psui MENU-PLANE-GRAPHICS, -FACE-AND-EDGE, -SKETCH-IN-PS, -SK-HIDE-SKETCHES, -SK-MODEL-ENTITY, P1 KEYS-SHEET-DETAILS; assembly menus + 7 tabs match. REQUESTS 'qa 21:50' (default plane size vs sketches) open. Re-run all after psui menu fixes: GLOB=s7-* run4.sh, then cmp-menus.py.
00h. 11-21 22:2x walk 6 (lead: feature dialogs, drawings, doc tabs): kit hm2/walk6 (gen8.py s8 cells on ui-parity starts block / block-drawing / doc-tabs, run4.sh :484 on vibe2, rev.py <out> [glob] = per-step state summary; drawing park = sheet_point [140,120]; window 1079 cuts the bottom ~90 px: tab bar off-shot) -> out-w8, re-run out-w8b (walk6/rr). Filed P0 psui FEEL-EXTRUDE-DRAG-PREVIEW, FEEL-MANIP-DEAD-ZONE, MENU-SK-SKETCH-PLANE (live 21:50 answered: planes ±76 mm, sketch plane pickable in edit); P0 studios DRW-BORDER-LIT (to confirm); MENU-FACE-AND-EDGE closed (edge picks now (10,0,10) in gen7). REQUESTS 'qa 22:20' (5 looks) open; psui 21:58 decides ps-edge / sk-model-edge. Verify on psui's walk-5 menu land: GLOB=s7-* run4.sh + cmp-menus.py; drag preview: s8-ext-arrow-drag-*. psui 6e5e17c8 QUEUED (22:2x) = batch 3 + walk 3-5 fixes: units chain qa-b3psui-watch (gen2 b[35]) -> qa-w5-rescore (bin/w5-rescore.sh: walk3 s[357]-* -> hm2/out-w9 + out-w9/cmp-menus.txt) -> qa-w1-rescore (walk w-[dl]* -> out-w1b); then re-score interaction-feel 90/125 and tick/verify psui's 10 TICKETS rows. 22:5x live answered walk 6 (all 5) and 20:18 (1): filed P0 studios DRW-BORDER-DRAG (replaces BORDER-LIT), P0 psui FEEL-PREVIEW-HOVER-LIT, FEEL-SHELL-RECLICK-REMOVED-FACE, SPEED-HEAVY-HOVER (ours plate top 330-373 vs live 42-53; 1000 parts face 646-871 vs 265-270; plane-border control ~330 ms = frame cost; probe qa-scratch/hl open.sh <copy> :154 + hl.py :154 x y label n; plate top (1340,605) side (1250,816) plane (739,700); parts-1000 face (1566,900) edge (1566,884)), P1 FEEL-FILLET-ARROW-CLICK. 23:00 psui and studios told. 23:3x batch 3 re-scored on green 9f33d43 (f411d924): 4/15, matrix 94/125; verified FIELD-HOVER-DIM, FIELD-VERTEX-EDGE, FILLET-MANIPULATOR; reopened ORIGIN-HOVER-EDGE, MC-LOOK partly; new P0 FEEL-FILLET-PICKED-STRIP, FEEL-FILLET-ARROW-DRAG (out-w6fa: gen8 s8-fil-arrow-* cells, FA=(1247,544), run via bin/w6fa.sh XD=:486); psui told. REQUESTS 'qa 23:02' (Fillet arrow drags + Shell manipulator + pick point vs midpoint) open with live. psui's walk 3-5 menu fixes are a separate commit ('psui: hover and menus as live (qa walks 3-5)', not landed 23:35); qa-w5-rescore then qa-w1-rescore wait for it.
00i. 11-22 walk 7 (navigation feel): kit qa-scratch/w7 (appdoc.sh = app without ui-script; w7.py ffmpeg framemd5 wallclock; kit/ rec.py+cell.py+run7.sh for hosts without ffmpeg). Light block (software both sides): ours first frame 150-300 ms, live 340-1800. Tickets: P0 FEEL-CUBE-CORNER-HOVER, P1 FEEL-NAMED-VIEW-AFTER-SAVE (psui); FEEL-NAV-INERTIA + FEEL-NAV-ANIM-LOW-FPS re-ranked P2 software-GL-only 01:1x (lead 11-22: speed on real GPUs; ours drops both only < 20 fps). Live (8) heavy: SwiftShader 1 frame / 3-10 s, plate never loads. qa-w7-vx8 (llvmpipe heavy) CANCELLED 01:05. GPU instead: unit qa-w7-mac (bin/w7-mac.sh): v0.4.65 macOS app in mac:~/noshape-host/qa/w7 (scissor, infento, plate copies; NOSHAPE_CONFIG_DIR=w7/cfg with last-viewed.json opening the Assembly 1 tab: scissor 5f4da3e78c789552, infento 6243c2e4dc39b669), NOSHAPE_PERF_ORBIT=300 bench (orbit x3 docs, zoom plate+scissor), gated: user idle >= 600 s, load < 6, no other noshape app, timeout 170 -> w7/mac/*.txt + logs. Then qa-w7-macnav (bin/w7-macnav.sh): ui-script keys Shift+5/7, ArrowRight, Shift+1/7, F on plate+scissor with NOSHAPE_FRAME_LOG (TMPDIR=w7/tmp) -> w7/macnav/nav-*.frames: frames per view change (animated = several over ~500 ms). Targets: PLAN 2.7 orbit 60 fps on big models; file dx P0 if a heavy orbit < 60 fps on the Mac GPU... compare with live per lead rules (>=2x, >=100 ms). Mac CGEvent from ssh is untrusted (no inertia test there). Inertia (lead 11-22: no ssh Accessibility; use in-app input): psui 38229ff2 adds ui-script drag "button":"right", "moves", "interval_ms" -> once in a release (05:00 train) add a right-drag flick to w7/macnav nav-*.json and re-run qa-w7-macnav (frame log: frames after release = inertia).
00j. 11-22 01:1x walk 8 (feature list, Measure + Mass, mate dialog): kit hm2/walk8 (gen9.py w8-a/b/c cells on ui-parity starts + 'three'; run.sh :487 now Xvfb 2240x1440 + windowmove 0 0, so shots are window px at 0,0 (earlier walks: window at +242+90 on 1920x1080, right/bottom ~240/90 px cut: right-anchored UI was off-shot); bin/w8.sh [glob] -> out-w8*; cmp.sh/tile.sh assume +242+90). Filed P1 psui FEEL-DIALOG-FINAL-BUTTON, FEEL-RENAME-INPUT-LOOK; ~50 cells match (TICKETS 01:4x). Live answered REQUESTS 01:12 (1)-(9). Armed: qa-rs38 (bin/rs38.sh: psui 38229ff2 in green -> gen2 b3-* to out-b3r38 (ORIGIN-HOVER-EDGE, MC-LOOK, FILLET-PICKED-STRIP) + walk 6 s8-[efs]* to out-w6v (7 walk-6 tickets incl. FILLET-ARROW-DRAG); qa-w6v stopped, replaced). After 38229ff2: re-check CUBE-CORNER-HOVER + NAMED-VIEW-AFTER-SAVE by hand (w7/appdoc.sh on :154). asm 017520625 + f843236ed (MANIPULATOR-RING dashes, instance silhouette 2 px #ffa033) land after 33829c47: re-score batch 4 b4-* when asm sends the sha. Still armed: qa-w5-rescore -> qa-w1-rescore, qa-w7-mac, qa-w7-macnav.
00k. 11-22 02:0x: Mac GPU results (TICKETS walk 7): orbit plate 109 / scissor 112.6 / infento 110.4 fps, zoom plate 116.9, none over 16.7 ms -> no speed ticket. Scissor + infento ignore SIGTERM after their run (P2 APP-SIGTERM-IGNORED-MAC, dx told) -> unit qa-w7-macguard (bin/w7-macguard.sh) SIGKILLs only own qa/w7 app pids older than 200 s while qa-w7-mac/-macnav run. Left: scissor zoom + macnav (gated on user idle). Walk 6 (5): FEEL-FILLET-ARROW-ANCHOR filed then closed no-gap (psui: both anchor at the edge midpoint; ours picks 5/25 pixel-identical, hm2/out-w6a). psui is adding ui-script drag "hold": true + "release" step -> when it lands, re-run walk 8 held drags (feature-list pill + drop line below Right over Default geometry, rollback bar mid-drag).
00l. 11-22 03:0x: walks 1-5 re-score on green 09de25e3b (bin/w51.sh; vibe2 ~/tmp/qa/apps had been pruned, w51 restages with a fresh mtime): 11 verified, FEEL-PLANE-LIT-WHILE-DIMENSIONING reopened (psui asked live for the rule). Mac: view changes animate on the GPU (34-35 frames / 500 ms), scissor zoom 105 fps. qa-w7-inertia (bin/w7-inertia.sh) waits for a release carrying psui's ui-script commit, then a gated right-drag flick on the plate (w7/macnav/nav-inertia.json, frames after release = inertia). psui queued 0fc65a29 (walk 6, batch 3/walk 7, walk 5 edge menus, walk 8 Final button + rename box, drag "hold": true + "release"): qa-rs38 triggers on it (b3 + walk 6), then qa-w8r re-runs walk 8 incl. new held cells w8-h-* (gen9.py) -> hm2/out-w8. WORKFLOWS (lead 02:4x, top priority when they land): live/workflows-1122/<nn>-<name>/steps.json (scenario + per-step at_px, settled shot, first_change_ms, settled_ms; top: start, viewport, start_camera); scenarios also in /root/live2-scratch/scen. Kit hm2/wf (starts.json = tests/ui-parity/starts.json, run.sh 2240x1440 + NOSHAPE_FRAME_LOG); bin/wf.sh '<glob>' -> hm2/out-wf/<name> (shots, state.json, frames.txt); wf/wftime.py <out-wf/name> = per step ms to first present / settled. 01 + 06 already replay (17 / 4 shots, green e97ac7f1c). File every look/timing difference by owner (timing only >=2x and >=100 ms; software-GL caveat).
00m. 11-22: WALK 9 done (TICKETS "qa 03:3x"): live's drwm/vsm/fsm (live2-scratch/scen) via kit hm2/w9 (bin/w9.sh, w9cmp.py, w9crop.sh), px stand-ins for {"empty"}/"ace_word" (psui P2 UIS-EMPTY-NON-PS). Unit qa-w9r (bin/w9r.sh) replays the ORIGINAL scenarios (kit hm2/w9o) -> hm2/out-w9o once green carries psui 768e0e85; compare vs out-w9m. Unit qa-strs (bin/strs.sh, log hm2/strs.log) reruns walk 9 + workflow 09 when green gains "studios:" commits -> hm2/out-strs-<sha9>. psui 30d77c0f/0fc65a29: qa-rs38 -> qa-w8r -> qa-w51b re-score PLANE-LIT, SKETCH-DIM-PLACE-PICKS-PLANE (wf 01/02), MENU-SK-MODEL-ENTITY, walk 8 Final/rename/held drags; KEYS-SHEET-DETAILS by hand. asm: MANIPULATOR-RING rest + #ffa033 band + FEEL-MATE-SECOND-PICK-HOVER queued behind 33829c47 (asm sends the sha).
00n. 11-22: WORKFLOWS (live/workflows-1122/<nn>, TICKETS "qa 03:4x"): unit qa-wfwatch2 (bin/wfwatch.sh, log hm2/wfwatch.log, ~10 h) replays each folder on green when its steps.json changes (bin/wf.sh -> hm2/out-wf/<nn>, cmp.txt + tiles) and re-tiles when live pngs change. wf.sh: "world" -> "vertex" (UIS-WORLD-TARGET), live_only steps -> 100 ms wait, window height = live's viewport_css_px (02/06/07 are 992). Review each by hand: wf/wfcmp.py <nn>, wf/wfcrop.py <nn> <WxH+X+Y> <out> [steps] (live left). Variants: a hand-edited copy into vibe2 tmp/qa/wf/ + GLOB=<name> run.sh -> out-wfv (02w-arrowpx: arrow drag 25.2 vs live 24.9). Done 01-20 (filed by owner, all told; TICKETS "qa 03:4x"); variants for runner gaps: 02w (arrow px), 14v (config_row px + full menu text), 18v (Replicate fields px). 21-30 (lead 04:4x): done 21 (core THREAD-ON-REVOLVED-CYLINDER; psui FEEL-HELIX-FACE-PICKED-LOOK, PARTS-ROW-OF-PICK), 22 (skasm SKETCH-TRIM-SHORT-END P0, OFFSET-DEFAULT-SIDE, MIRROR-LINE-LOOK), 24 (asm EXPLODE-DRAG-NO-STEP-DIALOG, FEEL-EXPLODE-PICKED-INSTANCE-LOOK; 24v-config-px: asm ASM-CONFIG-ROW-MENU), 26 (studios FS-* x5), 27 (skasm FORM-REMEMBERED-PART-STUDIO); 23 (dx DWG-SECTION-HATCH-PER-PART; studios FEEL-DRW-BALLOON-HOVER-LEADER P0), 25 (asm MATE-LIMITS-TAB-FOCUS, MATE-GEAR-DRAG-TURNS-NOTHING; variant 25v-nogear), 28 (psui FEEL-SECTION-PLANE-LABEL-LOOK P0, APPEARANCE-RGB-FIELD-SCROLL; variant 28v-face-off-line), 30 (= live, all 51 steps); owners told (05:3x). Next: 29 (skasm PASTE-SKETCH-CENTRED, psui FEEL-PLANE-LIT-AFTER-MENU; told) -- 21-30 all reviewed. 31-40 (live 06:0x+): 38 (psui SPLIT-KEEP-TOOLS-AUTO), 36 (psui MEASURE-READOUT-VARIABLE-ICON; 36v-measure-px), 39 (dx EXPORT-STORE-DETAILS; 39v-short-waits: 7 x 20 s waits pass the app's 180 s script budget, cut to 3 s), 40 (psui FEEL-SKETCH-RCLICK-PLANE-LIT P0, CTX-MENU-FLIP-UP; asm ASM-FACE-MENU-ROWS; studios DRW-TAB-MENU-CHANGE-TO-VERSION; 40v-plane-row); all told. 37 (psui EXPR-AUTOCOMPLETE-LOOK P2). 33 (psui FEAT-MISSING-REF-CHIP; 33v-hover-tip). Next: 31-35 when live lands them. wf.sh/w8.sh now scp to noshape-green.new + mv (a busy binary blocked the copy). Corpus re-save c2-loft-paths-guides (core 06:3x: stale copy, ALERT-984adcc3 explained) running on vibex7 -> ~/qa-parity/resave-loft/saved; copy it over vibex7 ~/qa/corpus/c2-loft-paths-guides.noshape when done. Variants 21v-nohelix, 22v-trim in out-wfv. IMPORT-TAB-TOAST waits on live REQUESTS qa 04:35. Unit qa-skre (bin/skre.sh, kit hm2/skre -> out-skre) re-runs skasm's walk 3-5 sketch P0 cells when green carries f78f42fa's three subjects. Timing: ours faster at every step so far.
   07:0x: hm2/wf/<name>.remembered (raw feature_settings.json) seeds live's account memory (run.sh -> $C/feature_settings.json + NOSHAPE_UI_REMEMBERED=1; 27, 12 seeded). 35 reviewed (ISOLATE-SHOW-INTERNAL-GEOMETRY asm; 35v-px runner variant only partly right: 2nd-direction px wrong). 27/12 seeded: CORNER-RELIEF-TOO-SMALL-WARN skasm, SURFACE-LOFT-GUIDE-FAILS core. 34 = live once seeded (34.remembered: fillet radius 2 mm, chamfer width 0.5 mm; ours faster: tab 0.6 vs 3.5 s, dialog 0.8 vs 3.4, ✓ 0.8 vs 2.0). 36: FEEL-PICK-SKETCH-LINE-THROUGH-FACE psui. 31: DRW-TITLEBLOCK-EDIT-BOX studios (step 16 Dimension tool 4.3 s vs 0.9 at load 13: recheck quiet). 32: runner gap (live swallows the press after a drag; variant tmp/32v.json clicks empty space) -> FEEL-DIM-SELECTED-REF-LINE-YELLOW psui (+Front plane edge lit 35-38: re-check after 454c71f2). 11:1x re-score DONE on green 659f12d65 (skasm 3 + PASTE-SKETCH-CENTRED verified, SM-FLAT-VIEW-FIT reopened, new P0 BEND-FACE-RECLICK-EMPTIES; psui 11 verified, FEEL-QUERY-PART-PICK-FILL reopened; variants tmp/11v.json, 02v.json). Unit qa-rs-ec2f (bin/rescore-subj.sh ec2f0d3ca: psui "qa workflow tickets as live", subject prefix, any requeue; 19 38 29 05 20: psui 6d72a4e3 requeued as 91ae59a8; finds the landed tip by subject) -> recheck FEEL-QUERY-PART-PICK-FILL, SPLIT-KEEP-TOOLS-AUTO, wf29 grey edges, SKETCH-ON-FACE-EXITED-LOOK, MEASURE-PANEL-POSITION/-VALUE-CLICK-PIN (wf20; panel drag by title, kept across reopen/restart by hand). 12:4x: psui's 13 'to verify' feel tickets re-run (bin/b3run.sh, bin/psui-cells.sh -> hm2/out-b3-1122, out-pv): 7 verified, 6 duplicate rows dropped.
00e. 11-21 17:4x compat: core's chamfer revert dc58aff96 verified on 2d708fa4 (cf-surface-pattern, cli-draft-hang SAME vs 0.4.64); cpcurves volume shift + manualblend Boundary surface 1 Error accepted by core (accepted.txt note). Core re-lands the chamfer edge sense next: then check cf-surface-pattern, cli-draft-hang, infento Linear pattern 1 (+y), add a TICKETS row. UIP-THREAD-MESSAGE-TWICE verified 18:17 (green 02ccb4ef7, 11/11).
00e. skasm stack on 3fd4db71: 5 verified; FEEL-DIM-TWO-POINTS-ZERO / CHAIN-LASTPOINT / PASTE-PLACE still open. ANALYSIS-READOUT-HIDDEN
   verified 05:4x (2b3887ebe, 7/7); FEEL-DIM-PICK-READOUT (cov2-dim-orient step 8), ROLLBACK-DROP-ROW, SECTION-ARROW-FOOT: psui's next batch, on its word.
00b. **Night order (lead 11-19 03:45)**: qa-night-seq-1120 (flow/night-seq.sh latest 1120): 02:00 big document -> session replay ->
   everyday flows, then nightly/flows-done-<mmdd>; qa-w7-nightly waits for that flag (03:20 at the latest) before hat15 / dock;
   user flows after NIGHTLY-DONE. Re-arm each night with the next date. Cut verdict: a must-carry still queued reads PENDING
   at :15 and HOLD only if missing at :50 (timers qa-cut-0450 / 1650). qa-big-after fetches tonight's big run and fixes its fetch line.
0000. **Standing (from the 11-19 21:38 item; its history moved to archive "## 11-20 moved (02:4x)")**: agent ids only from
   /root/lead-scratch/roster.md. Walk apps: `xdotool windowfocus` FIRST (else Tab never previews); drawings have no alt+c. tabrel.sh:
   vibe2 slot + 1 retry on SIGTERM. Night ui run: bin/ui-night.sh (timer qa-night-ui, worktree qa-night, vibex8 slot); after it
   restart the suites loop (rm suites/stop; systemd-run qa-suites). bin/uip-rerun.sh needs ABSOLUTE names paths (uip-rerun-0461.sh
   = on the 0.4.61 app); systemd-run units have no cwd.
0a. **Validity (lead 11-17 ruling)**: one source, blend's cfd943d5 (queued; bool's invalid_solids withdrawn, don't read it):
   with NOSHAPE_PARITY_VALIDITY=1 (bin/suites-models.sh exports it) models.log prints per feature "CHECK <doc> feature <k>:
   <part> valid <true|false> raw f/e/v; ..." (PartState.check, query parts' "check"; not in report.json). suites-diff.py
   (18:40) prints "invalid <doc> › feature <k>: <part> valid false" for a part false in the new run and not in the previous
   (only when both logs have CHECK lines); qa-suites.sh copies those to qa-alerts. bool's gate 2d5bf386 does the same.
   Compat: v0.4.56's CLI query parts has no "check"; once cfd943d5 is in a release CLI, add it to sig.py's part tuple.
   (suites-models.sh was moved to bin/retired by mistake at 16:35 and restored 18:28; the hosts kept their copy meanwhile.)
0n. **Speed report reference**: live's UI speed of everyday actions (behaviours "psui + qa (lead 11-18): UI speed of everyday
   actions", live/psui/ui-speed-1118/table.md): open document 12231 ms settled, tab switch 2291-2733, enter sketch 1291 (dialog 226),
   exit 889, undo 903-1011, open Extrude 1320 (dialog 221), first preview 2004, commit 1115, rollback drop 918-1094, context menu 117,
   Mass dialog 161. Use it with the nightly / release-build timings.
0t. **Compat now covers the corpus (06:40)**: compat-check.sh section "corpus models" = vibex7 ~/qa/corpus/*.noshape (127 saved by the
   models suite; refresh from vibex6 ~/qa-parity/saved after a models run). cut-verdict lists corpus changes with the tickets (read
   them: a status that gets worse is a HOLD unless accepted). cut-must.txt: fff088e5, 120ee19c, Ctrl+Enter fix when it lands.
   Live's selection latency with qa's method (behaviours "qa (lead 11-18): live's selection / hover latency"): face 964 / plane 955 /
   row 693 / box 15321 ms screen medians (software); ours 216 / 153 / 163 / 218: ours faster on every row.
   feat3 done 06:32: features > 5x live routed (blend 12, core 11, bool 5 rows; messages 06:40).
0b. **LOADED runs (lead 21:50)**: speed / timing at load > 16 (2 x 8 cores) don't count. suites-diff.py prints "LOADED: …" first,
   skips speed lines and tags timing scenarios "(LOADED)"; qa-suites.sh touches <run>/LOADED and alerts. Absolute speed only from
   the 02:00-04:00 nightly. The 21:03 run (vibex7, load ~60) and 11:19 run (load 19) are LOADED.
2. **User-flow timings (lead 18:00)**: qa-scratch/flow: mkflow.py (block: sketch on a face / Fillet / Extrude; two-blocks: tab +
   Fastened mate; block-drawing-empty: Insert view, base + projected placed; one file per round, the runner stops at 180 s), flow.sh
   (frame log + lat-steps.py, flowsum.py). Unit qa-flow-night runs it in the 02:00 window after NIGHTLY-DONE on v0.4.59 (vibex7 :673)
   -> qa-alerts. Live's Fillet / mate / drawing numbers asked of live 17:5x. DECISIONS 11-18 (user): a gap counts at >= 100 ms and
   >= 2x on a whole user action / rebuild; a regression >= 20 % and >= 100 ms, A/B-confirmed; report spread + load; feel rows vs live.
   Waiters: qa-wait-c031 (sketch reach), qa-heavy-wait (asm-xdev-subs v0.4.59 vs ce832447d's green), qa-pub-0459. Main RED 17:53 (psui).
3. Suites: the qa-suites loop's next run picks the newest green (4-hourly). Compare each finished run with the previous one
   (suites/<run>/worse.txt from bin/suites-diff.py: models, scenarios, `failure`, `speed`, `newdiff`; assemblies.log
   `^asm-…: … BOM rows` and `^assemblies:`; exchange.log `exchange score` and times over live). Regressions -> owners as P0
   (paused agents: to the lead), tickets the run confirms fixed -> mark verified.
4. Open P0s to re-check on the green that claims each fix: SCISSOR-LIFT-BOM-ROWS (41f62884a shipped in v0.4.56; 17:00 must carry
   core's fix: unit qa-sl-verify (sl/sl-verify.sh) waits for it on green, runs scissor-lift alone, -> qa-alerts + sl/run.txt;
   when it lands, the next qa-suites assemblies run must show asm-scissor-lift 59/87 BOM rows).
   IMPELLER-DELETE-FACE-2-SLOW reclassified 10:55: slower than live (~19 s vs 2.8 s), not a regression (v0.4.48 built other
   parts); core told. The knife Chamfer 2 / Fillet 5 / Fillet 3 "regressions" (v0.4.48 -> v0.4.53) were the same: blend's Mac
   A/B 10:40, v0.4.48 matched 20/52 knife features. Closed; they stay on blend's slower-than-live list. blend's impeller Fillet 3
   is WIP in blend10 (not landed): when it lands, re-time c2-impeller-loft v0.4.56 vs green on vibex6
   (bin/abn-feat.py 3 <cli,cli> ~/agents/qa-keep/abc/m <work> c2-impeller-loft; full paths, `~` after a comma isn't expanded).
5. Nightly (02:00, qa-w7-nightly; restarted 11:56 with two additions: live's fresh-copy times and the dock tab A/B, 0.4.53 vs
   the release, 3 rounds, Xvfb :672 -> nightly/tabab-<mmdd>.txt). On 11-18 send psui the tabab numbers: both ~100-200 ms settle
   at low load closes DOCK-TAB-SWITCH-TRAILING-FRAMES (psui: likely late software frames on a loaded host; vibex7 at load 17,
   0.4.53 818 ms too). After it, check suites/window-0200-<mmdd>.log ends NIGHTLY-DONE and the SCORE row is valid
   (the guard alerts otherwise); send blend faceblend / tpd / michael and skasm corner-break from the row.

## Open items
- **Speed (P0)**: owners got their slower-than-live documents 11-15 (blend, core, bool, bool2, dx, skasm; archive has the
  list). Re-list what is still slower after each valid nightly row.
- **Speed rule**: DECISIONS 9e5b481d4 (>= 100 ms and >= 2x on a user action; P0 = >= 20 % and >= 100 ms, A/B >= 5 runs on one host).
- Agent ids: only /root/lead-scratch/roster.md (read before every message_agent). No qa script holds agent ids.

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures). hat15 vs 0.4.43 always DIFFs (Fan Riser +5.83 mm³, STEP reference 51188.66 -> .65): known.

## Tools
- userdocs.py <cliA> <tagA> <cliB> <tagB> <doc>...: fresh 600 copies in ~/tmp/qa/ud-<pid>, per Part Studio feature status /
  message and parts (faces, edges, vertices, volume); prints SAME / DIFF. Uses store/sig.py + bin/nscli.py.
- Latency (/root/qa-scratch/lat/hat): mkscen.py <out> <doc> <face x,y,z> <feature> <field> <value> <rounds> <filter>;
  split.py <name> [tabs] (one round per file: the runner's 180 s cap); lat-priv.sh <doc name> <scenario prefix> <open rounds>
  (APP, XD, DOC env; NOSHAPE_FRAME_LOG + NOSHAPE_PERF=1); lat-open.py <dir>; ../lat-steps.py <scenario> <frames log>.
  quitv.sh <runs> <scenario> <app>... (XD, SD env) for crash loops; quit scenarios qa-asm-a / qa-tabs / qa-edit.
- One feature's own result: bin/feat-at.sh <doc> <feature> <cli>... (on a vibe host: later features suppressed on a copy, status, ms, parts).
- A/B: bin/ab-feat.py (2 CLIs), bin/abn-feat.py <runs> <cli,cli,..> (n CLIs; full paths, no ~), bin/ab-sum.py <jsonl> [live-regen.json].
  Since 11-17 10:50 both write "parts_same" (each CLI's final parts on a fresh copy, outside the timed runs; scp sig.py + nscli.py
  beside them, else None). parts_same False = the builds model different geometry: no regression claim from such an A/B.
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/agents/qa-keep), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.
- Private documents (hat8, hat15, hat15b, dock in vibe5 / vibex7 ~/lead-private) only as mode-700 copies in ~/tmp/qa on a
  host, deleted after; never in the repo or tickets.

## Hosts
**11-18 13:15 (lead): suite stages take the slot per step (suites-rest.sh: the build, each assembly, the exchange suite; suites-models.sh:
the build and the run), never for a whole stage (it held vibex8's slot 10:26-13:10). vibe2 OOM'd at 12:35 (30 GB): one qa build there at
a time (tabrel.sh builds with 4 jobs). Run 1118-0505's assembly stage re-runs per assembly (unit qa-rest-redo2, then the loop restarts).**
**11-18 08:00 (lead): ui-parity suite stages never on vibex7 (core / blend's build host; my shards held its slot 05:06-08:00):
vibex8 (<= 3 apps, slot) or vibe2. qa-suites.sh UH defaults to vibex8 now. vibex7 keeps the 02:00-04:00 window, compat and
the private-document runs. Binary uploads go to <path>.new + mv (an scp onto a busy binary fails).**
**11-17 21:23: land queue on vibe2 (user's server; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`); vibex7 drains its
queued changes. land-footer lands through vibe2. No suites on vibe2. Private docs stay on vibex7 ~/lead-private.**
**11-17 17:45: hosts renamed (user): vibex6 (watcher), vibex7 (land queue, ~/lead-private: hat8, hat15, hat15b, the dock),
vibex8; vibeN names are the user's own servers. qa's scripts, units and this handoff use vibexN.**
**11-17 17:20: vibe5 gone for good (lead), vibe3 gone; no qa script names either (the lock is qa-scratch/qa-host.lock).
vibex7 ~/lead-private has all four user documents (hat8, hat15, hat15b, the dock). One-off vibe5 scripts in bin/retired; the
local lock is still named vibe5.lock. Older host notes: archive. Heavy runs through `~/bin/slot` (DECISIONS 11-15).

## Batch 30 setup notes (moved 12-01)
- BATCH 30 (live docs/parity/speed-live-1130.json, copy tmp/speed-live-1130.json; psui times the UI side: read its findings
  first, no duplicates):
  - Scenarios: bin/gen-spd30.py speed/spd30/sc 5 /home/ngyekta/agents/qa-keep/spd30 -> spd30-{cov2,step}-r1..5 + speed/spd30/labels.json
    (cov2 78 steps / 72 s of waits, step 56 / 46 s). Docs (vibex8 + vibex9 ~/agents/qa-keep/spd30): cov2.noshape (parity
    save; 14/116 as since 11-26: f14 Transform connectors ERROR, 10 parts vs 11: note on earlyok) and step-flat.noshape
    (v0.4.76 CLI import_files with combine = live's Flatten assemblies: 148 parts as live, tab "8bf0237f68d19914af3307ae").
    step.noshape (no combine: 102 parts + 74 Assembly tabs) is NOT live's import: unused.
  - psui's release timings (09:4x, /root/psui-scratch/b30sc, resp/b30t.log; new `drawn` metric lands in 07148c87): no single
    input over the bar (cov2 hover 178/152, click 83/87, rollback to B6 31; STEP hover 677/718, click 106/118; wheels 9-17):
    don't file those. psui's rest (10:0x): Loft open 22/92, close 22/79, rollback up 21/99, back 25/80 (live 560/1800, 60/1420, 690/940, 580/1660): batch 30 single inputs all done, none over the bar; the 02:00 run scores the drags/spins after_ms + earlyvalue/earlyok. rbback in gen-spd30 = rel_px [0, 400] (the Loft
    row is off view after the rollback; psui's rollback_to it failed).
  - The scenario dir needs a starts.json ({}; gen-spd30 writes it): the first dry run died on it at 11:52 (out in dry-1).
  - Dry runs: step-r1 all 56 steps ok (13:57). cov2 failed steps 56-76 twice: (1) the parity-save cov2 had 62 rows -> qa-keep/spd30/cov2.noshape
    is psui's full doc (116 features; old one cov2-parity.noshape, vibex8 + vibex9); (2) 17:57 on it: a wheel finds its row once,
    and after the 15-notch spin "T src" is off view. gen-spd30.py (bak .bak-1130c) now runs cov2's list as psui's chain: "T src 2
    sketch" x100, "B6" x100, Loft open/close, rollback to B6 and back, "Body draft edges" -x100 to the top, the T src edit, then
    scroll1/scrollspin from the top (81 steps). Dry run 3 (bin/spd30-dry3.sh, unit name qa-spd30dry2 so qa-spd30rel waits for it)
    -> speed/spd30/dry3 DONE 21:37 (green 695d6afa0, no wheel timing yet): dlgopen/dlgclose/rbtop/rbback now run; 7 steps from the
    early edit on failed (T src not shown: 100 notches up from row 101 don't reach the top). Fixed 21:4x: up-wheels on B1/M1/D4/CP face
    base/CP seed/T dst 2 after it (an off-view row fails only its unlabelled step); cov2 87 steps, sc + labels regenerated before
    qa-spd30rel's copy (its release build of 101ffc6f81 started 21:38). No dry run 4 (qa-speed worktree busy): 02:00 run is the check.
  - WHEEL FIX: DONE 17:17. psui's 0fb5c72415 on main has the same wheel timing (interval_ms, timed at the last notch): qa's
    branch qa-wheel-1130 (3cd5000738) dropped, nothing to land.
  - SCORED RUN armed: qa-spd30rel (bin/spd30-rel.sh 495, speed/spd30/rel/run.log, SPD30REL-DONE): after qa-spd30dry2 (same
    worktree), the first green holding 0fb5c72415 built with release.yml's `cargo build --release --locked -p noshape` on vibex9 ->
    vibex7 ~/qa-speed/spd30/noshape-rel; docs + sc copied to vibex7; all 10 spd30-* scenarios at 02:00 (skip after 03:15). Score with
    bin/spd30-cmp.py speed/spd30/rel/out speed/spd30/labels.json (drags/spins: ours' idle after the last input vs live after_ms;
    others frame/idle vs first/settle; GAPS line) and file rows by owner (psui UI/viewport,
    core regen). If the build misses 02:00, it runs the next night.


## Archived 2026-12-03 08:3x (handoff before the move to a fresh thread)

# QA handoff (agent qa; current state only, updated 2026-12-02 05:0x)

qa tests releases and greens against the last release and live, times speed, files tickets in docs/TICKETS.md, and never
edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings: docs/DECISIONS.md (read first). History (all before
11-30 08:4x, including every scored run): docs/handoff/archive/qa.md. Scripts /root/qa-scratch/bin, results under
/root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa, landed with `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`.

## Rules that bite
- Never rewrite a running script in place (sed -i / cp+mv make a new inode: restart its unit). Stopping a unit leaves remote
  ssh waiters: kill them by exact pid after checking the command line. Never pkill -f, never glob deletes in shared dirs.
- Watcher: bin/wake.sh with run_in_background (timeout 7200000); restart it after each firing and after adding a unit to its lists. It also wakes on each new 'qa cut verdict' line in qa-alerts: read it at once.
- Hosts: vibex9 = qa suites/reruns via ~/qa-speed/bin/qaslot (one qa ticket); vibex8 = compat (private docs stay there), asm
  reruns, one qa ticket; vibex7 = 02:00-04:05 speed window only; vibe2 = land queue only; Mac blocked until 11-30 10:00.
- Speed: release builds only, absolute numbers only in the 02:00 window on vibex7; a gap is >= 100 ms AND >= 2x.

## NOW (11-30 08:4x)
- COMPAT LOOP -> 3-PLATFORM GREEN (lead 08:4x): bin/compat-loop3.sh 0.4.76 checks the newest main commit whose ci.yml run has
  T1 green on 3 OSes (cut-auto's pick), binary = the watcher green when it is that commit, else the CI Linux artifact as vibex8
  ~/agents/qa-keep/cand/noshape-cand-loop; no corpus 02:15-04:50 / 14:15-16:50 so it is done before the cut timers. Alerts as
  compat-loop.sh (accepted.txt filter). One-off unit qa-compat-switch (bin/compat-switch.sh, compat/switch.log) waits for the
  old loop's 175bc6c4 check (pid 3215890) to end, then restarts qa-compat-loop on compat-loop3.sh (out compat/loop3-0476.out).
  First pick then: 07962969 (CI 46347312000). cut-auto.sh reads the baseline from compat-loop3?.sh (bak .bak-1130b).
- CUT TIMERS: qa-cut-1545 / -0345 = cut-auto.sh check (newest 3-platform green, pick in compat/cut-pick); qa-cut-1650 / -0450 =
  verdict (cut-auto.sh -> cut-verdict.sh -> cut-check.sh). Log compat/cut-auto.log. v0.4.78 cut by the lead from 834cf5673 at 16:57.
  16:50 verdict was a false HOLD: cut-check.sh read the baseline with `compat-loop.sh` (not loop3) -> "no compat baseline" taken as
  sha "compat". Fixed 17:0x (baks *.bak-1130/-1130c): cut-check takes CUT_P from cut-auto (else matches compat-loop3?.sh), cut-verdict
  refuses a first line that isn't "green <sha> vs <release>" (NO VERDICT). Dry runs on 834cf567 (cut-verdict alone and the full
  cut-auto.sh verdict, alerts to tmp/cut-dry-alerts): GO, no missing must-carry, speed OK, CI green.
  CRASH957 (compat ALERT 21:47 on d6eab08a): first bad core 64fceb4f22 (qa-bisect957, bin/bisect957.sh: release CLIs of 64fceb4f22
  and d6eab08a; parent e6ace2bc clean). Lead ruling 22:4x (correct flip) WITHDRAWN 01:4x: live's
  mirror-line-touch-1130 gives INFO BOOLEAN_UNION_NO_OP with 2 parts, not an error; core has it as P1. The 3 rows are out of
  compat/accepted.txt again (bak .bak-1201), so the alert tracks it until core's fix lands (ticket doc: doesn't hold the cut).
  RESCORED 07:41 (qa-fix957 DONE, log tmp/fix957.log): core's fix landed as fbcf559f94 but does NOT change this doc: release CLI
  at fbcf559f vs 0.4.78: Mirror 2 still Error non-manifold, 1 part (12/34/22, 65613.29 mm3; live: INFO no-change, 2 parts);
  Chamfer 3 still Error. Core 08:0x: correct as is: Mirror 2 merges over area (Part 1 has two bottom faces at z 0) and
  pinches along the y 20, z 0 edge, so non-manifold is right, Chamfer 3 / Fillet 2 follow; fbcf559f covers line-only touches.
  No core change; crash957 dropped from the fix957 expectation. Lead asked whether to re-add the 3 rows to accepted.txt (.bak-1201).
  Compat baseline is v0.4.78 since 19:35 (qa-relbase done: release CLI SHA256 ok -> vibex8 ~/qa-rel/0.4.78; qa-compat-loop runs
  compat-loop3.sh 0.4.78, out compat/loop3-0478.out; cut-check reads 0.4.78 from it; last-checked e6ace2bc).
- HAND DRILL RESCORED (qa-drill9b DONE 11:37, logs tmp/drill9b-{rel,dbg}-asm-hand-drill-pinslot.log): main 5a92aa3c87 with both bool
  fixes: release AND debug 40/40 occurrences, 67/67 mates, 20/20 BOM as live (debug was 43/67). bool + lead told 11:3x.
  qa-isaacrel DONE 23:59 (release
  e8c9da7289): 126/129 mates, 60/62 BOM as bool said; the turned mate is Ball 9 itself (row stays open per bool). NEW vs live in
  a04711: Extrudes 27/40/41/42 "non-manifold body" (live OK) + Fillets 7/8/10/12 errors: core's 64fceb4f22 or bool's e8c9da7289;
  bool, core, lead told 00:00; bool 00:4x: the Extrude errors are core's eval.rs refusal, bool rechecks Fillets 7/8/10/12 after core's fix. Log tmp/isaacrel-asm-isaac-ball.log (earlier debug run 781893ec90: drillrescore-asm-isaac-ball.log).
- HAND DRILL: DONE 12:50. Release ops build of 781893ec90 (has bool's 2fa6ed43a9) 67/67 -> ASM-HAND-DRILL-UNIFY-CONNECTORS [x]
  (3c171ec1b9). Debug build of the same commit 42/67 (+9 Part Studio fillet/chamfer errors): P1 ASM-HAND-DRILL-DEBUG-BUILD (bool),
  bool + lead told. Rescore when bool names a fix: bin/drillrescore.sh pattern (debug, vibex8 step-one.sh) + bin/drillrel.sh <sha>
  (release, step-one-rel.sh; rm vibex8 ~/agents/qa-bisect/target/release after: 8.8 GB).
- ISAAC BALL 9: broke at bool f06939ddf6; debug 125/129. bool 20:0x queued 29227417 (Extrude 14/16/23 fixed; bool: mates 125 -> 126,
  BOM 60/62; Ball 9 still fails at Extrude 26: keep its row open). qa-isaacrel (bin/isaacrel.sh, tmp/isaacrel.log, ISAACREL-DONE)
  waits for its subject "bool: an Add that changed nothing is fused again" on main, then asm-isaac-ball on a release ops build (vibex8).
- CUT 05:00 12-01 (lead): v0.4.79 from e41063e65 (CI 46515938505, user docs ALL-SAME, speed level). a61c066d HOLDs on speed:
  +23% on all 4 user docs vs 0.4.78 (hat15/15b/8 ~12.6 -> 15.6 s, AppleWatchDock 5.76 -> 7.07; compat/a61c066d.txt, speedtab.py).
  Cause (bool): e8c9da7289's Cut film check measured volume on every Cut; fix e624f79744 (bool-filmspeed, "bool: a Cut measures
  its part's volume only when a piece of it is under 2 um thick"). ARMED: qa-filmtrack (bin/filmtrack.sh, tmp/filmtrack.log):
  once on main, the compat loop's first finished check of a green holding it -> its speed line to the lead.
  Compat baseline is v0.4.79 since 12:17 (qa-relbase479 DONE; qa-compat-loop runs compat-loop3.sh 0.4.79, out
  compat/loop3-0479.out; last-checked 2232d6ec). 08:56: stopped qa-cut-0345/0450's leftover a61c066d re-checks (started 04:58 and
  06:04, after their verdict), which held the switch; check cut-auto.sh for why it re-runs a check after the verdict.
  qa-abe8c9 DONE 04:54: hat8 parent c60426c8 17.82 s vs e8c9da7289 21.59 s (+21%, median of 5, SAME): cause confirmed; lead + bool told.
  SPEED 12-01 evening: d715aad2's HOLD (hat8 +25%, AWD +38%) was a false one: compat timed an APP binary (CI artifact / watcher
  green) against the release's noshape-cli, on a loaded vibex8. Like for like (tmp/bis2/abci2.log, 18:11) d715 is LEVEL with 0.4.79:
  CI app vs CI app hat8 12.46 -> 12.1 s, AWD 5.78 -> 5.69; release CLI vs CLI 12.57 -> 12.62, 5.73 -> 5.72. Lead: may cut d715 as v0.4.80
  tonight. Removing the non_manifold checks changed nothing (tmp/ab715/ab.log); per-feature regen_ms level (tmp/ftimes). a61c066d's HOLD
  was real (release-CLI A/Bs). COMPAT FIXED 18:0x (lead): compat-check.sh builds the candidate's release noshape-cli in qa-bisect on
  vibex8 (~/qa-speed/bin/noshape-compat-cli, qa-compat.lock) and times every document with it vs the release CLI; build fails = no
  verdict.
- HOSTS RULING (DECISIONS 12-01 22:xx, lead/user):
  - (1) ui-parity parts run 3 app instances in one slot ticket. bin/uipparts.sh is 3-wide (UIP_SHARDS=3, displays <display>0..2,
    UIP_PART=75, UIP_RESUME=1 skips done out/<take>.json; bak .bak-1201). qa-dep5060switch: after dep5060's part 3, it stops dep5060
    and resumes the last 5 takes 3-wide (bin/uipdep5060r.sh). Each part logs which green's app it used: parts copy the newest green
    app, not the rerun's.
  - (2) A timing run holds its host: ~/qa-speed/bin/qatime <what> <cmd> on vibex8/9 (bin/qatime) = a SLOT_QUIET_OK qa ticket +
    ~/.slot-quiet (the cargo wrapper refuses builds) while it runs; builds already running get <=45 min; the mark goes on exit or
    hang-up (tested). Used by the cut compat checks (cut-auto.sh sets COMPAT_TIMING=1) and A/Bs (hb15.sh).
  - The per-green compat loop stays on a plain qaslot ticket (lead 22:1x): its speed numbers are ADVISORY. No speed alert or HOLD
    from them without a qatime A/B first (quiet host, like for like); the loop alerts on feature changes only.
  - compat-check.sh: no app binary at all now (COMPAT_BIN, the green/artifact upload and the green==G check are gone; it builds
    G's release CLI). compat-loop3.sh and cut-auto.sh no longer download CI artifacts. Baks *.bak-1201b. vibex8's
    noshape-compat / noshape-cand* deleted.
  - v0.4.80 published 21:43; the compat loop runs on 0.4.80 since 22:14 (compat/loop3-0480.out). a684ebda's alerts: 3 crash957 rows
    (01:29: lead/core cleared Chamfer 1 + Fillet 2, Shell 1/2 per core 19:2x: all four in accepted.txt for 0.4.80) + Move boundary 3's text ("outward" dropped, core ab60af0ef8: intended, in
    accepted.txt for 0.4.79 and 0.4.80, 22:28).
  NEXT (lead 18:5x): (1) DONE 19:01: qa-suites stopped after ui part 1/5 of 1201-1648-f8d9f243 (parts 2-5 dropped, no orphans)
  and runs bin/qa-suites-loop2.sh (depth reruns first; ui parts <= 450 scenarios). (2) crash957 DONE (below).
  (3) qa-relbase480 (bin/rel-baseline.sh 0.4.80): baseline switch once v0.4.80 (d715) publishes. (4) cut timers 03:45/04:50.
  qa-hb15 DONE 20:05: hat15b level like for like (0.4.79 13.85 s, 27e9fd3dbe 13.80 s, runs 12.9-16.5 s): spdnm's +19 % was load
  noise; lead told. bin/hb15.sh + ab5.py kept for a rerun (v0.4.80 point = d715aad2ed; the tag is a release commit off main).
  DEPTH 61-69 DONE 22:45 (3-wide on e5f9e8215, 113 takes in 47 min; suites/uipdep6169-1201, steps.txt): 56/113, 1947/2480 states;
  TICKETS b9ed937e71 (8 psui + 7 core rows); psui, core, lead told 22:4x.
  DEPTH 70-74: qa-dep7073 (bin/uipdep7073.sh, display 526, suites/uipdep7073-1201): takes [a-z]+(70..74)-*; 70-72 (fs70, ic71, iso72) on main, waits for ec73 + a *74 take (live 23b89721).
  DEPTH 75-77: qa-dep7577 (bin/uipdep7577.sh, display 527, suites/uipdep7577-1201): [a-z]+(75|76|77)-* + ahc68-*below* retakes
  (live bdf8b91d); waits for a *77 and an ahc68 below take on main, then green holding them 30 min.
  Plus ch53-tangent-propagation, mi54-feature-fillet, fv51-asymmetric, gu57 x4: live's Fillet 4 mm / Gusset 20 mm were account
  leftovers (live 22:3x, remembered added in b76eb6bef5); the unit waits for green's ch53 take to have "fillet" in remembered.
  01:32 core accepted crash957 Fillet 1 (c1fee9fd53, live FILLET_OVERLAP) + cli-fillet2-segv Fillet 4, cli-chamfer-hang-pre Shell 4,
  cli-delete-crash Shell 2: all in accepted.txt (0.4.80); e7c0e9cb's alert fully cleared, lead told.
  Plus batches 50-69's 36 curves-fillet takes (cv50, ec67, tc66; suites/uipdep7577-1201/extra.txt): core's start-loader fix
  (queued 2314ebbf, "core: ui-parity start splines take the end derivatives ...") changes that start. qa-dep7073 and qa-dep7577 both
  wait for that subject in green's log (stopped/edited/restarted 22:5x). core: ft63-face-flip and en60-part-body are live failures
  (live 352a4fb8ae, landing with batch 78: live_defects from s13 / s4); rc68's 0 mm after Process is psui's. psui, core, live, lead told 22:3x.
  qa-spdnm (bin/spdnm.sh, tmp/spdnm.log): core's one-check fix 3e0eb13a02 vs 0.4.79 on hat8/AWD/hat15/hat15b once on main.
  crash957 DONE 19:11 (44feae2a54, sent to core): Shell 1 Warning (shells), Shell 2 Error in 650 ms, 12100.56 mm3; doc 33.06 -> 3.88 s.
  core 19:2x: ticket Chamfer 3 (ours 1075 ms on the shelled body) only if live is >= 2x and >= 100 ms faster. Asked live
  (REQUESTS "qa 12-01 19:15 UTC: chamfer3-957", input qa-scratch/live-in/c3-957/pre-chamfer3.x_t); the waiter watches for it.
  dogbone DONE 20:35 (sent to core): cf-sheet-metal-overcut-dogbone 10/10 (was 2/10), custom 5/5; wt-x9 removed.
  Cut timers qa-cut-0345/0450 (and 1545/1650) armed daily.
  CUT 12-02 05:03: GO to lead, c31708d4 vs 0.4.80, correctness only (lead 04:2x: its check was 3rd in vibex8's slot queue).
  bin/compat-split.sh (user docs on vibex8 at nice 19 outside the slot: private docs never to a third host) + compat-split2.sh
  (tickets + authored on vibex9 at nice 19 outside qaslot, which my ui part held); userdocs.py QA_NOTIME=1 skips retiming.
  Out compat/c31708d4-correct.txt: user docs ALL-SAME, ticket rows = e7c0e9cb's accepted rows. The timing checks (loop's qaslot,
  cut-auto's qatime) stay queued on vibex8. Old split's vibex9 flock waiter (ssh gone) dies on its first write.
  DEPTH 78-87: live 5dbc2b7f (queued 04:53; wr83 cp84 rb85 th86 cc87 + 78-82): new rerun group once on main, not made yet.
  DEPTH 96-97 (Transform, Circular pattern; live, queued after ae13ae71): qa-dep9697 (bin/uipdep9697.sh, display 531,
  suites/uipdep9697-1202) waits for a *97 take on main + green holding them 30 min. 88-95 landed as ae13ae71 11:4x.
  DEPTH 88-95: live a460e0e7 (queued 09:2x; df88 mf89 fb90 fl91 rf92 sw93 pl94 mc95, 96 takes, docs/parity/<tool>-live-1202.json):
  qa-dep8895 (bin/uipdep8895.sh, display 529, suites/uipdep8895-1202) waits for a *95 take on main + green holding them 30 min.
  MCB (core 11:1x): ops_harness moveCurveBoundary fix-forward de735440cb -> rerun takes on starts curves-fillet, spline-parts,
  spline-fillet-asm (134; batches 70-77 left to qa-dep7073/7577): qa-uipmcb (bin/uipmcb.sh, display 530, suites/uipmcb-1202) waits
  for green containing de735440cb. Score vs the previous runs of the same takes; tell core.
  psui acaa3729b8 (rc68 replay: std buttons get a ui_script mark) lands after 2373651c; rescore rc68 after it.
  HAND START 12:4x (lead: triggers hadn't fired, green cca6f633e lagged main): qa-hand7095 (bin/run-hand7095.sh, log
  tmp/hand7095.log, HAND7095-DONE) runs bin/hand{8895,7887,7577,7073}.sh in order, each its suite dir (88-95: tree main ee28fec474,
  app green cca6f633e, no ui-parity tool change between). qa-ab1151c (bin/ab1151c.sh, log tmp/ab1151b/log): main ee28fec474
  (has f078bc846b) release CLI vs 0.4.80: done, see SLOW1151. The old qa-dep7073/7577/7887/8895 and qa-ab1151b units are stopped.
  SLOW1151 CLOSED 13:0x: core's f078bc846b on main ee28fec47: slow1151-pre 1.018x, -before-extrude 1.018x vs 0.4.80 (qatime ab5,
  tmp/ab1151b/log); SPEED-CHAMFER-CONVEX-PIECES verified, TICKETS 84be62cad1.
  VERIFY DONE 09:1x (skasm for the lead): long press (7892fe749), origin corner marker and spline placed points (0abdfb955)
  all VERIFIED, TICKETS 04411516e3; skasm and lead told.
  70-77 triggers: core's start-spline commit 3f21f74153 rides in core-tag 2f63f3fb (requeued 07:20); the units match its subject.
  DONE 14:55 (TICKETS 6eaabb70e5, core/psui/live told 15:0x): uipmcb 95/134 scenarios, 1709/1993 (6 up, 7 down: P1
  TRIM-CURVE-EXTEND-EMPTY-RED core, regression of 59efb3c35f; bin/uipdiff.py old new compares uip.logs); 88-95 36/96, 1740/2485
  (live: no "remembered" in df88/fb90/pl94/sw93, 26 takes; psui: ui_script dropdown:* + unindexed Opposite direction, 18 takes;
  core 4 rows). hand7095 now on 7887, then 7577, 7073: score each, file by owner, tell them + lead.
  SUITE LOOP YIELDS (lead 14:5x: it starved the reruns): qa-suites-loop2.sh pending() also waits while qa-hand7095 is active;
  qa-suites-pause (bin/suites-pause.sh) stops qa-suites at the current run's "run done" and restarts it on the new script.
  Waiter: bin/wait4.sh (run_in_background, <=115 min, re-arm): SPD30REL, cut-auto.log, qa cut lines, the count of " done " lines in
  tmp/hand7095.log, units qa-hand7095 qa-dep96102 qa-chk481.
  15:5x: 7887 SCORED (first run of 78-87, no older run): 87/122, TICKETS 89506ca2b7 (P1 GUSSET-FRAME-CORNER-ERRORS core 10 takes;
  bc82 x12 = live's missing remembered; Wrap/Composite curve/Move boundary/Ruled rows core+psui); core/live/psui + lead told.
  bin/uipshow.py <suite> <take> <step> prints live vs ours at a step (uip.log steps are 1-based = states[step-1]).
  CUT BASELINE 0.4.81 (15:48, qa-relbase481: the switch had never run, loop was on 0.4.80): vibex8 ~/qa-rel/0.4.81 SHA256 ok.
  qa-chk481 = compat-check.sh 0.4.81 ee28fec4 (COMPAT_TIMING, no corpus; writes cut-pick ee28fec4); qa-loop481 then sets
  last-checked ee28fec4 and restarts qa-compat-loop on 0.4.81 (I stopped its redundant 7c811e8a check). 0.4.80 results kept as
  compat/{ee28fec4,7c811e8a}-vs0480.txt. 16:50 qa-cut-1650 = cut-auto.sh verdict on ee28fec4 vs 0.4.81 (CI 4aafef9f still running).
  16:36 CUT VERDICT GIVEN: GO ee28fec4 vs v0.4.81, correctness only (bin/compat-split3.sh = qa-split481: user docs vibex8 nice 19,
  tickets/authored vibex9 nice 19 outside qaslot; compat/ee28fec4-correct.txt). TICKETS ef9e48ded0: SHELL-GPF-CRASH957-GEOMETRY (bool,
  not messaged: 212k) + RELEASE-CLI-NOT-ITS-COMMIT (lead P1: v0.4.81 artifact = 0.4.80 on cli-delete-crash, qa's c31708d4 build not).
  16:5x: 75-77 + 70-74 SCORED (first runs; hand7095 DONE 16:48): 7577 48/81, 7073 24/60, TICKETS 6136b25530 (live: 73-74 seeds
  lengths under "" not "length:Millimeter"; psui: ISO-CURVE-ADD-CURVE ui_script array add button, MIRROR-FEATURES-ORDER; core:
  OFFSET-CURVE-TYPE-SWITCH-RED, BODY-DRAFT-*, 3D-FIT-SPLINE-EDGES, FIT-SPLINE-MAX-DEVIATION, core not messaged: 231k, lead asked
  to relay). live + psui + lead told. 73-74 seeds fixed by live 590935c377 (lands after batch 105): qa-dep7374 (bin/uipdep7374.sh,
  display 532, suites/uipdep7374-1202, 24 ec73/os74 takes) waits for its subject on main and in green, then reruns.
  qa-addbtn DONE 06:30 (app 601dbed6c): psui 1bac57294f verified, 2/24, 388/740; next diffs TICKETS 0d15289dd2 (ADDED-ARRAY-ITEM-*). psui took
  MIRROR-FEATURES-ORDER; SWEEP-FAILS-IN-LIVE (core, sw93 x3) filed bd27430dcb from psui's finding.
  SPEED-CHAMFER-TANGENT-ARC (core 0bff3624 queued, 226 -> 108 ms): qa-ch3time (bin/ch3time.sh) waits until the compat loop has
  checked a commit holding it, then qatime A/B on vibex8 (crash957 rolled back after Draft 2, 2 mm tangent chamfer on the arc at
  (51.829,0,-1.867), Chamfer 4's feature_list regen_ms, 5 x A/B; compat/ch3time.txt). Pre-fix, untimed: 4aafef9f 209-273 ms
  (12121.459 mm3), v0.4.81 525 ms (12120.065). Live 7 ms.
  Lead 20:1x: also c2-curve-pattern-composite Curve pattern 1 after core 53d59808 vs live 318 ms: qa-cptime (bin/cptime.sh, same
  trigger, doc vibex8 ~/tmp/qa/cp/src.noshape from a parity run; compat/cptime.txt). Pre-fix untimed 4aafef9f: 5.9-6.3 s (Replace
  face 1 343-369 ms). Report both to the lead in one line each. crash957 Chamfer 3 geometry row closed (93fa951b7f, no live rebuild).
  22:02: v0.4.82 CONFIRMED (compat/rel482-confirm.txt REL482-DONE 22:01; reported to the lead): cli-delete-crash Shell 2 Warning,
  Part 1 41203.21 (75 faces); cli-shell-gpf Part 2 53628.96 (112 faces), Parts 1/3 56213.73; crash957 Part 1 12102.81 (54 faces).
  Baseline: vibex8 ~/qa-rel/0.4.82, qa-compat-loop = compat-loop3.sh 0.4.82 -> compat/loop3-0482.out.
  qa-ch3time / qa-cptime use the 0.4.82 CLI as A; report each re-time to the lead in one line (median vs live 7 / 318 ms).
  01:0x 12-03 DEPTH 96-106 + RESEEDED DONE: 143/240 (5296/6773), suites/uipdep96106-1202; filed ebf7f92de5 (section qa 12-03 01:0x:
  psui 7 rows incl. regression PRESELECT-FILLS-FRAME-GROUPS (639e2d6001), core 5 rows + ENCLOSE / CONSTRAINED-SURFACE sub-bullets;
  DEPTH-73-74-REMEMBERED-UNITLESS and BRIDGING-CURVE-REMEMBERED verified); psui, core and the lead told.
  Re-times DONE 07:02 (601dbed6c release CLI vs 0.4.82, told lead + core, TICKETS c749ac96a4): Chamfer 4 110 vs 203 ms (live 7);
  Curve pattern 1 852 vs 4418 ms (live 318), Replace face 1 18.5 vs 223. The cp doc now lives in vibex8 ~/agents/qa-keep/cp (~/tmp pruned).
  qa-dep107112 (bin/uipdep107112.sh, display 531, suites/uipdep107115-1203): batches 107-115 (108 takes; 107-111 on main 05:0x, 112-115
  queued as live's a4325021) once 'depth batch 115:' is on main + green.
  Waiter wait4.sh: qa-dep107112 + 'qa cut' alerts (re-arm after each fire). Batch 116 (ec116, live d7995f9b) goes into the next depth rerun.
  qa-tabwatch (bin/tabwatch.sh, since 11-18; guard for the fixed P0 DOCK-TAB-SWITCH-TRAILING-FRAMES): lead 12-03 07:2x narrowed it to
  psui commits touching tab_thumbs.rs, workspace.rs, app-core tab_thumbnail.rs / start_thumbnail.rs / ui.rs (paths, not subject words);
  tabrel.sh A/B vs v0.4.53 on vibex7 unchanged. Last: 601dbed6 89-92.5 ms vs v0.4.53 93-93.5 (live tab switch 2.3-2.7 s).
  04:50 qa-cut-0450 verdict: GO e46739b2 vs 0.4.82 (all user/ticket/authored SAME, SPEED OK; compat/cut-1203-0450.txt); told the lead.
  03:45 check c814637e: corpus britatap 12/21/11 -> 14/25/13 = core's intended 0dbd7a4e26. ch3time/cptime now wait on core's commit
  subjects (not SHAs: a rebase changes them). NEXT: re-times, Add-button rerun, 107-112 as their commits reach main + green.
  01:0x disk (lead): qa-scratch 15 -> 5.8 GB by exact name (suite app copies, uncited loose shots/docs > 12 h, rel/0.4.75-76, 3 uncited
  old suites, 2 uncited maker-flow outputs); kept all TICKETS/handoff-cited paths and suites/last (1201-2246-e7c0e9cb).
  19:2x accepted cli-delete-crash Shell 2 0.4.81 Error -> Warning (0039; compat/accepted.txt). v0.4.82: macOS re-run, not out at 20:0x. 36 cv50/ec67/tc66 takes as uipmcb (uipdiff 0 up/down).
  16:50 qa-cut-1650 auto verdict: GO ee28fec4 vs 0.4.81, SPEED OK (compat/cut-1202-1650.txt). qa-compat-loop on 0.4.81.
  RELEASE-CLI-NOT-ITS-COMMIT closed not a bug (lead 16:4x: /opt/occt had 0039 ahead of its land; 52907b1b9e). v0.4.82 cut from
  ee28fec474: qa-relbase482 (rel-baseline.sh 0.4.82: CLI + compat loop baseline once published) and qa-rel482c (bin/rel482-confirm.sh:
  0.4.81 vs 0.4.82 on cli-delete-crash/cli-shell-gpf/crash957; expect Warning + 41203.21, 53628.96/112 faces, 12102.81/54 faces;
  compat/rel482-confirm.txt, REL482-DONE) -> confirm to the lead.
  Seeds reach any parameter (apply_remembered sets all saved values, hint or not). qa-bisect worktree users take flock qa-scratch/qa-bisect.lock.
- DEPTH 50-60 DONE 22:24 (parts 1-3 green 37c1e7927, last 5 3-wide on e5f9e8215; suites/uipdep5060-1201, steps.txt): 90/125
  scenarios, 2776/3163 states; TICKETS 6f02d927d2 (8 psui + 3 core rows; dp59 x6 = ui_script opens two-blocks' asm tab). core:
  fb55-bnd-uv fixed in a change landing tonight. DEPTH 61-69: see NEXT (pc61..cl69, ahc68, retakes 66694ad269). RULE (lead 17:0x): one rerun per new batch group, newest first;
  old reruns dep19..dep44 DROPPED (units stopped 17:0x; their takes run in the next full ui-parity suite). Depth reruns go ahead of
  qa-suites: bin/qa-suites-loop2.sh waits while an active qa-dep<N> has its green and no -DONE; qa-suites-swap (bin/suites-swap.sh,
  tmp/suites-swap.log) moves qa-suites onto it when the running iteration ends (never mid-run). Kept: qa-dep5060.
- DEPTH 45-49 DONE 21:29 (green aa4cf0fb3 of 07:20): 17/41 scenarios, 1335/1551 states; 13 psui rows in TICKETS (8ba26867a4,
  "qa 12-01 21:3x"), psui told. DEPTH 50-60 running since 19:18 (parts 1-3 of 4+).
- BATCH 30: DONE 02:47 12-01, GAPS none (alert 02:4x). Release 101ffc6f81 (vibex7 ~/qa-speed/spd30/noshape-rel), 02:00 window,
  5 reps per model vs live docs/parity/speed-live-1130.json (copy tmp/speed-live-1130.json). cov2 (116 features): ours <=25 ms to
  the first frame, <=615 ms settled (earlyok; live 3990); step board (148 parts): <=14 / <=121 ms vs live 40-3230. Results
  speed/spd30/rel/all (step from rel/out, cov2 from rel/out2). One cov2 app run hit the app's 180 s ui-script watchdog (r2-r5 no
  recording; r1 just fit): gen-spd30.py (bak .bak-1201) now writes cov2 as -p1 (view, 48 steps) and -p2 (list, 45 steps) from a
  fresh open each; spd30-cmp.py folds -pN into the model. Rerun bin/spd30-cov2b.sh (sc2c, NOSHAPE_UIP_LOGS=1) 02:31-02:47: 10/10.
  Regenerate: bin/gen-spd30.py speed/spd30/sc2 5 /home/ngyekta/agents/qa-keep/spd30; score: bin/spd30-cmp.py <out> speed/spd30/labels.json.
  The "load" line in run logs is blank (ssh quoting); psui's single-input timings agree (no input over the bar).
- RUNNING / ARMED (score each when done, rows by owner; wake.sh lists them): qa-mf39 (39 + 69 + 71 rerun on vibex9; 69 DONE
  08:35: 85 steps, SAME as 11-25 (step 77 fails as before); 71 rerun 11:48 failed s14 again: the CELL's fault (bare {"field": ""}; psui bc72425089 made a Hole's unlabelled boxes
  field #n) -> hm2/wf/71 now index 0 (bak hm2/71-*.bak-1130), qa-mf71 reran it: DONE 13:05, SAME as 11-25 with no failed steps (wfreg), no row),
  39c rerun (qa-mf39d) DONE 17:25 on cfff62aa4: 56 steps, none failed (wfreg NEW: its first complete run), no row.
  qa-mf39c (39 with capped waits, after MF39-DONE); uip.lock queue on vibex9: dep16b, dep19, dep20, dep21, hole17, lv0774, ps289,
  skdim18, skdim18b (ver2 DONE 21:08, scored, TICKETS 38ce0d42d9); armed on presence in green: qa-dep2324, qa-dep25, qa-dep26,
  qa-dep2728, qa-dep29 (tmp/dep29-files.txt blobs), qa-dep31 (sk31), qa-b30wait. Score uip suites with bin/uipsteps.py.
- qa-dep3233 (bin/uipdep3233.sh, display 513): live batches 32+33 (17 b32-* Booleans + 15 b33-* sketch to solid; 270da9bb72,
  781893ec90) once green holds them stably -> suites/uipdep3233-1130; also compare live's docs/parity/boolean-live-1130.json and
  sketch-solid-live-1130.json (parts/faces/volumes/bboxes per step). qa-dep3436 (bin/uipdep3436.sh, display 514): batches 34-36
  (41 sk34/sk35/sk36 takes, entity positions per step; data docs/parity/sketch-{solver,constraints,tools}-live-1130.json) on
  presence -> suites/uipdep3436-1130. qa-dep37 (bin/uipdep37.sh, display 515): batch 37 (14 sk37 takes, live 0c63ef5e47) on presence in green -> suites/uipdep37-1130. qa-dep38/39/40 (bin/uipdep38|39|40.sh, displays 516/517/518): batch 38 (13 sk38 takes, on main 5e37bbf156/31abcf439e), 39 (sk39, on main 555affc356) and 40 (asm40, on main 2fbdafbf0f; also compare live's docs/parity/assembly-mates-live-1130.json); qa-dep41/42 (displays 519/520) for asm41 / asm42 (relations, patterns, Replicate), queued at live: each starts on presence in green -> suites/uipdep<n>-1130. qa-dep43/44 (bin/uipdep43|44.sh, displays 521/522): batch 43 (11 asm43 takes, on main 1cf4ed984a) and 44 (exp44/imp44/app44/mea44, on main 20:58; also compare live's docs/parity/export-import-live-1130.json). Compat loop switched 09:29 (newest 3-platform green 175bc6c4 already checked: no new alerts). Open to the lead: qa-land-footer (branch agent/qa-footer kept).

## Open items
- **Speed (P0)**: owners got their slower-than-live documents 11-15 (blend, core, bool, bool2, dx, skasm; archive has the
  list). Re-list what is still slower after each valid nightly row.
- **Speed rule**: DECISIONS 9e5b481d4 (>= 100 ms and >= 2x on a user action; P0 = >= 20 % and >= 100 ms, A/B >= 5 runs on one host).
- Agent ids: only /root/lead-scratch/roster.md (read before every message_agent). No qa script holds agent ids.

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures). hat15 vs 0.4.43 always DIFFs (Fan Riser +5.83 mm³, STEP reference 51188.66 -> .65): known.

## Tools
- userdocs.py <cliA> <tagA> <cliB> <tagB> <doc>...: fresh 600 copies in ~/tmp/qa/ud-<pid>, per Part Studio feature status /
  message and parts (faces, edges, vertices, volume); prints SAME / DIFF. Uses store/sig.py + bin/nscli.py.
- Latency (/root/qa-scratch/lat/hat): mkscen.py <out> <doc> <face x,y,z> <feature> <field> <value> <rounds> <filter>;
  split.py <name> [tabs] (one round per file: the runner's 180 s cap); lat-priv.sh <doc name> <scenario prefix> <open rounds>
  (APP, XD, DOC env; NOSHAPE_FRAME_LOG + NOSHAPE_PERF=1); lat-open.py <dir>; ../lat-steps.py <scenario> <frames log>.
  quitv.sh <runs> <scenario> <app>... (XD, SD env) for crash loops; quit scenarios qa-asm-a / qa-tabs / qa-edit.
- One feature's own result: bin/feat-at.sh <doc> <feature> <cli>... (on a vibe host: later features suppressed on a copy, status, ms, parts).
- A/B: bin/ab-feat.py (2 CLIs), bin/abn-feat.py <runs> <cli,cli,..> (n CLIs; full paths, no ~), bin/ab-sum.py <jsonl> [live-regen.json].
  Since 11-17 10:50 both write "parts_same" (each CLI's final parts on a fresh copy, outside the timed runs; scp sig.py + nscli.py
  beside them, else None). parts_same False = the builds model different geometry: no regression claim from such an A/B.
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/agents/qa-keep), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.
- Private documents (hat8, hat15, hat15b, dock in vibe5 / vibex7 ~/lead-private) only as mode-700 copies in ~/tmp/qa on a
  host, deleted after; never in the repo or tickets.

## Hosts
**11-18 13:15 (lead): suite stages take the slot per step (suites-rest.sh: the build, each assembly, the exchange suite; suites-models.sh:
the build and the run), never for a whole stage (it held vibex8's slot 10:26-13:10). vibe2 OOM'd at 12:35 (30 GB): one qa build there at
a time (tabrel.sh builds with 4 jobs). Run 1118-0505's assembly stage re-runs per assembly (unit qa-rest-redo2, then the loop restarts).**
**11-18 08:00 (lead): ui-parity suite stages never on vibex7 (core / blend's build host; my shards held its slot 05:06-08:00):
vibex8 (<= 3 apps, slot) or vibe2. qa-suites.sh UH defaults to vibex8 now. vibex7 keeps the 02:00-04:00 window, compat and
the private-document runs. Binary uploads go to <path>.new + mv (an scp onto a busy binary fails).**
**11-17 21:23: land queue on vibe2 (user's server; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`); vibex7 drains its
queued changes. land-footer lands through vibe2. No suites on vibe2. Private docs stay on vibex7 ~/lead-private.**
**11-17 17:45: hosts renamed (user): vibex6 (watcher), vibex7 (land queue, ~/lead-private: hat8, hat15, hat15b, the dock),
vibex8; vibeN names are the user's own servers. qa's scripts, units and this handoff use vibexN.**
**11-17 17:20: vibe5 gone for good (lead), vibe3 gone; no qa script names either (the lock is qa-scratch/qa-host.lock).
vibex7 ~/lead-private has all four user documents (hat8, hat15, hat15b, the dock). One-off vibe5 scripts in bin/retired; the
local lock is still named vibe5.lock. Older host notes: archive. Heavy runs through `~/bin/slot` (DECISIONS 11-15).


## Earlier (12-10 02:52 UTC)
- v0.4.92 re-cut on green a0a4a6f71 (v3 5d273877fc + Draft opt-out ffb982a761): NO-GO (lead agreed; 05:00 cut skipped). Speed GO (5 docs
  0.93-1.04x of CI v0.4.91, features same; recut.txt), vibex9 compat a0a4a6f71-x9.txt: authored ALL-SAME, NETSTORE 7/7. BLOCKER:
  cli-shell-gpf Shell 3 Error 'Could not shell part with selections.' (Ok in v0.4.91, 0.4.89, cand cc4074a1; Error in bool-v3 and its
  base 45539ae423). cli-suppress-stall / cli-delete-crash diffs = part order only (bool 4c4e18c4bd, intended).
- Unit qa-shellgpf (bin/shellgpf.sh): checks current green, then bisects cc4074a17f..45539ae423 (first-parent, unslotted rb.sh release
  CLI builds on vibex9 via worktree qa-bisect) -> /root/qa-scratch/speed/bis0492/shellgpf.txt, "FIRST BAD ...", SHELLGPF-DONE.
  NEXT: file a P0 TICKETS row to the culprit's owner, message owner + lead (cc), <= 5 lines. Geometry suspects: core a12d52ca9e,
  521abfd0e3, cf15b7d841, f7234b658e; bool 20f13cf5e1; skasm cb9129712b. A fix green by ~16:00 makes the 17:00 cut: then re-check only
  the blocker (userdocs r0491 vs green CLI on cli-shell-gpf) + compat-x9.
- Rule (lead 12-10): a blocked release check (slot order etc.) -> message the lead at once. Slot tickets <= 90 min; uip-verify batches
  <= 7 takes per unit.
- ue470: ue470d 0/14 stopped at s102 (live HORIZONTAL / ours PERPENDICULAR = skasm's c0c58b5bbe). All 28 takes requeued as qa-v-ue470f1..f4
  (7 each), waiting for "a level met on a used edge stays horizontal" in a green.
- Armed rescores: qa-v-l2fix (live2 retakes 4d4626f264: asm-replicate-match-order, import-two-steps-toast-queue, dr454-hole-table,
  dxf485-insert-fix), qa-v-dxfrow (sketch-insert-dxf-select-row, 6b73f9643a), qa-v-b472c, qa-v-bk471, qa-v-bk471dv. Score each on finish.
- 12-10 00:40: killed my overrunning uishards part on vibex9 (exact pids) for the compat; qa-suites continues with later parts.
- Hosts: vibex9; vibe2 via ~/bin/slot (free -g >= 15). Private user docs only on vibe2 ~/lead-private (mode-700 copies in ~/tmp/qa,
  deleted after). compat-check.sh user docs + nightly.sh on vibe2 (backups *.bak-vibex8). Running: qa-depq run-1750, qa-compat-loop,
  qa-suites, qa-nightly, qa-redo-bo463. live REQUESTS: qa 12-10 asks only ps-box-drag-ends-on-plane (FEEL-PS-BOX-DRAG-HOVER).
- Helpers on vibex9 ~/agents/qa-keep/bis (tools/userdocs.py; r0491-cli, recut-cli, bool-v3, qa-4a6b: delete bool-v3/qa-4a6b once the
  blocker is filed). Waiter: bash /root/qa-scratch/bin/wait4.sh (re-arm on every fire). Notes: /root/qa-scratch/resume.md.

## Earlier (12-09 00:4x)

- Cut 12-08 17:00: GO 16:11 on b1134a7e; its full vibex8 check (16:51) matched 9cee5626's triage, no timing gap (TRIAGE 16:51).
  7eda2b2e compat 19:27: TRIAGE EXPECTED 19:28 (rows as b1134a7e, corpus as 9cee5626). Write a TRIAGE line for every new ALERT
  batch; only changed counts or Ok->Error need an owner. Timers qa-cut-0345/0450/1545/1650 (never stop transient timers).
- Hosts: qa UI runs on vibex8 through qaslot (one qa job at a time); suite 1208-0625-4c486a54 on vibex9.
- Waiter: bash /root/qa-scratch/bin/wait4.sh (run_in_background, timeout 7200000; re-arm after every fire; after adding a unit to
  its list, TaskStop the running waiter and re-arm). Armed units (uip-verify-d.sh <agent> <subject> <since> <label> <takes>):
  - qa-v-ue470c: the 9 part-a ue470 takes retaken by live2 (d8815952 + point-on-front 9681249266, seeds restored there), waits for
    my queued seed "qa: ui-parity: the ue470 takes' Hole seed starts in Metric" (land #2 at 21:20). Send skasm the first divergence
    left (row UE470-SKETCH-CLICK-PICKS-RIGHT-PLANE is TO RESCORE: ue470a scored the old takes on 9f9f8efd).
  - qa-v-ch472: mistake-chamfer-too-big-some-edges with my seed (5526f561d4, remembered chamfer width 1 mm) -> MISTAKES-ROWS.
  - qa-v-b472c: core 6e409ca5 (landed f08cf4d22f, B472 rim blend): fillet + chamfer too-big-some-edges.
  - qa-v-sk1a51: skasm 1a514020 (416cd82bdf) + e59a692a (ffde2a0ef4): of468-offset-face/-drag/-typed/-preselect (OFFSET-FACE-PICK
    Measure readout + preselect o) and asm453-hud-commit-then-drag (ASM-453).
  - qa-v-cd458: live2 9e4ce6cb "live-only reader steps (js) dropped" -> cd458-arc-end-hover.
  - qa-v-bk471: live2's B500 retake of bk471 (grep "bk471"; re-arm if the subject lacks it): 4 bk471 takes (second Dimension
    without hovers in the old takes). 23 takes with page-acting js steps get retaken by live2 (bu486/488/489, sp490, dr454/481/483/
    487, dxf485, gt477, gt479-click).
  - qa-redo-bo463 (psui keepTools seed), qa-depq (depth loop; run-2257 1/6 sent to live), qa-suites.
- Filed 12-08 evening (owners told): 3cc3ad6ee1 (batch 472 3/6: VB-PLACE-LENGTH verified, new SKT-CPARC-END-VERTICAL, Fillet
  too-big tooltip stays after OK), ffca3a8dde (skasm 13 takes 7/13: MIRROR-ABOUT-POINT, ARC-CENTRE s38 verified; OFFSET-FACE
  Measure missing), 3176e7fe6c (core 3d9f817a2d 2/6; core was over cap, lead told), 76ea82730d + 71e30e83c5 (ue470 rows),
  0524de302f (ue470 part b on ff830064: s81 passes, new P1 UE470-LINE-PERPENDICULAR s95).
- Waiting on live: dr454-hole-table retake commit (DEPTH-2021-SKETCH-DRAWING), asm-replicate-match-order retake.
- skasm still open: cp465 s60, ta466 s25, sf468 (focus after fillet), sketch-hover-over-a s54.
- Disk 12-08 23:0x: qa-scratch 14 -> 5.8 GB (lead's ask); kept the active and latest suite runs and every cited folder.
- Notes: /root/qa-scratch/resume.md (running log).

## Done 12-03 (reported)
- 11:3x UI-DUMP-SKETCH-MEASURE-PANEL to psui (3dabb3f07b); full suites dead since 12-02 15:12 found and fixed (lead told).
- 10:1x tc66 verify: core 499a87d55a fixes TRIM-CURVE-EXTEND-EMPTY-RED ([x] 9338f706a8); next diffs to psui CHIP-NAMES-CURVE-VERTEX, PRESELECT-TRIM-CURVE, core TRIM-CURVE-FAIL-FIELD.
- 09:3x depth 107-115 first run 72/108 (2680/3042): TICKETS 1bed3bfd17 (psui 20 takes, core 16); psui, core, lead told.
- 04:50 cut verdict GO e46739b2 vs 0.4.82 (user/ticket/authored SAME, SPEED OK). 03:45 check c814637e: corpus britatap
  12/21/11 -> 14/25/13 = core's intended 0dbd7a4e26.
- Add-button rerun (24 takes, app 601dbed6c, suites/uipaddbtn-1202): psui 1bac57294f verified, 2/24, 388/740 states; TICKETS
  0d15289dd2 (psui ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS, ADDED-ARRAY-ITEM-FOCUS; core ADDED-ARRAY-ITEM-EMPTY-QUERY-ERRORS).
- Re-times on 601dbed6c's release CLI vs 0.4.82 (qatime 5x A/B vibex8; bin/retime601.sh, ch3time601.sh, cptime601.sh,
  cpretime601.sh; compat/ch3time.txt, cptime.txt; TICKETS c749ac96a4): crash957 Chamfer 4 110 vs 203 ms (live 7); c2-curve-
  pattern-composite Curve pattern 1 852 vs 4418 ms (live 318), Replace face 1 18.5 vs 223 ms. The cp document is kept in
  vibex8 ~/agents/qa-keep/cp/src.noshape (~/tmp is pruned after 12 h: keep re-used inputs in ~/agents/qa-keep).
- 01:0x depth 96-106 + reseeded takes: 143/240, TICKETS ebf7f92de5. Disk: qa-scratch 15 -> 5.8 GB by exact name.

## Moved here 2026-12-26 07:45: releases v0.4.111 to v0.4.116, notes 12-20 to 12-26

### RESUME (2026-12-26 07:33 UTC)

**v0.4.116 = e69cb64671 is out (05:48), GO on Linux, macOS and Windows.** Its 195 documents' states have run in vibe2's slot since 07:32 (unit qa-rel0116; `ssh vibe2 'wc -l < ~/tmp/qa/relstatus-0.4.116.jsonl'`; RELSTATUS-DONE in compat/rel-0.4.116-status.log). **bool's gate for the Linux fix waits behind it: tell the lead when it ends.** UPDATE-CHECK-DOCUMENT is on main (634e39e44b).

**Lead's list of 07:32 (17:00 commit named about 13:00):**
1. **First look at main 2c61d0be87** with what runs on the Macs, against v0.4.116. Units started 07:32: qa-clis-2c61d0be (macOS CLI only), which the others wait for: qa-picks- (Shell picks), qa-shapes-, qa-candfil- and qa-cand43- (fillets), qa-featspeed- (times; compat/featspeed/2c61d0be.txt), qa-asmopen- (compat/2c61d0be-asmopen.txt). By hand once the CLI is on ymini2: infento's studios (below). Not on the Macs, so not started: Linux CLI, private documents, corpora.
   On main since v0.4.116's look: core-regr, skasm-middle, asmopen 7b42d997, psui-land1 f3d51ae0, bool's 33 s Shell and bent tubes 7774e337, 217 icons in two tones, drag marks 72bbc790. Coming by 12:30: core-mf1 (Move face hang), Move face 2, b11, bool's Linux fix, design's sizes.
2. **spark:** the two tickets for 777cfec5 (b9 takes, Classic screens) are withdrawn. qa-verify116 stays and plays after skasm's b17, design's four compares, look's and psui's (about 10:30).
3. **SPEED-GAMMA** (568 ms, live 246: Boolean 2 367, Import 1 98, Move face 1 67) **and SHELL-HANG-SHELL5-SPEED** (1.12 s, live 0.32): the rows have these numbers (a70a782694); still wanted: what takes the time inside Boolean 2 and Shell 5 (`sample` on the Mac).

- **"To verify" rows:** done so far with v0.4.116's CLI: bool's four Shell rows, FILLET-RANDOM-STANDOFFS, OPS-TANGENT-MATE, CUT1214-SHELL4-BOP-GPF, three speed rows, old copies removed. qa-verify116 on spark plays the 99 takes that 26 more rows name on v0.4.116's app (suites/main1224/63a93a01-verify116.txt); then `python3 tmp-em/verres.py <that file>` prints them by row: tick or reopen. Then DRW-ESC-ENDS-TOOL's drw-dimension takes.
- **Infento and Move face (core-mface, when on main):** ymini2 qa-cut/infento: `bash infrun.sh <cli> <tag>`; v0.4.116's state is in v116-*.json: Studio 1dc32b 5 errors (Fillet 3, Extrude 51, 42, 79, Fillet 12), 74d3d6 one (Fillet 10), f0eedd three (Fillet 3, Fillet 2, Chamfer 2); scissor-lift's Move face 2 over 120 s.

**17:00 cut (the lead names the commit about 13:00):** `bash bin/start117.sh check`; `python3 tmp-em/mk117.py; python3 tmp-em/mk117b.py`; `bash bin/start117.sh <sha> <CI>`. It starts everything: samekern, corpora (up to 6 processes), private documents on vibe2, Mac against Linux, times, Shell picks, fillets, loopcheck, triadcheck, tooltips, Classic, the short edge take, the takes (lastround117.sh) and the assemblies (asmopen117.sh). By newcomer:
| land | what is checked for it |
|---|---|
| core-regr | Ok to Error over the corpora, fillet picks, never43, sizes |
| skasm-middle | middle117.list (65 takes) and all edgemid takes, in must-117; hm1224-edgemid2: hover and click both take the front edge, also at end points and centres |
| skasm-asmopen | asmopen117.sh: 237 documents and a synthetic one with derived parts (ymini2 qa-cut/asmopen/syn), opened cold by both CLIs: placements, masses, times |
| bool's 33 s Shell | Shell picks, shapes, times |
| bool's Linux fix | linshell117.sh <new cli> <v0.4.116 cli> on vibe2 (three Shells, three times each), Linux times |
- Takes: must-117 (133, three tickets) first; rest-117 (153 old ones v0.4.116 never played, five tickets) only when must is done before 15:30.
- Worktree qa-bisect stays: clis112.sh, maccand.sh and app-v2.sh build the candidate from it.
- railfirst.sh and slow3.sh compare with v0.4.115; their documents are rebuilt from ymini ~/noshape-host/qa-keep/fslow-docs (bin/fslowprep.sh).
- An empty result means "not measured". Arrow presses: once lit 40 of 40 or red; right after arriving at least 21 of 40 (TRIAD-PRESS-BEFORE-LIT).
- **Classic differences of 1 to 4 pixels don't hold** (CLASSIC-BRANCH-ICON-PIXEL): `python3 bin/classicread.py <part> oldlook-<sha8>`.
- **Tooltips:** `bin/tipab.sh <old app> <new app> 6 <name>` as a unit, here, with nothing else running on vibe.
- Afterwards: arm qa-nightly for 12-27; qa-compat-loop (`systemd-run --unit qa-compat-loop … bin/compat-loop3.sh 0.4.116`) once its baseline is in; baseC again (`sparktakes.sh 7d4b8303 main479a8b79 baseC suites/main1224/baseC.list 1`, then first114.py).

**v0.4.115 is out (12-25 22:54:15) and GO on all three systems.**
The waiter is bin/wait5.sh (run in the background, one at a time). In Bash calls never `rm` with a variable in the path. Take every time from `date -u`.

**Order (lead 20:3x):** v0.4.115's installers before everything else once they are up, then restC, the 49 older takes. The lead passed the new tickets on to psui and skasm.

**v0.4.114's verdict:** 49 changed takes 0 worse. 80 new: 64 measured, 12 as live, 43 the same or v0.4.113 earlier, 7 explained, **2 worse, accepted by the lead (DECISIONS 12-25 16:26): hm1224-lowlevel t1 and t2** (s107, s133: a level line across an upright one gets PERPENDICULAR, live HORIZONTAL; skasm has it first for the next release). hm1224-crossway t1 and t2 match live. `python3 bin/count114.py` calls a cut play that is the same "better": take first114's word.

**Passed (9092bc31ff, carries over):**
- CI green on all systems. Undo/redo 5 of 5. 12 documents reopened the same. Plane clicks 18 of 18.
- Ok to Error: Mac 0 of 253, Linux 0 of 195, network folder 7 of 7. 4,288 features none slower. Private documents the same (hat8 12.04 -> 12.27 s).
- Shells: all 1688, 0 worse, 2 newly Ok, 10 that hung now answer. 81 slower-looking ones in turns on ymini: none over the bar (draft-pool-hang-b184 1 mm 1.12 and 1.12 s in 12 pairs). The 0.3 s allowance is for fillets only.
- Linux: 1477 quick Shells, 0 worse. Fillets 0 worse; 2450 picks: 11 Ok before and not now, all exempt (store/exempt33.json).
- Takes touched2: 15 as v0.4.113, 5 better, edgemid t2 open. touched1: 2 better, 4 the same.
- Look, all 6 parts: 13 real differences, all known (below) or a blinking cursor (fs-ed-ctrl-click-definition 10).

**Known, not faults:** pictures doc-help-menu 04, fs-profile-total-badge 14 and 16, docs-import-modal-options dark 06-12 (clock, measured times, or v0.4.113 differs from itself); sm-hem-edge 06 is as live (psui's 1d5c8f90b4). 1844be5804's compare: 10 real, all these, 1665 the same, plane clicks 18 of 18.
ymini2 qa-cut is a link to qa-cut-keep (mac-prune.sh skips links).

**Results (main b1e3f689 against v0.4.113)**
| check | result |
|---|---|
| Ok to Error, 195 documents (Linux, lib0042) | 0 |
| shapes, 257 documents with the 5 private ones (new libraries) | 0 differences, 0 lost |
| Boundary surfaces | clean, 16 public; the private documents have none |
| private documents' states (lib0042) | the same; hat8 14.3 -> 16.5 s on a loaded host: time it again when calm |
| 2450 picks at 1 mm (Mac) | 6 Ok before and not now, all exempt; 61 fillets and 1 Shell newly Ok, 23 fillets with another body; the lead's 2 s rule: nothing worse |
| 43 picks never tried before | no Ok to Error; the sprocket Shells above. **Once more on the candidate** (`bin/sizes.sh <sha> never43 300`) |
| 322 refused fillets at 2 and 0.5 mm | 0 worse, 0 hang, 37 newly Ok, 8 other bodies, all 45 closed |
| 42 single fillets | 0 worse; the three open ones are the same in v0.4.113 (FILLET-OPEN-BODIES-0113) |
| bodies of the 84 changed fillets | only neg972 open; the new Shell (cf-transform-pattern) is right |
| slower refusals alone, five times | extension-spring 0.06 -> 0.31, crash957 0.03 -> 0.25, screws 0.50 -> 1.17 s |
| feature times, 4288 features (Mac) | 1 slower: cli-draft-hang Fillet 4 |

**For the candidate:** `bin/start114.sh check`, then `bin/start114.sh <full sha> <CI run>` (v0.4.113 as baseline; cand1225.sh, last113.sh, lookv3.sh). At 07:08 only the look pictures were missing. ymini2's Shell pick set is rebuilt (qa-cut/qa-shells, 55 documents, 1688 picks). New takes on main since v0.4.113: suites/main1224/new-1225.list (42), not played. compat okerr against rel-0.4.113-status.jsonl (complete, 0 against v0.4.112). Since 09:09 start114.sh also starts qa-cand43-<s> (core14, slow11, never43 with 300 s, sizes) and lastround.sh plays new-1225.list first. `check` says BASELINE ready (09:12).
- The candidate must be built after 07:25 (0043-0046).
- Exempt picks: 33 of core's list (DECISIONS 12-25); the 34th, the standoffs' circle, stays open.

**After the release:** the older takes, the compat loop (qa-compat-loop, bin/compat-loop3.sh), my own scratch by exact name (vibe2 ~/keep/qa/del1.sh <src|cli|app> <name>; ~/tmp/qa/neg; ymini2 qa-shells/alone/fil-*).

**Measured for v0.4.113's verdict**
- The 49 newest takes: 22 match, 27 differ; 26 of those on v0.4.112 (suites/main1224/fb6ed549-on112.txt, -on112b.txt): 19 miss at the same step, 7 later in the candidate, 0 worse. skasm's 12 the same as v0.4.112. Tickets TAKES-1225-SELECT and -TOOLTIP (psui), -SKETCH (skasm).
- 244 Shells alone: only the six are slower. Screws refusal five times: not slower. Knurls 7 of 7, reopen 12 of 12, 16 Boundary surfaces clean, shapes 257 documents alike, 4,288 features none slower.
- Not measured yet: the 72 older takes, tonight's nightly speed run (stopped 04:46 for bool's gate; it had run at load 10-54 beside look 3, so no SCORE row for 12-25; the unit is armed for tomorrow 02:00).

**Learned today**
- **Dark compares:** a take's "theme": "dark" leaves the UI kit light. Take it out and set "config_files": {"preferences.json": {"darkMode": true}}, for both builds (design). hostv2.py still has to change, and vibe2 ~/keep/qa/look-0.4.112's *.dark pictures must be played again. After that close CLASSIC-LOOK-1224.
- bin/patchwalk.sh waits for "25x and 252" documents in the walks' log, which now says "257 and 257": fix before the next release (bin/patchwalky.sh is the ymini version without the wait).
- The runner of ae5faece97 crashes comparing takes whose constraints name no entities; compare them with a newer run.py. lastdiff.py counts takes the old version didn't play as not measured since 03:35.
- vibe2: my queued runs must count my apps themselves (q113g.sh does): eight at once drove the load to 108.

**After the release:** install and update smoke on three systems (bin/rel0113.sh runs); the compat loop again (`systemd-run -q --unit qa-compat-loop -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH=$PATH /usr/bin/bash bin/compat-loop3.sh`); the assemblies in vibe2 ~/qa-par/models missing in ~/qa-par/assemblies.log, plus asm-robot-relations, asm-linear-relations, asm-pattern-std, asm-hinge-live; the exchange suite, the export score, qa-parity1222 (its script still uses spark); cleanup of my own things by exact name (vibe2 ~/tmp/qa, old CLIs in ~/keep/qa/clis, ~/agents/qa-parity/takes-*; ymini2 qa-cut leftovers).
**Kept data:** vibe2 ~/keep/qa (picks, reopen, compat-v0443, clis, apps, look-0.4.112, pylib, pdf, calm.sh), second copies in /root/qa-scratch/keep-copy; also vibe2 ~/qa, ~/qa-rel, ~/qa-speed, ~/lead-private; ymini qa-keep (read-only).
**Proofs kept, "the part unchanged but right"** (the picked part is a disc exactly as thick as the wall, opened at its flat top): cli-72L-died 1 mm, draft-pool-hang-2133 2 mm, draft-pool-hang-b184 2 mm. motor-mount-jack 1 mm (0, 0, 113.494) is a closed hollow and right.

**0. Old look, clicks, Boundary surfaces: how they work**
- **Clicks through a plane** (suites/oldlook/planeclick.py, runs inside bin/oldlook.sh on spark): 18 of 18 on v0.4.111 and on main 30263e8bd8 (12-23 23:20). look's fix is on main as **e47f4488b8** (19:48; 46cb4d5224 was its id before the rebase). c29aee5811, which is older, had 6 WRONG, so the check finds the fault. No script looks for either id.
- **Old look against v0.4.111, pixel for pixel** (host.py, takes.list = 168 takes, light and dark, about 30 min or more in spark's slot). The 6 pictures that differed on main c29aee5811 were read 23:2x: **no change in the look**. Four are a text cursor's blink (Sheet properties' name, the Feature Studio's editor, the DXF dialog, Chamfer's field); two (Plane, Hem) are the 3D view's first rough frame: software drawing shows a 1x frame and the smooth one 150 ms later (render/worker.rs SETTLE); both looks occur in both versions (4 of 242 pictures in v0.4.111, 7 of 242 on main). The other 101 differ within one app too.
- host.py since 23:23: waits 0.5 s after every step (1.5 s in a replay) and compares the picture after the wait; only replays decide (REAL = none of A's among B's, PARTLY = some; read both one by one); a bare cursor bar counts as the same. Tried here: same app 12 of 12 the same, new look against old all REAL, a recoloured cursor isn't let through.
- 12-24 00:44 (lead): self-test and the 43-take replay withdrawn, the candidate's own compare replaces them (all 43 are in takes.list). bin/oldlook.sh now builds the app inside the same slot ticket (spark's cargo queue knows no SLOT_FIRST); for this candidate the lead allows it first: start with `-E OLDLOOK_FIRST=1`.
- **Boundary surfaces in every saved document**: bin/patchwalk.sh (core's patches.py, 252 public documents on ymini2, five private on vibe2); result compat/<sha8>-patches.txt. Tried on 04e2763054: finds the pipe's Bottom, 720 -> 2,402 mm2.
- After the release: delete spark's ~/agents/qa-parity/oldlook-* and ~/keep/qa/apps.

**1. v0.4.111 = 30663c7e600156bb19ac15cf4b25d4df585df498: published 12-23 18:38 UTC; install and in-app update v0.4.110 -> v0.4.111 GO on Linux, macOS and Windows** (18:52, reported to the lead; log compat/rel-0.4.111-install.log, evidence compat/rel-0.4.111-evidence).
- compat/cut-pin is removed; the Linux baseline is recorded (REL0111-DONE 20:24).
- **ec116-reedit-swap**: done 15:58, matches 3 of 3 on both apps, no ticket; lead told, spark copies removed.
- **All measured on it, against v0.4.110**: Shell 3s 1328 -> 1326 and 382 -> 381 ms; 253 documents, 4,288 features, none slower; Ok -> Error 0 (195 Linux, 253 macOS); MACDIFF 0 (191); A/B 9 ok; shapes 257 documents, only the impeller's Fillet 47 differs (known); knurls 7 of 7; network drive 7 of 7. Takes on 04e2763054's app: 73 of 130, 49 of the 57 misses the same on v0.4.110 (suites/cand1223/rel110.score); in TICKETS "qa 12-23 15:4x".
- **The first candidate 04e2763054 was a NO-GO**: fba3c3da7f made c2-surf-workshop-pipe's Bottom patch 720 -> 2,402 mm2 (live 618), the solid +43 %, with every status unchanged, only in the corpus copy (import of 11-28), not in the parity copy. shapes.py now flags solids that grow over 10 % too, not only ones that shrink. core takes the change off main; it comes back with this document as a test.

**2. vibe2: the lead calls it open again (18:5x), but at 18:53 both land slots were testing at load 115.** Unit **qa-vibe2idle** alerts "qa cut vibe2 idle" when the load is under 24 with no land tests. Then:
- Done 12-23 19:03: hold-vibe2 lifted, the compat loop runs again.
- **qa-uflow-watch**: `systemd-run -q --unit=qa-uflow-watch -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH="$PATH" bash /root/qa-scratch/bin/uflow-watch.sh`.
- **Assembly runner** (vibe2 pid **1398472**) goes on since 00:46 with 10 assemblies left, then the exchange suite; the older 1196398 was ended (same folder). cand1224.sh pauses it (bin/asmpause.sh, prints a withdrawn document); after the candidate `kill -CONT 1398472`. asm-linear-relations was withdrawn: run it again from vibe2 ~/qa-par-again (its model and the test binary are kept there), with asm-hinge-live, and add both to the totals.

**3. Scripts, new or changed 12-23**: compat-again.sh (up to 4 builds, alerts a failed one), macfirst.sh (macOS CLI beside vibe2's build), featspeed.sh FIRST="<docs>" (those alone first), pubagain.sh (the public half of walks.sh again), prevapp.sh <run dir> <commit> <list> <tag> (the same takes on another commit's app, on spark), twoapps.py and prevscore.py (is a miss new?), repeat3.sh, udshard.sh. **After editing a script that runs on the Macs, parse it with their Python 3.9** (shapes.py failed on all 252 documents over a nested f-string).
- PENDING core: their fresh impeller (c2-impeller-loft) is in the test set on vibe2 and both Macs since 12:02.

**Looks-only differences are no longer filed** (user 12-23, docs/DESIGN.md); which state shows when still is.

**After the release**
- **Baseline (lead, done 12-23 05:5x)**: cut-check, cut-auto, cut-verdict, compat-loop3 and cand1223 take it from bin/lastrel.sh: gh's latest release, with its CLI on vibe2 (~/qa-rel); none = NO VERDICT. A check made against an older release is run again. Explained volume changes (same topology) are listed with their reason in compat/accepted-volumes.txt (bin/volfilter.py); an unlisted one is still a NO-GO. Tested on copies of a0e5be88's result; not yet in a real cut.
- cut-verdict.sh itself doesn't read featspeed / FSOKERR: cand1223.sh does, before the verdict form is run.
- The impeller's P2s stay open: volume check 48 1621 -> 2079 ms on the import (DECISIONS 08003bb2be), a knurl's volume 4.62 -> 5.41 s, knife Fillet 8 82 -> 166 ms.

**Samples**
- **The sample is complete** (SCORE d8f18e1499): 89.3 % ± 1.8, 1097 of 1220 takes on 5cb14ec2fd (89.5 % without three outdated recordings). Part 5's misses are in TICKETS (qa 12-23 07:5x). live2's 19 new recordings: 15 match, the rest in TICKETS. un414-inch-type-units (004b4382d2): replay it on the first green that has it. The index row isn't written (index.py reads a whole suite).

**vibe stays free (user, DECISIONS 7cb755fa3f)**: shape walks and knurls = `bin/walks.sh <last release> <full sha>` (public documents and knurls on ymini2, the five private ones on vibe2 as a mode-700 copy). cand1223.sh calls it. shapes.py walk, knurl*.py, volpair.py, featspeed.py and ab5.py refuse to start on vibe; the old scripts are in bin/retired. maccand.sh takes the A/B's macOS CLI instead of building a second one; MACDIFF counts 191 documents.

**4. Hosts**
- **vibe2**: 30 GB, no swap. No second memory-heavy job of mine while both land slots test; nice 19; only the 05:00 checks go ahead. A run of mine that ends with SIGTERM was stopped by the memory guard: start it again. Paused there: my assembly runners (section 1); then rerun **asm-hinge-live**.
- **spark**: replays run 6 apps at a time (DECISIONS ed7cd66965; compat/uishards-part.sh does it by itself there; vibe2 3). A take that differs while a build ran beside it is replayed before it counts. Since 23:50 its lanes take takes from one shared list, longest first, and bin/uip-pack.py puts takes over 1,000 steps in tickets of their own, six side by side (lead); tested with a stand-in runner only: look at the first real part (lit1222 or sample-3).
- **This server** also runs live2's browser: anything of mine that can grow runs as a unit with MemoryMax and MemorySwapMax=0 (19:20: my knurl took 11.6 GB and cost live2 two takes). NOSHAPE_BOOL_FALLBACK=0 keeps OCCT out of a Boolean test.

**5. Running units**
- **The release's units**: section 1.
- **lit1222** (done 02:51 on 08003bb2be: 6 of 13, 910/1012; sent to skasm). After the cut: rerun sketch-mirror-box-select and ev1214-sketch-three-lines-selected-toolbar-coincident on the first green with skasm's batch a07643bb, then tick the rows that match. sn152-near-horizontal waits for 6f18f21ee4, the hm1220-zreach preach-36 takes for 8cbd762f69 (rim branch, sha in the relay; their start tooltip is the recording's). hm1222-userflow5 s178 is an open P3.
- **qa-sample-spark / qa-samplerest-spark**: done (09:34), suites/sample-1222.
- **qa-uflow-watch**: USER-FLOW-1 and -4 on each green whose code or takes changed (231/231, 534/534), -5 with its start copied (221/249), -3 only when vibe2 is quiet until psui's 0a30895930 is green (then drop its own rule from uflow-watch.sh), all but 3 per candidate. One loop only. 12-22 23:54: its run on vibe2 was stopped for load 79 (counts as HOST BUSY); it tries again when the load is under 24 twice. 
- **qa-parity1222** (assemblies, exchange, then the export score; PARITY1222-DONE).

**6. Waiting for others**
- **hooksnap s629 / s649**: 8482f3e686 does NOT fix them (green 751cc13dc0: t1 648, t2 650 of 668, as v0.4.109). skasm sends the sha for s629 -> replay both takes; s649 waits for live2's SLOT-RIM-DRAG. Open until my replay matches (lead).
- skasm: e638462613 (hooksnap s629) and 72dae78d2c (sk547 s14) are on skasm-next: replay hooksnap t1, t2 and sk547-line-rubber-hover-mid when they are green.
- psui's three drawing takes (tolerance-max, -min, text-above-below) and its branch fixes 16f6697118, 4f8ceb8d1c, 32bdb6767c: rescore when landed. Also drw-ordinate-reset-menu and drw-revision-table-hide-callouts-ok on a green with c7dcf45f96 and 6558af553c.
- bool: KNURL-10X71-CP30-FAILS (last good v0.4.52, first bad v0.4.53, first suspect 6f2fe7b9e9). skasm: ASM-SLIDER-FILLET-ORIENTATION-BACK is verified and closed. core: #43 / #47 volumes -> walk the saved impeller again (bin/i43shapes.sh <sha>).
- live2: retakes in REQUESTS "qa 12-22 19:48" (check the entry is still there: its save dropped the first one) and the three doubtful sketch recordings; replay each when it lands. Append to REQUESTS with >>, never rewrite it. **KEEP-TOOLS-SEED-STALE**: live2 corrects 13 Boolean takes (its c5566261); replay them when that is on main; until then they aren't counted against us (lead 20:47).
- **Drawing takes**: 414 of 417 scored or matching (the 7 never-scored ones match, 89 of 89 states, four after evening out the tab's name; SCORE not updated for them yet).
- **Before the roll**: suites/parity-1222/roll-first.list (11 ev1212 takes of two old verify units that could never fire; stopped 12-22).
- **Then the roll**: `bin/uip-run.sh <run dir> roll <list> roll` (45 min parts, only when the slot is idle): first the 2,526 "not run" of
  suites/1208-0625-4c486a54/uip.log, then takes without a result, then the oldest (suites/uip-results.json: result, green, time per take).
- **uiscore.sh** (12-23 03:55): each replay keeps its own copy of its takes on vibe2; before, another run of the same takes ending first removed them ("no scenario file").
- **"Not measured" is never a pass** (lead 12-22; docs/TESTS.md; old copies in /root/qa-scratch/bak-1222): the gate scripts hold on anything missing. cut-verdict.sh wants at least 194 (okerr)
  and 190 (macOS) documents: if a document is removed on purpose, lower those counts.
- **A build of an old commit on the Mac** never goes into agents/qa-bisect's folder from another tree: old file times would leave stale code in the next candidate CLI. Own folder, target cloned
  with `cp -cRp`, both removed after (bin/impab.sh).
- **Queue time and limits**: a time limit around a Mac or vibe2 slot run also counts the wait. uiscore.sh, abmac.sh, abymini.sh, featymini.sh and cand1222b.sh have longer ones now; maccand.sh's build is still 2 h.
- **T2 of 12-22**: every failure triaged by side (ours, the reference, the test) in TICKETS "qa 12-22 05:20"; a ticket says the side before its priority (lead). P1:
  EYE-BOLT-DIN444 (core), SPEED-KNURL-DECLINED (bool). The two Fuse cases, replayed alone on spark, are invalid again (in the ticket).
- **spark** (DECISIONS): ~/bin/slot there is for replays, suites, gates and timing, one at a time; crate tests and builds go through `cargo` directly, outside the slot. No private
  documents, no speed numbers against other hosts. Its tunnel drops at times: start jobs detached there and poll for a file.
- Never source the Mac's ~/noshape-host/env.sh just to look around: it takes a ticket in the build queue and waits. Read ~/noshape-host/slotq and slot1.d/pid instead.
- nightly.sh waits for an active qa-cand* unit until 05:00, then skips the night (12-23 was stopped at 05:32: no row).
- vibe2 ~/qa-rel keeps 0.4.109 (compat reference until v0.4.110 is out), 0.4.108, 0.4.107, 0.4.89, 0.4.43 (hat15). ~/agents/qa-bisect was removed 12-22 (lead); a compat check builds its CLI there again.
- SCORE rows never repeat (bin/score-row.py: a run in the table or older than its last row = no row / "not measured").
- SCORE.md: nightly trend-break note at 12-22 landed (20e1dc3414).
- **vibex9 GONE for good (lead 12-21 19:3x, DECISIONS)**: every qa route is vibe2 via ~/bin/slot, timing on the Macs (tlock). Done:
  compat-check.sh H9=vibe2 (one slot ticket); relstatus.sh all docs one slot ticket; cut-verdict.sh A/B rows marked m=1 go to abmac
  (Mac), Linux side vibe2; compat-loop3.sh starts bin/maccand.sh per checked candidate (qa-mac-compat stopped); uflow-watch runs once
  per new candidate (cut-pin or cut-pick), after its compat check and MACDIFF, on the newest green (uis-q -> vibe2 slot; restarted); uipparts.sh default vibe2 ~/bin/slot; nightly.sh saved
  docs = vibe2 ~/qa/corpus (vibex9's ~/qa-parity/saved is lost). Baks *.bak-1221. Main's watcher: light (T0) on vibe2.
- 09:05 ALERTs closed (bis1221 on ymini): cli-delete-crash Fillet 3 = core 7525043671 (live ev1214), cli-suppress-stall Mirror 10 =
  psui 4406b37d03 (live missing-sel-1210); both in compat/accepted.txt.
- Cut tools: compat/cut-pin (full sha, < 6 h) pins the candidate (used 12-21: a cut-window check skips the corpus, so a newer green
  checked then is a COVERAGE NO-GO); removed after the verdict. abmac-rest.sh's ymini half needs the CLI on ymini: when it reports
  "not on ymini", rerun the rows with bin/abrest3.sh (ymini2 only). bin/prelr.sh <LR> prebuilds the macOS LR CLI for abmac.
- **Worktrees (DECISIONS 949dbaaabf, max 3, done 12-21 05:53)**: qa (handoff/docs, read-only git queries), qa-uip (replays,
  suites), qa-bisect (every release-CLI build: compat-check vibe2, abmac/abymini/prelr ymini, maccand ymini + vibe2; checkout +
  build under /root/qa-scratch/qa-bisect.lock). MACDIFF per candidate: bin/maccand.sh (from compat-loop3).
- **USER-FLOW-1 closed**: 2/2, 462/462 on fff2016908 (psui, skasm, bool fixes). Regular runs: unit qa-uflow-watch (bin/uflow-watch.sh):
  every hm*-userflow* take once per cut candidate (compat/cut-pin); a take in compat/uflow-match.txt that stops matching -> qa-alerts REGRESSION. 25db42c32e: 462/462.
- **USER-FLOW-2** (f2325a0e8b; hm1221-userflow2--t1/t2, 317 states each): first count on green 05ceaf5c1f **221/317 x2** (sent
  12-21 07:3x): skasm s52 HORIZONTAL/PERPENDICULAR, s85 fillet R5->R3 moves the wrong line (-> s100 measure, s205 Chamfer FACE/EDGE);
  psui s19 tooltip, s68 Horizontal hidden (toolbar overflow), s306 features.related; s287 Mirror ruled known. skasm ef2639c8 fixes
  s52/s85/s100/s205 (299/317 on its branch): unit qa-uis-z*51uflow2b recounts on the first green holding it -> lead, skasm, psui.
  qa-uflow-watch replays it once per cut candidate. Per-step: bin/stepkeys.py tests/ui-parity/live/<take>.json <out json> (scored keys
  only: those in score-local.log "differences by key").
- crash979-before-shell Shell 1 "slower than 0.4.89" (cut alert, vibex9 load) CLOSED: ymini2 tlock 3 pairs, released 0.4.89 22 ms vs
  main 35 ms (bin/featy2.sh <shaA> <tagA> <shaB> <tagB> <kind> <doc> [runs]; old trees can't build on the Mac: use the released CLI).
- **Open, waiting on owners (no rerun until asked)**: psui hovsk3 s354 (POINT-ROW-DELAY 5e4014b781 on main), slot3 s193; live2 pointpick s842 retake.
  skasm's (snapk2, sktools3 cparc/intersect/use, unwake) all match on its own spark replay of 21e0728b44's sketch code (t1 each); skasm updates the tickets and replays 97 more sketch takes itself: don't queue those.
- Old unit qa-uis-z*45sktools2b still gated. uis-q's last arg = number of takes; its ERE must match whole take names.

## Moved from the handoff 2026-12-27 20:16
**State 19:22 UTC 12-27 (newest; wins over the blocks below): the candidate is 4a5f765cbc** (release/v0.4.119, CI 52155650131 since 18:54, nothing red) = 4972d97dd8 + cb27fd4e93 (row light) + the drawing's card. **Every check asked for is done and right; nothing speaks against GO. Not sent yet, HOLD still in TICKETS. Send by 20:10, without again3 if it isn't through (lead).** The lead's drawing test set: 271 of 271 on the Mac.
- **Done on 4a5f765cbc** (vibe2 ~/agents/qa-parity/cw119): rows with a real pointer (xt9 against xt2), drawing's card (xt11), toolbar, dialogs and lists, 26 steps (xt13; xt12 was the same run under too much load, don't use it), row-menu set 23 takes (mrow-main4a5f765c-1), Classic replays ver-filter-types, vs-cfg-value-unconfigure, drw-ref-update-linked-document, drw-sheet-ref-change-config (outn-x2, outn-x3): 0 differ; drawing loop (compat/4a5f765c-drawloop.txt) ok. Release takes 174 played, 0 worse twice (`bash bin/tk.sh`).
- Differences that are right, as live: nothing lights behind an open menu, Space closes it, a click beside it only closes it (the reference's row stays selected). One slip in looks, P3 design: the Release name field's border #aaa, was #ccc (1ae85a5b55).
- **Still playing on vibe2, the only open evidence:** edgetop t1 (cw119/long1/main4a5f765c-hm1226-edgetop.log, unit qa-long-4413) and dimown-radius t1 (long1/main4a5f765c-hm1224-dimown-radius.log, qa-long-4414), end by 19:46; asm-insert-rows-again3 t1 on both versions (4a5f765cbc: long2/main4a5f765c.log since 19:19:30; v0.4.118: long3/fa3c322697.log since 19:22:28, unit qa-long3-fa3c322697, because psui's test file opened in the long2 run: that one doesn't count; its extra last step, a 600 s wait, only raises the app's own limit). The first again3 plays (long1) stopped at that limit, 715 s, after step 50 in both: no difference. A miss counts only after a repeat against v0.4.118. Release take edgetop t2 (rel119v, playing since 18:57) may have had psui's file opened at about 19:02: play it again before a miss counts. Apps started by hand beside replays need their own USER.
- **To send the verdict:** read those logs; add them to compat/verdict-0.4.119.md (the rest is in it) with a GO line; fresh origin/main checkout, `python3 /root/qa-scratch/bin/tk119.py` (tried on a copy: ticks MENU-ROW-UNLIT, removes HOLD, files 3 P3 for the menus and the border, 2 ticked P1, 5 old take misses), commit "qa: …", land; then agent_status + message to the lead: played per group, nothing worse, not measured by name.
- **Groups played at 19:14:** 1: 17 of 18, 2: 41 of 55, 3: 53 of 63, 4: 16 of 19, 5: 11 of 69 (50 actions not played); tk.sh counts them.
- **Not checked for this release:** Classic dark (spark's cwpart.sh now names 4a5f765cbc; the app must be built there first: `bin/sparkapp.sh 4a5f765cbc main4a5f765c`, spark is free about 20:15; its light tickets end at once by themselves), question dialogs and Import at rounding 12, the timed check of all user documents, install and update from 0.4.117 and 0.4.118 (once the files exist).
- **Method, every release:** takes through run.py set NOSHAPE_UI_SCRIPT, which switches off three caches in part_studio/mod.rs (toolbar :5010, feature rows :6041, part rows :6174): one pass with a real pointer belongs in every check: vibe2 `bash ~/keep/qa/xt/xtrun.sh <new folder> <rows|draw|toolslow> <rows|draw> <app>:<display>…`, then xtcmp.py. toolslow has the longer waits: use it, not tools.
- compat/cut-pin, cut-first, stack-sha = 4a5f765cbc's full sha (old ones in *.4972); compat/cut-defer is gone.

**State 17:31 UTC 12-27 (wins over the 16:57 block): the candidate is 4972d97dd8** (4972d97dd898c91767d2aa8e4c67c1a72403a1ff, CI 52144037226, ends about 18:50) = bafa522759 + a5ef4a8f91 (hidden sketch thick) + bf79ae0461 (a part's outline goes out under its menu, as live). No further change is planned. compat/cut-pin, cut-first and stack-sha hold it; its app is vibe2 `~/keep/qa/apps/main4972d97d`. **The lead wants GO or HOLD by 18:45**, the takes per group, and HOLD out of TICKETS before the tag (cut-release.sh refuses while it's there).
- **The right-click fix passes** (light and dark, against v0.4.118). On 4972d97dd8: Part 1, Sketch 1 hidden and shown, Fillet 1, Extrude 1, Top, Origin; drawing loop ok. On bafa522759 (same assembly code): Plane 1's row, the Part Studio folder and mate connector, the assembly's Part 2, Origin, mate connector, Revolute 1, pattern, top row, Explode 1; V1 unlit as live. Second menus with one already open: not played; live fills the second row and lights nothing in the view (live2, one take).
- **Small new differences, allowed, P3 psui for 05:00:** MENU-ROW-ASM-FOLDER, MENU-ROW-MATE-MARK, MENU-ROW-PLANE-FILL (live2 reads the last two: hm1227-rowmenu-rev, -plane; and a fillet's row for FILLET-ROW-HALF-OUTLINE).
- **The bar for today (lead 17:30):** only a highlight while a menu is open and nothing acts differently: file it and go on. HOLD only for a wrong result, a click that does something else, a crash, lost data or something clearly slower.
- **Order now:** 1) unplayed actions of groups 1 to 4: no result yet for edgetop, strip-faceoff, dimown-radius (all queued on vibe2, dimown-radius--t2 also on spark); asm-insert-rows-again3--t2 timed out under load, its line was taken out of results.txt so the next ticket plays it again. menukeys-tools2--t1 compares nothing: its first step misses in both versions. 2) window takes: `cw119/mrow-mainbafa5227-3` (alert "window takes done"), read with `mrow-diff.py`; the 16 menu takes: vibe2 `takes-bafa5227-menu/out/results.txt`. 3) the step row: `cw119/mrow-main4972d97d-7` (unit qa-mrow6, clicks by position; first check that the menu opened, in v0.4.118 too). 4) the verdict: update compat/verdict-0.4.119.md, then `python3 /root/qa-scratch/bin/tk119.py` (ticks MENU-ROW-UNLIT, takes HOLD out, files the three P3), land, GO to the lead.
- **Counts:** `bin/tk.sh`, then `bin/unplayed.py`; 17:25: 164 of 256 played, 0 worse twice. An UNMEASURED line counts as played there: take it out by hand. **Reading the row pictures:** vibe2 `cd ~/agents/qa-parity/cw119; PYTHONPATH=$HOME/keep/qa/pylib python3 mrow-read.py|mrow-diff.py $PWD/<folder>`; grey rows only show in mrow-diff.py or by pixel.
- **Running:** qa-rel119v2 (vibe2 slot), qa-rel119w (2 lanes), qa-fix119 (window takes, menu takes), qa-mrow6, qa-sp119b (spark: my light 1 to 3, takes, dark 1 to 3). vibe2's load is 85 to 105 with the land queue; lanes start no take above 75. The lead watches qa-alerts and wakes me.
- **Clean up later:** vibe2 cw119/stale, mrow-*, apps mainbafa5227, main62216280, takes-9a3f2d5a-rel119v/results.bak1725, ~/tmp/qa/{qa-r*.py,qa-c.py,rows.png,qa-front.py}; here bin/{fix6221,fix4972,tk119}.sh/.py. Keep bin/mrow-diff.py and compat/mrow.

**State 16:57 UTC 12-27 (newer than the lines below): v0.4.119 is on HOLD for MENU-ROW-UNLIT (P1, psui; row in TICKETS "Release blockers").** New candidate **115fa7fe2a** (CI 52141081347 since 16:55) = 9a3f2d5a75 + psui's fix + a release note. It differs from **bafa522759** in one test file only, so **the build of bafa522759 counts for my checks: don't build again**. compat/cut-pin, cut-first and stack-sha hold bafa522759. What was played on 9a3f2d5a75 still counts. The lead expects to tag about 19:00, once CI and my check of the fix are green.
- **The fault:** in 9a3f2d5a75 a right-clicked row and what it lights in the view go dark as the menu opens; v0.4.118 and live keep both. Rows: default planes, Origin, parts, assembly instances, Origin and mates; a hidden sketch loses its lines. **Right as they are:** a version's row (V1) is unlit in live too; Fillet 1's menu must outline the whole rounded face, as live and 9a3f2d5a75 do (v0.4.118 only its left end); the row's eye goes while the menu is open; no other row lights under an open menu; after Escape all dark. BOM, variable table and Documents rows need no fix.
- **Running by itself on vibe2:** qa-appbafa builds app `mainbafa5227` (log compat/app-v2-mainbafa5227.log). Then **qa-fix119** (bin/fix119.sh bafa5227) plays three rounds with bin/mrow.sh, light and dark, against v0.4.118: `-1` (ps, asm, ver), `-2` (mc, asm2, ps2 plane, ps3 folder, asm3 pattern and top row, asm4 exploded view and step, asm5 folder), `-3` (the two window takes and four more), and beside them 16 menu takes (compat/menu119.ord, result compat/v2-menu119.txt). It writes "fix119 ... done" to /tmp/lead/qa-alerts.
- **Read it:** on vibe2 `cd ~/agents/qa-parity/cw119/mrow-mainbafa5227-1; PYTHONPATH=$HOME/keep/qa/pylib python3 ../mrow-read.py $PWD | grep light | grep -v " wait "` (also -2, -3). Columns: lit pixels in the list and orange ones in the view, v0.4.118 then candidate. At each `rclick` step the candidate must be lit like v0.4.118 (Fillet 1's view: about 388, not 21); at `hover` of another row no more than the menu's own row; at `Escape` 0. The list's count doesn't work in dark: compare those pictures. My takes: compat/mrow/*.json; no exploded view, pattern or folder row has been read on any build yet, so check first that those steps hit their row.
- **On 9a3f2d5a75** (mrow-main9a3f2d5a): it catches the fault in Part Studio and assemblies. V1 wasn't played there (wrong start document, corrected since).
- **Then tell the lead** whether the fix passes, and tick MENU-ROW-UNLIT and its HOLD line in TICKETS.
- **Takes at 16:53: 152 of 256 played, 0 worse** (109 match, 42 same or better, 1 once at load 39 and matched on repeat). State: `bash bin/tk.sh`, then `python3 bin/unplayed.py`. No recording played yet: asm-insert-rows-again3 | thinreach-rb, boxhist-n1, edgetop, strip-faceoff, menukeys-tools2 | dimown-radius, tie-perpon | mfoff-cham | 50 in group 5. Then second recordings of groups 1 to 4, then group 5.
- **Takes running:** vibe2 qa-rel119v (slot ticket to about 17:07) and qa-rel119w (2 apps beside); **qa-rel119v2** queues the next slot ticket for the rest when qa-rel119v ends. Spark: qa-sp119b has two more tickets for rel119s and alerts on WORSE-TWICE. A miss counts only once repeated on a calmer host.
- **Classic's whole window:** six tickets on spark (~/agents/qa-parity/cw119s, cwpart.sh light|dark 1..3, both versions played there; logs light1.log ... dark3.log), `light` placed next by the lead, `dark` behind the takes. qa-cw119b is stopped: don't start it, spark does it. From part l1 on vibe2 at 14:14: two real differences, both MENU-ROW-UNLIT; doc-help-menu-system-check and ver-compare-no-differences are clock and system text. Every picture with a right-clicked row differs on 9a3f2d5a75 for that cause.
- **After that, in this order:** question dialogs and Import at rounding 12; the timed check of all user documents (compat/cut-defer goes 17:05); install and update from 0.4.117 and 0.4.118 once the release files exist.
- **After the release, for the lead:** a list of hover and menu states that only pictures show. The replays compare focus, dialog, list, selection, features, parts, message and tooltip (KEYS in tools/ui-parity/run.py) and later sketch, assembly, camera and so on; a row's hover light, what is lit in the view and the pointer's shape are in none of them.
- **No waiter is armed** (the last call to start one was declined at 16:56): check /tmp/lead/qa-alerts on waking. `bash /root/qa-scratch/bin/wait5.sh <active units>`.
- Filed today: MENU-ROW-UNLIT, FILLET-ROW-HALF-OUTLINE (P2, 05:00). To file: sketch-split-at-crossing s11 misses again (SKETCH-SPLIT-PERPENDICULAR is ticked); lprof-lieneg t1 s63, text-end3 t1 s79, trim-b-top s37, moveface-arrow-endon2 s28 (the take).
- Clean up after the release, by full path: vibe2 ~/agents/qa-parity/cw119 (with mrow-*, mb, bom1, mrsrc), ~/agents/qa-parity/takes-bafa5227-menu; spark ~/agents/qa-parity/cw119s; bin/{fix119,sp119b}.sh. Keep bin/mrow.sh, bin/mrow-read.py and compat/mrow.

**The 17:00 cut (v0.4.119) against v0.4.118 (fa3c322697). Verdict to the lead by 16:30, GO or NO GO, naming 9a3f2d5a75 and what wasn't checked.**
- Release branch release/v0.4.119, final: **9a3f2d5a75** (CI run 52117966481). In the crates it differs from the tested **5aeafcf4bf** only in assembly-ui (three layout lines, a test) and the version; checked. compat/cut-pin, cut-first and stack-sha hold it.
- skasm's fix for renaming a split's first piece is NOT in: the notes' "Known faults" line about it stays. RELEASE_NOTES.md was the lead's draft word for word at 13:52 (the lead added a line on the time limit since).

**Done, all good** (paths under /root/qa-scratch)
- 253 saved documents 5aeafcf4bf: 0 Ok to Error, 0 ids, six colours as the documents' scripts set them; fold document Ok, nine split documents as accepted. The 19 that looked slower, in turns on ymini2: 0 slower (slow19/sum.txt).
- Goggles model on ymini: 176 of 176 Ok, 92 parts, 190 s against 241 s (first pair, enough for the verdict). v0.4.118 is also 176 Ok there with the same 92 parts: its errors on vibe2 are its time limit. The 3 mm fillet on core's goggles body: Error 9.7 s before, now Ok 65,913.09 mm3, valid, 2.2 s (gogm/fil.out).
- Fillet sample: 192 picks 0 differ; motor-mount-jack 10 of 10 not slower, closed; two goggles files level. Core's replay of 4,900 picks: none lost to the new code; crash957-after-del-sk4 (-4.9918, 0.5, 10.5842) Ok to Error is the known chance failure; 5 not measured, core plays them again.
- **Allowed by the lead:** c2-valve-config fillet on the face (-0.1422, 47.1775, 4.1817), Error in both, 0.92 to 2.33 s at 3 mm (since 9d29cdd10a; FILLET-FAILS-SLOWER-VALVE, fix due for 05:00). More picks like it that fail in both, up to about 3 s in all: note, no hold. A pick that worked and now fails, or a working pick over the bar: tell the lead at once.
- Insert check on 9a3f2d5a75: New light and dark show the placeholder and the typed text, the list filters, rows don't touch; Classic light and dark as v0.4.118 but for wrapped menu rows and the configuration in an instance's tooltip (e98adf6563, intended). Drawing loop check ok.
- 128 assembly and dialog takes on 0088dfd7fd: 126 played, 103 match, 0 worse, the rest as v0.4.118 (14 causes in TICKETS, f294363063).
- Shell picks c8b5b4e1: 0 worse of 1,664. Naming split pieces works.

**Running** (each writes "qa cut" lines to /tmp/lead/qa-alerts; re-arm `bash /root/qa-scratch/bin/wait5.sh <active units>` in the background on waking; none is armed now)
- qa-v2extra3: live's 23 Insert takes on the release app, vibe2 -> ins119/live.txt (15 played at 14:07, none worse). qa-ins119c: then cf137-cell-expression and cfg29-sml-variable-per-row -> ins119/two.txt.
- qa-priv119: private documents on 5aeafcf4bf against v0.4.118, vibe2's slot -> compat/twin-split-5aeafcf4-priv.txt.
- **qa-rel119v: 130 release takes on 9a3f2d5a75, vibe2** (compat/rel119v.ord: new119, then psui119) -> compat/v2-9a3f2d5a-rel119v.txt. **qa-sprel: spark**, tick119's rest on main5b68e16c, then compat/rel119.ord (p17, 111) on 5aeafcf4bf, no ticket after 15:45 -> compat/sp-5b68e16c-tick119.txt, sp-5aeafcf4-rel119.txt. spark's load is over 40, so its lanes stop: replay a miss from spark once on vibe2 or a Mac before it counts. If spark doesn't get through, give the rest to vibe2.
- qa-cw119 (light 1 in the slot, dark 1 and 2 beside it) and qa-cw119b (light 2, light 3, dark 3 after the takes): Classic's whole window -> compat/cw119-*.log. May end after 16:30. Expected differences: "Expected in Classic" in scores-1212.txt, wrapped menu rows, the instance tooltip.
- qa-gogm: second pair of the goggles model, then deletes the private copy on ymini (check: ~/noshape-host/agents/qa-cut/gogm gone). qa-occt: 3 mm rounds part 1, ymini 1798374537.89551 -> compat/round118-1-c8b5b4e1.txt. qa-shells2: 33 Shells in turns, ymini -> shells2/shells.sum.
- Reminders in qa-alerts: 14:43 (tell the lead at 14:45 which takes are left), 15:00.

**The verdict still needs:** the release takes on both machines (name every one not played or not measured), the private documents, the three-system tests (the lead sends the result), CI, the notes' lines read against the results (/root/lead-scratch/notes/v0.4.119.md). To name as not checked if so: rest of Classic's window, 3 mm rounds, slower Shells, question dialogs and Import at 12, install and update from 0.4.117 and 0.4.118 (after the release is built).
- Before 15:45: the timer qa-cut-1545 starts a check of cut-pin that may build on vibe2 from nothing (its target folder was deleted at 14:09 for the disk, 19 GB); clis/5aeafcf4 is the same CLI but for the version. Decide whether it should run.

## Moved from the handoff 2026-12-28 10:47
### Before that (12-28 09:23)
**0.4.121's verdict starts with one command** (needs only the commit; builds the CLI and the app in worktree qa-bisect, which must stay):
`systemd-run --unit=qa-go121 -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/go121.sh <sha>` -> compat/go121.log, "GO121-DONE" (runs
ended, not a verdict). vibe2 ~/agents/qa-bisect was deleted 09:12, so the first build there starts from nothing: start it early.
- Takes: compat/takes-0.4.121.list, made by bin/list121.py (counts and minutes: compat/takes-0.4.121.txt): the four P1s 50, Replace... 6, related
  drags 21, other changes since v0.4.120 23, Shell 95 + 18 long, drawings 30, every dialog, tab of a dialog and panel 232. 475 takes, 9.7 h of
  one app, about 2.4 h on vibe2. The first four groups (100 takes, about 35 min) play first, then the private documents, then the rest, then the
  dialogs and drawings again in New light.
- bin/run121.sh `<app> [groups] [lanes] [light|dark]`: a miss is played on v0.4.120 too, and again if that did better -> compat/v121/<app>-….txt,
  WORSE-TWICE first. Private documents against v0.4.120: vibe2 ~/keep/qa/priv121.sh, bin/privbodies121.sh.
- By hand besides: private Shells (one has 2 edges fewer = a PASS, bool.md A), timing picks of compat/rows-0.4.121.list, core's saved picks
  (item 8 below), the picture of sm-u-hm-long, install and update.
- Not on main yet under these names: hm1227-drw-replace-other2, hm1227-drw-dimframe, hm1227-asm-chgcfg-keep, hm1228-asm-cfginst, hm1224-reach2.
**Tickets:** closed 09:18-09:22 with plays in v0.4.120's app: ASM-SUPPRESSED-INSTANCE-LIST, SKETCH-POINT-ONTO-CIRCLE-TOP, SKETCH-MIDPOINT-SNAP-8PX,
SKETCH-ARC-CENTRE-DRAG, SKETCH-TANGENT-TILE-ON-LINE. New: SKETCH-DIM-CURVE-OWN-POINT (P3). Fast step-by-step comparison: bin/diffsteps1.py.
**On vibe2's slot, in this order:** qa-barwalk and qa-fm4 (compat/tight/*.log: name the feature that moves hat15's volumes and the right version, tell
the lead), qa-wholetrial (hours into the plan, then wholego.sh), qa-relnext, qa-p1base (compat/p1/main8a590b2d-base.txt), qa-left (21 takes of
tickets whose fix only main has, on app mainc9994a9c = main of 09:11 -> compat/p1/mainc9994a9c-left.txt: close or keep MENU-ROW-MATE-MARK (by
picture), DRW-SYMBOL-DRAG, TAKE-CFG29-TAB, SKETCH-ARC-PROFILE-DRAG, ASM-BALL-LIMITS-FLIP, PICKS-1223, DIALOG-FIELDS-1223), qa-v121a (run121.sh on
the same app, groups REPLACE, RELATED, SINCE: an early look and the command's trial). qa-next goes on in between (compat/v2-8a590b2d-on0500bc.txt).
qa-zoom118 after both hat15 runs: the four view takes on v0.4.118 (compat/tight/zoom118.log; compare with compat/tight/camwalk.py); the same there =
write "not new" into EXPLODE-ROW-NO-REFIT, VIEW-TALL-CROPS, ASM-ZOOM-SELECTION-LOOSE, ASM-EMPTY-VIEW-SIZE.
Alerts: bin/nextalert.sh in the background, again after each firing.

### NEWEST (12-28 07:06; wins over what is below)
- v0.4.120 ships: again3 = live; again4 = zoom (ASM-INSERT-FIRST-ZOOM P2, old). Part places at 0.01 mm: nothing worse than v0.4.118 (7 takes played on it, out/p-fa3c322697). Rows: ASM-REVOLUTE-OFFSET-FLIP, ASM-TURN-DRAG-ENDS-ELSEWHERE, ASM-TANGENT-OTHER-PLACE, ASM-FASTENED-SPLINE-SIDE (P1), PLAYER-FLIP-ICON-BY-PIXEL.
- NEXT: the tighter limit (lead 07:0x): 0.01 mm / 0.01 deg for parts at rest, the old 0.5 mm / 0.002 during a drag; where the view already differs, the view is the miss, not each part. In tools/ui-parity/run.py `placed_alike` (compared for 739 of 1,822 assembly takes; the js-step `pos` lists of 10 takes aren't compared at all) + test_compare.py. Score runs we have first: vibe2 ~/agents/qa-parity/asmlive.py <version=folder>.. (copy in qa-scratch/bin); list what turns from match to miss, tickets by cause.
- 07:31: the 70 done (298: 200 match, 89 same or better, 8 worse all ruled or ticketed); hat15 done (no status change, 12.1 s / 46.3 s); part-place check LANDED 50cf1831; ymini2 trial of bin/macinst.sh GO (0.4.118 over 0.4.117), its folder removed. When the lead says published: `systemd-run --unit=qa-mac120 -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/macinst.sh 0.4.120 0.4.117 0.4.118`.
- 08:25: **v0.4.120 (published 08:11) is GO on all three systems**: Windows, Linux, GitHub's Mac 9 of 9 films (compat/rel-0.4.120-evidence/films); ymini2 MACINST-DONE GO 08:25 (compat/rel-0.4.120-mac.log), its folder deleted. Left: qa-relnext's CLI comparison (RELNEXT-DONE) and the extra evidence.
- 08:23: **the four P1s for v0.4.121** (ASM-REVOLUTE-OFFSET-FLIP, ASM-TANGENT-OTHER-PLACE, ASM-FASTENED-SPLINE-SIDE, ASM-TURN-DRAG-ENDS-ELSEWHERE): 48 recordings, compat/p1-0.4.121.list. The day a fix lands: its app onto vibe2 as ~/keep/qa/apps/main<sha8>, then `systemd-run --unit=qa-p1 -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/p1check.sh main<sha8> p1-0.4.121.list` -> compat/p1/main<sha8>-p1.txt (main's newest player and takes). v0.4.120's own results: unit qa-p1base -> compat/p1/main8a590b2d-base.txt.
- New look, first part: after the trial, `bin/wholego.sh main8a590b2d <tickets>` plays newlook/whole/cover.list in 40 min tickets -> newlook/whole/part1/results.txt; `touch newlook/whole/stop` ends it.
- 08:01: the four hat15 volumes that differ from 0.4.43 (Fan Riser, Mac mini, two imported) are being worked out from fine meshes: unit qa-fm4 (vibe2 ~/tmp/qa/finemesh.py) -> compat/tight/fm4.log; which feature: qa-barwalk.
- 07:46: plan for the whole new look against Classic written (below, "Before New becomes the default"); its trial is unit qa-wholetrial on vibe2's slot -> /root/qa-scratch/newlook/whole/trial-results.txt; put the measured hours into the plan.
- Running: qa-relnext (run 52235374450), qa-next (skasm's 7, the 18, never-played -> compat/v2-8a590b2d-on0500bc.txt), qa-zoom4 (compat/tight/zoom4.log: does v0.4.120 refit on an exploded view's double-click? live refits on EVERY activation, in and out: 122.6 -> 79.9 mm wide, also when the parts fit already; read of hm1226-explode-reset and hm1227-explode-missing; ours only from the row menu's Activate, assembly_panels.rs row on_click). File it P2 psui after the play. qa-barwalk (compat/tight/barwalk.log: Fan Riser 45094.52 / 45100.35 mm3, which feature; then a fine STL of the body both ways; older right = ticket for core).
- After psui's next batch lands: replay the 8 (hm1227-drw-calloutbare t1/t2, hm1227-asm-insert-esc1/2/3 t1/t2).
- When the lead says published: `systemd-run --unit=qa-mac120 -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/macinst.sh 0.4.120 0.4.117 0.4.118` (macinst120.sh is the old form).
- After rest70: compat/on0500b.ord (266, 5 done), then on0500c.ord (skasm's 7), all with v2takes76.sh and 8a590b2d. sm-u-hm-long is in next-0.4.121.list.

### hat15 and the New look trial (12-28 10:39)
**hat15 done (10:39):** v0.4.120 is right, v0.4.43's volumes were short (legs 1.11, lip 0.39 mm3 by base area x depth; the chamfer nearer to an exact 5 mm cut: 5,527.50 /
5,537.04 / v0.4.43 5,542.68). Ticket CHAMFER-SPLINE-WALL-WIDE (core, P3). Left: the Mac mini from STEP (+0.325 of 715,929 mm3) by fine mesh after the verdict (vibe2 ~/tmp/qa/finemesh.py;
fm5.sh isn't needed any more).
**New look trial done (10:39):** 28 of 36 played (cap), 17 match, 2 the same in both looks, 9 differ, no P1: tooltips and a menu under a resting pointer, a view that is a little smaller
(fc478: both corners snap to the axis; drag16-asm-parallel), the player's fixed pixel for `empty` (PLAYER-EMPTY-PIXEL-NEW-LOOK, psui, P2: 736 takes, so BEFORE the whole run) and
NEW-LOOK-REPAIR-MENU-LIT (design, P3). Whole run: 2,326 takes at about 63 s = about 40 h of one app at worst (newlook/whole/cover.list; bin/wholego.sh), after the verdict.
**vibe2 (lead 10:28):** order: 0.4.121's recordings (REPLACERELATEDSINCE, SHELL, NEXT3), then the rest. The long nightly run waits until 17:10. relstatus-0.4.120 ended (docs121.sh plays
v0.4.120 itself). qa-left was stopped 10:29: after the verdict again with `p1check.sh mainc9994a9c left-c9994a9c.list left` (unit qa-left). Deleted there: cw119, old takes, apps, CLIs, releases 0.4.112-116.

## Taken out of the handoff 2026-12-28 12:28
1. **First: hm1227-asm-insert-rows-again3 and -again4 (t1, t2) on both builds** (lead 06:0x): do parts picked row by row in Insert land where live puts them? `ssh vibe2 python3 ~/agents/qa-parity/poscmp.py` compares the places with live's own (js steps); -again3 with a longer limit by units qa-a3-t1/-t2 -> out/a3var-main8a590b2d, compat/a3var-t*.log.
   As live, or as v0.4.118: nothing changes. **Wrong part, place or number where v0.4.118 is right: tell the lead at once, before 08:30** (it stops the release). The highlight itself (ASM-INSERT-ROWS-SELECTED: insert-esc1, 2, 3 s7) is ruled a known difference.
4. hat15 against 0.4.43: done 07:25.
7. **Timers:** 15:45 check, 16:50 verdict (compat/cut-defer is removed). compat/cut-pin still holds 8a590b2d: the lead names the next candidate.
10. "VIBE120-DONE" and the like mean that a set of tickets ended, never a verdict; bool started on it at 05:17.
5. **Classic dark is done** (168 recordings, 0 not measured, nothing worse; lead told 21:27). Expected against v0.4.118: clock times, folder path, under a right-click menu an unlit row,
   no eye, no outline, menus 1 px lower or 18 px higher (a row that now wraps).
   Pictures that change from replay to replay, never new: ver-version-properties-tree 02 06 08 10 12, ver-toggle-merges 02 04 06, ver-merge-drawing-info 02 06 08,
   appearance-part-mixer-tab 07 08, fs-ed-ctrl-click-definition 08, ver-repair-close-zoom 02 06 08 10 12, ver-compare-moved-feature 04 08,
   exp377-sketch-dxf 05 08, ver-vrow-publish-fs-dialog 02 06 08.
6. Nothing left to file: a toolbar button unlit under its right-click menu is as live (live/part-studio/331z-toolbar-rmb-zoom3x.png); the 18 px menu is the wrapped row.

# Moved from qa.md on 2026-12-29 12:12

## START HERE, NEWEST (12-29 03:16)

- **Two separate faults with a feature's arrow. No GO or No-GO yet: the lead decides from the table of waits (below).** Apps: /root/tmp/qa/green3f023043 (newest code; 658adab1 adds docs only) and app-v0.4.120.
  1. **The tick right after letting go loses the arrow's change** (ARROW-LAST-VALUE-LOST-ON-NEXT-FEATURE): custom features and BUILT-IN ones. Tick 0.11 to 0.13 s after letting go, feature edited: Helix height, partial Fillet offset, Draft's flip arrow, both Face blend flips LOST in 2 of 2 on 3f023043, Draft angle 1 of 2; v0.4.120 so far 1 run: the same but Helix kept. After 8 s all saved right (Mutual trim not clean: its two arrows were read the wrong way round, `wait` and `once1` don't count for it). Extrude never loses (12 of 12 edits, reach*.py).
  2. **An EDITED custom feature saves an older arrow value even 25 s later**: dialog 30.3, saved "20 mm", preview stays at 20 (arrowreal.py's edit control, every time, 524fdf32, 3f023043, v0.4.120, also with a fast function). reach3.py: 1 of 4, v0.4.120 showed 30.2 and saved 26.3. With 0.3 s of rest before letting go 6 of 6 right. psui has the files (/root/qa-scratch/for-psui) and steps since 03:00 and is on it.
- **Running by itself:** unit qa-five (v0.4.120 three times, stops after five-v3 and five-vwait), then unit qa-five2 (bin/fiveruns2.sh): both apps side by side, 3 times each, tick after 0.3, 0.6 and 1 s and Enter at once (Helix, Fillet) -> compat/v122/five-<g|v><wait>-<n>.txt; then the arrow turns 2 to 5 -> compat/v122/arrow-real.txt (stops at a loss, alert "ARROW LOST").
  **Table: `python3 /root/qa-scratch/bin/fivetab.py`** (the numbers in [] are the real seconds from letting go to the press). Names: once1-3 = 3f023043, v1-3 = v0.4.120, tick at once.
- **The lead's rule for 0.4.122:** v0.4.120 loses the same after the same waits AND the tick after 0.6 s saves everything = no hold, known limit in the release notes, fix in 0.4.123. 3f023043 loses what v0.4.120 keeps after the same wait = hold. Lost at 0.6 s or later in either version = hold. Mutual trim: "not compared" if it isn't clean once more. **Send the lead the table (feature, wait, version, lost of runs), then go on with the arrow turns.**
- **Arrow turns (new feature or typed size lost?):** 887c98f8 loses in 3 of 4 cases, new and edited (control of the check). Turn 1 of 5: 3f023043 and v0.4.120 8 of 8 kept each. The new feature's control is ok. In edited runs the arrow's own value doesn't count (fault 2), the typed size does if the control keeps it. A lost feature or size on 3f023043 = tell lead and psui at once.
- **Tickets to file or change (psui, 0.4.123), nothing filed yet:** (a) the saved value, P1, "custom features, sometimes", with the numbers above; shared cause with (b) only as a guess; (b) stale preview, P1: the FIRST new custom feature keeps its default 25 mm shape, 30 s long, also with a function that loops once (feature "qa Slider", source in arrow122.py), a second typed value doesn't correct it, the app is idle meanwhile, saved result right; v0.4.120 the same; (c) ARROW-LAST-VALUE: add the built-in features and the table; what a new and what an edited feature keeps.
- Slow sketch: settled (v0.4.120 3 of 3 wrong, 524fdf32 3 of 3 right), ticket is ticked.
- **On 3f023043/658adab1:** lookpick ok but on a shared display (lands122's and at0230's runs both used :171 from 02:30 to 02:39: fields, lookpick and switch from then don't count); unit qa-redo171 repeats fields and lookpick on 658adab1 after run122; if lookpick is ok there, tick LOOK-PICK-NOT-RECORDED. Look at: fields light-560 "3 faults" (same time, probably the shared display); editlate t1 now differs at step 114, the tooltip of Extrude (3 of 3; before it passed 153): design's toolbar change? run122.sh's arrow part now calls arrowreal.py.
- hm1220-edgepick-use-iso t1 s82: 524fdf32 misses in unit qa-tryedge2; v0.4.120 and 9ecc0d7b wait there for load under 16 -> compat/v122/edge-try.txt; new since v0.4.120 = tell lead and psui at once, old = ticket.
- SLOT-CLOSED-PATH-STAYS: a closed path without its own sizes moves in live when the width is typed; no miss until hm1229-sk-closedstay has played.
- Next by themselves: qa-at0230 until 07:00, qa-whole at 05:15 (send the lead each ticket pid). The alert waiter (bin/nextalert.sh) runs again after each firing.
- **0.4.122 is on HOLD until 0057 is on main** (SWEEP-CORNER-TRIM-CRASH: the user's clip crashes at some widths; bool's gate ends 03:00 to 04:00 UTC). bb92f17a landed as 9ecc0d7b. A clean clip run without 0057 doesn't count: the memory damage can stay silent. Verdict about 2 h after the first green with 0057, with the list of what wasn't played and the known differences.
- **Everything is in /root/qa-scratch/compat/checks-0.4.122.md.** items-0.4.122.txt says which commit starts which check; marks122.sh knows design's changes by their code if they land under another subject. On each green by themselves: unit qa-lands122 (from its next restart qa-lands122b) until 02:20, timer qa-at0230 (full run, then each new change until 07:00). Results: compat/v122/lands.log, compat/r122-<sha>/summary.txt.
- **Ready for what still lands:** 0057: clip57 (14 widths, twice, then one width under valgrind). core's Offset: offset, fold (saved by v0.4.120), clover at 5 and 2 mm; tell core and the lead the clover's result. design: toolbar, lookpick (then tick LOOK-PICK-NOT-RECORDED), switch, measure, fields, boxes (small buttons, table lines). look's icon edges: unit qa-iconedge until 04:00. psui: psuirecs.
- **Slots are settled for 0.4.122:** new ones right 17 of 17, the user's own right, those drawn in v0.4.120 right 17 of 17; some changed there stay askew, not worse than v0.4.120 (SLOT-SAVED-ASKEW-BY-A-NEW-RADIUS, P2). slotold therefore ends "26 ok, 8 wrong". Documents: /root/keep/qa/slots120-1229. A closed slot's moving path: SKETCH-SLOT-CLOSED-PATH-MOVES, P2.
- **Memory:** command-line checks here only in a scope of 4 GB without swap, one at a time; apps 9 GB, one at a time, load under 16.

## Before that (12-28 22:12; wins over everything below)
**1. v0.4.121 is out (21:51:26) and passed install and update on all three systems** (told the lead 21:55: update card's Restart 0.4.120 -> 0.4.121, document, part and drawing the same). All three films (from 0.4.118, from 0.4.120, 0.4.121 itself) passed on 3 of 3 systems (22:11). Left, write to the lead only if something is wrong: qa-mac121 (the real Mac mini, waits in ymini2's slot) -> compat/rel-0.4.121-mac.log; the released command line at the end of rel-0.4.121-install.log (unit qa-relnext).
- Verdict 0.4.121, NOT PLAYED: PICK's 4 long ones until ticket j (unit qa-spark121j, 3699982 -> spark-j.txt), 49 SKASM-AROUND-MATE, most of DESIGN-DIALOGS, 19 of RELATED-DRAG, SKETCH's 20 second recordings: from 02:30 on 0.4.122's main.
**2. 0.4.122: verdict to the lead by 04:30 UTC (cut 05:00); earlier only what stops the release.** Rows and results: compat/checks-0.4.122.md. Passed on greens: core's sweep, Replicate numbers, the view behind the toolbar, the update helper on Linux, flat icons by script.
- By themselves: qa-lands122 (until 02:20: each new green gets the checks of the changes it brings, compat/v122/lands.log), then point 5. qa-iconlook (after look's four-icon fix is on a green: pictures at 200 %, light and dark, compat/v122/iconlook-*/): look at the icons, tell look what is cut off or blurred.
- hm1224-ses-editlate: psui plays it five times on spark (psui-scratch/dk/app.log, APP-DONE; branch psui-dimkeep 3289f1d3d0); read it, write it into the checks. No plays of our own.
- Slot: the 44 names are compat/v122/slot44.names (the same as skasm's recs.names on spark); skasm queues them. Sketch Offset (core): offall.sh `<cli> <folder>`; v0.4.120: 55 ok, 16 wrong, 1 refused of 72.
- qa-early122 plays six recordings with new start documents on 104d4734 -> compat/r122-104d4734/early.txt. drw-massnone and -masssub t1 only miss by the assembly's name (TAKE-MASS-ASM-NAME, live2); t2 plays with the name rule put right in my copy. To come there: rigid-more t1/t2, massnone t2, masssub t2.
- The lead's icon order: look once in the running app when 18c5ef7c is on a green. The alert waiter (bin/nextalert.sh) is running; start it again after each firing.
**3. A rule since 22:07:** I deleted /dev/null here by a literal `rm` in a longer command (back within 15 s, told the lead). A delete stands on its own line, names one path under a scratch folder of mine, never one from a variable or an option; a script that writes to an `--out` or log path refuses anything outside my scratch folder.
**4. New against Classic:** the app is still queued on spark (pid 3220539). Unit qa-appwait waits for it and starts qa-whole (12 tickets, light) if that is before 00:20 UTC; else it only alerts, and from 05:15: `systemd-run --unit=qa-whole -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/wholespark.sh main7200a8fe 12 light`. Send the lead the first pid and each later one. Sorting differences: newlook/whole/plan.md.
- To play again on an app from 956de9be or later: compat/v122/again.names (in the 02:30 run's group NAMED).
**5. 0.4.122's checks start by themselves at 02:30 UTC** (timer qa-at0230 -> bin/at0230.sh, log compat/v122/at0230.log): run122.sh here (clip sweep, icons, look pick, switch rows, Measure, toolbar, view behind it, slots), each check only if its change is in the green main (compat/items-0.4.122.txt, by commit subject: look at NOT IN IT, a subject may have changed), again on later greens until 04:50; recs122.sh on vibe2 (compat/takes-0.4.122.list from bin/list122.py, against v0.4.121, 3 apps, tickets of 40 min), slots, shells and fillets first. Rows by hand: compat/checks-0.4.122.md. Tried end to end with one check on v0.4.120.
- The lead wants there, after slots, shells and fillets: the mates recordings, DESIGN-DIALOGS, the rest of RELATED-DRAG, SKETCH's 20 second recordings. DECISIONS: LOOK-PICK-NOT-RECORDED is ticked when lookpick122.py passes on a build with design's change (not on main at 18:24).
**6. Rules that stay:** heavy private documents only on vibe2 in my own slot ticket, one at a time; one that needs more than about 4 GB waits while less than twice that is free (dji-goggles-integra-ref: 14 GB). Private Shells by hand the same way. Timing that looks slower at a high load: again in turns with RAYON_NUM_THREADS=1 (vibe2 ~/tmp/qa/turns/turnsn.py, ~/keep/qa/featat.py).
**7. Then, for 0.4.122:** drawing loop check, picture of sm-u-hm-long, FILLET-FAILS-SLOWER-2 times, Mac mini by fine mesh (vibe2 ~/tmp/qa/finemesh.py); `p1check.sh mainc5fc685e left-c9994a9c.list left` (unit qa-left); skasm's seven, the 18 and the never-played takes (bin/after-hat15.sh). tworefs/tworefsb: steps 90 and 105 don't count.
- hm1228-drw-masspart has no result: a live-only script picks its material. hm1227-asm-axes-swap2--t1 was cut off: in the 02:30 list.

## Still true from the morning (12-28)
- By hand for the verdict: private Shells (one has 2 edges fewer = a PASS, bool.md A), timing picks of compat/rows-0.4.121.list, core's saved picks (item 8 below), compat/pieces/expected.txt,
  the picture of sm-u-hm-long, install and update (`macinst.sh 0.4.121 0.4.118 0.4.120`, unit qa-mac121, when the lead says published; form: archive).
- run121.sh `<app> [groups] [lanes] [light|dark]` -> compat/v121/<app>-....txt, WORSE-TWICE first. Worktree qa-bisect must stay (CLI and app builds).
- qa-left after the verdict: close or keep MENU-ROW-MATE-MARK (by picture), DRW-SYMBOL-DRAG, TAKE-CFG29-TAB, SKETCH-ARC-PROFILE-DRAG, ASM-BALL-LIMITS-FLIP, PICKS-1223, DIALOG-FIELDS-1223.
- After psui's batch lands (group TK2): the 8 of hm1227-drw-calloutbare and hm1227-asm-insert-esc1/2/3. Part places: 0.01 mm / 0.01 deg at rest, 0.5 mm in a drag.
- Alerts: bin/nextalert.sh in the background, again after each firing. v0.4.120: GO on all three systems (08:25).

## RESUME HERE (2026-12-28 06:10 UTC)

**v0.4.120 is tagged at 898cbef825efd11605fb75b164379ee652d0b30a** (8a590b2d plus the release notes, nothing else); release.yml run 52235374450, publishes by itself around 08:30. GO sent 05:53. Verdict: /root/qa-scratch/compat/verdict-0.4.120-final.md; results and rulings: compat/verdict-0500-draft.md.
2. **Playing:** the 70 left-over recordings (group R) as unit qa-rest70 -> compat/v2-8a590b2d-on0500.txt; state: `python3 -I /root/qa-scratch/bin/v2groups.py`; bin/front.py on vibe2 puts names first in the running queue. A new worse one goes to the lead at once; report when all are done. bool goes first on vibe2's slot; nothing beside its timings.
   Then the 67 never played, then the 18 of pre0500b-again.ord on the held build (main4a5f765c). Judge against the held build on the same machine. Closer to live overall and live's end result: known difference with a ticket, no question.
3. **Install and update check:** v0.4.120 done. Next release: relnext.sh `<version> <sha>` as a unit before it publishes; after it, `systemd-run --unit=qa-mac<n> -E HOME=/root -E PATH=$PATH /bin/bash /root/qa-scratch/bin/macinst.sh <new> <old> <older>` (ymini2), its folder there deleted when GO. Never mac-smoke.sh.
   Evidence also: the version with its commit in the Documents footer, an old document opened, a part and a drawing drawn (the films don't show the first two).
5. **Misses:** all have rows now (TICKETS "qa 12-28: recordings that miss the same step in v0.4.120 and the build before it"; "first" = wrong result or a click that does something else). To do: replay ue470-split-front on vibe2 for the error's words (PATTERN-DIRECTION-FILLETED-EDGE).
   Play again when psui or live2 say theirs is on main: hm1227-asm-chgcfg-large (ee1dba6ee4), -slidersign-facing (if it still differs then, it's a real miss), hm1226-pocket-corner (new recordings; the old two don't count). Never count drag16-asm-revolute and ea167-drag-rim.
6. **ymini IS CLOSED UNTIL 17:40 UTC (user): no ssh, runs, copies, messages.** All Mac work on ymini2, public documents only.
8. **For v0.4.121:** compat/next-0.4.121.list, rows-0.4.121.list; core's fix of LETTERING-CUT-SLOWER: picks saved by v0.4.118 (face:2a08fd8de9ac) and by v0.4.120 (face:8ac62bf86729, face:800402f86079) must both find the round (bin/oldpick.py, oldpick2.py). FILLET-FAILS-SLOWER-2.
9. **Long recordings** (over about 250 states): bin/longrun.py + longgo.sh play them beside my own ticket, both builds at once, not cut at a ticket's end; LOADMAX sets the load limit. Only while the lead gives me the host.

**After the release:** list of hover and menu states only pictures show; clean-up done 12-28 06:09 (about 8 GB; cw119/mrsrc and keep/qa/newlook/src stay: hand-made takes, used per version), left: ~/keep/qa/{dlg119,ud119 except ring.py, ovr.py}; SPEED-ASM-OPEN; Move face hang (ymini 1798364550.45352); restart qa-v2-beside.
Core keeps both round113 folders. skasm's SPLIT-PIECE-NAME-COLOUR (bde015f377): fs/split-names-1227/t1.json on the release (rename and colour the pieces, save, reopen, undo; old documents keep theirs), then tick or reopen its ticket.

**Other notes**
4. **Real pointer:** vibe2 `~/keep/qa/xt/xtpass.sh <app under ~/keep/qa/apps>` as a user unit (5 min; rows, draw, toolslow against v0.4.118 and the held build; tried 22:56). Draft verdict compat/verdict-0500-draft.md.
7. **Install and update check:** qa-rel0119 is stopped. For the next release, once its tag is pushed: `systemd-run -q --unit qa-relnext -E HOME=/root -E PATH=$PATH /bin/bash
   /root/qa-scratch/bin/relnext.sh <version> <full sha>` (films from 0.4.117, 0.4.118 and fresh, 3 OSes; CLI to vibe2; ends RELNEXT-DONE). Not mac-smoke.sh.

**All timings: each version starts first equally often** (the first start is slower). **Both sides must be release builds from CI**: our own build on vibe2 is up to 40 % slower (12-29); the cut's Linux CLI is an artifact of the release run about 50 minutes after the tag.

**Tickets:** tick FS-FOLD-AFTER-SPLIT-FAILS when 832eaaff87 is on main.

**05:00 cut:** look's ee388f11 (finer sketch curves): look times letting go of a dragged corner on a Mac from 15:15; check its result, within 20 % or 0.1 s. Core's FILLET-FAILS-SLOWER-VALVE.

**After the release:** qa-v2-beside again after 17:00 (bin/v2run.sh); Move face hang: the local script gave up at 13:35, ymini ticket 1798364550.45352 is still aside, fetch its result by hand; SPEED-ASM-OPEN timing on the Mac; delete vibe2 ~/agents/qa-bisect's target after the last CLI build; private copies here in gogtime/docs and core7/docs.

**What stops a release:** live and the last release agree on a take and the candidate doesn't, twice in a row. Use bin/uip2b.sh (uip2.sh counts "live defect" lines as unmeasured).

**After that**
1. The rest of mustA, new118, mustB and ue470 (126 takes), 40 minutes per ticket.
2. walkpriv again on vibe2 (`~/bin/slot bash ~/tmp/qa/walkpriv/run.sh`, ticket number to the lead): the candidate's five private documents.
3. Classic dark on the whole window: vibe2 classicwide/hostv4.py with THEMES=dark, SCREEN=2480x1200 (2900x1500 for the Documents pages).
4. Boundary surfaces (bin/patchwalk.sh); c2-housing-draft Shell in turns when ymini is quiet; part 4 of the picks (101); the 17 skipped Shell picks on v0.4.117, one at a time under 5 GB.
6. Every cut: bin/okerr-all.py, picks-all.py, matrix-all.py and the 3 mm rounds (bin/round113m.zsh, round1m.zsh) against several releases back.

**Keep until core says so:** the 3 mm rounds, ymini2 agents/qa-cut/round113, vibe2 ~/tmp/qa/round113 (copy in ~/keep/qa/round113). Ticket FILLET-LOST-SINCE-113 (P1, core): 8 rounds, all refused in 0.4.117 too.

**Open for the next cut (design):** NEW-LOOK-DARK-DIMENSION-BUTTON, NEW-LOOK-TALL-DIALOG-OVER-TABS, NEW-LOOK-CAMERA-MENU-CUT (P2; replay view-cube-iso picture 2 when it lands), NEW-LOOK-TWO-DEAD-GAPS, LOOK-SWITCH-ROW-HOVER-STAYS (P3).

**The Macs:** at most 2 lanes for Shell picks, each program stops itself at 5 GB; a pick stopped that way is not tried, never an error. /root/qa-scratch/mac2 holds the second Mac's name (`ymini2`). One ticket per Mac, 40 minutes at most.

**v0.4.117 is out since 17:03 and checked, all three systems fine** (all paths under /root/qa-scratch): the release's own checks and restarts green; fresh install, updates from v0.4.115 and v0.4.116, sketch and extrude in the installed app, saved and reopened: 9 of 9, films in compat/rel-0.4.117-evidence/films; Windows updates to it 139 of 139 (compat/win117-updates.txt); no feature Ok before and in error now, 195 documents; tooltips 432 to 483 ms; Fillet menu's corners parallel (rel117/fillet-0.4.117-light-200-crop.png). On waking: `date -u`, `tail -n +3417 /tmp/lead/qa-alerts | cut -c1-250`, keep one `bash bin/wait5.sh` waiting.

**The new look against Classic, how to read it**
Read what differs, play it again in Classic (look classic2) before it counts: load moves tooltips and drags. Then cut text, cut icons, menus leaving the window by picture. Heights: design's heights.py results, not measured again. Behaviour goes to psui, toolbars, dialogs and menus to design, pages, cube and sketch to look; the list to the lead when the pass is through. At 19:20 all 44 compared in light: 33 the same, one fault, NEW-LOOK-RAIL-MOVES-UNDER-POINTER (P1, design; three takes show it). The tooltip after a click on Part 1 is no fault: in both looks a click within 0.4 s of arriving leaves it to show, a later one takes it away for good (14 waits from 0 to 700 ms, both looks the same; meant so, `with_list_row_tooltip`). The other plays differ because sizes differ (another row under the resting pointer, a drag or a click by pixel path) or by one digit in a text. Hover sweeps (eee70cc0f9): NEW-LOOK-TWO-DEAD-GAPS (P3, design); NEW-LOOK-DARK-MENU-NO-HOVER is fixed and closed. Still to read: dark (r4) and 1280 x 800 (small).

**The 05:00 cut of 12-27 (v0.4.118), against v0.4.117** (each check's place and measured time: compat/cut0500-plan.txt)
| when (UTC) | what |
|---|---|
| 22:00 to 23:30 | most lands are queued by 22:00. Round 1 starts on the first green with them: build on spark and both Macs (16 min), then everything below; a fault goes to its owner at once, while a revert still fits |
| 00:15 to 01:00 | bool's Shell fix lands, or waits for the next cut |
| soon after 01:00 | the candidate. Round 2 on that commit: CI (63 min), documents, features, shapes (90 min), picks (50 min), seven knurls, and only the takes and Classic pictures that something landed since round 1 can touch. On main by 02:15 at the latest |
| 04:30 | verdict; whatever wasn't measured is named |
| after the release's build | install and update on Linux, macOS and Windows, below |

What it covers:
- **Ok to Error:** every feature of the 195 documents and of the 252 with times, v0.4.117 against the candidate (bin/okerr.py, bin/featspeed.sh); each one by name with its body checked. Slower only from 20 % and 0.1 s.
- **Against v0.4.117:** mustA 71 and mustB 83 takes, cut0500-new 24, the ten of base117 (their v0.4.117 result first), shapes of 257 documents, Shell, fillet and Move face picks, private documents (vibe2), Classic's 168 takes to the pixel except tooltips (`bin/lookv4.sh <sha>`; the restyled screens and the switch touch all of them).
- **New look and its switch, light and dark:** the 44 newlook takes against Classic by state (newlook/nl.py, diff.py), 13 of them at 1280 x 800; Preferences: switch New and Classic with a part, a drawing and an open menu, no restart, kept after a restart, Classic for a new user, v0.4.117's settings file still opens, a broken theme file gives a message; Fillet menu and a feature's right-click menu: the item under the pointer shows (NEW-LOOK-DARK-MENU-NO-HOVER), and a split button is filled as a whole while its menu is open, not only its arrow (design is fixing it).
- **What landed:** Dimension between parallel sides and pulled ends (d0d76143), psui's eleven (b00932c2), restyled screens (cd9c41bf), ue470 fillet (dcbed055), cube names (710aa3c0). Expected by 22:00 for round 1 (lead 19:15): look switch, split buttons filled as a whole, rail fix, cube pieces, look's pages, edgecoin, swallowed chamfer, BOM (rows, Suppress, Ctrl+Z), perhaps the one-sided fillet foot. bool's Shell fix (df3e6d2128) by 01:00 or not at all, then in round 2. A check for each is in the plan file.
- **Install and update, three systems:** fresh install; update inside the app from v0.4.116 and v0.4.117, filmed; version shown, a document saved in v0.4.117 opens, one part and one drawing drawn, a sketch and an extrude made and opened again; 150 Windows starts and about 130 Windows updates (branch parked/qa-win-starts).

Candidate script: bin/cand1225.sh (bin/lastrel.sh says 0.4.117 since the release); write a new compat/cut-pin for the candidate. First to give way if time runs short: mustB's takes that matched in v0.4.117 and that no land touches.

**Open questions**
- used22 (TAKE-USED-POINTS-STALE): live2 records both takes again, result in relay file live2-c153-0750.md. 24.89: close the row; still 20.09: don't compare the used lines' points from s54 (probe: s53).
- WINDOWS-APP-GONE-AFTER-UPDATE: 1 of 326, crashed or closed not known; log compat/win-lost/job.log, film compat/film-trial/up115-Windows.mp4 (keep both).

**After that, in this order**
1. `bash bin/cmpold116.sh deffe82bc7d957fe1602b6be3768e7d84f24bf88 mustA`: corner-cha, holecall-*, edgebox2, mfoff, mfslab on v0.4.116 (tell the lead its ticket).
2. docs/TESTS.md line for the short edge take once edgeshort's result is in (9092bc31 should miss, 0f18f2f7 passes); edgeshort was cancelled 18:46, queue it again after the cut. The rows of verify116b (suites/main1224/verify2.list, cancelled too) are played on the candidate instead.
3. Worktree qa-bisect stays until the 05:00 cut: the candidate's macOS CLI is built in it on ymini (old CLIs there are deleted, 12 to 8.7 GB); delete it after that here, on vibe2 and on ymini by name. Arm qa-nightly for 12-27; `systemd-run --unit qa-compat-loop … bin/compat-loop3.sh 0.4.117`; baseC again (`sparktakes.sh 7d4b8303 main479a8b79 baseC suites/main1224/baseC.list 1`, then first114.py); spark's loopall.sh and loopplay.sh from their -real.sh; delete branch parked/qa-update-film once its films are done (keep parked/qa-win-starts).

**Rules for takes:** two versions are scored with ONE runner (9291a4b336 reads an edge's middle differently). Every Mac script sources ~/noshape-host/qaenv.sh right after env.sh.

**How to read a take:** a miss counts against a version only if live and the last release agree and it doesn't. An empty result means "not measured". Arrow presses: once lit 40 of 40 or red; right after arriving at least 21 of 40. A new edge check goes into docs/TESTS.md once edgeshort's result is in (9092bc31 should miss, 0f18f2f7 passes).
Known, no hold: sectmid s30, boxout-ps s34, hm1223-edgemid2 t1's tooltip, Classic pictures 1 to 4 pixels off (`python3 bin/classicread.py <part> oldlook-<sha8>`), the exempt picks (store/exempt33.json).
Every script on the Mac needs a time limit: v0.4.116 never ends one move (cf-transform-pattern). ssh cut off by a timeout leaves the remote run going: look for it (`ps`, parent 1). In Bash calls never `rm` with a variable in the path. Take every time from `date -u`.

**Notes that still matter**
- Dark compares: a take's "theme": "dark" leaves the UI kit light; use "config_files": {"preferences.json": {"darkMode": true}} for both builds.
- A replay or slot run's time limit also counts the wait. A take that times out at load over 24 is not measured.
- A build of an old commit on the Mac never goes into agents/qa-bisect's folder from another tree (old file times leave stale code).
- Never source the Mac's env.sh just to look: it takes a ticket. Read ~/noshape-host/slotq and slot1.d/pid.
- spark: ~/bin/slot is for replays, suites, gates and timing; builds go through `cargo` outside it. No private documents.
- If ec116-reedit-swap's miss comes back, keep the run's dump. Looks-only differences aren't filed (docs/DESIGN.md).
- Kept data: vibe2 ~/keep/qa (picks, reopen, compat-v0443, clis, apps, pylib), second copies in /root/qa-scratch/keep-copy.

**Waiting for others, or when there is room**
- hooksnap s629 and s649 (skasm); KNURL-10X71-CP30-FAILS (bool: good v0.4.52, bad v0.4.53); live2's five re-recordings; psui's hovsk3 s354 and slot3 s193.
- The first green with 0a30895930: drop flow 3's rule from uflow-watch.sh. qa-uflow-watch again when vibe2 is calm.
- Assemblies missing in assemblies.log (vibe2 ~/qa-par/models), then the exchange suite, export score, qa-parity1222, SCORE rows.
- The roll (`bin/uip-run.sh <run dir> roll <list> roll`): the takes not run in suites/1208-0625-4c486a54/uip.log, then the oldest.

## State before 0.4.127 (2027-01-01 09:15 UTC)

- **0.4.126: GO given 02:27 for eaacedfc81; tagged v0.4.126, release run 53076865795.** Verdict /root/qa-scratch/compat/verdict-0.4.126.md (what ran on which build, what wasn't
  measured), short form go-0.4.126.txt beside it, everything after 0.4.125 in after-go-0.4.125.md (newest last).
- **0.4.126 is published (05:39:58) and its install and update checks are done.** In-app update from 0.4.125 (run 53095997466) and 0.4.124 (53096118093) on Windows,
  Linux and macOS, old downloads gone, the user's files kept; a waiting download survives two restarts on Linux (main 673c1110 against the real feed). Mac install
  (compat/rel-0.4.126-mac.log): Gatekeeper, fresh, over 0.4.124 and 0.4.125 good. Its NO-GO was false: the part's picture had to be the same to the byte.
  - `bin/relopen.py` now compares the body itself and allows 3 of 255 colour steps (lead), with the count of pixels printed; a body 0.01 mm taller and one face in another
    colour were both caught on the Mac.
  - **For look (ao.wgsl, 0.4.125 -> 0.4.126):** a 60 x 40 x 15 mm plate with an 18 mm hole, isometric, 800 x 600, CLI on the Mac: 6943 of 480000 pixels differ, by at most 2 of 255,
    every one brighter in 0.4.126. Pictures: /root/qa-scratch/compat/relopen126/old.png and new.png.
  - The release check fails on a download left behind since ebb9046601.
- **For 0.4.127's checks (lead 01-01):** the waiting download over two restarts with the RELEASE program 0.4.126: `gh workflow run qa-os.yml -f update_from=0.4.126 -f restarts=2`
  (Linux, macOS, Windows; check_restart.py closes and starts the app while the update waits; a second download is a fail). Tried 07:06 from 0.4.125
  (run 53104590137): all three systems download 0.4.126 again after a restart, as they must: the cure f7476dd020 came with 0.4.126. So 0.4.126 has to pass. On Windows
  the app is ended by force (it runs as another account). On main since 08:26 (9d55a982).
- **The 44 dialogs in New (dab6101274; newlook/dsg/a125-new.txt): 33 match live, the other 11 gone through 01-01.**
  - Tickets: doc-tab-manager-search (TAB-MANAGER-S-OPENS-TOOLS-NEW-LOOK, P3 design), cl100-picked-frames (PLAYER-CUT-LIST-TOOL-TAKES-THE-STRIP-BUTTON-NEW-LOOK, P3 psui:
    46 takes that start from frame-l say nothing about New until the player is fixed).
  - Match live when compared by hand (live's file wasn't in the folder used): tg110-reedit-standard, tg216-frame-ok, ver-search-history.
  - Same in Classic: sketch-insert-dxf-select-row (ticket closed by psui 12-26), asm-standard-content-edit-instance (our first standard part is another than
    live's: known, TICKETS "Standard content, first item inserted"; the one difference of New alone is a click of the recording at an empty place 20 px beside).
  - The recording points at fixed window pixels, where New's panel or menu has another row: drw-gtol-type-list, drw-weld-panel-lists, drw-sheet-properties-custom-zones,
    asm-section-view-edit (only the row lit under the resting pointer). Classic matches in all four. Not seen in New: custom-zones' tooltip and its
    Include border; needs a take that names them.
- **Cleared 01-01:** vibe2 ~/agents/qa-cand; here the builds 21f3f770, 805e3e19, 9b986492, dab61012. **vibe2 ~/agents/qa-keep is a LINK to ~/keep/qa: never
  delete through it.** qa-dbllane now takes green 673c1110 as main (its first 11 pairs were on 21f3f770). Kept: a5/eaacedfc (0.4.126), a5/eeacf2ae (0.4.125), cand126.
- **On spark, nothing of it holds the release:** the rest of the 122 drag recordings (unit qa-dragfollow,
  list recut/drag-eaacedfc.txt), New part A (unit qa-whole2). `dropturns-1.sh` there plays two versions in turns with the load written down.
- **SKETCH-DROP-LEVEL-MISSED-ON-ARM (P2 skasm):** 30 plays in turns on spark: 13 of 90 drops missed, the same in 0.4.125 and 0.4.126, always a Vertical, always the same five drops
  (`cand126/dropturns.py`). Left: the same plays with the new player once skasm-rest is on main.
- **New look on 673c1110, four differences looked into, none is New's fault, no tickets:** rigid-more s32 and nplock2 s59 are the same in Classic; bomrows4 s31: live's click lay outside
  its window; bracket-variables: Classic matches all 292 steps, in New the free line lands one pixel off, so the list sorted by value swaps until s127.
- **userflow6 s549-s561:** the player's fault, PLAYER-PART-STUDIO-STATE-HOLDS-THE-ASSEMBLY (P3 psui); hm1227-bom-mass s95 has the same pattern, not a miss of the app.
- **0.4.120's split and trimmed offset copies:** all 25 right in the published 0.4.126 (bin/offtrim.py, compat/offtrim126.txt); seen fixed in TICKETS.
- **The lead's order of 01-01 04:5x, in this order:**
  1. The test player's Cut list button in New: branch agent/qa-cutlist (worktree noshape-wt/qa-cutlist, crates/app/src/ui_script.rs, one unit test), on skasm's
     agent/skasm-rest. `/root/qa-scratch/cutlist/t.sh` runs the test without and with the fix, then clippy. skasm sends its new sha before it lands: rebase on that,
     land after it (e7f4f2606b, tests and clippy green 06:07). Then some Classic takes as well (tools are matched to buttons earlier than before), `bin/afterplayer.sh <sha8> 46x cut` (the 46 recordings in New, about an hour), and tick the ticket.
  2. Fold groups: done on b4f47ced59's code (before its last rebase, same patch): 0 of 30 folded, twice (0.4.125: 14 of 30); in the ticket, closed.
     Left: `bin/afterplayer.sh <sha8> 46x perp` once skasm-rest is on main (sk552 and hs442, three times each, New and Classic; f0818dd1 shows sk552's and
     cl100-qty's fault in New only, as known). skasm ticks that ticket from my results.
  3. Slot-end drags: done. 0 faults in 70 on main 673c1110, 0 in 90 on 0.4.125, 5 in 90 on f0818dd1 (the last with the fault); ticked by skasm (4b15eb6a42).
  4. Done: the "same miss in both" list is sorted, 11 new tickets for skasm and a note at SKETCH-POINT-PLUMB-WITH-CORNER (aab0ec8416).
- **After skasm-pair is on main:** count over the 261 double-clicks and 8 plays at (-32, 48).
- **design's part F:** New look whole-app check on the first green that holds dce96f44c1, light and dark; only what is wrong in New alone.
- **The crash runs of 0.4.126 are done (vibe2, 07:48:52 to 08:48:27, ~/keep/qa/crash59/hn1.log):** 10 of 10 runs clean (644 to 835 s), one cut at 542 s by the 3 GB stop and not
  counted; 0.4.124 beside it crashed 2 of 2 (751 and 848 s). Load 98 on average, over 100 in 89 of 247 readings. The other 9 are not needed: 0.4.124 crashed in 14 of 19 runs at a load
  of 60 or more, 3 of 5 at 80 or more, 8 of 8 in this same setup. Should it ever run again (the lead): two lanes, 10 GB free before each run, room for the land checks' own load,
  and tell the lead when the ticket is next.
- **skasm's recordings (Classic, this machine, one at a time by one.sh):**
  - Sketch, on main 5190c57c: `same/skrest-a`, `same/skrest-b` (bin/takes.sh, each ends TAKES-END), then hm1230-sk-ofsorder t1. So far ofsd3all t1 and userflow4 t1 match; slotgrab t1,
    slotgrabsep t1 and dimsigntyped t1 lose live's path at a value that stays shut on a double-click (not measured from there; again once skasm-pair is on main).
  - Tangent for standing pins (6db1f1e5d7), on green 0d53f01f: `bin/tan.sh` (28 recordings, same/tan/new; 0.4.125 in same/tan/0125 only for what differs; ends TAN-END). Send skasm the names of
    any that differ from live or are worse than 0.4.125, except half round pins and the end faces of a Revolve or a Sweep. hm1228-asm-tangent-half has no live recording: not measured.
- **New look 47 on f0818dd1 (cand126/look-f0818dd1.txt):** 46 of 47 played, nothing wrong in New alone. Six are the same in both looks and run on main and 0.4.125 (bin/both6.sh, same/both6-*),
  with hm1224-rare-level t1, which spark didn't play.
- **Thin pads in a pattern (lead's check):** 6 of 8 as live; PATTERN-HANGING-BOSS-COPIES-FILL-DOWN (P1 core).
- **The other 46 New-look differences on main 673c1110 (light): done, nothing wrong in New alone** (newseven/, told design, whose line 11 stays open until the whole-app check is done light
  and dark). `bin/newalone.py newseven/673c1110` lists what differs in New and not in Classic. Don't file, design has them fixed on branches: NEW-LOOK-SECTION-POPUP,
  -SEE-THROUGH-PART-EDGES, -SMALL-DIALOG-FAULTS, -REVISION-TEMPLATE-SWITCH-ROW, -ASM-HOVERED-FACE-OUTLINE-COVERED, TAB-MANAGER-S-OPENS-TOOLS-NEW-LOOK.
- **The 22:54 alert "roundf eaacedfc: spark build FAILED" was false.** It was the spark release build of eaacedfc81 itself: built at 22:48:01 (program sha256
  3c2d4adb679a); my follower copied only the last 25 lines of the build log and looked for the BUILT line there. Every spark result for eaacedfc in the
  0.4.126 verdict comes from that program; no line of the verdict rests on the alert.
- **Standing checks that proved nothing (gone through 12-31 and 01-01).** Each repair was seen catching a planted fault; tests in /root/qa-scratch/blind/t-*.sh.
  - Stopped: qa-tabwatch (last real number 12-07; tabret.py by hand per release), qa-index-daily (last row 12-08, no full suite since),
    qa-cut-0450/-1650 (could only say NO VERDICT: the script behind expects vibex9 and qa-bisect; verdicts are given by hand), qa-chainwatch (followed two
    ticket chains that had ended).
  - Repaired 12-31: round126 (ends with roundcheck126.py: short, empty or absent = ROUND NOT COMPLETE; early exits send an alert), bigalert (wakes for
    NOT MEASURED, NOT COMPLETE, NO-GO, verdicts), cut-auto (refuses a named commit), dblcmp.py ("COMPARED n of 70").
  - Repaired 01-01: roundf3 (asks spark for the BUILT line in the whole log and for the program; no answer = NOT MEASURED), dragfollow (20 silent answers, or
    its limit before the end = an alert), macinst and updfrom (waited for ever, silently, for a release that isn't published; now an alert after 3 h),
    play126u (a recording that isn't there ended like a played one; now it stops with NOT MEASURED).
  - Tested 01-01, already right: the end lines of whole2 (missing or double results), updfolder (one system missing or not updated), macinst (checksum,
    Gatekeeper, opening, commit, saved document).
- **Loop region:** live's 3906.4 mm2 is the outline of both round ends joined; ours left the overlap as a region of its own. That is
  SKETCH-SLOT-ENDS-OVERLAP, cured on main by b3a310b35c; to be seen there with the loop, U and saved-slot checks (slotgap/play.sh, chk.py).
- **70 takes whose double-click the player skipped** (dblskip/takes; it plays them since 9e568b7aba): unit `qa-dbllane` replays them on 0.4.124 and main
  in turns (stopped at 11 of 70 pairs); `python3 bin/dblcmp.py` compares both with live. An app before 9e568b7aba and one after don't compare on them otherwise.
- **After this:** the rest of New as default (table below; first the seven recordings design fixed, then the other 29); restart
  qa-hold124b when the load here is under 14; main's times once smooth surfaces are off (look, after a7a2feaf44).
- **Alerts:** bin/bigalert.sh in the background, one only, started again after each firing.
- **Classic after resizing:** declined by the user, not measured, by no other route.
- **One check at a time on this machine:** `bash bin/one.sh <command>`; no output means not measured. vibe2: private documents only inside my slot
  ticket, one at a time. spark: no private documents, release work first (the lead's ~/lead/order1231.txt).
- **The lead wants messages only for** a decision, a blocker, a finding that touches the release, or a finished table; progress goes here.
- **Never count:** drag16-asm-revolute, ea167-drag-rim, hm1227-asm-chgcfg-large, hm1226-pocket-corner, hm1227-ptvert4 s45 and s72;
  hm1229-asm-ballreorientc is played as qa-ballreorientc.
- One take: `bash bin/lane.sh <unit> <display> <out> <take>`; every difference: `python3 bin/fullcmp.py <ours dir> [0.4.124's dir]`.
