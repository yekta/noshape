# bool: current state

Owner: bool. noshape's own Boolean (crates/brep, kernel cpp rust_boolean.cpp / boolean.cpp's unify), the Shell builder
(by_quadrics, shell.cpp), the Thicken builder (thicken_direct.cpp), the speed of Booleans, Shell and Split. History:
docs/handoff/archive/bool.md. Rulings: docs/DECISIONS.md. Updated 12-07 17:32 UTC.

## RESUME HERE (12-07 17:32 UTC)
- NEXT (lead 12-07 17:3x): OUR BOOLEAN'S OWN SHARE of impeller-loft's fillets (Mac release, NOSHAPE_KERNEL_PROFILE,
  boolean.rust): "Fillet Stevenrohr zum Halter" 372 ms / 15 calls (feature 1259, live 54), "Fillet 3" 230 / 3 (1330,
  live 100), "Fillet 4" 118 / 1 (350, live 91), "Chamfer Stevenrohr Halterung" 62 / 4 (142, live 15). Mostly
  boolean.rust.brep, sections_ahead ~100 ms in Halter. core (roster) works op_fillet / min_distance / op_split on the
  same features: TELL CORE what files/functions you touch before starting. Land on a clean gate. Impeller's 39
  Booleans recorded in order: ymini2 ~/noshape-host/tmp/bool-perfeat/imprec (impr-mac.sh; order.txt in local
  ~/tmp/bool/imp); profiles survey/c2-impeller-loft.prof (prof-mac.sh <models>).
- LANDED 12-07: Halter fuse (d2d86535e7, 3187 -> 1333 ms); genesis Fillet 1's 1+30 fuse (223b7c1c9c, 513 -> 128 ms,
  live 116; lead ruling 6c8f398275: our Kept vs OCCT tree path's Modified on an unchanged face is fine). Remove
  worktree bool-gns + vibex8 ~/agents/bool-gns, bool-gns-gate (or reuse bool-gns for the next item).
- GRAZING un-parked then PARKED AGAIN 12-07 (lead: OCCT keeps them; tolerance growth over 30-60 um slivers not worth it):
  impeller e9fce85c (cut 1+2, 143 faces, Mac 575 ms; "a non-manifold result" at an edge with 4 users, across_material
  None): the part's edge (hub face x z=-5) and the tool's floor/round edge cross twice 1.12 mm apart, 34 um apart
  between (tols 5 / 0.1 um); OCCT closes the lens with 35 um vertex tolerances. Genesis "3" 74a0cf6c (fuzzy 0, OCCT
  invalid) then cbe9def1 (fuzzy 1e-6 re-cut, OCCT fused-tools valid 178/435/261, 25119.65 mm3): at a fillet wedge's
  end the part's face is 1.7 deg off the wedge's flank, the round's section veers 61 um off the knife edge; 22 pieces
  decline "on another solid's face"; forced all In/Out/On (TMPFORCE) still non-manifold; ours declines fusing the 16
  wedges ("a face lost"); ours spends 230 ms before declining (sections_ahead 150).
  Kit (never commit): /root/bool-scratch/grz-dbg-full.diff (TMPDBG at the non-manifold and on-face declines, TMPX,
  TMPFORCE=<piece>:<in|out|same|opp>,..., probe NOSHAPE_B26_ONE / NOSHAPE_B26_FUSED), grz1-6.sh + imp1-2.sh (vibex8
  agents/bool-keep; cases agents/bool-keep/gnc, agents/bool-keep/imp).
- Survey 12-07 (Mac release bool-gns build vs live, 140 models with live per-feature times; survey-mac.sh,
  survey-gaps.py <dir>): every gap >=100 ms and >=2x is a fillet (list sent to the lead for core); outputs ymini2
  ~/noshape-host/tmp/bool-perfeat/survey/*.out, local copy ~/tmp/bool/survey.
- Probe kit: /root/bool-scratch/gns-probe-replay.diff (probe_b26), gns1-6.sh (vibex8 agents/bool-keep),
  gen{c,p,r}-mac.sh, gnc{1,2}-mac.sh, c45-mac.sh, prof-mac.sh, impr-mac.sh (ymini2 ~/noshape-host/bool-keep).
- Worktrees: bool-gns (landed, clean), bool-mt (Mac, clean, detached at old 6eed87e417; reset to main before reuse),
  bool-gate-base, bool-rec, bool-handoff. vibex8 73%: keep bool-gate/occt (OCCT result cache). Mac A/B binaries ymini2
  ~/noshape-host/tmp/bool-perfeat (bin-ops, -a, -b): rebuild from main for the next A/B.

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
