# core: state

Rewritten 10:33 UTC, 12-24 (replaces the handoff of 04:06).
08:32:52: I emptied ~/agents on vibe2 and spark by mistake (rmwt.sh without a name). The lead runs the recovery; restore nothing yourself, and
leave vibe2's ~/recovered-agents-1224 to qa. core-scratch/rmwt.sh now takes <host> <core-name>, one host a call, and refuses anything else.
Kept data goes to ~/keep/core on the hosts (DECISIONS 43a118cdf8).

## Landed today
c61c010a56 (10:32) FILLET-FACE-PROPAGATION-DUCT (P0): a picked face's fillet runs on along tangent edges; where that fails, the face's own edges
alone, as v0.4.111 (detail.rs `fillet`: FilletTry / FilletDid). Parity 0 lines, shapes 0 of 3118 (195 documents), 0 slower than main.
   Retest of qa's 42 picks on 3ce99c93bb (release, ymini2 10:14): the five faces Ok at 0.5, 1 and 2 mm; 37 of 42 exactly as v0.4.111; the two
   rail edges still Error at 1 mm; the other three round more than v0.4.111 did. model-core --lib 165 green, the new test fails on main's code.
If qa's check of 253 documents and 55 pick lists finds a new Ok -> Error, that comes before everything else.

## In flight (two worktrees)
1. core-gaparc: free, warm on ymini2 and vibe2, next used for DOCK-RIB-ROUND-SPEED. Branch core-tightcorner (f47fab108d) is a WIP probe, not
   for landing (copy core-scratch/tight-probe.rs).
2. core-t2red (parked/core-t2red, 26285b7346): the draft from a curved parting line (shell.cpp op_draft_parting_curve, fitted_cubic). A smooth
   curve: 40-48 equal spans, least squares within 1e-8 m; a kinked one: main's interpolation, knots removed within 1e-7. Not slower, 0 shapes
   differ. ONE T2 CASE LEFT: features_c::parting_line_draft_on_curves_as_live case B (the saddle), 5.0006e-8 m off, limit 5e-8. Knots
   removed within 5e-8 fix it but cost the kinked document (c2-parting-line-draft-parting-line, ms, Draft 1 / Draft 2 / Split 3: main
   98/87/83; 1e-7 100/88/83; 7e-8 173/135/217; 5e-8 328/248/218). So: 5e-8 only for curves that are smooth but noisy (the 64-span fit within
   ~1e-6 m: the saddle 2.4e-7, the kinked one 2e-5). Then .shell.new, .all8.sh on ymini2, .g13.sh on vibe2, patches.py, bool's gate.

## Next (the lead's order, 09:4x)
1. DOCK-RIB-ROUND-SPEED (P2, private document: vibe2 only, ~/bin/slot): whole document 6.6 -> 12.6 s, tab C features 43 and 44.
2. RAIL-EDGE-FILLET-ALONE (P2): not settled by the P0 fix: c2-config-parts-linear-rail (-91.0196) and cli-draft-segv (-20) at 1 mm without
   propagation are still Error; v0.4.111 said Ok and rounded next to nothing.
3. The draft fix (above).
4. FILLET-TIGHT-CORNER, now P3: with propagation on ours matches live (R4.5 26 faces 26642.342, R6 26 faces 25508.350, R8.5 on two top edges 18
   faces 25544.892): make the probe a test. Off (live 16 faces 27407.000 at R4.5, ours 14 faces 27416.673): live rounds the sharp block, then
   the corner's edge with the corner's OWN radius. The ticket needs that rule.
5. FILL-G0-LAYOUT (P2; core-scratch/fill/NOTES-1221.md, end). Next idea: the shift's quadratic form edge by edge.
6. FILLET-FACE-CHAIN-VERTEX (P2, new): live rounds the whole chain of the duct's lip (20 faces, live/core/fillet-face-chain-duct-1224).
7. FILLET-REFUSAL-MINUTES (P2, qa's, new): 1 mm fillets that take 72-244 s to end in an error (screws, loft-paths-guides).
8. tonight's T2 (/tmp/lead/t2-status) against my list. REVOLVE-POLE-VERTEX, BOUNDARY-HELD-FREE-RIM's rest (794.27 for 800.175) (P3).
   MOVE-FACE-EXTEND, IMPELLER-47-SPEED.
The Shells slower than v0.4.111 are bool-late's; nothing for me.

## Check set on ymini2 (tmp/core-s4)
q252 now holds 195 documents (rebuilt from main's parity run and bool's keep; the older set had 252, the missing 57 not traced). BA = main of
58f500e8bd, GN = the fix, LN = 3ce99c93bb, r111cli = v0.4.111; pk + pkdocs: qa's picks (fil1.py). Scripts in core-gaparc: .bld.sh, .chk.sh.
Never load env.sh over plain ssh while my own job holds the slot.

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
