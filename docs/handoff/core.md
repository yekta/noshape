# core: state

Rewritten 01:20 UTC, 12-24 (replaces the handoff of 00:48). KEEP ymini2's tmp/core-s4/q252 and old252 (the 252 check documents, older saves).

## In flight (three worktrees; logs in core-scratch)
1. core-runout: FILLET OF SEPARATE EDGES, PROPAGATION OFF is on main (c41700a564). In land.sh since 01:21 (land-ro2.log): b6eed1e295, a test
   of live2's second block (corners R5, R4, R8, R6: front R3, right R3, front R4.5, all as live, 12 faces) and ticket FILLET-GAP-ARC. Then
   remove the worktree, its copies (ymini2, vibe2; rmwt.sh), branches core-runout and parked/core-runout.
2. core-t2tests (9b563ce0d9): two T2 tests corrected, in the land queue's tests since 01:17. Then the same cleanup.
3. core-t2red (parked/core-t2red, cbd4cb8e8b; stacked on 2; ONE commit): the draft from a curved parting line, a real fault since v0.4.76
   (shell.cpp op_draft_parting_curve + features_c::parting_line_draft_on_curves_as_live). Rebased 01:20 on main with shell2c. Running:
   ymini2 (.all6.sh: parity, shapes, times against v0.4.111 and main, then the T2 tests with and without the fix; t2red-all6.out, on the
   Mac tmp/core/fin6.log and t2s6.log) and vibe2 (GCC 13; t2red-g13b.out). Then patches.py on q252 and old252,
   c2-parting-line-draft-parting-line's Split 3 as fast as main (0.3 s), tick PLDRAFT-VOLUME and the T2 rows, tell bool and the lead: it
   goes into bool's next gate, first in the stack, after the release.

## Next
1. In the morning: /tmp/lead/t2-status against my list of red T2 tests; what isn't on it is new (lead 00:56).
2. FILLET-GAP-ARC (P2): two flat sides picked, propagation off: live also rounds the round corner between them (front + right R3: 16 faces,
   27814.513 mm3), ours runs both out on it (14 faces, 27820.738). live2 is asked for the rule (REQUESTS 12-24: edges for faces, a radius over
   the corner's, a slot's and a boss's two straight edges).
3. FILL-G0-LAYOUT (P2; parked/core-fillg0, core-scratch/fill/NOTES-1221.md, end): WAITS for live2's FILL-UV-ONE (one edge arched at a time).
   Known: the layout is scale-invariant and doesn't care where edges are cut (C2split = C2 to 0.04 of 0.91). RULED OUT tonight: foot points
   on a smoothed fit of the boundary; it explains T3arc at all four heights (0.12 left), but not C2 (0.89) nor D60 (0.95).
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
