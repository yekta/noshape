# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-12 12:58 UTC.

## RESUME HERE (12-12 12:58 UTC): unify fix landing (lead ruling), core's re-gate + slabs chained, flaky case next
- LANDED: 1420, 2115; core's 1073 chamfer. QUEUED f0c5daf9 (08:44): the 2262/2294/1479 stack. Worktree bool-bezjoin
  kept till it lands (then rm).
- UNIFY FIX de71dcae2e (seeds 3336/3382): gate rc 1 on one case only, parity56 6a55ae8fc0719d71 (Fuse, 7 tools, unify 0,
  OCCT parallel): replayed alone it "history differs" on main without the fix too (b26c.sh, case copy vibex9
  ~/tmp/bool/c6a55). LEAD 12:5x: land as is; land.sh started 12:55 from bool-unifyin (check its outcome in git log
  origin/main; tell the lead "landed"). After it lands: rm worktree bool-unifyin + vibe2/vibex9 ~/agents/bool-unifyin*.
- CORE 626e956261 (amends f1b36e960c, which failed on 2 Face blend docs): unit bool-gate-coretools2 (worktree
  bool-coretools-gate) waits for kn-1212 -> /root/bool-scratch/gate-coretools2.out. Verdict to core at once; rm the
  worktree + vibe2 ~/agents/bool-coretools-gate* after.
- NEXT (lead): the FLAKY CASE parity56 6a55ae8fc0719d71: OCCT's parallel run gives a different history run to run, so
  the gate flips on it. Make the gate's comparison deterministic (stable history naming, or OCCT serial in the gate's
  replay: tools/bool/gate-host.py brep_corpus_replay env, crates/kernel/tests/brep_replay.rs). A flaky case costs
  every land.
- KNURLS unit bool-kn-1212 running since 12:30 (main vs k-bez stack and vs k-uni) -> /root/bool-scratch/kn-1212.out.
- 3020 FIX 9bbf3b260a (worktree bool-slabsunify): unit bool-gate-slabsunify waits for coretools2 too.
- SWEEP 3000..3599 rest (vibex9; ~/agents/bool-keep/sweep9/{ours,occt}.jsonl, compare.txt, dv/<seed>/, d<seed>-*):
  - 3020 FIX 9bbf3b260a (worktree bool-slabsunify, off main 42c55b9078): slabs path, after its fallbacks: valid &&
    unmerged_neighbours(r) -> unify_shape (the kernel's whole unify), kept if valid with the volume (1e-9). Cause: OCCT's
    plain USD left a hole wall in two pieces on one cylinder, after either Boolean; on OCCT's input too a full unify
    gives 34 (OCCT's run 35 leaves a pair apart). T1 shell::a_hollow_shell_joins_a_holes_wall_left_in_two (34/85/53,
    47226.990 mm3, fixture sweep-3020-input.brep). Kernel 698 pass. Gate: unit bool-gate-slabsunify waits for
    coretools + unifyin + kn-1212 -> gate-slabsunify.out. Expect shells diffs vs OCCT where OCCT leaves neighbours apart:
    look at each; live decides (REQUESTS) if any.
  - 3091 Shell (11 vs 13), 3318 ADD (24 vs 25): OCCT's shortfalls (ours merges a face OCCT leaves in two; volumes
    equal; 3318's unify inputs both give 26). No action.
  - 3274 / 3520 (ours Ok, OCCT "no change"): OCCT's Boolean misses the overlap (common 0, its fuse 2 solids invalid);
    ours common 188.1 / 157.9 mm3, point classification 197.8 (coarse) / 158.4. Ours right. No action.
  - 3445 Shell 0.018 mm3 (1.3e-6): inside the slabs, OCCT's Boolean vs ours give two B-spline walls 0.0009 mm2 apart.
    Low.
  - Blend seeds (core: its blend = OCCT's on each run's input, so the inputs differ; probe shell::sweep_blend_input_probe,
    bi9.sh <dump bases> both blends both orders, bi9p.sh with the kernel profile; core's dumps vibex9 ~/tmp/core/):
    3473 NOT the Boolean: same faces + edges; the chamfer (both blends) fails by edge ORDER (core told). 3386 / 3506
    ours Ok, OCCT fails (ours better). 3535 all lines/planes, r 4.7 on both edges of an 8.4 mm face: core's/live's.
    3558 OPEN (mine): step-4 fillet on ours' input returns it unchanged (core's blend.direct splits once vs 6 on
    OCCT's input). Our step-2 Common wrote a torus/plane by_v section (rust_boolean.cpp torus_sections, the
    interpolated() call after "A cylinder's fitted") as a cubic of 1027 poles; fitted() first there (scratch
    bool-sweep2, + NOSHAPE_FIT_DEBUG prints) gives 5/69, but step 4 is still unchanged: not the cause. Next: what
    else differs in that input (8 surfaces vs 9: two 2.16 mm2 planes share one; 16 curves vs 19).
  - Scratch (bool-sweep2): op_boolean dumps "boolean-N" under NOSHAPE_DUMP_OPS; probes shell::sweep_boolean_probe
    (bp9.sh / bd9.sh), sweep_prism_until_probe (pu9.sh), sweep_shell_probe (sp9.sh).
- bool-sweep2 (scratch, never land; base de01f8c6): probes in shell.rs (sweep_*_probe, unify probe prints input
  validity), bool_sweep.rs NOSHAPE_SWEEP_STEPVALID per-step "valid", pattern.rs VCHK + eval.rs VCHK-B + boolean.cpp
  VCHK-C/UCHK traces (NOSHAPE_PATTERN_TRACE / NOSHAPE_UCHK). Scripts bool-scratch sv9.sh, sv9b.sh, uin9.sh, kt9.sh
  (copies vibex9 ~/agents/bool-keep).
- SEED 18 FILLET: OCCT corner by edge order; live2 request FILLET-CORNER-ORDER (04:06). Low.
- JUDGED earlier: 2115 ours right (OCCT-input slab fuse drops a filler); 753 ours right; 1479 ours right; 942 853 575
  picks; 1819 617 topology only (low). live2 ev1211-* seeds: check in the next ui-parity run.

## Earlier today (kh Fillet 3, landed 14691be12d)
- THE FIX: Support::Extruded's feet (blend_section.rs foot()) by new Shape::surface_foot_near (geom.cpp
  face_surface_foot_near: Newton on the untrimmed surface from the last uv, no classifier; face_project_point_near
  refactored onto the same foot_near/near_face helpers). Before: 1624 of 1804 feet fell off the face (860 no foot at
  the face's uv clamp, 764 outside) into face_project_point, 0.3 ms each. T1 projection::surface_foot_near_past_a_
  swept_face passes (vibe2 release).
- RELEASE A/B (vibe2, alternated, f3r.sh A B): Fillet 3 A 1198/1213/1226 ms -> B 854/884/862 ms (live 11);
  Fillet 2 unchanged (~2.7 s, live 416); 31/32 match both. Same-binary old/new on vibex9: 1707 -> 1194 ms.
  Profile B (840-900 ms): boolean.rust.brep 9 calls 490-526 (the one big cut 380-395: sections_ahead 190-200 =
  14 B-spline x B-spline OCCT pairs, ~150 ms thread time each, no pair repeats across calls so no cache gains;
  boolean.rust.sections 160-190), split.ours 4 calls 210-220, bounding_box 43 calls 100-105, face_project_point
  130 calls 46-66. NOTE: the handoff's earlier "brep conversion 0.8 s" was the whole Boolean (conversion 2.5 ms).
- 19:10 B-spline pairs probed (/root/bool-scratch/f3-pairs-probe.diff, AHEADPAIR per OCCT pair): all touch (gap
  <1e-16, the spring lines); 5 of 24 give nothing past the shared edge (<60 ms wall). split.ours 215 / boxes 100 each
  under the 100 ms bar. kh F3 CLOSED for bool (lead told): the rest needs core's round-end redesign (DECISIONS 12-09).
- After e4bc1969 lands: remove local worktree bool-f3 (vibe2 target already removed).
- core 18:0x: britatap F1's balls leave revolved face 5 onto G1 bridge patches 8/9; core makes the balls switch
  support at borders (direct build, no op_boolean). Re-check britatap F1 + kh F1 when core says it landed.
- Scripts (local /root/bool-scratch, copies in vibe2 + vibex9 ~/agents/bool-keep): f3b.sh <tag> (release ops build
  -> ~/tmp/bool/f3/<tag>-bin), f3r.sh <tags> (kh times alternated x3 + profiles), f3all2.sh, probe diff
  f3-probe.diff (FOOT/PNEARFALL/BRCALL/AHEADJOB prints).
- EARLIER (15:33): LANDED f815832c (731bd56c51), 8b2df1c3 (07b0278ee8), sliver-Shell T1 22b66934 (1c7d47a0ab; bool-shliver removed).
- DECLINES -> FILLETS (lead 12-11: free-form splitting justified where the OCCT cut is a big share). The 10 non-manifold
  cases: 856a411e + 269c9e2e = knifehandle Fillet 1; ad98 = knifehandle Fillet 3; 5715b348 = britatap Fillet 1;
  345139a4 = impeller "Fillet Bohrungssitz Ansaugflasch"; other 5 = old test parts (not in parity or tests/perf docs).
  Live (live2, live/bool/declines-1211/LIVE.md): kh F1 211, F2 496, F3 12, britatap F1 38, impeller 247 ms.
  Release profiles (vibex9 ~/tmp/bool/rec4/<model>.prof, rec4.sh): op_boolean is 70-83% of each fillet (britatap F1
  14.6 of 17.6 s; kh F1 3.2 of 4.0; impeller 4.6 of 6.6; kh F3 mostly our own Boolean + split.ours). Core's share
  (props_volume estimates, unify) sent to core 65f6ad8f; lead told.
  britatap F1's cut (blend_section.rs:2336 tools_touch; case vibex9 agents/bool-keep/bt1, probe bt1.sh): the
  section-blend tools are tangent to target B-spline face 4 and 30-340 um off its edges (SEDGENO probe in get_sedge),
  OCCT's section 0.11 mm from the spring-line edge -> no Boolean can make them one. Core takes it (pcurve-fitted
  contact curve to 1e-6) after its pipe G1 land + singularities box.
  knifehandle F1's cut 856a (vibex9 agents/bool-keep/kh1, kh1.sh): same cause, the loft tool's edges 0.1-1.2 mm off
  OCCT's sections. Core (12-11 15:3x) rewrites the tool sides: contact curves as pcurves on the support (1e-6), contact
  faces trimmed from the target's own surfaces, only the blend face lofted (blend_section.rs ~1930 k::loft_tool); after
  its pipe G1 land, likely its next session; it tells bool when britatap F1 goes through our path. Lead told.
  NEXT: knifehandle Fillet 3 (1.8 s vs live 12 ms), all our own Boolean: 9 calls, boolean.rust.brep 0.8 s,
  sections_ahead 0.56 s, face_project_point_near 1800 calls 0.56 s, split.ours 0.39 s (profile vibex9
  ~/tmp/bool/rec4/c2-surf-workshop-knifehandle.prof line ~181; rerun rec4.sh). Record its cuts (rec2.sh pattern) and
  replay them alone to profile.
- Diagnostic worktree bool-p0 (never commit; also SEDGENO/NPAIR/ALONG/DECLFACE probes): SHELLWHY prints in shell_part, DECLWHY prints at the 3 non-manifold
  declines (boolean.rs ~8215/8233/8276), FEATSTART (regen/mod.rs) + RECCASE (bool_corpus.rs) prints.
- Owed: Mac occt-fma cleanup.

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
- NEXT: the shell sweep (44 seeds),
  large fillet/chamfer seeds (942, 1073, 853, 575). Older detail: the archive's 12-11 section.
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
