# core: state

Rewritten 23:55 UTC, 12-23 (replaces the handoff of 23:49). core-dip is on main (97bb0f9eee) and cleaned up everywhere.
KEEP ymini2's tmp/core-s4/q252 and old252 (the 252 check documents and the older saves).

## In flight (two worktrees; logs in core-scratch)
1. core-runout (70ddd66505, parked/core-runout; for the 17:00 release): FILLET OF SEPARATE EDGES, PROPAGATION OFF. A block's flat side picked:
   ours was 14 faces, 7861.972 mm3 (v0.4.111 too); now live's 12 and 7859.564 (within 0.02). Tests green on ymini2 23:46: a_picked_ 3,
   model 861, model-core --lib 165. Only model-core (blend_section.rs), a model test and the ticket row: no gate (lead agrees), no GCC 13.
   WAITING in ymini2's slot since 23:49 (.fin5.sh, log fin5.log): full parity of main against this, shapes.py and feature_times.py over
   the 252 documents, times against v0.4.111 and main. To read: 0 other parity differences, rust-zero-solid-f197's Fillet 1 unchanged,
   nothing slower. All green: land.sh (it runs clippy), then clean up.
2. core-t2red (parked/core-t2red, TWO commits): THE RED T2 TESTS. None is a fault that v0.4.111 lacks (the lead knows).
   a. 3db4473f2d, tests only: parting_line_draft_on_curves_as_live by distance to our faces (volumes against live's within 0.05 mm3, as before),
      std_sheet_metal within one of the last digit, ops regen_profile's failed fillet removed (it builds since ba70dc6466). Lead: land it now,
      alone, if it passes on main WITHOUT the kernel change.
   b. e96248620a, shell.cpp op_draft_parting_curve: level_parting_line_matches_occt, a REAL fault since v0.4.76, 0.007 mm3 of 6016; the curves
      go through the fewest samples within 1e-8 m. Closes PLDRAFT-VOLUME (tick it and the T2 rows). Lead: no gate of its own, it goes into
      bool's next gate after the release: rebase once shell2c is on main (same file), keep it ONE commit, tell bool and the lead when its own
      checks are done (if late, the gate after).
   WAITING on spark behind bool's gate (.t2s.sh, log t2s.log): the tests with main's shell.cpp ("base", decides a), then with ours ("new").
   GCC 13 builds on vibe2 (g13t2.log, "build 0" is green). Then for b: full Mac parity, patches.py on both saves, shapes.py,
   c2-parting-line-draft-parting-line's Split 3 as fast as main (0.3 s).

## Next
1. FILL-G0-LAYOUT (P2; parked/core-fillg0, core-scratch/fill/NOTES-1221.md, end). live2's spline profiles SA20, SB35, SC40 came back as exact
   sweeps (relay 22:35), no layout in them. Tonight on T3arc +10: the corners really stay put (the knots are in mm); the shift is close to
   z times a smooth field (a foot-point step from a flat quadratic start, 4 numbers, leaves 0.27 of 2.09; live's own noise is 0.01). Next:
   the same form on T3arc +5 and +35, C2 and E; D (one closed edge) has no shift, so corners start it.
2. live2's flat-side case with other radii (coming): check core-runout's rule against it.
3. REVOLVE-POLE-VERTEX (live2, relay 23:00): a smooth dome's tip has a vertex, from a full revolve and a half one mirrored; the rim circle none.
4. BOUNDARY-HELD-FREE-RIM's rest (P3): only the upper rim free, 794.27 for 800.175 (the ticket; harness core-scratch/rim).
5. MOVE-FACE-EXTEND, after the Fill. IMPELLER-47-SPEED (aim under 1 s; the rest is bool's Boolean).

## Known
- BRITATAP-FILL-VOLUME is parked, inside live's band (core-scratch/bsurf/NOTE.txt, end).
- CHAMFER-FAIL-RETRIES: skipping a too wide chamfer's retries would save 60 ms at most and could lose one that builds.
- c2-surf-workshop-pipe: Fill end's missing vertex is the smooth tip of the inner revolved face, not the Fill (REVOLVE-POLE-VERTEX, live2).
- core-scratch/ncmp.sh <tmp folder> (over ssh, bash -s) compares two parity runs' lines, times and random ids taken out. .fin3.sh and .fin4.sh
  never write BA/n, so their own diff line fails: use ncmp.sh.

## Waiting on others
- c2-config-parts-standoffs Revolve 1 and c2-sm-rocker-enclosure-body: sketch translation (skasm).
- asm-bjr-config: Kerf Compensation 1's input (dx), Extrude 55 (bool). c2-hunting-knife f24: refetch 15-24 (live).

## How to run
- Ids: /root/lead-scratch/roster.md only. Hosts and limits: DECISIONS 7cb755fa3f, 33f87ca19e.
- `NOSHAPE_RB_HOST=<host> tools/tiers/rb.sh bash <script>` from the worktree; env prefixes don't reach the host.
- Gates: model-core only: full Mac parity + model-core --lib + model --test all (f1bedcbd58). Fillet builders: also kernel tests, g++-13,
  shapes.py (096f115deb). Surface builders: patches.py over both saves. build.cpp, boolean.cpp, shell, crates/brep: bool's gate.
- One document: `NOSHAPE_PARITY_ONLY=<doc> NOSHAPE_PARITY_MODELS=$HOME/parity/models <ops-bin> parity::parity_models --ignored --nocapture`;
  NOSHAPE_PARITY_SAVE=<dir> keeps the document. A T2 test "passing" in 0.00 s didn't find its models.
- Dumps: NOSHAPE_DUMP_OPS=<dir>; replay with NOSHAPE_REPLAY=<dir>/<name> and kernel crash_inputs::replay_one. Profile: NOSHAPE_KERNEL_PROFILE=1
  (core-scratch/prof.py <cli> <doc> <log>: every feature over 40 ms).
- TRAP: the Macs' cleanup takes tmp folders idle for a day: a check script must count its documents first.
- TRAP: a script that swaps a source file on a host and puts it back must `touch` it, or cargo doesn't rebuild.
- Private documents: mode-700 copies on vibe2 only, deleted after.
