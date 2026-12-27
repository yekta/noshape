# look: handoff (2026-12-27, 17:20 UTC)


## Orders in force (lead, 17:00), in this order
1. FIRST: the picture branch. `b0190877f8` failed on clippy (scene/view_look.rs, a type without a name), fixed in `2d4f7d3380`. Get it queued; when it lands, tell design (waits for it) and the lead its sha on main.
2. Dragged-corner pictures (spark: bool's picks, qa's window check, 15 min of builds, then ours): check light and dark at 200 %, send the lead the paths; faults fixed before 22:00.
3. `agent/look-last` compiled in spark's build time. 4. Body 242a83fe's open sides. 5. The three mesher rules, then the mesh commit through bool's gate (after bool's 0055).
Deletes: full literal paths only (NO-APPROVAL-PROMPTS). 40 lines at 160 characters per command. End the turn at 180k.

## Picture branch: agent/look-fields, worktree look-faults, HEAD 2d4f7d3380, clean
- unit look-clip: clippy over all 13 edited crates on ymini2 -> clip.finished (last line `clippy exit N`). unit look-clipland queues the branch by itself when that is 0
  -> clipland.finished, `land-look-faults.log` (has it `QUEUED <sha>`?). An error instead: fix, commit, `touch -c` the file, start both units again.
- All its tests passed on ymini2 before the clippy fix. Backups: look-fields-before-main, -before-stack, -before-cut (delete once landed).
- Timing on ymini passed (lead and qa): rtrun.finished. Letting go 7.6 -> 7.0 ms at 200 curves, 65 -> 61 at 1200; drag step the same.
  ymini keeps only look-shots/rt (both timing programs) until it has landed.
- Pictures: `/root/look-scratch/ink-ba/` (before/after crops, sheet-dark.png, sheet-light.png) right at 200 %, not sent yet.
  unit look-inkdrag (spark, behind qa's batch) -> inkdrag.finished, `win/inkdo/p8x2/<theme>/ink-drag` (old app), `win/inknew/p8x2/<theme>/{ink-drag,ink-parts}`
  (new). Frames held-0, held-1, let-go-0, let-go-1, after. Make crops like inkba.py does, look, send all in one message.

## agent/look-last (worktree look-sketch, on design's agent/design-typed 175c74463c)
- `44f6214925` the 3D view's and Measure's last typed-in looks as tokens, `656213c60b` darker drag arrows in light. Guard 0 left there; theme tests pass; not compiled yet.
- unit look-lastb -> last-build.finished (compile, box tests on spark), look-lastpics -> lastpics.finished, `win/last1` (light and dark; compare arrows with /root/design-scratch/s10l).
  Then rebase onto design's newest (8e8b92b39e or later), land after design's branch, tell design its last 30 of the guard are done there.

## agent/look-coarse (off main, no worktree: `git switch agent/look-coarse` in look-faults once the picture branch has landed; one work-in-progress commit, `coarse-fix.diff`)
- 242a83fe's cause: 7 offset faces aren't ours, so 131 of 185 faces go to BRepMesh; at coarse the outline of flat face 97 cuts through holes 0.25 mm from it and BRepMesh leaves
  the whole face out (nearly all of the 147 open sides, the same without our mesher). At finer steps only face 120, a 0.2 mm sliver, is left out (4 to 6 open sides).
- Fix in crates/kernel/cpp/mesh.cpp: when BRepMesh leaves a face without a triangle, all its faces again at half, then a quarter of the steps. No crates/brep, so no bool gate. With it 147 -> 5 at coarse.
  (Its first version went by the self-crossing flag, which most plates don't set: now by the missing face.) worktree look-mesh has the same change plus `ZZ_NOFINER`, for measuring only.
- unit look-cof (vibe2, `~/bin/slot`) -> cof.finished: `CA <outline> <gap> <at> | q9 | q6 | q3` faces left out. A round plate of 40 mm radius with a 4.75 mm hole 0.25 mm from its rim at 0.26 rad
  leaves 2 out without the fix: the test for crates/kernel/tests/planar_mesh.rs (set_rust_mesh(false), no face without triangles, watertight, at q 6), if `CA` shows 0 with it.
  `ordloc/lf-{new,main}-{with,without}.out`, 873 bodies, `LO <file> | left ms` for display 6, 3, 1 and export 6, 3, before each its `faces out` lines. Needs: nobody 20 % and 0.1 s
  slower; if the second try never helps when the first didn't, stop after the first.

## The three mesher rules (done, 873 bodies)
- `hair` (LOOP_HAIR) changes nothing anywhere: take it out, if the last lines of cof.finished (hairchk.sh; the private files, counts only) show no difference either.
  NB hairchk looks for .brep files and finds none there (they are .noshape): make it use what look-gog's earlier probe used, or run it on the local `gog/` copies.
- `noswap` (4 qualities +0.3 to +2.7 % triangles, face areas near the limit) and `bent` (46 faces worse at coarse, 25 at medium) matter: each needs a test that fails without it.
  `mut6.py` measures the askew round (tests.rs) at six skews with and without each rule in `brepmut`: runs as unit look-mut6 -> mut6.out (last line `done`); then set areas and counts that tell them apart.

## 3. The mesh commit (next release after)
- Tests were green at `66bb891ce0` (50 mesher tests, `mesh_repair` 5). Against main, 873 bodies: faces over the allowed error, coarse 101/257, medium 158/547, fine 132/376, very fine 78/95; triangles
  +8.6/+4.5/+1.1/+1.2 %; open bodies in the export 227/228, 227/228, 227/227; the four private files 0 open sides.
- Speed is right now (uncommitted `Bends`: each spline step measured once, arcs by formula): fine +6 %, medium +0 % (bar 10 %), nobody 20 % and 0.1 s slower. Tests 51 + 5
  pass; over allowed 102/159/134/78 (main 257/547/376/95). Never commit `zz_probe.rs`, its `mod` line in `crates/kernel/tests/all.rs`, `.zz*`.
- Then: amend; `muts.sh` (`none` passes; `steps`, `seed`, `off`, `dome` fail a test); 242a83fe's cause (above) into `tickets-mesh.diff` at CAUSE_HERE; tell the lead; gate `tools/bool/gate.sh <sha>`.
- Release note, no promise of "no gaps": large trimmed faces and narrow fillet ends no longer show black, missing or collapsed; the export warning still covers parts that do have gaps.
- **Private files** (vibe2 `~/lead-private/goggles-1227`): mode-700 copies on vibe2 or local only, never spark or a Mac. Never repeat the parts' names; tests use made-up sizes.
- When landed: tell psui the sha; delete vibe2 `~/tmp/look-gog`, `~/agents/look-mesh`, local `gog/`, `ordloc`, `probe-bin`, `pg/gog1.png`, `/tmp/look-{old,new}.perf`, `/tmp/ffp`, `parked/look-mesh`, the worktree
  `look-mesh-gate`, spark's `agents/look-mesh`.

## 4. After that
1. MESH-EDGE-PAST-END (`look-edge`) with its own gate. 2. `whole.sh` on ymini2 (needs look-sketch `.y/{bench,whole}.rs`).
3. Clean up: ymini2 `agents/look-sketch`, `look-shots`; ymini `look-shots`; `cubelab`; spark `agents/look-audit`, `look-sketch`; backup branches.

## Settled with others
- design rebases onto us or we onto it; it takes our side in `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`. Title rows are 48 everywhere already. Typed text starts 12 px from a field's
  outer edge; design goes through its own fields once `TextBoxLook` is on main: don't change any in its files. `pane_switch` and `take_out` come with `948c13cc`.
- qa: smoother sketch curves in Classic are no fault; points that look different in Classic are one.

## How to run
- Guard: `bash /root/look-scratch/guard.sh <worktree>`; theme test local with `CARGO_TARGET_DIR=/root/look-scratch/theme-target CARGO_BUILD_JOBS=3 nice -n 15`.
- Land: unit `look-land` running `/root/look-scratch/landv.sh <worktree name>` -> `land-<name>.log`; queue host vibe2.
- Pictures: scenes `v3/sc/*.json`, jobs `v3/jobs-<run>.txt`; ymini2 `pgm.sh`, `ink3.sh`. WGSL: `/root/look-scratch/wgpu-venv/bin/python -I /root/look-scratch/v3d/vals.py`.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files. One run per tree and host at a time.
