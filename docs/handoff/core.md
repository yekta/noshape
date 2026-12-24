# core: state

Rewritten 00:48 UTC, 12-24 (replaces the handoff of 23:55). KEEP ymini2's tmp/core-s4/q252 and old252 (the 252 check documents, older saves).

## In flight (three worktrees; logs in core-scratch)
1. core-runout (parked/core-runout; for the 17:00 release): FILLET OF SEPARATE EDGES, PROPAGATION OFF: a block's flat side as live (12 faces,
   7859.564 mm3). ALL CHECKS GREEN (ymini2): parity the same on 189 documents, shapes 0 of 4380 features differ over 252 documents, f197 the
   same, 0 slower than main. Against v0.4.111 four rows are slower on main too (Shells and Chamfer 6, bool has them). In land.sh since
   00:45 (land-ro.log). Once on main: remove the worktree, its copies (ymini2, vibe2; rmwt.sh), both branches.
2. core-t2tests (9b563ce0d9): two T2 tests corrected (std_sheet_metal within one of the last digit; ops regen_profile's failed fillet
   removed). Pass on main without the kernel change. In land.sh since 00:48 (land-t2t.log). Then the same cleanup.
3. core-t2red (6ab2e64e67, parked/core-t2red; stacked on 2; ONE commit): the draft from a curved parting line, a real fault since v0.4.76:
   shell.cpp op_draft_parting_curve and features_c::parting_line_draft_on_curves_as_live, which fails without it (normals 1.2e-6 off), as does
   kernel level_parting_line_matches_occt. With it all green on ymini2 00:47 (kernel 5, model 41, .t2s.sh), GCC 13 build green.
   TO DO: rebase once shell2c (bool, 483fa7016d or its landed sha) is on main, same file. Then full Mac parity, patches.py on both saves,
   shapes.py and feature_times.py (.fin5.sh in core-runout is the pattern; copied to core-scratch/scripts), GCC 13 again,
   c2-parting-line-draft-parting-line's Split 3 as fast as main (0.3 s); tick PLDRAFT-VOLUME and the T2 rows; tell bool and the lead: it
   goes into bool's next gate, after the release, as one commit.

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
