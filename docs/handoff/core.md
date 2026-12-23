# core: state

Rewritten 23:49 UTC, 12-23 (replaces the handoff of 23:22).

## In flight (three worktrees; logs in core-scratch)
1. core-dip (331e9784, in the land queue's tests since 23:28): only the test "a flat side picked for a fillet rounds the whole outline"
   (propagation on). Once on main: remove worktree core-dip, its copies on ymini2 and vibe2 (core-scratch/rmwt.sh), branches core-dip and
   parked/core-dip. KEEP ymini2's tmp/core-s4/q252 and old252 (the 252 check documents and the older saves).
2. core-runout (parked/core-runout; for the 17:00 release): FILLET OF SEPARATE EDGES, PROPAGATION OFF. A block's flat side picked: ours was
   14 faces, 7861.972 mm3 (v0.4.111 too); now live's 12 and 7859.564 (within 0.02). Tests green on ymini2 23:46: a_picked_ 3, model 861,
   model-core --lib 165. Only model-core (blend_section.rs) and a model test: no kernel, no brep, so no gate and no GCC 13.
   RUNNING on ymini2 since 23:49 (.fin5.sh, log fin5.log): full parity main against this, shapes.py and feature_times.py over the 252
   documents against main and v0.4.111. To read: 0 other parity differences, rust-zero-solid-f197's Fillet 1 unchanged, nothing slower.
   Then: ticket row, clippy (land.sh does it), rebase over core-dip (same place in features_a.rs), land.
3. core-t2red (parked/core-t2red): THE RED T2 TESTS. Run on main + this branch, ymini2 23:43. No fault among them is new since v0.4.111:
   - std_oracle transform, sweep, shell, boolean and parasolid_round_trip: green on main (tests, fixed by 255c7ae7a1 and 8389c652a1).
   - level_parting_line_matches_occt: REAL, in v0.4.76 and later (0a7714bbd2), 0.007 mm3 of 6016. Fixed in shell.cpp
     op_draft_parting_curve (through the fewest samples within 1e-8 m); green here. Closes PLDRAFT-VOLUME.
   - parting_line_draft_on_curves_as_live: the test's probe; measures the distance to our faces now, exact volumes within 0.005 mm3.
   - std_sheet_metal_matches_onshape: the test's last digit (6.3461 for live's 6.346; ours sums the hem's end ~5 ppm large, cause unknown).
   - ops regen_profile::a_failed_fillet_...: that fillet is Ok since ba70dc6466; test removed.
   RUNNING since 23:49: the rerun on spark (log t2s.log), GCC 13 on vibe2 (g13t2.log). Then: full Mac parity, patches.py on both saves,
   shapes.py, c2-parting-line-draft-parting-line's Split 3 as fast as main (0.3 s), a gate (shell.cpp; the lead queues it on spark after the
   release), tick PLDRAFT-VOLUME and the T2 rows, squash, land.

## Next
1. FILL-G0-LAYOUT (P2; parked/core-fillg0, core-scratch/fill/NOTES-1221.md, end). live2's spline profiles SA20, SB35, SC40 came back as exact
   sweeps (relay 22:35), so they hold no layout. Lead from T3arc +10: the u shift depends almost only on x, the v shift doesn't fit yet.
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
