# look: handoff (2026-12-27, 16:35 UTC)


## Orders in force (lead, 16:27), in this order
1. Picture branch queued 16:32 (below); when it lands, send design (agent/design-typed waits for it) the sha it has on main, and the lead too.
2. Dragged-corner pictures: check light and dark at 200 % myself, send the lead the paths; fix any fault before 22:00 (05:00 release).
3. vibe2 from 16:35: three mesher rules, body 242a83fe (timers below). Any crates/brep change goes through bool's gate, after bool's 0055.
4. Then: the typed-in looks left in the guard (viewport.rs 10, analysis_tools.rs 20), the faint drag arrows, then the mesh faults.
Deletes: full literal paths only (NO-APPROVAL-PROMPTS). 40 lines at 160 characters per command. End the turn at 180k.

## Picture branch: agent/look-fields, worktree look-faults, HEAD 774be07555, clean
- 20 commits on 894d5cc71a. All its tests pass (ymini2, on d73bbeaafc before a rebase that touched none of its files), guard and theme on the new base.
  Queue: `/root/look-scratch/land-look-faults.log`. Backups: look-fields-before-main, -before-stack, -before-cut (delete once landed).
- Timing on ymini passed (lead and qa): rtrun.finished. Letting go 7.6 -> 7.0 ms at 200 curves, 65 -> 61 at 1200; drag step the same.
  ymini keeps only look-shots/rt (both timing programs) until it has landed.
- Pictures: `/root/look-scratch/ink-ba/` (before/after crops, sheet-dark.png, sheet-light.png) right at 200 %, not sent yet.
  unit look-inkdrag (spark, behind qa's batch) -> inkdrag.finished, `win/inkdo/p8x2/<theme>/ink-drag` (old app), `win/inknew/p8x2/<theme>/{ink-drag,ink-parts}`
  (new). Frames held-0, held-1, let-go-0, let-go-1, after. Make crops like inkba.py does, look, send all in one message.

## Running
- look-mutar2.timer 16:35 -> mutar.finished, `ordloc/mm-{noswap,hair,bent}.out`: `python3 arcmp.py mm-<rule>.out ar-new.out` in ordloc says what each rule
  is worth (compare with ours, not main). A rule that changes nothing goes; one that does gets a test that catches it.
- look-ckp.timer 16:36, waits for it -> ckp.finished: CK (counts), CP (where the last open sides lie), CE (edges of those faces) for six bodies, ours then main.

## Small ones, after that (from design)
- Drag arrows of Extrude and Section view nearly the ground's colour in light: look at a picture first. Variable Studio's "Insert into all" check mark green, ours
  black/white. Document pictures' ground stays white in dark (start_thumbnail.rs GROUND): to decide.

## 3. The mesh commit (next release after)
- Tests were green at `66bb891ce0` (50 mesher tests, `mesh_repair` 5). Against main, 873 bodies: faces over the allowed error, coarse 101/257, medium 158/547, fine 132/376, very fine 78/95; triangles
  +8.6/+4.5/+1.1/+1.2 %; open bodies in the export 227/228, 227/228, 227/227; the four private files 0 open sides.
- Speed is right now (uncommitted `Bends`: each spline step measured once, arcs by formula): fine +6 %, medium +0 % (bar 10 %), nobody 20 % and 0.1 s slower. Tests 51 + 5
  pass; over allowed 102/159/134/78 (main 257/547/376/95). Never commit `zz_probe.rs`, its `mod` line in `crates/kernel/tests/all.rs`, `.zz*`.
- 242a83fe: at coarse the narrow faces 169/170, 173/174, 177/178, 181/182 fold onto each other; at fine only faces 118, 119, 121 are left.
- Then: amend; `muts.sh` (`none` passes; `steps`, `seed`, `off`, `dome` fail a test); `ckp.sh` (242a83fe's cause into `tickets-mesh.diff` at CAUSE_HERE, counts updated); tell the lead; gate `tools/bool/gate.sh <sha>`.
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
