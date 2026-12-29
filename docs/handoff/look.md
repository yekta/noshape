# look: handoff (2026-12-29, 18:30 UTC)

The older text is in docs/handoff/archive/look.md. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
0. **Speed of New without a graphics card (lead, 18:22; order: play times, pass table, mesh).** Limits: with a card no frame 20 % slower than Classic, without one no picture 0.1 s slower (15:56).
   *Shadow change* queued 18:18 as `3718694a` (clone `S/look-speed`, `S/landspeed.sh`); landed: tell the lead (he asks qa to repeat its play), delete vibe2 `~/agents/look-speed/target`.
   *Whole play*, New and Classic in turns, app with the fixes: waits in vibe2's slot -> `S/spdplay.finished`, `python3 S/playstat.py S/play`; 2 rounds only, the lead wants 5 or more and processor time when the host is busy.
   *Zoomed-in gap*, ticket NEW-LOOK-SLOWER-ZOOMED-IN: clone `S/cards` (branch agent/look-cards + `S/hidden-prototype.patch`, which must not land; the bench additions may). `S/passgo.sh` builds on vibe2 and runs
   `S/passrun.sh` in the slot (6 rounds, both documents, 1x and 4x, near 1 and 2.5) -> `S/passrun.out`; `S/cardstat.py` makes the table. Still to add: the copy and the cards' blending, from `ui-test-support/tests/window_drawing.rs`.
   *Windows' shadows*, ticket WINDOWS-SHADOWS-WHOLE-CARD: clone `S/winsh`, branch agent/look-winshadow; full CI 52581374217 tests the same change (`cc1e4c2f74`) -> `S/winci.finished`; green: queue it, delete the GitHub
   branches `cand/look-winshadow` and `cand/look-winshadow-quick`. No more full CI runs by hand on 29 Dec (the release needs the machines).
1. **The 3D view's mesh and the thin rounds, landed together (goes first).** Worktree look-mesh-gate, branch `agent/look-mesh-land` = `0892bcf3f9` (27 commits on main of 12:52; the mesh code is that of `6e096ec1c7`, which the gate measures).
   The lead's order (12:48): "don't split it"; queue it without asking again once these four are fine, then send the lead the sha and the worst case of each check, and psui the sha:
   a. *Same code*: the gate's commit and the landing's have identical mesh code; if not, run the gate again on the final commit.
   b. *Gate*: no part gains open sides or changes its volume; name any part over 0.1 s slower than main or over twice the triangles.
   c. *Pictures*: the dock and two other parts with thin rounds, main against mine, in both looks. The dock's stay on vibe2 and here.
   d. *Cut outline* of the section view, in the same pictures.
   Dock, main -> mine: view 10 -> 18 ms, 33,462 -> 52,830 triangles, 540 -> 0 open, 0.071 -> 0.036 mm; coarse 21 -> 68, medium 45 -> 82, fine 193 -> 175, 0.03 mm 196 -> 387, 0.006 mm 433 -> 549 ms (0.116 -> 0.006 mm). Accepted by the lead; they go in the ticket.
   Check a passes (13:12). Units: look-gate11 (`S/gate11.sh`, 4 jobs, starts at 12 GB free; below 8 GB it ends the crate tests, or everything once its replay runs, and does that part again; log `S/gate8.log`) -> `S/gate2.finished` -> look-fin (`S/fin.sh`) -> `S/fin.finished`, `S/ordloc/{ar-final,lt-main,lt-final}.out` -> look-dockpics -> `S/dockpics.finished`, `S/dock/priv/pics/`.
   Per part: `scp vibe2:agents/look-keep/three/bar-{main,final}.out S/ordloc/`, then `python3 S/barcmp.py S/ordloc/bar-main.out S/ordloc/bar-final.out`. The probe is checked. fin-run's slot limit is 4500 s: watch for a timeout.
   Two other parts, done and fine: `r-cap` (main shows black specks along the cap's rim in the section view, mine none) and `r-wall` (`S/win/rn1/`). Exports 0 open on both; Fine r-wall 20,574 -> 24,332 triangles, volume 2649.0 -> 2656.6, exact 2661.56.
   To stop the gate: stop the units, `ssh vibe2 "bash -s <sha>" < S/gatestop.sh`; it must stop below 8 GB free or when bool needs the slot.
   Then: `S/tickland.py S/ordloc/ar-final.out <out>` and `S/thinland.py` as a ticket commit on top, rebase, queue. Tickets MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-FILLET-PINCH, MESH-THIN-TORUS-COARSE, MESH-EDGE-PAST-END.
   Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps"). Never loosen the "boundary node off the surface" check.
2. **Look stack:** clone `S/next`, detached `45b6d13a91`, on `refs/look/main` (main of 14:33, design's stack in it). stack10 on spark (`eafc9a4a86`): clippy and build fine; only tests that read files spark hasn't got failed, and
   `spawn_guard` (fixed in `22c6b295eb`). Since then the picture review's fixes: `662cfc9168` (cube's Y axis, name rims, section stem), `431bce5111` (back rim), `6042fc7032` (explode step's arrow), `d5521048f3` (mate connector's axes, a mate's square).
   The review's list, worst first: `S/view-faults.md`; ticket EXPLODE-STEP-MARKS in the stack.
   Units: look-stack11 on spark (clippy, tests of the four crates, app `~/tmp/look/stack-app6`) -> `S/stack11.finished`; then look-stk12 (pictures `S/win/stk12`, `S/win/cubes`, and the new tests with every fix out by `S/mut12.py`: each must
   fail; `mut12.py back` puts them in again) -> `S/stackpics12.finished`.
   Then: look at stk12 at 200 %, send `S/rev-msg.txt` (items 3 and 7 from stk12) to the icon reviewer, land; ticket text `S/ticket-sketch-ink.md`; tell design whether dark is good.
   Leave out crates a change doesn't touch: the land queue tests them (lead 15:16).
   The clone's origin is the local one: `git fetch /root/projects/noshape-wt/look-mesh-gate refs/remotes/origin/main:refs/look/main`.
3. **Small fixes:** landed 16:47 as `534a8b621c` and `1ac56bd166` (no dark line on a cutting tool's round sides, outline of the Appearance dialog's chosen colour; they had no tickets). Worktree look-tol and its copy on vibe2 removed; `agent/look-tolerances` is kept.
   **Default tolerances' search** `80165a1fe3` on `agent/look-tolerances` (conflicts with main in `default_tolerances.rs`), waits for live2 (REQUESTS.md, 28 Dec 13:54).

## Next
- `cost.sh` (400 round bosses, a Remove's dialog open, orbit and meshing) again with the stack's app (its `new-app` on spark is deleted: copy `stack-app6` there); `whole.sh` before New becomes the default.
- Insert's results as list: `afe9af8932` (branch look-list-land), once live2's hm1228-ctxfilter t2 agrees; tick INSERT-RESULTS-AS-LIST-DEAD.
- Thickness analysis with a part picked: after live2's THICKNESS-PICKED-PART.
- Measure is mine again (design 14:33), nothing open there. design-after123 (not on main) also changes `reflection.rs`, `assembly_reflection.rs`, `thickness.rs`, `analysis_tools.rs`, `ui/src/measure.rs`: small edits only, or start from it.

## Orders that stay
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing. Icon reviewer: thread 5e628222; then I look myself at 200 %, light and dark, whole windows.
- Different things keep different icons; solids keep two tones. No typed-in colours, sizes, radii, opacities. Faults in Classic are fixed too. No slower orbiting or typing with a dialog open.
- Live's recorded behaviour first; not recorded: a request for live2 at the end of REQUESTS.md, then the next ticket. A test for each fix, and a run with the fix taken out.
- docs/DECISIONS.md and handoffs land alone. Reports only for a landing, pictures or a failure, 5 lines at most.
- Builds on spark (5 apps, goes of 20 minutes, through its queue), ymini, ymini2 (one ticket each, 40 minutes) or vibe2 (one job of mine), never here.
- Private files (goggles, b0/s48.step, the dock, corpus cases of unknown origin = the 873 bodies): vibe2 and here only, mode 700, never spark or a Mac; no part names; deleted when done.
- ymini is the user's own Mac with their Noshape running: own TMPDIR, NOSHAPE_CONFIG_DIR, NOSHAPE_CACHE_DIR; no screencapture.

## Settled
- Live draws a round with 72 sides at every zoom. `linear_deflection` of an export is twice the chord asked for, calibrated against live: don't change.
- Broken input, not the mesher: 269c06e4 (edge tolerance 2.5 mm); 09489f90 f17/f19 (endless planes). Two solids sharing a face or an edge look open and aren't.
- A picked cylinder's side: `silhouette_edges` pairs triangles by position, not by vertex number (`agent/look-seam` `60bee792d2`).
- design's own fields, not to change: `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head`.
- Left typed in on purpose: analysis scales, appearance palettes, environment maps, the drawing's paper.

## How to run
- Style guard: `bash S/guard-any.sh x 14 <folder>`. Syntax: `rustfmt --edition 2024 --check --config-path /dev/null <file> 2>&1 | grep "^error"` (always after a rebase).
- Land: unit running `bash S/landv.sh <worktree name>` -> `S/land-<name>.log`; requeue from the same worktree name. The queue's truth: vibe2 `~/land/daemon.log`, `pending`, `run/*/check.log`.
- Units: `systemd-run -q --unit=… -E HOME=/root -E PATH="$PATH" /usr/bin/bash <script>`. rb.sh copies the code when it starts; `touch -c` edited files. Never edit a script a unit reads.
- Pictures: `S/stackpics.sh`; scenes `S/v3/sc/*.json`; sheets `sheet.sh`, `crop.sh`. Corpus run: `S/export-run.sh`, totals `python3 S/extot.py <log>`. Dock: `S/cmp-run.sh`.
- vibe2's mesher kit: `~/agents/look-keep/mk`, sources `S/mk`, `vq.sh build <name>`.

## To delete when done (after a look inside)
Cleaned 12-29 07:49 (vibe2 53 -> 60 GB free, spark's `~/tmp/look` 15 -> 3.2 GB, both Macs' look-shots and look-logs). Left: vibe2 `~/agents/look-keep/{dock,three,pics}`, `~/agents/{look-mesh,look-mesh-gate}`; spark `~/tmp/look`;
ymini and ymini2 `~/noshape-host/look-corpus`; here worktree look-mesh-gate-gate once the gate is through, and in S: `dock/priv`, `rounds`, `gog`, `three`, `ordloc`, `corpus-mac`, `dots/raw`, `pg/gog1.png`, `gogck.out`, `next`, `wgslck`, `band`; old look-* branches.

## qa's Mac mini turn (12-29, v0.4.122, 600 frames, 4 runs a look in turns)
Average ms a frame, New / Classic: small 9.25 / 9.32, large (410 surfaces) 9.22 / 9.18. Slowest frame: small 24.5 / 30.9, large 34.7 / 29.3.
New's 3D area is ~10 % smaller there (2264x1504 against 2388x1588). Both ~108 frames/s: the screen may set the pace, so smaller differences don't show.
The large document's slowest frame is 18 % and 5 ms over Classic: inside the lead's 20 %, one run's worst, to be looked at again with my later changes in.

## Added 19:32 UTC
- look-speed landed as `9eb62eb6` (19:25); its target on vibe2 deleted.
- Design's hover list (New look only, not urgent), each read in the code and none has a hover: history-ui `merge-no-changes`, the "Go to" names
  in compare_mode.rs, `cmp-cfg-…` (only its inner `value` field takes the click); start-ui `label-create`, `vh-changes-…`, `recent-caption`;
  app-core section_dialog.rs `button` closure and `sec-pop-select`; release-ui `cp-edit`, `cp-delete`, `add-other-filter-back`,
  `rel-view-pending-…`, `rel-comment-history`; preferences-ui `er-c`. Wait for design's `fold_title`, `word_button`, `link_words` (crates/ui,
  branch agent/design-lit) to be on main, then one change with a test that each lights up in New and that Classic is unchanged.
- Thickness picks (live hm1228-thickness-picked t1; t2 queued): `8e499a3c84` on `agent/look-thickpick` (worktree next2, = refs/look/thickpick): a
  picked part or face keeps the colours and is outlined (`Highlighting::mapped`). Unit look-thickrun tests it on spark after landrun (fix out first,
  must fail) -> thickrun.finished. Then land alone. A picked edge and a hovered feature row over the colours aren't recorded: left as they were.
- **Zoomed in (19:50):** look-speed's worktree is removed (landed). Worktree `/root/look-scratch/cards` (uncommitted, not compiled yet): the
  renderer leaves out what the cards cover (`Style::hidden`, software only), the app fills it: `picture_area::covers_view()` in a list's card and
  in `ui::studio_toolbar`, taken by the viewport laid out after them (`Viewport::set_hidden`, `left_out`). Tests
  `what_shows_round_the_cards_is_the_picture_drawn_whole`, `what_lies_under_a_card_ends_inside_its_round_corners`,
  `the_view_leaves_out_what_its_cards_cover`. Units look-hidego -> hidego.finished (table before/after: pass-before.out, pass-after.out),
  then look-hideapp -> hideapp.finished. Drawings and the rail's own panels aren't connected.
- Pass timings before the hiding fix, 6 rounds: `/root/look-scratch/pass-compact.txt` (New +26-35 % at 2.5x nearer, +1-11 % at 1x; at Classic's picture size -3 to +9 %: it is size). After: `pass-after.out`.
