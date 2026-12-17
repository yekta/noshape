# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-17 09:5x UTC.

## RESUME HERE (12-17 07:5x UTC): batched pocket gating; Shell 5 pocket pruned to the cavity's region next
- GATING: cdd880c294 "Shell's pocket cuts consecutive slabs that are apart in one Boolean" (worktree bool-batch, clean;
  consecutive box-disjoint slabs, <= 32 per Boolean, a declined batch -> single). Unit bool-gate-batch,
  /root/bool-scratch/gate-batch.out (started 06:12). PASS -> land at once (lead: for the 17:00 cut). Mac: Shell 5 1417 ms,
  pocket 877-889 ms vs 1.33 s one by one; parts identical.
- QUEUED b6ce61c8 (worktree bool-bench, tests only): shell_corpus_time (wrong since 6b767a4218, 11-20) and
  shell_corpus_probe / shell_corpus_case_probe (wrong since 11-02) read the shellcorpus' 0-based "face n" (NOSHAPE_DUMP_OPS;
  31 of 211 cases have face 0, none >= its face count) as 1-based: they shelled the wrong faces. After it lands: remove
  worktree bool-bench. NUMBERS THAT REST ON THEM (lead asked, to check release notes / rulings): every gate's Shell check
  ("shells N vs main M", gate-host.py shells() -> shell_corpus_probe) since 11-02 (A/B consistent, but on the wrong faces);
  TICKETS lines citing the 211-case Shell corpus: ~2734 (25 slab ... main c2fa9d2431), ~6688 (84 failing, 98.6 s), ~8566,
  ~8574 (240 -> 250 s), ~8589, ~8597, ~8605, ~8612 ("shell corpus unchanged"); archive bool.md ~5343 (shc-ab.sh: shell_corpus_probe,
  13 results changed) and ~416 (shrec-loose 159 Booleans); my 12-17 07:1x scan sizing (sent to the lead, withdrawn 07:46).
- RESCAN after the gate (lead): bool-quad's .scan.sh (test shell::shell_corpus_routes, fixed to 0-based) on vibe2 -> resend size.
- SHELL 5 FINDING (07:5x, Mac probe NOSHAPE_QUAD_CONSUMED in bool-quad/bool-mt shell.cpp after lap("offsets")): Shell 5 is a
  3 mm shell of a part Shell 3 left with 5 mm walls: every kept face's offset (all 47) lies within t of another face; live's
  cavity is 2890 of 175798 mm3, one thin channel under the ridge + slivers, ~12 new faces 6-380 mm2. The direct walls (B) would
  be a general offset with global trimming: dropped. NOT a consumed-lobe rule.
- OPTION 2 DROPPED (09:56, lead's bar: region test < 0.2 s and Shell < 0.6 s on Shell 5). Octree cavity_boxes in the pocket
  (diff /root/bool-scratch/prune3.diff; NOSHAPE_SHELL_NO_PRUNE / NOSHAPE_PRUNE_CAP): volumes always equal (173081.355), but
  Shell 5 needs 347k cells / 3.6 s uncapped (exact per-plane bound included; capped at 0.15 s it prunes nothing) and the
  proven region is one box around nearly the whole part: cuts 683 ms vs ~700 unpruned; slab tools alone 0.4 s. Shell 5
  stays on batched slabs. bool-quad: probes only (reset it to origin/main when next used; keep shell_one_case idea).
- LANDING: 0e346e3a (batched pocket; gate PASS rc 3 knurls only; Shell probe rerun with fixed numbering 11:19: ours identical
  to main on all 211; lead: ships at 17:00). 38b2b59ee0 (corpus face numbering) landed 08:41.
- NOW FIRST (lead 11:2x): the 3 shells where ours differs from OCCT alone (vibe2 ~/agents/bool-keep/shp-batch-{ours,occt}.txt,
  /root/bool-scratch/shp.sh + shp-cmp.py; cases in ~/agents/bool-corpora/shellcorpus/cases): which is right (live capture if
  the corpus has one, else volume / faces / wall thickness). If ours is wrong: a correctness bug in what ships, before the
  rescan items. Seen: 17488d26389dbcfc same volume 8.626012570 cm3 and 30 faces, ours 73 E / 48 V vs OCCT 72 / 47 (an
  extra edge + vertex: a split edge?); 8b2df1c30cfd75db volume 26.98774879 vs 26.98774895 cm3 (1.6e-4 mm3, history same:
  likely noise); b5fdaf97d2a64ae4 39.39762995 vs 39.39763396 cm3 (0.004 mm3, topology + history same). All path slabs.
- RESCAN running: unit bool-rescan2 (restarted 11:20 after the probe rerun) -> /root/bool-scratch/rescan.out.
- NEXT (lead 10:0x): RESCAN (/root/bool-scratch/rescan.sh: bool-quad .scan.sh on vibe2 -> /root/bool-scratch/rescan.out, log vibe2 ~/agents/bool-keep/scan.log;
  bool-quad = cdd880c294 + probes, 0-based faces). Then FIRST the shells failing every route (a Shell erroring where live
  succeeds beats any speed item): per case check live's result in the corpus's live captures where they exist; send the
  lead the count and the top few by how likely users hit them. Then SLAB-REDO-NEAR-EMPTY P2.
- CHAIN ON HOLD: /root/bool-scratch/shell5-chain3.diff (1208 lines; bool-mt base d38c162528). Superseded for Shell 5.
- Worktrees: bool-batch (gating), bool-bench (queued), bool-quad (scan + probes, base c909bca41: shell.rs 0-based fixes,
  QUAD_ALL counter, QUAD_CONSUMED probe, shell_one_case test with NOSHAPE_SHELL_CASE=<dir>/shell-4), bool-mt (Mac tree =
  origin/main afdae60c87 + bool-quad's diff; .q1.sh runs shell_one_case on ymini2 ~/noshape-host/bool-keep/s5dump/shell-4),
  bool-bisect, bool-boolfail, bool-gate-base, bool-boolfail-gate.
- Then: SLAB-REDO-NEAR-EMPTY P2 (probe /root/bool-scratch/nearempty-probe.diff), edge-section stage 1b, rim_chamfer_cut's
  tool built directly. qa: cli-delete-crash Part 5 vs live (2ca95d1513) if ours is further.
- TOOLS: one corpus case: NOSHAPE_BOOL_CORPUS=<dir> brep_replay::brep_corpus_replay; a doc's features:
  NOSHAPE_SAVED_DIR=<dir> regen_profile::saved_documents. Mac: NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash
  <script> from bool-mt (write only under ~/noshape-host). Live STEP faces near a point: /root/bool-scratch/stepfaces.py.
  Shell 5 input: /root/bool-scratch/s5dump/shell-4 (faces 18, 31 from 0; 3 mm inward).

## Earlier (12-13 14:0x UTC): 1663 stack LANDED
- LANDED: f19e627a (599 + Windows heal) as 6a861201 10:45; volume switch 3a1d4b39 (df314786c2). Worktrees bool-winprobe/
  winfix/599/volume, branch bool-winprobe, host copies removed (winfix probe diff /root/bool-scratch/bool-winfix-probe.diff).
- 1663 + 2115 + tolerance retry LANDED (c2fa9d2431, b3562394cf, 06ef6465e5); worktree bool-1663, vibe2 bool-1663-gate
  and ~/tmp/bool/shf removed. Was QUEUED 88ddf506 (12:28, bool-1663; lead: no re-gate). Gate PASS rc 3 (replay 4911->4910,
  models 157 = main, shells 2 vs main 3: abf39 now = OCCT). The -1 (shfall 7c92b1d0) = the retry re-running OUR Boolean at
  fuzzy 5e-7: ours declined there, last path read "declined" (in the app: OCCT fuzzy replaced ours). Fixed: keep_tolerances
  only when last_boolean_path() != "rust" (Mac: case taken again, T1 tolerance_growth ok); + clippy literal in kernel_robustness.
  AFTER IT LANDS: remove worktree bool-1663 + vibe2 ~/agents/bool-1663-gate; vibe2 ~/tmp/bool/shf (case + binary k) delete.
- 767df955 CLOSED (box, 10:22): three stacked layers, the third not ours to derive. (1) section 1072 vs input edge
  [46,61] 4.47 um apart (TWOFIX: section split reach max(band)). (2) then non-manifold: at each corner arg 3's cylinder
  face 21 and arg 5's B-spline face 36 (NOT one surface: 0.25 mm apart elsewhere) bound the same triangle (pieces
  48/82, same 3 edges, each 1.4 um off the other's face); each classed inside the other's solid, both dropped
  (LENSFIX: keep one -> taken). (3) then ours 342 F/797 E/465 V, 13430.504 mm3 vs OCCT 350/789/449, 13430.002: at 8
  of 16 corners (x 13/14/26/27 mm, y +-20, z +-8) OCCT keeps a small piece of arg 10/22/23/26's Face0 and merges our
  4.2 um vertex pairs into 12-26 um vertices; we bound that 0.5x0.5x0.25 mm corner by the other tool's surface (0.25
  mm off) -> +0.0625 mm3 each. Keeping the other lens piece moves 0.01 mm3 only. No live value (bool-corpus).
  Probe diff /root/bool-scratch/bool-mt-probe-767d-lens.diff (TWOPROBE, NMPROBE/NMPIECE/NMSURF, TWOFIX, LENSFIX);
  bool-mt .probe-two.sh on ymini; dumps ymini ~/noshape-host/bool-keep/lensout + /root/bool-scratch/lensout.
- FAN-OFFSET-SLIVER CLOSED again 12-13 10:26 (lead's box): live's 4 extra 0.7 um edges are Parasolid's placement
  of a near-tangent meeting, 46 deg round the R4 circle from ours and OCCT's; no rule yields it (TICKETS row). Case:
  vibe2 ~/tmp/bool/fan/one (recorded with NOSHAPE_RECORD_BOOLEANS on a parity run, NOSHAPE_PARITY_ONLY).
- GAMMA-2UM-ROUND-SNAP CLOSED 12-13 10:35 (lead's box): live's snap of the lower round onto the upper's surface (2.5 um,
  inside the STEP's 5e-6 uncertainty) is Parasolid's tolerant merge; OCCT's fuzzy 5e-6 (+68 mm3) and unify linear tolerance
  (no change) don't give it (TICKETS row). Probe: /root/bool-scratch/bin/usdtol.cpp (link: g++ 15, --start-group libTK*.a);
  bool-mt brep_replay.rs SHOW_OCCT prints OCCT's unified counts; cases vibe2 ~/tmp/bool/gam/{one,fz}.
- BOOL-COAXIAL-HOLE-CUT CLOSED 12-13 12:5x (box): four stacked near-tangent layers, each a ~2 um reach past ours (TICKETS
  row has them). Linux OCCT leaves Part 3 whole at fuzzy 0..5e-6 (serial/OBB too), 9/21/14 at 1e-5; Mac right. Probe diff
  /root/bool-scratch/bool-mt-probe-coax-layers.diff (ARCMID, ANAEE/ANAEE10 section-edge reach, DUMPFACE/CYCPROBE region
  dump), script /root/bool-scratch/probe-coax.sh, OCCT probe /root/bool-scratch/bin/cutfz.cpp (fuzzy list; SERIAL/OBB/GLUE).
  Cleanup: vibe2 ~/tmp/bool/coax (ops binary, rec/, one/, faces, cutfz), ymini ~/noshape-host/bool-keep/coax + shf.
- TANGENT-SECTION-MARCH CLOSED 12-13 13:1x (box; TICKETS row): ours traces OCCT's 4 curves only with the tangent gate
  at 1e-4 (now 1e-2), then the pair still has a 4 mm section along the housing's top edge (the along-edges class): two
  lead rules for one pair. Case ymini ~/noshape-host/bool-keep/tan/one (5fc7ca84cdc683ec; its Boolean: ours 19/53 vs
  OCCT 15/43 unified, the app's path rust = live at that feature); vibe2 ~/tmp/bool/tan (rec/, delete when done).
  Probe scripts /root/bool-scratch/.probe-tan{,2,3}.sh, diff /root/bool-scratch/bool-mt-probe-tan.diff.
- TANGENT-SECTION-MARCH: lead 12-13 13:2x "keep it closed".
- NEXT (lead 12-13 14:0x): real-document Shell speed. RANKING DONE (shellrank.py: feature_list regen_ms + NOSHAPE_SHELL_DEBUG
  paths over qa's 190 + 8 private docs, /root/bool-scratch/shellrank.txt): real docs have NO hang / OCCT fallback; slowest
  impeller "Shell Gehäuse" 3.0 s vs live 29 ms (only 0.55 s in its quadrics path: the rest is outside the path timer,
  pre-checks in op_shell_solid_unbudgeted or ops-side), rings Shell 1 2.1 s (quadrics 1.25 s, no live time),
  parting-line 0.44 s (live 13), snap-hook 0.38 s (live 6); vibex9 ~3x loaded. IN FLIGHT: Mac release re-time, unit
  bool-shtime-mac (bool-mt reset to main c2fa9d2431, probes saved /root/bool-scratch/bool-mt-probe-1213-1330.diff),
  script ymini ~/noshape-host/bool-keep/shtime-mac.sh -> /root/bool-scratch/shtime-mac.out (3 runs each: Shell rows ours
  vs live + path times; outputs ymini ~/noshape-host/tmp/bool-sh/). Then profile where Gehäuse's 2.5 s go (Mac sample or
  laps around the pre-checks), fix, then rings Shell 1. Bar = live/OCCT result, gate unchanged, one-gate box.
- Fail chain PARKED (lead 12-13 14:0x): TICKETS SHELL-SLAB-FAIL-CHAIN (class breakdown, parallel-fuse numbers). Revisit
  (b) = by_quadrics collapsing-fillet trimming after the real-doc speed, with live2 STEP captures of cli-draft-hang Shell 4
  and cli-shell-gpf Shell 3. Tools: vibe2 ~/agents/bool-keep/kbin-sh (release kernel tests, main), shprobe.sh,
  slabstat.sh, slabfail.sh; dumped Shells vibe2 ~/tmp/bool/shc; fuse probes ~/tmp/bool/fusepairs, fuseall(p).
  Sweep rerun with Shell times: vibe2 ~/tmp/bool/ssw (1135 Shells: 271 slabs, 14 FAIL, 69 >= 1 s, worst 32 s).
  Cleanup when done: vibe2 ~/tmp/bool/{tan,coax,shc,ssw,tl4,sr*}, kbin-sh; vibex9 ~/tmp/bool; ymini bool-keep/tan.
- Recording a doc's Booleans: copy the gate's ops test binary (vibe2 ~/agents/<wt>-gate/target/release/deps/all-* that
  lists parity::parity_models), run NOSHAPE_PARITY_MODELS=/home/ngyekta/parity/models NOSHAPE_PARITY_ONLY=<doc>
  NOSHAPE_RECORD_BOOLEANS=<dir> <bin> parity::parity_models --exact --ignored --nocapture --test-threads=1; replay with
  the kernel all-* (brep_replay::brep_corpus_replay, NOSHAPE_BOOL_CORPUS=<dir>). Delete the copied binaries after.
- 842/1813/1833, "an internal face", "two edges" CLOSED (tables under Parked).
- Probe tree bool-mt (never land): main + core's dump-hook patch + crash_inputs probes + the 767d probe; older diffs
  /root/bool-scratch/bool-mt-probe-{1663-2729,twoedges}.diff. Crate tests on ymini (lead); gates on vibe2.

## NEXT (lead 12-11 00:0x): live-vs-ours Shell/Boolean doc diffs, real documents first
- 12-11 01:04 pdiff.out on main: first differences unchanged (fan-blade/gamma/wire-clip Boolean 2 = held P3s
  BOOL-FAN-OFFSET-SLIVER-EDGES, BOOL-GAMMA-2UM-ROUND-SNAP; curve-pattern CP1 0.016 mm3, not a Boolean). IN FLIGHT:
  unit bool-pdiff2 (pdiff2.sh: every differing feature) -> /root/bool-scratch/pdiff2.out, queued on vibex9's slot
  since 01:06. DONE 04:10: only the held P3s (fan-blade/gamma Boolean 2) + curve-pattern CP1 (not a Boolean).
- PARITY DIFFS (core's run /root/core-scratch/pall-base.cmp; rerun on the current green first): fan-blade Boolean 2
  (56/139/84 vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0
  mm3), curve-pattern Curve pattern 1 (0.016 mm3). cf-surface-pattern SP3 stays parked (nurbs x sphere = OCCT's).
  Worktree bool-pdiff; probe via vibex9 agents/bool-keep/pdiff.sh <docs> (NOSHAPE_PARITY_ONLY) ->
  /root/bool-scratch/pdiff.out.
- Fuzz shells 8b2df1c3 / f815832c: already as live on main (07b0278ee8, 731bd56c51).
- J QUEUED 70d98d11 (12-11 19:34): feature_add runs a Remove / Intersect given without booleanScope in the dialog's
  steps (selections on defaults, operation, rest); e2e a_remove_given_a_direction_that_misses_keeps_the_merge_scope_
  of_the_add; ops e2e 379/379 (vibe2). Wider staging (any op) broke the collar-New and mirrored-disc tests. After it
  lands: rm local worktree bool-j + vibe2 ~/agents/bool-j.
- NEXT: done 12-12 (shell sweep sent to live, fixes in RESUME; big seeds judged). Now the lead's 12-01 NEXT ranking.
- Pending docs: SCORE row from /root/lead-scratch/bool-share/<date>*.txt (every 2 days 03:10 UTC on vibe2).

## Parked (lead)
- Grazing sections (a section touching a face edge near-tangent; re-parked 12-07, see RESUME): genesis fillet "3"'s 1+16 cut (74a0cf6c, cbe9def1), impeller Bohrungssitz cut e9fce85c, 4fa221df (sliver pieces 0.5-1.4 um off the
  bound, tol 12 um, OCCT 2.6 s), 8bcb1d20, 674f398f; britatap Fillet 1, Halter, genesis 1+30 fuses.
- nurbs x sphere sections stay OCCT's for good (cf-surface-pattern SP3: live 131/387/258, ours with them 129/382/255).
- knifehandle Fillet 1: the trimmed round (DECISIONS cdbe49cf21), core's.
- BOOL-COAXIAL-HOLE-CUT P3 (a04711 Extrude 4: OCCT leaves Part 3 whole and non-manifold; live 9/22/15).
- Ball 9 (a) and Ex14/Ex15 of a04711 (isaac 127/129 > live's 126).
- Short section from a corner (parity56, 30 cases of one doc's pattern cuts, OCCT 250-500 ms): OCCT's stub C->P
  6-18 um; a join needs rust_boolean.cpp's edge_section to rebuild section edges by more than OCCT's curve id.
- "two edges leave a vertex in one direction" CLOSED as left to OCCT (lead 12-13 09:0x; 767d after its box). 12 gate
  cases (gate TSVs), each a micrometre misfit, no common fix:
  | cases | cause | OCCT |
  | 11cc9211, dbc28f46 (bool-corpus fuse 1+4) | collinear input edges unsplit: a tol 8.7e-6 vertex 2.6 um off the chord | 0.57 s |
  | 2e097bff, 93930979 (parity56 fuse 1+1) | vertices 14 um apart unmerged, one tol 5.2e-5 | 3 ms |
  | 767df955 (fuse 1+101) | section vs tolerant edge, a B-spline/cylinder lens, OCCT's corner choice (RESUME) | 11.3 s |
  | ce16a730 (shfall fuse 1+42) | two sections ending 3.9 um apart; next "a point near two vertices" | 3.8 s |
  | 760a83ca (shfall fuse 1+25) | degenerate-edge pieces at a B-spline pole | 9.4 s |
  | 1ba3f24a, f516559d (fuse 1+40) | vertex tol 1e-4; OCCT invalid | 2.5/3.9 s |
  | 32069af5 (parity56 cut) | 1 um arc vs a long arc on a cylinder | 27 ms |
  | 711ad742 (cut) | section arc 1.6 um off an input arc's end | 23 ms |
  | fcc67670 (cut) | B-spline faces 2+3 (not probed) | 0.79 s |
- "an internal face" CLOSED (lead 12-13 08:4x): its 2 cases (corpus6 addb9a14, corpus2 b2511301, one fuse of 72 tools,
  internal faces in tools 10 + 22) decline next on "a tolerant input" (vertices to 2.1 mm) with them stripped; OCCT's
  result invalid in both.
- "a piece's point on another solid's face" (shfall: hex prisms 2.4-4.8 um off each other's planes), 0599 "a cylinder
  face without curved edges", 1234 "no point inside a face piece": left to OCCT.
- TANGENT-SECTION-MARCH P2 (impeller Flansch+Gehaeuse: extrusion touching an offset B-spline face; OCCT's by design).
- BOOL-TOL4-DRAFT-VOLUME, FAN-OFFSET-SLIVER, GAMMA-2UM-ROUND-SNAP, SURFACE-PATTERN-GRAZING-SLIVERS: P3 rows in TICKETS.
- Shell by_quadrics general trimming (SHELL-HANG thin walls): after the Boolean declines.

## NEXT (lead 12-01)
The Boolean difference or decline costing real documents the most (corpus or parity56, by features blocked or OCCT
seconds lost). A decline costs only speed (OCCT gives the result): work one only if it is in a user or corpus document
and OCCT takes >= 0.5 s there, time-boxed. Survey: the decline ranking above, or the gate's replay TSVs (vibex8
~/agents/bool-gate/cache/*-replay.tsv: case, path, reason, OCCT ms) grouped by reason.

## How to run
- Worktrees (/root/projects/noshape-wt): bool-mt (the one Mac tree, synced by rb.sh to ymini2), bool-<topic> per fix,
  removed by exact path once landed. Probe diffs (never commit) in /root/bool-scratch (mt-probe-*.diff).
- Mac: `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-main.sh bash tools/<script>` from bool-mt; per-feature timing:
  NOSHAPE_PARITY_ONLY=<model> on a release ops test build prints "  <feature>: N ms, live M ms" (kh-tan.sh pattern).
  Replay a case dir with the Mac kernel binary: ~/noshape-host/bool-keep/why-mac.sh.
- Probe a corpus case: scripts vibex8 ~/agents/bool-keep/b26q*.sh, p620-fix.sh (env NOSHAPE_B26_DIR=<corpus dir>
  NOSHAPE_B26_CASE=<hash> NOSHAPE_B26_HEAD=1 NOSHAPE_B26_RES=1 cargo test --release -p noshape-kernel --test all
  bool_replay::probe_b26 -- --ignored --nocapture; prints path, decline, counts, volume, ours vs OCCT). Run through
  `NOSHAPE_RB_HOST=vibex8 tools/tiers/rb.sh bash /home/ngyekta/agents/bool-keep/<script>` (remote paths: rb.sh drops
  env prefixes, use `rb.sh env A=b bash <script>`) inside a systemd-run unit.
- Corpora: vibex8 ~/agents/bool-corpora/<corpus>/<hash>.brep + .txt (op, counts, volume, OCCT ms, path).
- Gate: a copy of the tree's tools/bool/gate.sh run with `<sha> --host vibe2` (env GATE_HERE=<wt>/tools/bool) as a
  systemd-run unit bool-gate-<topic> -> /root/bool-scratch/gate-<topic>.out ("GATE DONE rc N"; rc 3 = VERDICT CHECK,
  knurls not run, accepted). One gate at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
  approves). Cached TSVs compare: ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles <a> <b>'.
- T1s: bool_patterns:: on vibex8 (agents/bool-keep/bpat.sh; "rc 0" + "test result: ok"); Mac kernel + brep crate tests
  before land.sh when the Mac slot is free.
- Land: `git diff --stat $(git merge-base origin/main HEAD) HEAD`; `git diff --name-only origin/main HEAD | xargs touch
  -c`; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`. Never poll --status. Handoff edits land alone (docs-only,
  own worktree).
- Hosts (vibex8 gone 12-09): gates on vibe2 (`free -g` >= 15 GB first; the land queue is there too), crate tests and
  probes on vibex9 (`NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`),
  Mac runs from bool-mt via `NOSHAPE_RB_HOST=ymini2 /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>`. Older vibex8 paths below moved with the corpora to vibe2/vibex9. Long runs
  as systemd-run units. Delete probe / A-B binaries after use. Agent ids only from /root/lead-scratch/roster.md.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay NOSHAPE_BOOL_CORPUS=<dir>
  bool_replay::bool_corpus_replay --ignored (prints each case's path and decline).
