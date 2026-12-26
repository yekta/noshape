# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-26 09:32 UTC. Read docs/DECISIONS.md first; history (all states until 12-26 07:30) is in docs/handoff/archive/skasm.md.

## Now

- **b11 = agent/skasm-b11 (364abb7066, worktree skasm-next holds b12 at the moment), for the 17:00 cut: on main by 12:30, else the next cut.** The five worse takes of b17 are traced:
  - sketch-trim-key, sketch-undo-trim, sketch-trim-drag: only the player. **Proved 09:30: main's app (afc416cdec) matches live in all three, twice.** It pressed Shift+Z and our zoom ran on during the next clicks (fixed in 3a2dddf991; they match in 3 of 3).
  - te150e-r1b, -r2b: ours, a line took the click on the margin of the Horizontal tile of its own end. Fixed in 364abb7066 with a test, not yet played.
  - Last check: unit skasm-y17 (ymini, waits for a ticket): the UI suite and 1,886 takes (Show constraints on, or a view key) into y17.txt and skasm-keep/v17/out. Then fetch it to v17q, `cmpv.sh v17q`, `truew.py b11q.res v17q.res`; 0 really worse: rebase (no conflicts at 09:33), land.sh in a unit.
- **CLI result store = agent/skasm-store (worktree skasm-exact), own land, land.sh running (unit skasm-land-store, land-store.txt).** Tests green on ymini2 (CLI, ops 117, assembly 191). skasm-y18 checks that the new test fails without either half of the fix.
- **b12 = agent/skasm-b12 (on b11, 11 commits), its own batch after b11.** Live's final rule for tied lines (hm1226-tieend, two takes alike), MIDPOINT to the opposite edge's middle, 5 px edge over face, the profile's sums, and three for the player: it stops when a sketch opens on fewer parts than live's, a clicked feature row goes to the open dialog's field (the cause of the missing bosses in ev1212-*-undo-redo and hover-on-selected), and NOSHAPE_SNAP_TRACE prints the tiles near a press. Newest: Transform's and a pattern's handles take the press over a dimension's value (tr185-dim-line, in the app too, qa 12-26); y18's patch holds it. Not compiled yet: skasm-y18 on ymini2 also runs its five suites and traces 19 takes (tr3a.lst) into skasm-keep/v18/tr.
- **The longer player's differences (268 of 4,094 in b17q.res), grouped 09:30:**
  - being traced in y18: hm1223-feel-flange s216 (a click on a tile and Delete: live removes a TANGENT, ours a COINCIDENT), sk1216-inf-mid-origin s89 (6 px from the Origin live takes the Origin, ours a level's crossing 8 px away), hm1219-sktools2-point s153, hm1220-ptcircref s127, sk28-fillet-four-corners s24, ev1211-use-face-locate-hole s46.
  - not targets: hm1217-walkmidsq and ibjoin-3 (live's takes disagree), hm1223-chainarc, ev1214-probe-dim-line-*, ev1212-revolve-remove-groove-*, hm1219-sktools-fillet (a fillet over a fillet), hm1223-feel-hook s240 (a 0 mm dimension between crossing arcs), sketch-offset-circle-inward s10 (live's hover was stale), hm1219-sktools3-use (each used line twice).
  - small, open: hm1218-arcs, -arcs-sk, hm1223-arcsdrag (a free point moves 0.011 mm), ev1214-*sketch-heavy* s61, hm1219-sktools3-intersect.
  - own.py lists picks whose owner differs from live's: nothing new.
- **infento, less checking = agent/skasm-ray (worktree skasm-exact, 2 commits, not compiled as a whole yet):** the check for an inside-out solid (0.95 s of the opening) asks a ray from a flat face before the volume, and skips solids a feature only moved or grouped. Unit skasm-ray starts on ymini once y17 has left it: kernel tests, `an_inside_out*`, then infento's profile old against new three times each (ray.txt). Green and faster: own land.
- **infento's first opening:** 12.5 to 15.6 s (release CLI, a Mac at load 6 to 11), live 8.9 to 11.3 s. Studio 1dc32b alone is 12.4 s of 14.6: its features run one after another, 2.8 cores busy; OCCT's Boolean 4.5 s, fillets 1.9, unify 1.5, drafts 1.5, has_inside_out_solid 0.95. To do on a quiet Mac: the release app three times without the store and three times with it.
- **live2 still owes (relay):** a lock on a renamed or deleted named position (ASM-AUDIT-P2, hm1226-nplock).

## Next

1. After b11: tick EXTEND-ONTO-ITSELF, LEVEL-TIED-END-SLIDES, DIMENSION-ON-TILE-MARGIN, SKETCH-WAKE-TOO-LONG, CHAMFER-INSIDE-CORNER, SKETCH-TANGENT-ARC-END-VERTICAL, ELLARC-END-ON-AXIS-DRAG, TAKE-PLAYER-STOPS-EARLY, USED-LINE-DIM-SCALES, USE-OVER-OTHER-REGION, USED-ENDS-FALSE-TIE, SKETCH-FILLET-GAP-ESCAPE, PICK-WITHOUT-HOVER; one line to qa on what changed for the user.
2. The takes that b17's longer player shows for the first time: by cause, largest group first (grp.py DIR).
3. ASM-SELECT-OTHER-POPUP: the popup is in ours since 11-26; asm-face-menu-select-other is in appr.lst to judge it.
4. The app replays (appr.lst, after b17 on spark) judge ASM-MATE-DRAG-433, EXPLODE-TRIAD-DRAG, SKETCH-TEXT-161-199, TRANSFORM-FOCUS-AFTER-DRAG, SKETCH-FILLET-ARROW-458, DEPTH-0750, SKETCH-LINE-FROM-EDGE-VERTICAL (hm1218-bracket s211), hm1224-lowlevel s539, sketch-hover-defined, edgemid s487/s513, dimown-radius/-diameter.
5. scissor-lift's opening when core's MOVE-FACE-OFFSET-HANGS is in.
6. No single rule found, left open: THREE-LINES-PARALLEL (hm1225-par3), WAKE-JUMP's sd385 and ev1213 take.

## Clean up when b11 is on main (look first, exact names)

ymini2 skasm-keep b9s, mb9s, pm-*, mpm, ue-m.sh, dq*, mdq, dqs, v9.log, v12, v14, v15, v16, x1; ymini skasm-keep dqs, mdq, v4*, v8 to v11.log, v13, v14, mqw, inf (after core); agents/skasm-next on both; spark ~/tmp/skasm/pp, appr, b17*, mb17, mdq, dqs, agents/skasm-next's target; vibe2 ~/tmp/skasm b9*, b10*, b11*, wx-*, dbg, dbe, hv*, spd, mf.sh, agents/skasm-next; tags skasm-b8-pre, skasm-b11-pre to -pre5; branches agent/skasm-b6 to -b10, -c114 (after the release), -perplevel (3 unlanded commits, not judged).

## How to run
- p5 and p6: `systemctl reset-failed skasm-p5; systemd-run --quiet --unit=skasm-p5 --collect -E HOME=/root -E PATH="$PATH" bash /root/tmp/skasm/p5.sh`
  (empty p5.log first; p6 the same way). Compare one step: `bash /root/tmp/skasm/pair.sh <take> <step> [all4 | all5]`.
- Crate tests: from worktree skasm-mac, `touch -c` the changed files, then `bash ~/tmp/skasm/mt.sh <ymini | ymini2 | ""> <log> '<cargo commands>'`
  (rb.sh; "" lets it pick the host). Never edit skasm-mac while a run is syncing.
- Replays: spark, `tk.sh <list>` in its ~/tmp/skasm through ~/bin/slot; build with sb.sh from worktree skasm-uf3. Waiting: `waittk.sh <n>`.
- Reading results (~/tmp/skasm): stepdiffs2.py, st.py <take> <a> <b>, newdiff.py <take> <from> <to>, pd.sh <take>, trials.py, splh.py.
- Older notes: docs/handoff/archive/skasm.md.
