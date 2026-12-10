# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-10 21:15 UTC.

## RESUME HERE (12-10 21:15 UTC): re-land stack held on a mac/win Shell bug (177 faces), debugging
- Re-land stack: branch bool-reland = 996feeb8a4 on origin/main (revert of revert 539d44beca + gpf 225d6d346c,
  94528a4e55, 4ec9bec10e + fix 46a248d0a9). Mac ymini: kernel 683/683, brep 74/74, model kernel_robustness 73/73 pass.
  Gate: unit bool-gate-reland on vibe2 (/root/bool-scratch/gate-reland.out, "GATE DONE rc N"). CI 48643580492 dispatched
  on bool-reland. Lead: NO T2; re-land waits until e2e shell_of_a_disc_with_a_boss_and_a_block... passes on CI mac+win.
- CI facts: ci.yml's Test jobs check out tag last-green, not the run's head (red 48579870158/48616920993 tested
  483c8db8/53758f97 = stack, pre-revert). Main itself unaffected. Ticket SHELL-DISC-BOSS-CI-MAC-WIN in TICKETS.md.
- Cause so far: CI/release macOS builds OCCT + kernel with -ffp-contract=off (setup-cxx; MSVC alike). With that, the
  stack's slabs path (OCCT Boolean, rust off) gives 186 pieces; ShapeUpgrade_UnifySameDomain (lin 1e-7, ang 1e-10,
  shell.cpp ~12400 after cylinders_on_one_frame) returns 33 faces, InvalidMultiConnexity on the shell -> fallback to
  split = 177 faces, 4278.1375. Linux (vibex9): unify -> 28 valid. Our path (rust on) 28 on mac. Next: diff the unified
  face lists (probe /root/bool-scratch/unify-probe.diff = TMP prints, never commit; logs uprobe-mac.log / uprobe-x9.log
  in /root/bool-scratch once unit runs end) to see which pieces stay apart; fix platform-independently (e.g. unify
  tolerance/angle on near-same planes, or the frame step), pin, rerun CI on bool-reland.
- Macs: both ymini/ymini2 now build with -ffp-contract=off by default (env.sh CFLAGS/CXXFLAGS; ~/noshape-host/occt =
  the no-FMA build, old = occt-fma). bool-mt (Mac tree) is detached at 996feeb8a4 WITH the TMP probe applied; its old
  probes saved in /root/bool-scratch/mt-probe-1210.diff. Mac scripts: ~/noshape-host/bool-keep/{tcr,te2e,up,kerr}.sh.
- After: land bool-reland (+ the fix) on 0 new gate diffs + CI mac/win green; tell qa the sha (cli-fillet2-segv,
  cli-shell-gpf). Cleanup: vibex9 ~/agents/bool-keep/fs/*, ~/tmp/bool/fs; handoff is >250 lines: trim.

## Earlier (12-10 19:1x UTC): cli-fillet2-segv P0 FIXED, next: gate + land
- ROOT CAUSE: a3be157c1a (commit 5 of the Shell stack) does not break Shell 3's builder. It makes cli-fillet2-segv's
  Shell 2 (19.9 mm, faces on 2 parts) go Error -> Ok by shaving slivers: part B 44489.7743 -> 44488.7888 mm3, 16 -> 43
  faces; part A -0.0002 mm3. Shell 3 then gets that part and fails. LIVE (live2, live/bool/fillet2-segv-1210/
  RESULTS.md, STEP imports): Shell 2 ERROR (both parts, and each alone); Shell 3 on v0.4.92's input Ok, 17146.7383 mm3.
  So the NO-GO was real.
- FIX: 46a248d0a9 on branch bool-fs-fix (pushed; worktree bool-gpf, on top of 4ec9bec10e = stack + gpf). shell_part
  (model-core detail.rs) gets removes_a_cavity: inward, faces removed, under 1% of the part gone -> cut(part, result)
  and some piece must lie > 0.99 t from the kept faces (a cavity bounded by the offsets), else "Could not shell part
  with selections.". Pin: kernel_robustness::fillet2_segv_shell2_fails_and_shell3_shells_as_live (exact .bin inputs
  in crates/model/tests/data/fillet2-segv-shell2-part-{a,b}.bin; Shell 2 Err on each part, Shell 3 17146.7383 +-0.01)
  passes with shell_walls_past_half_the_part_as_live (1765 cube, 19.9 mm keeps its 0.804 mm3 pocket: 19.9 mm away).
  In-doc on vibex9 (release CLI, guard + full stack): Shell 2 Error, Shell 3 Ok, Fillet 5 Ok (= v0.4.92 = live).
- NEXT: (1) noshape-kernel + noshape-brep + model crate tests on ymini2 (user: Mac slot free); (2) the split gate
  on vibe2 with gate.sh <sha> of the re-land stack; (3) land as revert of the revert 539d44beca (main) + the stack
  fixes + bool-gpf (225d6d346c, 94528a4e55, 4ec9bec10e) + 46a248d0a9, rebased on main; tell qa the sha to recheck
  cli-fillet2-segv and cli-shell-gpf.
- STEP UNITS (live2): the km-scale STEP files were MY probe's fault (write_step_shapes(.., LengthUnit::Millimeter) on
  metre shapes; the unit argument is the shape's own unit). The app's export passes Meter (ops/src/export.rs:1023):
  no product bug.
- PROBE NOTE: a text BRep dump of a Shell input is NOT faithful (Shell 3's slabs common gave 0 from the .brep, 17146.7
  in-doc); dump with Shape::to_bin_bytes. Scripts: /root/bool-scratch/fs/ (rec.sh, probe4.sh, pin.sh, bindump.sh).
  Cleanup: vibex9 ~/tmp/bool/fs (cli, cli-tip, docs) and ~/agents/bool-keep/fs/{rec-*,dump-tip,bin-tip,s3}.

## Earlier state (12-10 16:4x UTC)
- HOSTS: vibex8 GONE: bool gates/corpora on vibe2 (free -g >= 15 GB first; land queue there too). vibex9: crate tests
  + probes (`cd <wt> && NOSHAPE_RB_HOST=vibex9 /root/bool-scratch/rb-main.sh bash /home/ngyekta/agents/bool-keep/<s>`).
  Mac ymini: kernel/model crate tests, macOS pre-land: `NOSHAPE_RB_HOST=ymini /root/bool-scratch/rb-ymini.sh bash
  /Users/yekta/noshape-host/bool-keep/<s>` (tkall.sh = full kernel, tfix.sh). systemd units always. NEVER `~/bin/slot --help`.
- GATE RULE (lead): gate replays in slot tickets <= 90 min (one per corpus group), never one 2 h+ hold.
- STACK (branch bool-shellorder, worktree of that name): eacc78a793 (shellorder) + 352001e8e0 (x86/aarch64 FIX: in
  cylinders_on_one_frame the target among equal-area pieces (1e-9 rel) is the lowest u0, then v0, then centre; cause:
  OCCT's four 150.796447 mm2 pieces of ell_part's r6 hole wall share one surface, last bits of their areas differ by
  arch; target u pi..2pi (x86) -> unify left 6 faces). Kernel test pins the wall at 1 face (face 3, both paths):
  passes vibex9 + ymini; full kernel x86 682/682, ymini 676/676. bool-1223fix = 352001e8e0 + 68797905bb (1223fix) + 1568500574 (sector).
  Cherry-pick of 352001e8e0 alone onto origin/main CONFLICTS (cylinders_on_one_frame is 96a9c1be43's, not on main):
  it lands with the stack (lead told 00:2x).
- LEAD ORDER (12-10 01:4x): (1) r24.33 seam window, (2) end-cap sliver, (3) 897 e2e, (4) the gates on the stack
  (shellorder + par + 1223fix). (1)-(3) DONE; (4) RUNNING, see GATE below. Reports <= 5 lines.
- bool-1223fix = 352001e8e0 + 68797905bb + 1568500574 + af77960dd9 (117 at live; 897's lip) + 2aa1d3975f: (a)
  cylinders_on_one_frame puts a cylinder's pieces on ONE PERIOD that fits them all (first of the target's and its
  pieces' starts from which each fits within a turn; none fits: the old mid-based turn): 897's r24.33 wall 5 -> 1
  face (9223.32, live 9223.322); (b) run_on_past_openings also runs a filler on past an end on a removed CYLINDER
  (struct Opening; trimmed by in_front_of cylinder): the end-cap box under the block's side reaches the hole's arc.
  897 SHELL 1 = 45640.2075 / 18 = LIVE. e2e 897 asserts Shell 1 (18, 45640.2075 +-0.05) and final 79431.45 (42
  faces, both paths): pass; 117 e2e passes. live2 (12-10): live's Mirror dialog unites an overlapping copy, as ours
  (live/core/mirror-dialog-op-1210/); 897's REST-built later steps not filed against.
- SEAM FIX e73b85ac6e (12-10 06:3x, now ba7f472a40 after the rebase): cylinders_on_one_frame's window (the period's
  start, where unify puts a ring's seam) prefers a piece start on an INPUT vertex (of `solid`), then one unify keeps
  (an edge on none of the pieces ends there). Cause: the seam at the target's u 0 where only pieces met split both rims
  (dcede135 r 6 wall on OCCT's alone: 59/37 -> 57/35; 2756e521 r 8: 116/70 -> 115/69). "Kept first" alone moved
  a0c44ecb's seams off input vertices (+2 edges); the exact unify-merge rule was worse; input-first fits all.
  Shells-only re-gate on vibe2 (script /root/bool-scratch/shells-only*.{py,sh}): 0 new; 3 differ, all SHELLS_KNOWN
  (main 8); vs the old stack gate edges only drop. Release kernel shell:: 41 pass. TMP probes saved:
  /root/bool-scratch/seamfix2-with-tmp.diff.
- REBASE (12-10 06:3x): land.sh hit a conflict with main's 4a60cb032b/5d273877fc (Shell's OCCT retry). Merged:
  retry when valid but unmerged_neighbours, or invalid with a valid split / opposite axes (`opposite` computed before
  the frame step and unify); main's opposite_axis_cylinders kept; e2e keeps seed 345's test (revert 0b2f2d66 still
  queued) beside 1703's. Pre-rebase branch: bool-1223fix-pre-rebase (delete after landing).
- P0 15:4x (qa NO-GO v0.4.93): doc cli-fillet2-segv (vibex9 ~/qa/tickets/cli-fillet2-segv.noshape) Part Studio 1 ›
  Shell 3 "Could not shell part with selections." and Fillet 5 "Unfilleted edge overlapped by fillet." (Ok in 0.4.92 =
  f805605c0). The landed stack (16 commits 733ae713a2..37fccf8e46) REVERTED in 1619ac3186 (queued 15:5x, worktree
  bool-1223fix). BISECT DONE (vibex9 release CLIs; scripts ~/agents/bool-keep/fs/step.sh TAG + probe.py, local copies
  /root/bool-scratch/fs/): CULPRIT a3be157c1a (stack commit 5, "Shell's concave corners at a round wall follow it, and
  a cylinder's pieces unify as one face"); f59cb2be67 (commit 4) Ok; Error from a3be157c1a on, with NOSHAPE_BOOL_RUST=0
  too: Shell's own builder, not ours' Boolean. (The doc's other Error features are pre-existing.) NEXT: dump Shell 3's
  input (TMP NOSHAPE_SHELL_TMPREC recorder, /root/bool-scratch/gpf-tmprec.diff) at a3be157c1a, find why its corner /
  unify step fails it, fix forward on the full stack with a kernel pin on that input (tests/data/shell), re-gate,
  re-land the stack (revert 1619ac3186's landed sha) + bool-gpf; tell qa the sha to re-check cli-fillet2-segv and
  cli-shell-gpf. bool-gpf (worktree, 4ec9bec10e: 345 merge, Shell 3 fix, known-list cleanup incl. a237eca5) gated
  CHECK 0 differences on the stack (gate-bad05c564); ON HOLD, re-gated on the fixed stack. Its knurl ticket dropped
  (lead). vibex9 ~/agents/bool-gpf/target holds a warm release build (checked out at a3be157c1a's tree last).
- STACK LANDING: bool-gate-stack3 (ba7f472a40 vs main 3ed23e0b9) done 10:18: FAIL only on abf39e20, which main's
  gate lists as known (6e4244bfe1) = 0 new differences; replays taken 4897 -> 4900, differing 85 -> 83; shells 8 -> 4
  (7606a33e b6d529b5 d4d9563e now as OCCT's). Rebased on main (the 345 revert 100ee81db1: e2e.rs conflict, seed 345's
  test kept out), clippy fix 14b2fe8c34 (bool_sweep's filter().last()), queued 06e52aa8 (worktree bool-1223fix).
- KNURLS: the gate's knurl group alone (k10-25, k10-25-12, k25-15; k25-25 and k25-71-12 empty on vibe2) PASS, same
  binaries, 1 thread, 2.0 GB peak, 445 s (script vibe2 ~/agents/bool-keep/knurls-stack3.sh with gate-host-knurls.py,
  the < 48 GB skip patched out). kall NOT RUN (lead 12-10: 45-50 GB a process on 32 GB vibe2 makes earlyoom kill
  others' processes, the land queue's builds or qa's run; kall is nightly-only and no host here fits it since vibex8
  left).
- GPF RE-LAND READY: branch bool-gpf (worktree of that name) = 14b2fe8c34 + 5febe3c580 (the seed 345 merge back:
  reverts 100ee81db1, seed 345's e2e after seed 1703's) + 45d50ddd42 (Shell 3 fix: in by_slabs' pocket a slab whose
  OCCT cut fails waits for a later round, a cavity piece whose cut alone isn't valid is dropped; kernel T2 pin
  shell::cli_shell_gpf_shell3_on_the_merged_cylinder = 53629.125 mm3, tests/data/shell/gpf-shell3-input.brep).
  Next once 06e52aa8 lands: rebase, gate bool-gpf (gate.sh <sha>, vibe2, the split gate), land on 0 new.
  Known-list cleanup (its own commit): drop 7606a33e b6d529b5 d4d9563e (as OCCT's on the stack); a237eca5 only if
  the gpf gate shows it as OCCT's (it came with the merge). Shell 1 is Error in v0.4.91 too (lead told; qa not).
- LIVE CAPTURES (live2, /root/onshape-research/live/bool/shell-gate-1210/; inputs /root/bool-scratch/live1210/):
  99b55ec9: ours and OCCT's both = live (volume within 0.004 mm3). 8b2df1c3: OCCT's = live (103/61); ours splits
  the countersink's rim: extra vertex (28,-20,2.8284) mm where the offset cone's seam lands opposite the hole
  wall's seam (x 12). Extending cylinders_on_one_frame to cones (/root/bool-scratch/cone-frame-try1.diff) made it
  WORSE (OCCT's split too, 2 shell:: tests fail): not the fix. f815832c: both wrong: live 16 faces, 2720.05 mm3;
  ours misses 0.65 mm3 near (20, 20.3, 30.7) as 7 small faces where live has one 25.28 mm2 face; OCCT's
  +1.5 mm3. Both are items after the gpf land.
- 3 SHELLS (lead 12-10 02:5x, decided): 17488d26 now = OCCT's alone on the stack (23 faces). a237eca5 KNOWN (seam
  edge + its 2 ends' history only: ours Modified, OCCT's unify Deleted; shape equal). abf39e20 KNOWN as timing (main =
  stack; ours' 41-slab fuse 25.4 s CPU vs OCCT 22.5, crosses the 30 s budget on a loaded host; no live time: fuzz
  shell, so no profiling item). Both in SHELLS_KNOWN: 9e76993679 on bool-gatesplit. The probe's `face 0` line in
  abf's .txt panics a DEBUG build (n - 1); release skips it.
- GATE SPLIT QUEUED bc0021c2 (12-10 05:2x; worktree bool-gatesplit, rm once landed): 54e8346741 + 9e76993679. gate-host.py `groups`
  (bool parity heavy [knurls on >= 48 GB]), `run --part GROUP|suite|shells|verdict`; group results
  <RKEY>-replay-<g>.tsv, the verdict joins them (and caches the whole file); a missing group/suite = FAIL. gate.sh:
  part()/sides(): one ticket per group per side, the suite per side, shells+timing; verdict outside the slot; --main
  too. Measured on vibe2 4x1 (12-09): bool 17, parity 20, heavy 3, suite 26 min a side. Offline join test = old
  verdict. First real run = the next gate. Nightly kall still one ticket.
- LIVE2 RETAKES CHECKED (12-10 03:1x, stack, both paths unless said): 897 Mirror (Add, scope part) 78861.7740/32 =
  live; Shell 2 ERROR = live; Fillet 1 ours Ok, live ERROR = TICKETS FILLET-897-LIVE-ERROR (blend, parked: ours
  succeeding is fine); Extrude 5 not like-for-like. 1703 (Remove opposite = dialog): cut 3268.7283/8, pattern
  3185.1870/13 (other sense ERROR), mirror 3132.7988/13 = live on ours; OCCT path's pattern 3132.80/14 without the
  1703 fix. shell-2732, 117, 1473 unchanged in live. Probe diff /root/bool-scratch/tmp-897-1703-probe.diff.
- SHELL-GPF-MIRROR-0492 CLOSED (TICKETS [x], qa 12-10: the revert 100ee81db1 restored Shell 3 on green f805605c0). The
  merge's re-land (bool-gpf, gate running from 12:13) must keep Shell 3 Ok: the T2 pin holds it at 53629.125 mm3.
- Pending docs: SCORE row from /root/lead-scratch/bool-share/<date>*.txt when it appears (lead 12-10: bool-share now
  every 2 days 03:10 UTC on vibe2; note "all" no longer has the k25 corpora).
- RULE (DECISIONS 121129a82c): a removed wall is kept whole only when it is a boss wall: 2 loops, convex full turn,
  not adjacent to another removed face; all removed faces boss walls -> "Could not shell part with selections." In
  fbdb3c86f9 (detail.rs `boss` + `next_to`); features_c shell_keeps_a_boss_wall_whole_as_live now uses the block
  side (not adjacent), as live 1223 (c). Checked vs captures (live/bool/shell-1223-1209/index.md): (c) side y -5.88
  not adjacent -> kept (live 1814.3143/23); (d)/(e) alone -> error; (f)/(g) don't remove the wall; (b) boss + adjacent
  top z 7.44 -> both removed -> live ERROR: CHECK ours still errors (untested). NOT YET RUN after the rule change:
  model features_c test, ops sweep_seed_1223_second_shell_hollows_the_part, 117 e2e (expect 4280.04/34, not 5658).
- PAR gate (8408acc9c5) waits for shellorder. SEED 30 QUEUED 99490d08 (remove bool-s30 + vibex9 agents/bool-s30 once
  landed). Remove worktree bool-1223 (probes) once 1223fix lands.
- Mac bool-mt: at a75812f53f (TMP tools probe) + the uncommitted ubis probe; old WIP 4bc278805d (TMP).
- PARITY DIFFS (lead 16:0x, after 1223), core's run /root/core-scratch/pall-base.cmp: fan-blade Boolean 2 (56/139/84
  vs live 56/143/88), gamma + wire-clip Boolean 2 (884/2406/1345 vs 2405/1344, 699568.9996 vs 699571.0 mm3),
  cf-surface-pattern Surface Pattern 3 (129/386/259 vs 131/387/258), curve-pattern Curve pattern 1 (0.016 mm3), rocker
  matched there. Worktree bool-pdiff (origin/main a4a2518d4b); probe unit bool-pdiff (vibex9 agents/bool-keep/
  pdiff.sh <docs>, NOSHAPE_PARITY_ONLY) -> /root/bool-scratch/pdiff.out.
- QUEUED (lead reports; never poll): P0 front bcfbca3b (bool-p0front), split names 002d696b (bool-splitg), retry v3
  60d465a3 (bool-retry). Remove those worktrees by exact name once landed.
- TMP commits (never land): 4f0648b5e5, c34815a1eb, fb99700807, 81b119dfd7, 9ede5db9d9, 4bc278805d.
- J (feature_add runs the dialog's steps in order, P2 REMOVE-GIVEN-DIRECTION-SCOPE): after the P0 stack lands.
- 1703 CLASS FIX: folded into bool-1223fix (see THEN).
- SPLIT NAMES (QUEUED e0a10a62): live's id-order rule (lead yes): pieces of a part cut apart listed after the
  untouched parts; a user name passes to every piece (ctx name + part_source); a hole keeps the part's place. e2e
  a_part_cut_apart_follows_the_parts_left_alone_as_live (live D/E/F) + a_block_cut_apart_lists_its_pieces_as_live PASS.
- SEED 897: QUEUED f005845f (20:15). LANDED: 195, 1984; 117 5072e538 queued (rm bool-117 + bool-117-gate once landed).
- SEED 345 (QUEUED f248d02e) (merge_cylinder_groups: loops not round the axis = holes; seam pair moved to the
  widest hole-free angle; e2e rod_mirrored_onto_itself_is_one_face_on_both_booleans PASS).
- 1703 note: the sweep's feature_add runs std extrudeEditLogic, which FLIPS a Remove with no oppositeDirection (same
  as the P0); live2's REST captures don't. Unflipped, ours = live.
- DONE, no action: 2304 (face order); 2274/2991 (OCCT path keeps the chunk; ours right); 1473 (live = ours).
- ORDER: waiters + gates above; then J (feature_add runs the dialog's steps in order; after the P0 stack lands, it touches feature.rs), shell sweep.
- SWEEP order after these: shell (44 seeds), large fillet/chamfer (942, 1073, 853, 575). compare
  ~/tmp/bool/sw1208/compare.txt; traces ~/tmp/bool/sseed/<seed>-{1,0}.{jsonl,txt} (sseed-mac.sh <seeds> on the Mac).
- Mac: bool-mt (the one Mac tree) switches branches: bool-1703-mt (711ff50a29), bool-split2 (a898135f6e); probes as diffs in /root/bool-scratch (mt-probe-tfront.diff).
- TRIAL 0..300 REST (Mac trial-{ours,occt}.jsonl, copy ~/tmp/bool): fillet 18/79, chamfer 30, picks 196 = FACE ORDER
  only (same geometry/picks; OCCT's fillet ends a two-edge corner by face order: seed 18 standalone 2480 vs 2506 mm3,
  harness vibex8 ~/agents/bool-keep/usd/fil <brep> <r> <edges>; dumps ~/tmp/bool/s18). Live asked (REQUESTS bool
  12-08 13:00). DECIDED (a), DECISIONS ecc3f0feef: face-order class = known sweep noise, filed per seed, live's
  capture decides; no input sort (b' broke 8 blend/model tests that match live). bool-order branch dropped. 215 (ours Ok, OCCT Error) fine; 15 = 3e-6 relative noise on 1.6e6 mm3 parts.
- NEXT after the gates: full generator sweep on vibex8; then the rerun classes below.
- RULES: never kill computed pids; no glob rm in shared dirs; Mac writes only in ~/noshape-host; scripts run via
  rb.sh on the Mac live on the Mac (noshape-host/bool-keep); bool-mt = the one Mac tree (TMP probes never committed; saved diffs /root/bool-scratch/mt-probe-*.diff). Mac runs: systemd-run unit -> `NOSHAPE_RB_HOST=ymini2
  /root/bool-scratch/rb-main.sh bash /Users/yekta/noshape-host/bool-keep/<script>` from bool-mt.
- GENERATOR: 5d6a4b2346 + 2214002072 had NOT landed; rebased onto main and QUEUED 86d4edb1 (11:0x, bool-sweep; its
  TMP replay diff saved /root/bool-scratch/sweep-tmp-replay.diff). Mac trial seeds 0..300 (new generator): 8 differ
  (~/tmp/bool/s300/compare.txt): fillet volume 18/79, chamfer 30, fillet status 215 (ours Ok, OCCT Error), diverged
  picks 15/196, SHELL 117 (volume 4153.3 ours vs 4168.5, ours 61 faces vs 41; ours decline "a piece's point near its
  face's boundary") and SHELL 195. Full sweep on vibex8 when the gates are done (gentrial-mac.sh shape, or the old
  sweep-run.sh with the new binary).
- RERUN CLASSES (on 2276's fix, ~/tmp/bool/rerun/compare.txt): 1473 + 824: the Up-to-next TOOL differs by path
  (extrude.rs next_parts = compound of all parts incl. a pattern's overlapping instances; op_prism_until splits a long
  prism by them, results depend on the parts' face order): 1473 asked live (REQUESTS "bool 12-08 10:5x"); wait for it.
  2119: same tool both paths, ours unifies two pieces of one cylinder (r 11.21) that OCCT's result leaves apart: ours
  looks right (7 faces vs 8): an OCCT-path unify miss, low priority. 2804/462: OCCT path calls a no-op changed
  (fallback only). Rest: fillet/chamfer class 1, mirror 1591/2124/2827/1002, 12 topology.
- ORDER (lead): real Boolean differences first (a test each, Mac brep+kernel tests before land.sh, gate by sha);
  then status flips; then attribute (1) fillet/chamfer topology.
- (4) RULING (lead 12-08, DECISIONS e8c30ed07f): split pieces named by ONE kernel-independent rule, live's. Capture
  filed REQUESTS line 9199 (bool 12-08 04:50). Until it lands: reproduce the OCCT path's piece order with a geometric
  key applied to our Boolean's pieces (eval.rs ~1556: piece 0 keeps the target's id); switch to live's on capture.
- QUEUED 5c3bee8d = bc28aca0a2 (OCCT asked ahead for no same-surface sections): gate clean (85 -> 85 +0 -0, shells
  8 = 8, crate tests pass, knurls not run), Mac brep+kernel pass. vibex8 ~/agents/bool-gns-gate removed; disk 79 %.
- LANDED 12-08: 5fe347281c (check skips kept input faces; survey own Boolean 23.5 -> 22.8 s, check 2.8 -> 1.9 s, no
  feature under 2x live) and b8c5abe7fc (P0 extrude Remove + merge scope; e2e feature_add_on_a_face_with_its_merge_scope).
  5fe347281c's first gate had tested a stale branch (gate.sh resolves its arg as a ref: ALWAYS GATE_REF=<sha> with
  /root/bool-scratch/gate-chk.sh, check the first line); its real gate (bool-gate-chk2, 02:31) was clean: replay
  4886 -> 4886, differing 85 -> 85, suites equal.
- Sections ahead findings (probes: /root/bool-scratch/ahead-probe2.diff = TMPAHEAD/TMPSTAGE/TMPPAIR; ahead-cpp.diff):
  all job time is IntTools_FaceFace::Perform; empty sections 27 % of it (1.6 s found nothing, 1.1 s only along shared
  edges); sharing an edge predicts nothing (134 such pairs non-empty, 134 empty); the rest is spread over ~10 pair
  kinds, none > 160 ms. Converting offset faces to B-splines (ShapeCustom) hangs: dropped. No feature over 2x live
  gets under it from the ahead alone (their excess is mostly the fillet's own work, core's). Impeller Boolean
  Flansch+Gehaeuse (200 vs live 96) is one OCCT section, offset vs extrusion, 230 ms on vibex8.
- A/B on vibex8: agents/bool-keep/kab-build.sh <tag> (via rb-main.sh from the worktree) and kab-run.sh <rounds>.
  Mac ymini2 unreachable since 12-07 22:25. Survey driver (Mac): svp-ab.sh <a> <b>; gaps: survey-gaps.py.
- QUEUED c1c2aa3d (c6fd18e667: free::apart's Bézier hulls made once; bit-identical). Gate clean (rc 3 knurls; replay
  4886 -> 4886, differing 85 -> 85). Mac A/B boolean.rust: Halter 473/430 -> 368/350 ms, Fillet 3 296/254 -> 244/232,
  Fillet 4 140/146 -> 129/125, Chamfer 85/77 -> 61/60.
- WHERE THE TIME GOES (Halter big fuse 304da0a8, vibex8 1 thread): ahead 246 (OCCT sections 148), round 1 + round 2
  each pairs_trial 29, face_pair 25, place 30 (round 2: vertex groups found only while splitting curves after the
  crossings; can't stop earlier), states 68 (= ray_state: 1218 NURBS rays, 14377 Newton starts 51 ms, 7551 of them on
  839 pieces x 9 starts), C++ build 85 + check 69. Mac per Halter: ahead 155, build 53 + check 45, states 43. OCCT ahead
  jobs: 15-44% of their time on pairs whose section comes back EMPTY (likely faces touching along a shared edge).
- Kit (never commit): /root/bool-scratch/tmpprof-full.diff (TMPPROF laps in boolean_in, TMPACC sub-timers
  edges_in_pair/nurbs_pair/apart/edges_trial/e_in_face/on17, TMPAHEAD per-job print in occt_ahead; env NOSHAPE_TMPPROF=1),
  imprf2.sh (vibex8 replay of agents/bool-keep/imprec = impeller's 39 recordings, laps2.py + ahead.py),
  implap-mac.sh / abimp-mac.sh (ymini2 bool-keep), featlaps.py (per feature laps from a parity run). Perf on vibex8
  can't unwind the kernel test binary (use the laps).
- Worktrees: bool-sweep (generator, uncommitted), bool-gns (bc28aca0a2 queued), bool-mt (Mac copy, at bc28aca0a2), bool-gate-base, bool-rec, bool-handoff. vibex8 79%
  (bool-gns-gate removed 12-07 19:5x); Mac A/B binaries removed. states timers: /root/bool-scratch/tmpprof-states.diff.
- GRAZING parked again 12-07 (DECISIONS): impeller e9fce85c, genesis 74a0cf6c / cbe9def1; kit grz-dbg-full.diff,
  grz1-6.sh, imp1-2.sh (vibex8 agents/bool-keep). LANDED 12-07: d2d86535e7 (Halter fuse), 223b7c1c9c (genesis Fillet 1).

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
- Gate: /root/bool-scratch/gate-<topic>.sh (copy of gate-tan.sh: runs the tree's tools/bool/gate.sh on vibex8) as a
  systemd-run unit bool-gate-<topic> -> /root/bool-scratch/gate-<topic>.out ("GATE DONE rc N"; rc 3 = VERDICT CHECK,
  knurls not run, accepted). One gate at a time. Exceptions: tools/bool/gate-host.py REPLAY_EXCEPTIONS (case hash -> reason citing a live capture; lead
  approves). Cached TSVs compare: ssh vibex8 'cd ~/agents/bool-gate && python3 bin/gate-host.py cmpfiles <a> <b>'.
- T1s: bool_patterns:: on vibex8 (agents/bool-keep/bpat.sh; "rc 0" + "test result: ok"); Mac kernel + brep crate tests
  before land.sh when the Mac slot is free.
- Land: `git diff --stat $(git merge-base origin/main HEAD) HEAD`; `git diff --name-only origin/main HEAD | xargs touch
  -c`; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`. Never poll --status. Handoff edits land alone (docs-only,
  own worktree).
- Hosts: bool gates, replays, probes on vibex8 (replays via ~/bin/slot); builds rb.sh NOSHAPE_RB_HOST=vibex8; long runs
  as systemd-run units. Delete probe / A-B binaries after use. Agent ids only from /root/lead-scratch/roster.md.
- Recordings: NOSHAPE_RECORD_BOOLEANS=<dir> on a CLI / parity run; replay NOSHAPE_BOOL_CORPUS=<dir>
  bool_replay::bool_corpus_replay --ignored (prints each case's path and decline).
