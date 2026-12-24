# core: state

Rewritten 04:06 UTC, 12-24 (replaces the handoff of 01:55). KEEP ymini2's tmp/core-s4/q252, old252 (the 252 check documents), BA (main's build).

## In flight (two worktrees)
1. core-t2red (parked/core-t2red, 26285b7346): the draft from a curved parting line (shell.cpp op_draft_parting_curve, fitted_cubic). A smooth
   curve: the fewest equal spans (40-48) whose least-squares cubics keep within 1e-8 m; one of several pieces (kinks at its joints, as
   c2-parting-line-draft-parting-line's): main's interpolation with knots removed within 1e-7. NO LONGER SLOWER: 0 of 4380 features differ,
   0 slower, 0 status changes, parity the same as main's, GCC 13 clean, kernel and ops T2 green (ymini2 03:51).
   ONE T2 CASE LEFT: features_c::parting_line_draft_on_curves_as_live case B (the saddle, falls to the interpolation) is 5.0006e-8 m off a
   live sample, limit 5e-8. With the knots removed within 5e-8 instead of 1e-7 it passes (.dbg.sh). RUNNING on ymini2: .dbg2.sh, what 7e-8,
   5e-8 and 3e-8 cost on that document -> /tmp/core-dbg2.log. If 5e-8 isn't slower than main: put it in (Precision::Confusion() in
   fewer_knots), update .shell.new, run .all8.sh on ymini2 (T2, parity, shapes, times) and .g13.sh on vibe2, patches.py on q252 and old252,
   then tell bool and the lead: ready for bool's gate (bool's stack doesn't wait for it).
2. core-gaparc (branch core-gaparc, 1e5c1e1ba5): IN THE LAND QUEUE since 04:03: FILLET-GAP-ARC, a round corner left out between two picked
   straight edges is rounded without propagation, as live (areas equal to 1e-3 mm2). Green: model-core lib, model all, parity, shapes and
   times over 252 documents. After it lands: tell the lead, remove the branch and its copies on ymini2, vibe2 and spark.
   The worktree now stands on branch core-tightcorner (a WIP probe, not for landing): FILLET-TIGHT-CORNER, a round wider than its corner.
   live2's answer: live/core/fillet-tight-corner-1224/index.md: the sharp block's rounds first, then the corner's edge rounded with the
   corner's OWN radius. With propagation on ours has it at R4.5 (26642.342, live 26642.343, kernel's fillet_over_smaller_blends); the probe
   asks R6 on (live 26 faces, 25508.366) and R8.5 on two top edges (18 faces, 25544.960) -> /tmp/core-ga.log. With propagation off ours runs
   both rounds out (14 faces, live 16): rare, P3; the way: take the corner's face off, the picked edges' section_blend, the corner again.
   The ticket's text still says "asked live2": put the rule in.

## Next
1. /tmp/lead/t2-status when tonight's T2 on spark is through (started 03:58): anything red that isn't on my list is new.
2. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end): FILL-UV-ONE is in. Ruled out: foot points on a smoothed fit, MDS on the rim's
   chords, a spring flattening. Next idea: the shift's quadratic form edge by edge.
3. The five features slower on main than v0.4.111 (cli-suppress-stall Shell 3, Shell 7, Chamfer 6; cli-suppress-segv Shell 6;
   cli-delete-crash Shell 1): the lead repeats them alone on ymini. Don't time on ymini until the lead says it's done.
4. REVOLVE-POLE-VERTEX (P3; live2, relay 23:00): a smooth dome's tip has a vertex, from a full revolve and a half one mirrored; the rim none.
5. BOUNDARY-HELD-FREE-RIM's rest (P3): only the upper rim free, 794.27 for 800.175 (the ticket; harness core-scratch/rim).
6. MOVE-FACE-EXTEND, after the Fill. IMPELLER-47-SPEED (aim under 1 s; the rest is bool's Boolean).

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
