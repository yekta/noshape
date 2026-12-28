# look: handoff (2026-12-28, 16:10 UTC)

**16:10 UTC Dec 28, FIRST (wins over everything below):**
- **NOW (lead, 14:50 and 15:22): code on the mesh, MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH (all P1), ready for bool's gate tomorrow (`gate3.sh`, started by hand). "Builds and long
  profiles belong on spark, vibe2 or ymini2 (this machine stays free)": nothing compiled or profiled here any more, so not `mq.sh`, `cg.sh`, `cg3.sh`, `pball5.sh`. The bodies are private: vibe2 only.**
- **Kit on vibe2, `~/agents/look-keep/mk` (700; delete when done, also its `files/`), scripts' source `/root/look-scratch/mk`; from here `vq.sh build <name>` (mrest's working tree -> `mq/<name>`; waits in
  vibe2's build queue, so in the background; a build itself takes under a minute), `vq.sh mr <a> <b>` (12 bodies, ms at 6, 3, 1, "same" or DIFF, 20 s), `vq.sh fa <a> <b> [files]` (triangles and faces past
  their allowed area; not yet run there).** On vibe2 itself: `cg.sh <name> <q> [bodies]` (instructions, exact, parsing included), `top.sh <name>-<body>-<q>` (functions), `dbg.sh <name> <q> <bodies>` (the area rounds of
  a build with `ZZD` prints: `zzdbg/`, `dbgpatch.py`), `face.py` (what a face is); `area.py` needs numpy, which vibe2 hasn't. All brep tests: in `zzb/`, `../mq/<name> --test-threads=4` (5 s).
  Clippy: in `zzb/`, the same target directory (23 s).
- **Committed on mrest's look-mesh-rest, not pushed (look-late's three.sh takes them at 17:10):** `b68912279a` (first derivatives by knot span, swaps ask angles first): 12 bodies "same", 125 tests, clippy 0.
  `7ff4c8d9a8` (step raster: no weights, one sweep each way, angles only where they decide): 12 bodies "same", 125 tests; **clippy not run yet**. Instructions at quality 6: b0 2306 -> 1524, b6p1 854 -> 618.
  The early stop (old part 3) is dropped. Not done for either: runs with the fix taken out.
- **The hoses' wrong areas are real, large faces (tubes 0.2 m long), and the cause is found:** at quality 6 and 3 triangles that stand up or lie turned over make up for the area others miss, so `off_area` says
  "right" and the rounds stop; then `folded`/`without` takes nodes out and the area goes 16 to 31 % wrong. The finest mesh is right (face 10 of hose 7: 3050 mm², 3058 at quality 0.24).
- **The fix, on mrest's local branch `look-mesh-fold` (checked out there; WIP commit, not pushed; `look-mesh-rest` stays at `7ff4c8d9a8` for look-late's 17:10 run).** It replaces `turn1` (dropped), in `mesh_grid_why`:
  `swap_sides` from blunt corners only; `unfold` takes out nodes that turn triangles over (forced at the end) or stand them up past 60 degrees (`STANDS` 0.5; `nearer`: kept only if the area comes nearer to
  `area_by_corners`), before the first area look and after each cut; `FOLD_AGAIN` 3 looks at the area; a change of sign counts as progress, and too small an area is cut on; a face still too large after cutting everywhere
  asks for finer outline steps (`finer`, `Asks` with `before`) and gives up its rounds. Seen in the prints (surf-intro 2, hose 6 at quality 1): at the first look the error sits in a few dozen turned or standing triangles, mostly on the outline.
- **Builds measured with `fa` (faces past their allowed area over the 12 bodies and 4 qualities, against the first build's own mesh at 0.05; `blunt` = `7ff4c8d9a8` + blunt corners had 15):** `neg` 3 (hose 6 face 8 at
  quality 3 -3.3 % of 2.28; b6p1 face 11 2.5 % at 3 and 0.5 % at 1, both as before), but knifehandle 0 and surf-intro 2 at quality 1 3837 and 2824 million instructions against step's 1382 and 757. `each` (+ after each cut) 6 misses (hose 6 faces 2, 8, 10 and hose 7 face 8 at quality 3 too); `ask` (asks at the first
  stop) surf-intro 2 at 578, but hose 7 at 3083 (each 1039, step 1033) and knifehandle 0 at 4775. `ask2` (asks only after cutting everywhere: the branch's code): areas as `each`,
  surf-intro 2 back to 752, hose 7 1039 (at quality 3 1909), hunting-knife 2 630, **knifehandle 0 still 4346**. Quality 6 is about even (b0 1586 against 1523, hose 7 about 500 against 416).
- **Next:** (1) `neg`'s areas with `ask2`'s speed: `neg` + ask2's asking, without the clean-up after each cut (on vibe2 `bash fa2.sh neg <new>`, 10 s; `cg.sh <new> 1|3|6`). (2) The new test `a_bent_tube_keeps_its_area_at_every_quality`
  (end of mesh/tests.rs, `TUBES` made-up sizes) is in build `ask3`, never run yet: `cd zzb; ../mq/ask3 bent_tube`; keep the sizes that fail on step. (3) Bring knifehandle 0 at quality 1 down (faces 7 and 8: four to five
  rounds of cuts for errors just past 0.5 %), then hunting-knife 2 (each 630, step 354). (4) All brep tests (125 plus one; **none run on any of these builds**), clippy (also for `7ff4c8d9a8`), counter-runs with each part out,
  `mr`, one clean commit onto look-mesh-rest, push to `agent/look-mesh2` and `agent/look-mesh-rest`, look-mesh-gate there (after look-kmac3b), kmac3 again.
  Kit's new scripts: `bf.sh <old> <new>` (build + fa2), `bfc.sh` (+ instructions), `pf.py <a> <b> <file part> <q>` (per face), `zd.sh <file part> <q>` (dbg2's rounds, prints by `tmp-dbg3.py`). vibe2 was at load 60 to 90: ms
  there are noise, count instructions; a build can wait 10 minutes for its turn.
- **look-ins is CONFIRMED** (live2's repeat, 15:10, agrees with points 1 to 7): land it after look-dead once step6 is green. Seen once only: a click in the 3D view with a part on the pointer
  places it in the old configuration and leaves the typed field open. relaywatch.sh isn't running (still open: ctxfilter's repeat, DEFAULT-TOLERANCES): start it with 8601.
- **Ticket to write (lead: "note it in the ticket"):** new look, a sketch shown over 400 dark parts of 9000 triangles costs 3 to 4 ms a frame (`ink_marks` are drawn a second time); it may stay.
- Disk done (77 %): theme-target and breploc's old targets deleted; mrest, look-dead, look-ins are sparse (without `tests/ui-parity/live`; mrest without `tests/`). Tests need
  `tests/ui-parity/starts.json` to compile: never leave out all of `tests/`. breploc/target is in use again (mq.sh).
- **Orders (lead, 13:49 to 14:08):** for 0.4.122: my tickets ASM-INSERT-CONFIG-NUMBER-FIXED and DEFAULT-TOLERANCES-SEARCH-DEAD, then points 2, 6, 8, 9 of
  design's step5 list. No builds on this machine; spark is the build host. Mesh tickets wait for bool's gate tonight.
- **Round fix `30613082`** (worktree look-mesh) queued 14:04, not on main at 14:25. Landed -> delete vibe2 `~/agents/look-keep/round`, sha to the lead. Then
  after 17:10 and with the seam test green: `git -C /root/projects/noshape-wt/look-mesh checkout -B look-seam agent/look-seam`, `landv.sh look-mesh`.
- **`/root/look-scratch/look-dead`** (branch look-dead, HEAD `884254e897`, on `c5fc685e80` = cand/0.4.121; `30613082` not on main at 14:55). The app crates' libs compile (14:34); their tests
  not yet. `572c039005` op part_default_tolerances, `8d8d61fd1e` picker's search, `e9320bb8bb` psui's results as list, then points 2, 6, 8, 9 (points 1 and 11 were done before).
  Units look-step5 -> `step5.finished`, look-step5pics -> `win/step5` (check at 200 %, light and dark, whole windows to the lead), look-step6 -> `step6.finished` (look-ins in the same
  tree and target; `step6.sh now` without waiting). Don't edit look-dead's tree while they run. Failures: fix, rerun; copy `docs/AGENT_API.md` back from spark `~/agents/look-dead/src/docs/`.
  To land: rebase on main once 0.4.121's commits are there; owners in docs/TICKETS.md about 428-433 to look. About 10 files clash with `agent/design-even` (`f733603821`), a few places each:
  start_window, release_prefs, compare_mode, assembly_behaviors/panels/view, select_item, pane, classic_tests: whoever lands second merges.
- **`/root/look-scratch/look-ins`** (branch look-ins, `aa68f9502f` on `884254e897`): Insert's number and text inputs. NOT compiled; style guard green (14:43). `assembly_insert_typed.rs`;
  test `inserts_number_and_text_inputs_apply_with_generate`; ops `source_config_in`. Open: do the parts come back when the old value is typed again (mine: no).
- INSERT-RESULTS-AS-LIST: lands when ctxfilter's repeat agrees. DEFAULT-TOLERANCES: my request (look 13:54, REQUESTS.md) unanswered; the tabs Current document and
  Other documents depend on it.  APPEARANCE-CUSTOM-COLOR-DEAD is psui's.
- **Clone next = `6f0fd36a6e`** (branch look-strengths; `bce476ab37` + the cut's outline), syntax-checked only. `r2-scene.finished` (`510ce2ce2b`): theme 49 ok, scene lib 744 ok, 4 failures:
  1. sketch line lit over a part: fixed in `1dc78bc6f1`; 4. hidden and phantom edges in dark: `dark-part-base` `#646464` (`bce476ab37`); both unproven.
  2. `an_outline_covers_the_picked_faces_boundary_beside_it` (67 against 66) and 3. `a_picked_cylinders_sides_are_of_its_rims_ink` (0.0638 off): the messages now
     print the pixels; decide only from them. `cr.sh` group 1 runs the three render tests first.
  Unit look-run3 -> `r2-app`, `r2-cr1`, `r2-cr2`, `r2-cr3` (every line "fails:"), `r2-clippy`. Then r2-scene whole again, then move agent/look-onto + look-strengths.
- **spark's queue is the lead's:** tickets in `~/.build-q-aside` come back by themselves; don't touch them.
- **`band4.finished` (14:26): pixels of prev and new equal; with a picked outline the best frame is 0.3 to 1.1 ms slower than main's** (1.38 -> 1.71, 2.76 ->
  3.86, 3.23 -> 3.88, 2.91 -> 3.45 ms), but the Mac's load was 11 to 23 and the unchanged frames vary by as much, so no verdict. Unit look-band5 (after
  kmac3b): the same with 12 rounds -> `band5.finished`, compare the smallest times per case. New not slower than old -> delete zz_band.rs and `.y/` in look-faults
  and land look-marks; slower -> make the outline cheaper first.
- `cuttime3.finished`: a section's one-pass outline is as fast as the old three passes or faster, but 400 bars at 1440x900 5.7 against 4.2 ms. `6f0fd36a6e` in clone next reads every other pixel;
  look-cuttime4 (after band5) -> `cuttime4.finished`: old and new by turns, and their pixels. look-kmac3b still measures `eb33e47cd3`; look-late (17:10) runs `three.sh` with mrest's newest commit.
- Pictures coming by themselves: look-sp7pics, look-sp8pics, look-pics2 (sp14, audpics, `cost.finished`): each at 200 %, light and dark, whole windows to the lead.
- Watcher: `bash /root/look-scratch/anyrun.sh` in the background, started again after each report.
- **Trial rebase, 13:15: branch `look-on-design` in clone next** = my 57 commits on design's `c08840134e` (two conflicts, both from recorded resolutions; style guard and theme files green, not compiled).
  With main of 13:15 only `config_panel.rs` clashes beyond design's own four files: keep my `.map(noshape_ui::note_box)` and main's `.child(title)`, `.child(HINT)`. Do it again when design's branch is on main.

**12:48 UTC Dec 28, newest first (wins over what is below):**
- Lead 12:22: **no build of mine on vibe2 before 17:10**; three-build outside the run slot. Units from 17:10: `look-gate3l` (gate3.sh), then `look-late` (three.sh). 12:42: building on
  spark is fine; vibe2 `~/agents/look-mesh/target` deleted.
- Clone next `510ce2ce2b`, on `3d974aca09`: `704058aaf0` finished sketch's dark ink `#4c4c52` (dashes 2.5:1 on a part's shaded side, 3.1:1 computed), callout test's circle; `3d974aca09` **the picked
  cylinder's missing side**: `silhouette_edges` paired triangles by vertex number, so the seam (two copies of its vertices) never was a side; now by position. Not run yet.
- **`agent/look-seam` `60bee792d2`**: the same fix on main (Classic has the fault too), clone worktree `/root/look-scratch/seam`. When r2-scene has `a_cylinder_has_a_side_at_its_seam_too`
  green and look-round is on main: `git -C look-mesh checkout -B look-seam agent/look-seam`, landv.sh look-mesh (its clippy runs on vibe2: after 17:10).

## Orders in force (lead)
- **Builds (lead, 11:49): none on this machine.** Always vibe2, spark or ymini2 with `tools/tiers/rb.sh` and `NOSHAPE_RB_ONLY=1`. So no `pball5.sh`, no `pz.sh` here any more: the clone mrest
  goes to vibe2 with its `.y/time.sh` (`time1.sh`, a unit). Running a binary that is there (`breploc/target/release/deps/noshape_brep-f8b97efd78b1c15e` = `8b588f1cab`) is fine.
- Waiting for runs: one background `bash /root/look-scratch/anyrun.sh` reports whichever `*.finished` comes next (since `anyrun.seen`); start it again after each report and
  after 2 h. No wait per run any more. Four branches merge cleanly onto main (09:47).
- 28 Dec 11:08 (lead): the mesh stack isn't needed for 0.4.121; one landing for all of it, correctness and speed first; while runs wait, go on with the parts still too slow.
- 28 Dec 07:15: round edges must look round at every zoom, no slower opening or orbiting (fixed, see A). Leave the Thickness analysis with a part
  picked until live2's recording THICKNESS-PICKED-PART is in. Then **whole windows**, light and dark: finished sketch, draft arrow, hidden edges, flat
  pattern, parts in context. sp6-a and sp6-b are approved (callout, dimensions, arrows, section; a short dimension's arrows stay as live has them).
- While runs wait: the mesh stack for bool's gate, then open tickets. No replies unless asked; pictures only after my own check at 200 % in both themes.
- Tests on spark (NOSHAPE_RB_HOST=spark NOSHAPE_RB_ONLY=1, at most 20 minutes a go, its queue's order is the lead's); kernel tests and timings on ymini2,
  one ticket at a time; ymini not before 17:40 UTC (the user works there); vibe2: one job of mine at a time, corpus and private bodies only there.
- Commands print at most 40 lines of 160 characters. At 180k tokens end the turn with "compact me".
- Tell design when dark is good (they hold back dark pictures with a picked part or face): after the picked line is right in sp14's pictures.

## A. The look: `agent/look-onto` = `agent/look-strengths` = `b4a980c3d1`; on top, waiting for their check, `c373c2740d`, `f7cc1b006a`, `b7d751eb5f`, `59a8256661`, `7b0ed846fd` (clone `/root/look-scratch/next`, section E)
**Two scene tests red on spark (`sp12.log`, 07:45, their first run ever; `b4a980c3d1`):**
1. `silhouettes::hidden_and_phantom_edges…`: hidden edges 1.75:1 on a very dark part, 1.8 wanted. Fixed: `hidden-share` 0.65 (`59a8256661`), not run yet.
2. `silhouettes::a_picked_cylinders_sides…`, light, part 0.6: no lit line at the side at x = -0.01 (straight Front view), only the dark outline at rest (sRGB 108 = 3/4
   edge + 1/4 ground). Cause open. Read through twice (test, builder, cull, shader): the camera is
   orthographic and the test reads the right pixels, a lit line would show 3 px outside the part, the line's depth is in front of the band's. So the lit line isn't drawn
   at all (state not seen as lit, or no draw): don't read it all again, wait for the run. `sp6-cr.finished` (stage "one") prints the pixels with the cull off, at 1x, at rest and without the band, and the
   side's triangles (`sildiag.py`; unit look-sildiag puts the test's own text back in look-sketch, `sildiag.back`). `chk14.finished` runs both tests again (reported only).
   As long as it is open, stage "one" of sp6-cr proves nothing for this test.
To offer with the pictures: parts just over the split (`edge` in view_look.rs, luminance 0.05) have edges at 1.4 to 1.9:1; split at about 0.11, all would be above 2.1:1.
Worktree look-sketch is detached there (`.y/` untracked, never commit). Commits are made in the clone `/root/look-scratch/next` (branch look-strengths), then
`git fetch /root/look-scratch/next look-strengths`, `merge --ff-only FETCH_HEAD`, `branch -f` for both names, `touch -c` the changed files.
It sits on design's `5ce2722bd7` and lands after design's `agent/design-typed` is on main: `git rebase --onto <main> 5ce2722bd7 look-onto`. Two known conflicts:
assembly_behaviors.rs' folder row (`self.menu_on(&MenuRow::Folder(id))` with `tree_fold`/`tree_sign`) and builder.rs
(`silhouette_segments(display, faces, view_look::lit_line(2.6), true)`).
Tried at 09:57 on design's newest `c08840134e` (154 commits on; branch `on-design` in the clone): only two conflicts, both neighbouring lines: classic.txt (design's
`color-scale.tick-ink #333333ff #ffffffff`, then our `color-scale.unknown`) and classic-dark.toml (keep both blocks). git remembers them there (rerere). Theme tests and style
guard green on the result; no function either side changed is called by the other. Not compiled.
Newest commits:
- `c73ac3a55e`, `b4a980c3d1` **round parts under an open dialog, Classic too (lead, 07:41).** Cause: with a dialog open the view mixes in the model before the feature (and shows a Remove's tool);
  both were meshed once with the quick preview's 12 corners a circle and never again, so faces had corners under round edges. The committed part always had
  live's 72 (behaviours.md, mesh-1118; the same at every zoom); live is round with a dialog open too (part-studio/2077: 72 fits to 0.07 px, 12 to 0.17).
  Now a second pass (`FinerPass`, behaviors.rs) meshes them like the part, at low priority on a Regenerator of its own, so typing doesn't wait for it.
  New look only: Classic has the same fault, to be allowed by the lead. Test `a_round_part_stays_round_under_an_open_dialog`. NOT compiled yet at 07:35.
- `e09e0d3992` Draft analysis' arrow has a dimension's ink (2.8:1 before in dark). `2a7d5e0cff` a picked sketch line over a part takes the other ink.
Tests green: model-data font, assembly-ui, drawing-ui, render offscreen, scene --lib, render's three mended, scene asm_scene. Clippy: one complaint, fixed.

**spark's queue follows the lead's list** (`~/lead/order1227.txt`, `order.sh`): tickets that wait stand in `~/.slot-aside-first` and `~/.build-q-aside`, so an empty queue isn't a
fault. At 09:09 look-sp6b's pictures were third on it, look-sp13's part-studio-ui tests (`build:423535`) fifth.

**Units on spark, one after the other in look-sketch's tree (never start a second rb.sh from it):**
1. look-sp13: open tests -> `sp12.finished`; counter-runs -> `sp6-cr.finished` (every one must FAIL; no SKIP, no "nothing taken out", no compile error).
2. look-sp7 -> `sp7.finished` ("one" six must fail, "two" one, "three" three). 3. look-sp9cr (must fail). 4. look-clip2 (clippy, must be 0).
5. look-sp14 (after clip2 and sp8pics): picked line, draft arrow and round part must pass, the first and last with the fix out must fail, previews' tests, app
   -> `sp14.finished`; pictures mk-finink, s-analysis-draft, ds-hole, ds-extrude, ds-cut -> `win/sp14`, `sp14pics.finished`; then `cost.sh`: 400 round
   bosses, a Remove's dialog open, orbit and meshing, old and new app in turns (llvmpipe) -> `cost.finished` (deletes both app copies).
Pictures with the older app: look-sp6b (dashes, hidden edges) -> `win/sp6b`; look-sp7pics (flat pattern, preview) -> `win/sp7`; look-sp8pics (parts in
context, curve body, phantom edges) -> `win/sp8`. Sheets: `sheet.sh`, `crop.sh` in /root/look-scratch; every step of a scene has a numbered picture at 2x.

sp6b (11:08): `mk-dashes` checked at 200 % in both themes, good. `mk-hidden` pressed a wrong button (hidden edges never came on); scene fixed and added to sp7pics' jobs -> `win/sp7`.
To mention with the pictures: a very dark part's light edges in light are a new choice. To look at too: a dialog's previewed edges.
No test on purpose: the removed face's outline. Left typed in on purpose: analysis scales, appearance palettes, environment maps, the drawing's paper.

## B. Picked outline and marks: `agent/look-marks` `fc8dd491b1`, worktree look-faults
Rebases onto main without a conflict (9 of 9). Waits for look-bandtime3 (ymini2, GPU ms of the outline, old and new in turns -> `bandtime.finished`).
Not slower: delete `crates/render/examples/zz_band.rs` and `.y/` there, land with `landv.sh look-faults`. look-cuttime2 -> `cuttime.finished`, limit 1 ms.

## C. The mesher
- **Coarse faces landed 06:44**: `3ea84b5e02`, `e975ab98df` (COARSE_SHA for the tickets). `agent/look-coarse` can go.
- **NEWEST (12:09).** Stack = `agent/look-mesh2` = `agent/look-mesh-rest` = **`54c66d33bc`** (look-mesh-gate detached there; `8b588f1cab` + a sharper test: "rows for columns" now fails as it must; 124 tests, clippy 0).
  The converter is now `brepconv2.py` (closed, revolved, extruded, offset, sphere, torus; edges' directions with their face's: without that the hose's rims ran backwards and its end rings
  got 6631 triangles; not the mesher's fault, the kernel gives them right). One core at fine, busy machine: hose 290 ms, knife handle 730 ms (half of it one face's refining).
- **11:45: the slow B-spline faces.** Clone mrest, on top of `4825c1fe19` **`8b588f1cab`** (124 mesher tests pass; clippy 0; counter-run "a side left in" never ends, as it must; "rows for columns" fails, as it must, since `54c66d33bc`): 40 to 45 % less CPU on c2-surf-intro-examples 2,
  triangles and areas the same to the last digit. The search samples of a face made once as a grid (`Samples`, 50 -> 5 ms a round), first derivatives alone (`basis_slopes`, to the bit),
  numbered sides instead of hash maps (`Sides`, `Directed`), the area check's two lists at once (`Off`), triangles' middles kept over a swap, blocks before cells near the outline.
  Clippy 0 at 11:49; `agent/look-mesh2` = `agent/look-mesh-rest` = look-mesh-gate are on it, so look-kmac3 and the gate run it. look-three's rest.tar is still `4825c1fe19`'s (same meshes).
  Local timing without a kernel: `brepconv.py` (.brep -> text), `zz_file.rs`, `zzsync.sh`, `pz.sh`, stage timers `zzstage.py`; tests, clippy, counter-runs `pball5.sh`. What is left there: the
  whole first pass is wasted when the finished face then asks for finer edge steps (`coarse_steps` after, not before); stopping earlier would change meshes, so only after the gate.
- **NEWEST (28 Dec 11:05), wins over what follows:** kmac2 (10:50) refused the stack `0d802a1454`: clippy (`chunks_exact` in mesh_repair.rs) and 6 slow bodies (display
  35 to 52 % slower in all: cf-o-ring-generator 3 -> 175 ms, c2-surf-intro-simple, cf-hose-routing). Cause: rings with an OVAL section (a revolution closed both ways) crossed themselves in
  their parameters and were tried a dozen times over. `agent/look-mesh2` = `agent/look-mesh-rest` = **`4825c1fe19`** now: one stack, one gate, one landing. On top of `11e24d93fc`: `4d652846df`
  walls beside a surface of revolution and Bezier edges meshed here; `4825c1fe19` oval rings meshed here (`Revolution.closed`, `foot`), a folded outline goes to BRepMesh at once, a face
  meshed again keeps its raster (`Steps::serves` up to 1/32 of the box), clippy. Local: 121 brep tests, clippy, counter-runs (`pball4.sh`). Units: look-kmac3 (after cuttime) -> `kmac3.finished` ->
  look-gate3 -> `gate-stack.finished`; look-band4 after kmac3. Still over the 10 % bar perhaps at quality 1 (surf-intro-examples 2 16 -> 86 ms, knifehandle 0, hunting-knife 3, hose 7): kmac3
  leaves `~/noshape-host/look-corpus/stack/dbg-*.log` (rounds and rasters) for them. look-three's rest.tar is `4825c1fe19`'s since 11:02 (swapped before its build).
- **Outline timing (bandtime, 10:44): look-marks was NOT as fast as main** (2880x1800: 9.7 against 8.0 ms). `da0a858077` in look-faults, cherry-picked into clone next: tiles that know what lies
  near them, a third of the reads, same pixels. look-band4 (after kmac3) measures main, before and after, and compares the pixels' sums -> `band4.finished`; land look-marks only when new <= old.
- **Mesh stack `agent/look-mesh2` `0d802a1454`**, worktree look-mesh-gate detached there (untracked `.y/`: kmac2.sh, mt.py, zz_meshtime.rs: delete after, never
- **The code of MESH-BLACK-BIG-FACE and STL-OPEN-BIG-FACE is in the stack** (`0f66fd2b2f`, `0d802a1454`): 0 open sides on the reported bodies at all four qualities.
- **After the stack, on their own: `agent/look-mesh-rest`** (clone `/root/look-scratch/mrest`; not in the gate that is queued, don't add it there):
  `e27f87ff9f` a thin fillet with a spline for an edge or an end gets its nodes across from the other side's, as between circles (`Rim`, `alike`, `rims_alike` in
  mesh/mod.rs): made-up rounds were up to 7.5 % off at fine, now 0.05 % at most, and the test's run went from 8.7 s to 0.6 s. The commit above it: a round thicker than its
  ring is wide (MESH-SPINDLE-RING), where it stays beside its axis. All 58 mesher tests pass locally; the fillet's tests fail with the spline rims or BENT_ROUNDS taken out; with
  the ends taken out only my measurement before they were written showed it (up to 7.8 % off). `ea10e6f232` on top (09:52): clippy's two
  complaints fixed; all 117 brep tests and clippy green locally (`pball.sh`). Not run: kernel tests, the real bodies.
  **New on top (10:40), branch now `11e24d93fc`, brep tests (119 passed) and clippy green locally (`pball2.sh`), each fix's test fails without it; the C++ and the kernel test aren't compiled yet:**
  `48dbcf44e7` an arc of at most 1e-7 m radius (a 1 mm chamfer's corner on a 1 mm round) is one step instead of declined: the cause of the 9 open sides in a82edb92 and 91923f72.
  `cfd9d99994` hyperbolas and parabolas are edges here (`conic_at`; kinds 7 and 8 in mesh_rust.cpp, mesh_bridge.rs): a chamfered hex nut (9faf88eb, 102 of 265 faces were
  BRepMesh's, 12 to 24 open sides), a961f7df, 1423725e. `11e24d93fc` a kernel test for them (rust_mesh.rs `a_chamfers_hyperbolas_mesh_here_and_close`), never run.
  344f33f1's missing sliver triangle is no fault: the display drops triangles without area on purpose, its STL is closed.
  Flat faces 14 % too big in 50a8ad1c f54 and 35b0acca have vertices 1 mm off their curves; `at_curves` in the stack may cure them: see look-three's numbers.
  Refused by the stack still: offsets of a surface of revolution (020d3fc3, 76b75cf7, 723bdbe1; only slightly off, at quality 3), a Bezier edge (823330a1, one).
  Tools: `loopof.py <brep> <face>`, `otherk.py`, `ckinds.py`, `nearv.py`, `decl.l` (the 40 bodies not wholly ours in the old numbers).
  To do: those, its own gate, then land. **Its ticket on vibe2 waits until qa's three 0.4.121 recording runs have started, then queues itself again: leave it alone (lead, 10:44).** Its rest.tar was
  replaced at 10:40, before any build: `ar-rest`/`lt-rest` are `cfd9d99994`'s, though `three.finished` says ea10e6f232. **Unit look-three** (`three.sh`, started 09:52, two tickets in vibe2's queue; vibe2 was at load 63 with 8 waiting) builds main's
  mesher (6a0da74a7e), the stack and this branch, and measures all three -> `three.finished`, `ordloc/{ar-stack,ar-rest,lt-main,lt-stack,lt-rest}.out`; its files stay in vibe2
  `~/agents/look-keep/three` (mode 700, private bodies: delete when done). The two tickets' text (`tickland.py`: FACE-AREA-REST's
  sentence on spline edges, SPINDLE-RING) changes with it.
  Local run: `/root/look-scratch/pb.sh <test filter>` (small copy `brepm3`, 2 minutes to build).
- After a PASS: don't use `cr13b.sh` (vibe2 `~/tmp/look-gog` was emptied by the pruner, its binaries are gone): look-three's numbers instead; copy `ar-stack.out` to `ar-cr12o.out`,
  `lt-main.out` to `lt-c0.out`, `lt-stack.out` to `lt-cr12o.out` in `ordloc`, then
  `tickgen.py`, `tickland.py`, `tickets-mesh.diff`: MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH, MESH-EDGE-PAST-END; MESH-OPEN-242A83FE closed;
  new MESH-FACE-AREA-REST, MESH-SPINDLE-RING. Land, sha to the lead and psui. Release note: "large trimmed faces and narrow fillet ends no longer show
  black, missing or collapsed" (no promise of "no gaps"). cr19.sh, cr20.sh, aftergate.sh name an old commit: don't use them.
- Bar: no body 20 % and 0.1 s slower than main, all 873 within 10 %, no more open sides than main, every face within its allowed area error. Never loosen the
  "boundary node off the surface" check. `crates/brep` lands only after bool's gate.
- `hair` (LOOP_HAIR) changes nothing in 873 bodies; `noswap` and `bent` have a test. Old worktree look-mesh (`9addee6312`) holds uncommitted probes on purpose.
- Left aside: 269c06e4 is broken input (edge tolerance 2.5 mm); 09489f90 f17/f19 are endless planes.
- Loose edges looked into (09:55): 818552c9 has no open side (two solids touch along an edge). 91923f72 and a82edb92, 9 open sides at every quality, main too: a corner
  of faces 15 to 19 has two positions one f32 step apart (7e-9 m): invisible, but the STL counts as open. Of the 873, 20 have open sides their file doesn't explain; in 2d2b9055,
  3d7e46c7, e9184110 two solids share a face (fine). Worst causes were offset surfaces and loose edges on flat faces, both taken by the stack since 27 Dec 19:44.
  **`ordloc/ar-newv.out` and the list in tickets-mesh.diff (MESH-FACE-AREA-REST) are older than that: renew both from look-three's `ar-stack.out` before any more code or
  tickets** (91923f72's corner and 344f33f1: explained above). Tools: `edgeuse.py`, `faces.py`.
- **Private files** (vibe2 `~/lead-private/goggles-1227`, psui's b0/s48.step): mode-700 copies on vibe2 or here only, never spark or a Mac; never repeat the
  parts' names; tests use made-up sizes. A corpus case of unknown origin counts as private.

## E. Everything drawn in the 3D view, checked for the New look (lead, 07:45): verdicts
How: every line, dot and flat shape the code draws, its colour, width and size (`/root/look-scratch/draws.py`, `lits.py`); every `[view3d]` colour's contrast on both grounds
and on the usual part (`vcon.py`, `tiles.py`); corner counts. The recordings are qa's `whole/cover.list`; behaviour is qa's play, not repeated here. `c373c2740d` is the fix
("fixed" below). It isn't compiled yet: unit look-sp14 checks it first (`chk14.finished`) and leaves it out if it fails.
Seen in pictures for this list: mate axes, origin, planes, parts. The rest is judged from the code, the numbers and the lead's earlier approvals; `win/aud` will show
connection and deviation analysis, exploded view, assembly section, shown mates, interference and a bend, light and dark.

| Thing | Verdict |
|---|---|
| Mate connectors (Part Studio, assembly, snap marks) | Good: colours in both looks. Rim and dot sizes were typed in: fixed |
| Mate icons | Good; the strokes inside the icon stay in the code, they are its drawing. Look at them in `win/aud` |
| Mate axes, values, limits, drag values | Colours good, seen in light and dark; widths and dots typed in: fixed |
| Move triad, Transform, arrows, angle and flange handles | Colours good; triad and Transform widths typed in: fixed |
| Exploded lines and triad | Good, in the ink that reads on what lies behind; widths fixed |
| Section handle, Part Studio | Good (approved in sp6-b) |
| Section handle, assembly | **Old**: Classic's thin stroke, one flat line when hovered or dragged. Fixed: as the Part Studio's; click width as before; test added |
| Section caps | Good (approved in sp6-b) |
| Measure lines and labels | Colours good; line width typed in: fixed |
| Sketch curves, constraints, dimensions, construction, projected, snap marks | Good; the tools' own preview lines had typed widths: fixed |
| Origin, planes | Good, seen in light and dark; origin's size fixed |
| Faces, edges, points, parts hovered or picked | Good (approved earlier) |
| Hidden edges, unshaded modes | **Too pale in light** (1.4:1): fixed, 2.2:1 (dark 2.0:1). Shaded with hidden edges: good |
| Ghosts, previews | Good; the outline round removed material was **too pale** on parts and on light (1.2, 1.5:1): fixed, 3:1 on both |
| Connection analysis | **Old**: colours typed in, Classic's for both looks, violet 1.2:1 on dark. Fixed: tokens, 3:1 on ground and part, held by the theme's contrast test |
| Other analysis marks | Colours good; widths and dots fixed. Thickness and curvature scales are data: the same in every look, on purpose |
| Box select | Good: colours and line from the theme (dash lengths in the code) |
| Cosmetic threads | Nothing to change: the code draws no thread marks in the 3D view, only in drawings |
| Bend lines, flat pattern | Colours good; widths fixed |
| Debug marks of custom features | Good; widths and dots fixed |
| Points of patterns, routing curves, custom features | Colours good; sizes stay in the code: they are also the click area |
| Round marks | Round: at most about 0.1 px off a true circle at their size |
| Lines that aren't a sketch's or a part's edge (measure, triads, turn arcs, exploded, analysis, bends) | **Old**: in steps, sketch lines and edges smooth. Fixed in the line shader, New only (`f7cc1b006a`) |
| Back of a surface in a section view | **Fault in both looks**: half the hover colour lay over it. Live's shaders ask for the side in the cap mask only. Removed in both |
| Decal on a picked face | Classic's amber typed in; New takes the theme's (the same amber today). Fixed |
| Failing part in an assembly | Red share typed in, less than a Part Studio's failing face. Fixed, New only |
| The picture kept with a document | **Fault in dark**: a sketch-only one had dark's pale lines on white, for everybody. Fixed (`b7d751eb5f`, `print::on_paper`) |
| Caps, lit lines and points, ghosts, comparison, zebra, shading: the shaders' own numbers | Good: from the theme in New, or Classic only |
The second half of the table is the second pass (the shaders, 08:20). look-sp14 now also runs all of render's tests, and three of them with the fixes taken out (must fail).
Fixed: `7b0ed846fd`, a dark part takes the better of the two edge inks (2.2:1 at least; just above the old limit 1.5:1 in light, 1.3:1 in dark). None of the
default part colours changes, Classic neither. Test `edges_read_on_a_part_of_every_brightness` (scene --lib, not run yet: look-sp14). Say it to the lead with the pictures.
New tokens: `view3d.mark-width`, `view3d.mark-dot`, `view3d.analysis.joint`, seven widths in `view3d.handle`. Classic has its old numbers there, so it draws the same.
## D. After that
1. Pictures of the rest with look-onto on main: title bar, tab bar with a folder, Configurations' empty note, section view, drag arrows, analysis marks, assembly
   mate values, axes and exploded view, the drawing's shaded view. 2. MESH-EDGE-PAST-END with its own gate. 3. `whole.sh` before New becomes the default.
4. Clean up, after a look inside: vibe2 `~/tmp/look-gog`, `~/agents/look-mesh`, `~/agents/look-keep`; here `three/`, here `gog/`, `ordloc`, `pg/gog1.png`, `gogck.out`, `g-*.txt`, `gg-*.out`, `hl-*`,
   `aa-*`, `ck-*`, `wb-*`, `wv-*`, clone `next`, `wgslck`, `band`; spark `~/tmp/look`; ymini2 `~/noshape-host/look-corpus`, `agents/look-*`; old look-* branches.
## Settled with others
- design takes our side in `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`; it goes through its own fields: change none there.
- qa: smoother sketch curves in Classic are no fault; points that look different in Classic are one.
## How to run
- Guard: `bash /root/look-scratch/guard.sh <worktree name>`. Theme test here: `UPDATE_DOCS=1 CARGO_TARGET_DIR=/root/look-scratch/theme-target CARGO_BUILD_JOBS=3
  nice -n 15 cargo test -q --locked -p noshape-theme --lib`. Shaders: `/root/look-scratch/wgslck/target/debug/wgslck <file>`.
- Land: unit look-land running `/root/look-scratch/landv.sh <worktree name>` -> `land-<name>.log` (queue host vibe2).
- Pictures on spark: `~/tmp/look/run.sh <run> <apps, at most 5>` in `~/bin/slot`; scenes `v3/sc/*.json`, starts in `v3/sc/starts.json`.
- rb.sh copies the code when it starts, not when its ticket comes up, and keeps file times: `touch -c` edited files. Never edit a script a unit is reading.
- New-look tests: `in_theme("<test>")` in new_look_tests.rs; one that needs a GPU can SKIP on spark, so its counter-run is the proof.
