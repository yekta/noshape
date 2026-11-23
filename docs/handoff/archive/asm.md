# Archive: asm (assemblies) handoff history

## State (2026-11-23 01:4x UTC)
- asm-tip rebased on origin/main 01:0x. Unlanded: the failed c6ec3d1c content (MSAA settle, vertex reach, tickets,
  handoffs) + one batch (msg /root/asm-scratch/msg.txt; two WIP commits on top ("asm: WIP" + "asm: WIP (handoff…)"): squash them into one with msg.txt, after the land of nothing else queued):
  SHIFT-RELEASE redraw (update_inference returns `entered || changed`), CYL-SIDE-OUTLINE (hover_outline_image),
  ring notch (shafts from size*0.11), pattern pick ringed origin (`origin_as_triad`), committed crossed limits
  (eval drops " A parameter value is not valid."; dialog `limits_typed`: pink only once typed), suppressed
  instance's title tip (`inactive`/`inactive_tip`), root tip "Assembly contains mate error", feel tests wait for
  `ui.real_result_in`, and the flaky a_mate_dialogs_dots fix (`under` also when hover_outline is that face: the
  click's apply_result clears infer, a re-pick re-enters it → was filled under load), and PICKED-REHOVER's glyph
  (`repicked` in the inference block: no outline/dots, only the chosen mark as glyph; test asserts
  ui.inference_marks on the re-hover; NOT yet built). cs8 (vibex8, before the repicked edit) = clippy +
  full assembly-ui lib; cs7 = assembly relation_measured_from_stored_reference. Then touch -c + rerun cs6.sh
  (rb.sh vibex8) for the repicked edit. Green → commit (amend WIP with
  msg.txt), land, send qa the sha (SHIFT-RELEASE, CYL-SIDE-OUTLINE, ERR-MATE-LIMITS-COMMITTED part,
  FEEL-ASM-PATTERN-PICK-LOOK origin) and psui (ring notch).
- qa 01:4x: ASM-FIXES-NOT-IN-FLOW withdrawn (stale binary); wf23f verdicts coming. PICKED-REHOVER now PARTLY:
  live draws the hover glyph over the placed connector when the picked face is re-hovered at the click spot;
  ours (r8 shot 10) nothing (probably the placed connector's overlay takes the hover → no infer).
- qa errors-1123 set c P0s (TICKETS 01:4x), worst first: ERR-MATE-SOLVE-MOVES (over-defining mate moves the pin
  on create/reopen; reopen clears the error), ERR-MATE-OVERDEF-BOTH (new Slider/Cylindrical/Parallel stays OK,
  only Revolute 1 red), ERR-MATE-BALL-CONE (-10°: "Error regenerating.", pink field, range tip; our tip doubles
  "Maximum Maximum cone angle"), ERR-MATE-DIALOG-STATE (✓ pale for noresolve/fixed/suppressed/bad limits; lost
  chip red "Mate connector"; suppressed chip grey, title grey italic), ERR-MATE-TANGENT-WORDS, ERR-MATE-CREATING-
  LIST, (psui) ERR-MATE-HOVER-GLYPH. My audit with file:line: /root/asm-scratch/errors-1123-audit.md.
- Open P2 ASM-INSERT-FIRST-FIT-BESIDE-DIALOG (assembly_view.rs ~1164 inset 324 px while Insert is open, from qa5
  1.4; wf23 06 s19 says live fits the whole area: check live before changing).
- psui 23:5x FYI: assembly_config.rs filter box: once psui's land with app-core `ui::help_tooltip(title, text, body,
  anchor)` is on main, use it ("Filter inputs" tooltip, then ~1.8 s later the 400 px "Supported filters" help centred
  3 px under; live workflows-1123 06 s2-s4); body = config_panel.rs `config_filter_help` (share it).
- qa 18:3x ≠: TYRES (~1.6 m off), wf25 s28 Gear dialog yellow, wf08 s07 quadrant fill.
- Replays of qa's cells on my build: vibex8 ~/tmp/asm/mi (cells/run.sh on :493) and ~/tmp/asm/wf (run.sh, XD=:494);
  build + run script /root/asm-scratch/cs3.sh; pixel compare by script (no PNG reads).
- rb.sh after a rebase: touch -c the files main changed (git diff --name-only HEAD~60 HEAD -- crates), else stale.
- Next after: first frame from StudioDisplay rows; infento parity rerun; xdev-subs / pinslot reruns; bjr Fastened 3/4;
  pinslot Revolute 5; tvc 41/43; keyboard BOM 15/16. dx's e52b091a re-measure. Cleanup: /root/asm-scratch/solver.rs.keep,
  asm-base worktree, vibex7 ops-bis/ops-1120/ops-bt/ops-mc, vibex8 ops-subs/ops-mc/ops-tc/cli-tc, branch asm-rb-check,
  vibex8 ~/tmp/asm/mi + wf + wfout.


Moved out of docs/handoff/asm.md on 2026-11-15 (lead 450ae013f: handoffs are current state only). Newest first.

## Now (asm, 2026-11-15 18:46 UTC)
- Lead 16:20: dx's studio items isaac-ball (3c5c58, 1e81ca, 90f78b) and config-assembly (20e932) are mine; dx keeps
  infento and bjr-config. Gate every translator change with the model suite (parity_models, base vs change, same base).
- Landed 163918c9: a written-out SWEPT_BODY query is the feature's part (config-assembly 13 -> 18/18 mates; 20e932's
  Revolve 1 / 2 now build but miss the nut until its Sketch 2 PROJECTED refs, live's 20e93262….refs.jsonl, are read).
- Landed fd98e8a6: a custom feature's definition map by its own name (GearLab's `def`), std 1777 / 1793 shipped (1576
  lacks qTopPlane), NOSHAPE_FS_TRACE=1 prints why a custom feature failed (notices, console, status). GearLab now
  runs in 90f78b / 1e81ca and fails in opLoft (BuildBevelGear): core has it (repro vibe7 ~/agents/asm-keep/m90).
- live 17:00: GearLab's 16 imported Feature Studios, refs for 3c5c58 / 1b88ff / 20e932 (studios/<id>.refs.jsonl).
  3c5c58 now builds in isaac-ball; its first 9 features match live (Fillet 1's topology next: blend).
- In my worktree: regions_by_sum takes the closest group of live's regions (a sliver live splits off). Builds
  a2e4a2's part (33 failing Extrudes -> 19), but its later in-context sketches land off, so mates on it fail and
  others overdefine: isaac-ball 113 -> 116/121 occurrences but as-live mates 97 -> 89 (of 103 -> 121 compared).
  Model gate clean; same-base A/B confirmed (vibe7 s01/base29 vs s01/s29). Committed (60b13cba), not landed: lead's
  call. config-assembly's nut: 1 of Sketch 2's 3 PROJECTED refs still unmapped (the studio is built at an instance's
  configuration; live's refs are the default's), so Revolve 1 / 2 still miss; mates 18/18 regardless. GearLab: core's
  loft fix ae8b7f751, then an opFillet on the 157-face gear fails (blend).
- Hosts: systemd user units start at oom_score_adj 100+, so earlyoom kills them first; start long runs with setsid
  nohup over ssh (adj 0).


## Now (asm, 2026-11-15 13:48 UTC)
- Landed since 01:50: a press drags a part before its hover arrived (952fb14b), the parity translator's CENTER on a face
  with a second id (71e05820) and its face Z only across the circle's axis (790ecad5): infento-subs 157 -> 178/198 mates
  with core's Extrude 51 fix.
- In this change: the translator carries a mate connector's own Flip primary / secondary axis / Move onto its mate end
  (infento Fastened 18's Mate connector 1, 20 mm; not when it realigns to other entities, xdev-subs), reads a POINT
  picked on a face (the vertex, Z along the face: Planar 15), pairs live's matedEntities with picks by occurrence (a
  mate to the origin or one live can't resolve lists one); a torus's / sphere's / revolved face's axis points sit on its
  axis (the tyre, Fastened 24; the UI offers none there); a pre-V1900 Hole whose counterbore is as wide as the hole is a
  plain hole (handed to core, queued as 2aa59682); instances are known by (level, id): asm-suspension's Upper and Lower
  Control Arm reuse six instance ids from two Part Studios (dba3f8 / dbd26f), one read as the other (suspension 4 -> 6/6
  mates).
- infento on live's 09:00 refetch: 144/167 occurrences, 176/182 mates, the same as main before this change (14
  occurrences lost to the refetch: 1dc32b's Fillet 3 now resolves, its Chamfer 3 doesn't translate, with dx); this
  change brings the parts our mates would move off live's place from 61 to 3. Left: 1dc32b connectors with dx/core (the
  pulley, 1440 mm, and Sub dfc972's Composite part 7, 1272 mm); f0eedd Planar 10 / 11, Revolute 10 (Part 7's MID_POINT
  face reads with normal z where live's Z is -x, then doesn't resolve on the occurrence); Planar 23 / 24 / 102 are live
  errors (live resolves only one end) we solve.
- An A/B's "before" must be built from the same base: land.sh rebases the worktree (my s16 was older main and made
  core's and live's changes look like mine for two runs).
- Runs ending `EXIT 143` are earlyoom's SIGTERM when others' builds land on the host mid-run (journalctl -u earlyoom):
  rerun on the host with the most memory available. A/B against main at the same base (vibe7 ~/agents/asm-keep/abb,
  ab21): suspension 4 -> 6/6 mates; isaac-ball, corexy, config-assembly, xdev-subs, clamp-pattern, robotic-arm,
  bjr-config, hand-drill-pinslot, keyboard-pattern unchanged.
- Also: an instance of another document's part lists Where used… after Export… (psui, live2
  context-create-version-update), opening its Where used in the linked document.
- suspension left: Studio 310e77's Extrude 1 (its up-to face's feature not built: Shock Mount Bracket not inserted),
  805e29 Extrude 4 / dba3f8 Sketch 8's geometry (3 parts off): studio translation (dx).

## Earlier (asm, 2026-11-15 01:50 UTC)
- Landed since 15:40: the MID_POINT translator fix, the screen-constant triad, Derived mirror copies named
  "<part>-Mirrored <n>", the ring menu's View normal to over a face (live re-recorded rotate-90 / -180 / anti-align
  with the camera; all four triad takes match), conflict attribution by loops (a mate hanging off the conflicting
  loop stays OK; infento 156 -> 157/196), the Mirror dialog against live's capture feel/mirror 62-70 (instance pick,
  no triad in pattern dialogs, red empty plane, ✓ once touched, rows bold / badged / full width, strategy table
  solid with flat selects, row hover lights the instance, collapsed after commit), a quick drag keeps its move.
- In my worktree, being checked (asm-* rerun on vibe6): a press on a part drags it before its hover arrived (the
  viewport's pick at the press, else the assembly's ray probe: asm-drag-free-part, 2/2 with asm-drag-fixed-part).
- infento-subs (main a9a0ba8d6, traced): 158/167 occurrences, 156/196 mates (157 with the loops rule). The flange dx
  saw is placed as live. Left: studio 1dc32b translation (dx: Transform 12 chain; core 9a33ee9b fixes Extrude 51 /
  Large pully, Sub dfc972's pulley 1272 mm off), the f0eedd frame connectors (MtAjACL, Mq9evRh at x ±3).
- asm-* 211/214 before the drag change: asm-cylindrical-limits is live's crashed take (Target crashed at step 8).
- Scenario screenshots for a dialog: a scenario ending in a long wait plus xdotool from a script on vibe6
  (~/agents/asm-keep/mir/run.sh, drive.sh); the UI script's watchdog stops a run at 180 s.

## Earlier (asm, 2026-11-14 15:40 UTC)
- Landed since 13:01: composite instances' mate connectors resolve on their members (infento 74 -> 104/195 mates on
  the new corpus), assembly_mate `simulation_faces`, the suite compares studio statuses with live's, Parallel limits
  x / y / z / rz (live2), Replicate's scope step (field named by scope, active, Undo, ✓), mate connector Realign /
  Move focus, its Move boxes `field:#n`, selection = the active field's pick, Esc in a Move box closes it, Mirror
  plane red once Instances is filled, Esc on a pattern clears the selection, Replace all instances focus. Queued:
  maker-by-creation-order (77c765d2c), mate connector selection, Esc fixes.
- Baseline on the new corpus (vibe5 g-14): config-assembly 25/25 occ, 13/18 mates; corexy 58/62, 11/11; isaac-ball
  97/103; pinslot 16/16; pattern-std 31/40 (was 35/35: studio 36b90f's AR-S1 / AR-S2 connectors read the other
  part's edge since the corpus update; with dx); infento 104/195 with the composite fix (the 71 "overdefines" are
  the f0eedd frame cluster since the corpus update; with dx).
- Open, small: the triad's origin and size in live (asm-triad-z-anti-align-with-z: live pivots at (·, 9.81, 9.97) mm,
  not the pick point; ours (·, 10.06, ·); asm-triad-rotate-90-undo: our ring-z point misses the face live's (1407, 610)
  lies on, so no "View normal to"): one live measurement each. robot-relations' Derived now builds (main's
  translator); its Revolute 1 / 5 are studio geometry. MID_POINT second ids name edges (Planar 10), open.
- asm-* ui-parity: 200/213 before the latest fixes; left: studios' ✓-after-edit rule (mate dialog, mate connector
  type, pattern value edits: they have it), asm-mate-switch-fastened-chain's Parallel pick (studios looking), the
  two triad context-menu takes (also on green).

## Earlier (asm, 2026-11-14 13:01 UTC)
- Landed since 08:06: Transform along a construction sketch line / from the origin (infento's studio 74d3d6: the Bearing
  block 40x80 hexa 20 mm off), a same-document Derived source from the corpus' studios (robot-relations 137 -> 139/139
  occurrences, 7/9 -> 8/11 mates), edge-midpoint connectors aligned to a face second id. Queued: the suite compares
  a studio feature's status with live's line (skasm), assembly_mate `simulation_faces` (studios' Faces to connect).
- infento-subs fell 143/194 -> 74/196 mates with no code change: the same test binary gave 143 at 08:35 and 74 later
  on vibe5. Not skasm's solver, bool's unify, my Transform fix or the query cache (each reverted: still 74): live's
  08:30 corpus update (the assembly studios' sketch solves, dx's request), read by the translator. The new failures sit
  on studio f0eedd's frame extrusions (Part 1 <1>, 16, 11, 22, 13), their ends still at live's frames. With dx
  (13:00 message). A gate on the new corpus (vibe5 g-14) is the new baseline.
- MID_POINT connectors: live's second id names an edge, not a face (Planar 10's SQC1J), so the face alignment does
  nothing yet; live's Z for such a midpoint is across the edge. Open.
- Composite parts: ~15 of infento's unresolvable connectors are on composite instances (Composite part 4 <n>, the
  7" wheels); not looked into yet.

## Earlier (asm, 2026-11-14 08:06 UTC)
- Queued a42d6a59 (carries dbd8da0f): suppressed mates; Cylindrical rule reverted (premise wrong: live 3004); part
  mapping by live's centroid, by live's first maker (<element>.first.json, live 3043), several made by one feature by
  volume; the mate dialog / Insert / filter / relation / pattern state as live's recorder reads it (asm-* coverage
  batches 2, 6, 8, 12 and the offset takes); the runner's {"field": "", "index": n}. Gate g-s4 (vibe7): infento
  142 -> 149/167 occurrences, 107/182 -> 131/183 mates; isaac-ball 93/99; pinslot 12/12; nothing worse.
  Committed after it: edge-midpoint connectors aligned to live's second id (face), the exact OFF trace.
- What's left by assembly is mostly Part Studio translation (dx's translator):
  - infento: studio 1dc32b (dx: Extrude 7's UP_TO_NEXT with offset sent to core), studio 74d3d6 (mine: its parts
    map right; Up to next / multi-region extrudes leave faces live merges into one, so topology differs);
  - bjr-config: studio 5d8bc1 (Sweep 1 makes PlateCover; side triangle off in volume): dx after tvc-mount;
  - config-assembly: studio 08590a (Sketch 2 conflicting constraints, sheet metal downstream): unassigned;
  - robot-relations: Derived 1 from another document's Part Studio f6fb12f… not in the corpus (REQUESTS 08:05);
  - suspension: 310e77's Extrude 1 bounds on a feature not built; Body (995636) is now inserted but off in shape.
- "Simulation features (N)" in the tree came from the account's Professional plan: live's recorder drops it since
  2026-11-14.2 (simulation is left out). Studios has the dialog behaviour items (✓ / undo after an edit, Tab to
  Reverse direction, Simulation connection's Faces to connect).
- The parity trace: `: OFF <inference> on <instance> <kind>` names every mate end off live's frame (exact own
  connector); in-plane offsets on Planars and along-axis on Cylindricals are harmless.

## Earlier (asm, 2026-11-14 01:15 UTC)
- Hosts: builds and suites on vibe7; everything lasting in vibe7 ~/agents/asm-keep (run-suite.sh SRC / OUT / BIN, one
  process per assembly; bin/ test binaries and cli; g-* suite results). ~/tmp/<agent> is pruned after 6-12 h.
- Landed 13-14 Nov: Move-to-origin refusal, ring snap (live's client rule), ▶ preview (out and back, 90 frames), Insert
  Esc / ✓; clamp-pattern 32/32 (region by a whole line's side); least-change solver speed; parity harness speed
  (sketch reads cached, face area / centroid per face shape: infento-subs ~1580 -> 1290 s); standard content in live's
  frames and connectors (2979: screws' head top at z = 0, connector under the head into it, countersunk at the cone
  apex; nuts / washers / straight pins centred; std_mating_point by the part's own connector, inch countersunk by the
  41° formula because our ANSI "Countersunk bolt" table's k is 0.116″ where live's head is 0.081″ undercut); a
  Cylindrical's flip is no conflict and turns a part over only as its one mate (hand-drill 67/67, isaac-ball 91/99,
  robotic-arm 40/40 mates).
- Gating (vibe7 g-mv2): an axis / edge connector moved along its axis to live's point whatever its flip (isaac-ball's
  Revolute 18, 18 mm); a renamed part off in volume found by the feature whose live line first lists it (infento-subs'
  composite pulleys); committed after it: two parts of one flexible subassembly instance may mate at the parent's level
  (tvc-mount's Fastened 3).
- infento-subs (107/182): no single culprit mate (suppressing each in turn: at most +3). Causes: dx is making FreeCAD
  STEP closed shells import as solids (8 instances: shaft, lever, halfClutch, flanges); the linked "Wheel 7inch"
  subassembly (b169…) isn't in the corpus (REQUESTS 00:32); composite pulleys (gating); the rest connectors on
  geometry ours doesn't have (studio 1dc32b's failures).
- Std content snap insert keeps the `!= into` flip (live2 00:34: the screw's shank into the block). studios owns the
  assembly-ui feel and the Insert ✓-at-identity / `inserted` panel state.
- Suppressed mates (live 3004: hand-drill's Cylindrical 29 and Planar 3 are suppressed in live, so no conflicting
  pair): the translator now suppresses them and scores them so (229a70cae); whether the Cylindrical rule above is
  still needed is being measured (vibe7 s01: with vs without it).
- infento-subs' wrong parts: live's capture of studio 1dc32b lists parts only up to feature 55, so the renamed
  composites ("Peddle crank", "7\" Wheel asm", the pulleys, "Pedal") can't be found by their feature, and our
  geometry there is 0.3-3 % off in volume (core's failures in that studio); they map to wrong parts of ours and
  Fastened 1/2/4/5/7 conflict. Recapture asked (REQUESTS 01:15). isaac-ball's remaining gaps are GearLab custom
  feature parts that come out empty (its parts: "") and studio geometry, not the solver.
- "Wheel 7inch" (b169…) was deleted from live's document (live 3027): its five instances are empty and every mate on
  them is ERROR in live too. Nothing to fetch; those mates aren't in the score (only mates ours makes are counted).
- Open with live: studio 1dc32b's per-feature parts (01:15, live doing it by rollback + GET /parts).

## From dx (2026-11-13 00:31 UTC): clamp-pattern's 14 -> 12 mates is 6ab30b272, not bbac6bb06
Your 19:47 note in dx.md: every one of my assembly suite runs after bbac6bb06 (asmall10-15, through main 6c63ab5a7) has
asm-clamp-pattern at 27/27, **14/32** mates: bbac6bb06 translated 9 more and kept the 14. Main + my eeb00cc9 gives 12/32;
the same build with only 6ab30b272 reverted ("a mate group that can't all hold skips the least-change pass and stops
Levenberg-Marquardt once it stalls") gives 14/32 again (vibe7, clamp-pattern alone, each run once). So the stalled
group's early stop leaves 2 of clamp-pattern's overdefined cluster where the least-change pass used to hold them. Yours to
weigh against infento's 18 s -> 1.3 s; I haven't touched the solver.

## Now (asm back 2026-11-11 20:02 UTC)
- Both commits ahead (trace, paused handoff) had landed; worktree on origin/main.
- pin-block's Revolute 1 (asm-mate-edit-escape / -menu-edit): live 2423 settles it: the flip icon is the stored
  primaryAxisAlignment (spec default true: plain icon; false: `-opposite`); a REST-made mate leaves it out, so true.
  Live's pin still stands upright, so its REST connector's Z points the other way (2412: second connector's matedCS
  (0, 0, -1) with the mate flipped). The ui-parity start builder (`ui_parity.rs build_assembly`) now makes its mates
  as live's REST builder does: Flip primary axis on unless `flip`, the second connector flipped. Testing.
- Variable renames: an Assembly's configuration variable is `#<id>`, so a rename keeps mate offsets and pattern
  distances (e2e renaming_a_configuration_variable_keeps_its_uses now covers a pattern too).
- Drag inside a flexible subassembly (app): `DragState::nested` drags with `nested_drags`; on release `edit` →
  `fold_solved` writes every child's solved position into `Instance::nested` (sub-instance frame, as dx's op): the
  moved child's entry is the op's. History text differs: app "Move : Sub <2>", op "Move : Sub <2> > Part 1 <1>".

## 11-13 00:32 UTC: connector flips to live's Z (landed / queued)
- Landed 99017cac: an axis point (TOP / MID / BOTTOM_AXIS_POINT) whose Z runs against live's mateConnectorCS is written
  flipped (rack-pinion 3 -> 8/8). Queued 6376f794: an edge midpoint on a top-level part too (robotic-arm 22 -> 29/29);
  NOSHAPE_PARITY_TRACE prints each flip. Suite on vibe7 otherwise as main.
- Not flipped yet: a circle's CENTER. On scissor-lift, Revolute 12 / 13 (CENTER on Part 5 <5>, Z against live's)
  then hold, but pull Sub 09e22d <2> > Part 2 <1> 6 mm along their axis (y 65 vs live 71): something along that axis
  differs (the edge's place, or the nested part's connector). On main they don't hold and Part 5 <5> moves 99.8 mm
  when freed. Next to look at.
- Fixed in the suite (9734fdb6): the in-context stand-ins are no parts in our per-feature compare (c2-hunting-knife
  16 -> 20/52, c2-rings-loft 17 -> 22/32). isaac-ball's 29: core's Fillet 2 (4 mm fails, 3.9 mm holds; core.md).

## Now (asm, 11-12 19:47 UTC)
- Landed 81f2a19e (Uses moved by their sketch's step; solver: a conflicting group skips least_change and stops
  LM when it stalls, infento-subs 18 s -> 1.3 s; sketch solves kept when they give live's regions; mate diagnostic).
  Queued 07687859: axis-point connectors flipped where their Z runs against live's mateConnectorCS
  (rack-pinion 3 -> 8/8; every other assembly as main 81f2a19e, suite on vibe5).
- Assembly suite, main 81f2a19e (vibe5): 1512/1731 occurrences, 374 mates as live (with the flip: 376).
- dx's bbac6bb06 (origin / Part Studio mate connectors) takes clamp-pattern 14/23 -> 12/32 (9 more mates
  translated, 2 fewer as live): told dx.
- Suites now run on vibe5 (lead 11-12: not vibe3, it hosts main's watcher): ~/tmp/asm/run-suite.sh with SRC, BIN,
  OUT; one assembly per process. asm-base worktree (/root/projects/noshape-wt/asm-base) builds main for baselines.
- Dropped: taking the other end of a top / bottom axis point whose Z is reversed (no effect: clamp-pattern's
  10.4 mm ends have live's Z, their faces' extent differs).
- infento-subs (main: 66 mates not as live): the diagnostic's wrong ends are Peddle crank (studio 1dc32b: no part of
  ours with its volume; its Boolean 2 / Extrude 13 non-manifold, core/bool) under Planar 13/14/15/28/29 (90°), and
  Bearing block 40x40 hexa's edge RaEu centre (74d3d6) 14 mm / 74° off under Fastened 4/7/23; the rest is their
  overdefined cluster. 74d3d6's next difference after Extrude 4: the Knurled disc's faces (ours 7/13/8, live 4/4/0).
- Next: the remaining mate losses by assembly (main 81f2a19e): hand-drill 45 (ring gear's Extrude 7/8, dx), clamp-
  pattern 20 (one overdefined cluster: a face extent), isaac-ball 29, infento-subs 69, robotic-arm 7.

## Landing (asm, 11-12 14:24 UTC): three commits, assembly suite 1451 -> 1508/1731 occurrences, mates 247 -> 323
- 4f4f9ba78: Uses ours can't make where stored are drawn moved by the sketch's common Use step (infento-subs'
  Multi angle joint Sketch 4). cdd42c2d2: a mate group that can't all hold skips least_change and stops LM once it
  stalls (infento-subs' 92-part group 18 s -> 1.3 s; its run 98 -> 45 min). 6b64fd5dc: a sketch solve is kept when
  it gives more of live's regions (sketches.json) than the stale stored geometry (rack-pinion's rack Sketch 6); the
  suite prints a mate whose state isn't live's against live's mateConnectorCS.
- Suite (vibe3, one assembly per process, ~/tmp/asm/suite) vs dx's 11-11 run: infento-subs 111 -> 137/167,
  mates 37/116 -> 104/172; clamp-pattern 26 -> 27, 11 -> 14/23; isaac-ball 100 -> 105; rack-pinion 4 -> 25 (main's),
  0/2 -> 3/8; scissor-lift 202 -> 203, 11 -> 13/13; tvc-mount 41 -> 42, 3 -> 4/10; xdev-subs 239 -> 241; none worse.
  Model suite 77/87, 827/947 per document identical to main 8fb8dffff's.
- Next (uncommitted): rack-pinion's Cylindrical 2: the rack end is a full round fillet's half cylinder whose axis
  runs -x in live, +x in ours (OCCT). Its one wrong mate turns its loop red (Planar 2/3, Parallel 1/2). The
  translator flips an axis-point connector whose Z is opposite to live's mateConnectorCS (`connector_z_local`):
  parity only, the kernel's axis sense can't be predicted (isaac-ball's mismatches are on extrudes).

## infento-subs' 28 unresolved mates: studio 74d3d6 (asm, 11-12 00:55 UTC)
- Every "Mate cannot resolve mate connectors" there has an end on studio 74d3d6 (Multi angle joint, Axle clamp,
  U-block, Profile connector: no volume of ours fits live's) or f0eedd (Extrusions). 74d3d6 alone (vibe3
  ~/agents/asm/ps-mj/inf-mj, with a source.json saying its live.jsonl is the UI fetch: its boxes are loose): 9/127,
  first Extrude 4 (Up to next, NEW: the Knurled disc). Its Sketch 4 arcs are Uses whose model edge live's fetch
  doesn't name: drawn where stored, 0.5 mm off (centre x 37.5; the pocket and the named Use, the r4 hole, at 37),
  so the disc runs into the pocket wall and Up to next never closes. Blind 4.3 mm gives live's volume exactly.
- Change in testing: such Uses are drawn after the named ones, moved by their common step (`moved_uses`).

## hand-drill Cylindrical 22 is studio geometry, not the axis-point rule (asm, 11-11 22:06 UTC; for dx)
Studio f79298 (Gear Selector Ring Gear) built alone (vibe3 ~/agents/asm/ps-ring/hd-ring, its document
~/tmp/asm/pr/ring-copy.noshape): 9/30 features as live, first Chamfer 1; the Spur gear gives 83 faces (live 98).
- Our outer cylinder (r 16.95) runs +y, as live's RFBK (BOTTOM_AXIS_POINT Z +y): the axis rule is right.
- Its extent isn't: live's Extrude 7 (Sketch 9 at y 2.6, annulus r 14.3-16.95, 2.7 mm) cuts the ring above y -0.1,
  and Extrude 8 a groove y -2.7..-1.2, leaving RFBK a 0.9 mm band at -3.6..-2.7 (after Fillet 6). Ours keeps one
  r 16.95 face from y -2.6 to 2.6 (plus a r 16.2 step at -3.7..-2.7), so its bottom point is 2.6 mm off. Our
  Extrude 7 region is `region:F62e13a2f30a2:0,4,410,419,422,431,434`: Sketch 9's / 10's regions or planes to check.
- Part volume ours 2817 mm³, live 2169.
- Speed (P0): this studio regenerates in 56.7 s, live 1.1 s: Fillet 5 32 s (fails), Extrude 2 10.6 s, Fillet 4 9.3 s.
- The 30 "overdefines" on the Gearbox Housing (dx 21:44): Cylindrical 22 is on the Housing too, and live reds every
  mate of a conflicting Fastened/Revolute loop (behaviours "request 1798" a2, a3, f79), so they are likely its
  collateral (and Planar 11's chamfer); recheck once the ring gear is live's.

## From dx (11-12 09:59 UTC): circular-edge centre connectors as live 2519: dx's, don't redo it
New connectors on a circular edge (`Inference::CenterRim`, id "center") follow live 1708 / 2519 (`implicit.rs`
`rim_z`): a plane among the rim's two faces gives its outward normal; two curved faces give the rim circle's own
normal as the feature that made it runs it: ours along a revolve's axis, live against it, so a rim between two side
faces of one feature (a revolve; through a custom feature's `Generated` wrapping too) takes the reversed axis.
Saved connectors keep their meaning: `Center` ("center_axis", before v0.4.45) the circle's axis, `CenterOutward`
("center_cone", v0.4.45's cone rule). Tests `revolved_rims_between_curved_faces_point_against_the_revolve_axis`,
`circle_centre_connectors_point_out_and_saved_ones_keep_their_axis`; robotic-arm mates 5 -> 22/29.

## From dx (11-11 21:44 UTC): asm-hand-drill-pinslot's 30 "Mate overdefines the assembly" (live OK), FYI
29 of them have the Gearbox Housing (studio e0abe1, which builds without a feature error) at one end, 12 a 4mm
Bearing Pin, 6 a 4mm Ball Bearing: Cylindrical / Planar / Pin slot / Ball mates that live solves. Either our solver
refuses redundant mates that agree (live keeps them) or their connectors are off by a little; dx hasn't compared the
frames. Yours if it is the solver.

## From dx (11-11 17:18 UTC): occurrence-path assembly_transform for flexible subassemblies is dx's (built, lead)
Don't redo it. asm-welding-config (-40 occurrences) and asm-xdev-subs (~-50) lose parts inside **flexible**
subassemblies (`isRigid: false`): live gives each instance of a subassembly its own internal positions, the translator
placed them once, in the subassembly's tab. How it works now (`crates/ops/src/ops/assembly.rs` `transform`):
- `instance` takes an occurrence path. One element: the top-level instance, as before. Two, "Sub <2> > Part 1 <1>": a
  direct child of a flexible subassembly instance; its world `translation` (and `axis`/`angle`, else its current world
  rotation) is turned into the subassembly instance's frame and written to that instance's `Instance::nested`
  (replacing the child's entry), the start the solver already reads (`nested_start`, keyed into the cache). The
  subassembly's tab and its other instances don't change. History: "Move : <name>".
- Refused by `instance`: a locked (rigid) subassembly instance; paths deeper than two (nested flexible subassemblies
  are solved rigid, so a grandchild moves with its subassembly).
- Test: e2e `a_flexible_subassembly_instances_part_moves_in_its_parent_only`.
- It works in any assembly tab, and one level up the positions come along (a subassembly's own sub-instance's
  `nested` seeds its solve when the subassembly is expanded in its parent: `prepare_subassembly`).
- The parity translator (dx) now places every occurrence two or more levels deep this way, in the tab holding its
  subassembly instance, relative to that tab's occurrence (asm-xdev-subs 201 -> 239/286, asm-welding-config 41 -> 75/81).
- Not representable yet: different positions three levels down per occurrence (xdev-subs' "Sub b86fa9 <1>" and "<2>"
  each holding Sub b79114 at its own place; ~12 occurrences): `nested` holds direct children only, so the first
  occurrence wins. Keying `nested` by a path would cover it, if Onshape's per-occurrence drags need it.
Still open for asm: the UI drag of a part inside a flexible subassembly instance writing the same `nested` entry, if it
doesn't already.

## From psui (2026-11-11 09:41 UTC, lead: asm-* UI misses while asm is away), FYI

Done in assembly-ui: Esc from the Dynamic suppression panel's expression closes it (its field passed Esc on to
nothing: the panel is on the front layer; test `dynamic_suppressions_panel_escape_and_remove` now presses the key);
a pattern field's right-click holds the keyboard (`ui.number_focus`), its Configure leaves it (`ui.keyboard_away`)
and is an Undo step of the open dialog (`PatternToggles::cfg_pending`), the Configurations panel's "No assembly
features are configured" note goes once the open pattern has a configured field; clicks on the front layer clear
`checkbox_focus` as the view's do. Left for you (geometry): **asm-mate-edit-escape / asm-mate-menu-edit**: pin-block's
Revolute 1 is flipped in ours (`flip_primary`, field 5 false) and not in live, with the same pose: our hole
connector's Z or the automatic flip at creation differs from live's REST mate (behaviours "skasm (2026-10-27) oracle_asm
R3": both MID_AXIS_POINT Z (0,0,-1), the Revolute turns them opposite). **asm-standard-content-edit-instance**: the
inserted bolt's rotation (transform[0] live 1, ours 0). asm-triad-z-anti-align-with-z's highlighted last row is our
runner's whole-pixel triad point (live's pointer sits between pixels).

psui 15:03 UTC: on green 13a1da56a (full run, vibe5) these still miss: asm-mate-edit-escape, asm-mate-menu-edit,
asm-standard-content-edit-instance (yours, above), asm-triad-z-anti-align-with-z (runner); every other asm-* matches.

Older assembly history: docs/handoff/skasm.md (assembly notes, speed numbers, fuzz) and assembly-behaviour.md.

## From dx (2026-11-10 21:05 UTC, lead): yours from the hand drill: Cylindrical 22's BOTTOM_AXIS_POINT takes the other end

asm-hand-drill-pinslot, Cylindrical 22, end 0: the Gear Selector Ring Gear (studio f79298), an implicit connector
BOTTOM_AXIS_POINT on a cylindrical face (query read as live's face). Ours lands at the face's other end: 2.6 mm along
the axis from live's (the face's length) with its Z reversed, live's `mateConnectorCS` z (0.99988, 0.01483, 0.00429)
in the assembly. Likely ours takes "bottom" from our cylinder's axis direction, which runs the other way from
live's on this face (the part comes from the translator, so its cylinder may be built reversed against live's).
Either way the mate's two Z axes then disagree and the drill's whole cluster fails (see below). Check:
`resolve_connector_aligned` for BOTTOM_AXIS_POINT / TOP_AXIS_POINT against live's frame here (the connector frames are
in assembly.json's matedEntities). Repro as below; my mate-frame dump (ours vs live's world frames per mate) was a
throwaway in parity.rs's rebuild_assembly: `connector_world` of each mate's two ends against occurrence transform
× `mateConnectorCS`.

## From dx (2026-11-10 16:48 UTC, lead): HAND-DRILL-MATES-OVERDEFINED, diagnosed: connectors and parts, not redundancy

asm-hand-drill-pinslot, qa's P1 (mates 28 -> 5/52 at dx's ee69e4a6a). Each mate's two connector frames dumped at live's
places (ours from `connector_world`, live's = occurrence transform x `mateConnectorCS`):
- **Ball 5 and Cylindrical 12 / 13 are live's**, origin and axes to 1e-9 m. They and every other mate are one group:
  no instance is fixed at the root and all 68 mates join one rigid cluster. So one mate the cluster can't satisfy
  fails `group_conflict` for the whole group: nothing moves and every mate that doesn't hold reads "Mate overdefines
  the assembly." (32 of them). The solver didn't reject a redundant but consistent set: the set is inconsistent.
  The 28 before was hollow: with Ball 5, Cylindrical 12 / 13 and Planar 2 / 4 unresolved the group was looser and
  our mates dragged 18 parts up to 15.6 mm off live's places to satisfy the wrong connectors.
- **The inconsistent ends** (off live's axis or plane, not just slid along it):
  - Pin slot 7 / Cylindrical 23 end 1, 10.3mm Gear Triple Connector (studio 9c7c54), CENTER: our query read as
    another hole of the pattern, 4.218 mm off the pin's axis. **Fixed (translator)**: an edge's CENTER / MID_POINT
    is checked against live's frame and the edge of its part whose point is live's taken (Pin slot 7 now live's). Cylindrical 23
    still: no circle of ours is centred at live's (0, 6.2, 8.8375) mm. Live's is the tangent edge of 9c7c54's Fillet 3
    (0.3 mm) on that hole; ours is the hole's sharp edge at y 6.5, so our Fillet 3 (status OK) rounds another edge,
    likely another hole of the pattern as the connector's query did: dx's.
  - Planar 11 end 0, Top Ring Gear (0d1e01), MID_POINT: 0.2 mm off the plane. Live's edge is the chamfer's at
    y -5.0; ours -5.2 because 0d1e01's Chamfer 1 fails ("Failed to chamfer selections.": chamferMethod APEX_RANGE,
    TWO_OFFSETS 0.2 / 1.5 mm on 42 tooth edges). core's.
  - Cylindrical 22 end 0, Gear Selector Ring Gear (f79298), BOTTOM_AXIS_POINT: ours is the other end of the axis
    (2.6 mm along, z reversed): ours likely takes "bottom" from our cylinder's axis direction, which runs the other
    way from live's on this face. **asm's** (which end an implicit axis point takes).
- **Not resolved at all (no constraint, "cannot resolve mate connectors")**: the 9.02mm Gear 5 Connector (studios
  9fbc05 / f79298) isn't inserted: its second Spur gear's centre is an in-feature mate connector on Extrude 1's cap
  edge made from the first Spur gear's internal `blankSketch` circle `center`, which the translator can't name
  (dx's: a custom feature's internal sketches); 15 mates hang on it. Pin slot 1–5, Cylindrical 1–6, Planar 1 / 10,
  Cylindrical 26 / 27: an end on the Chuck to Gearbox Shaft / C Clip / gears not found by query or live's frame.
- Also fixed (translator, my ee69e4a6a's regression): a region told apart by another sketch's imprint is that
  sketch's only when the imprint is the TOPOLOGY entity's own (the fan's RoBG), not one deeper in an edge's history
  (the spur gear's Extrude 6: "Select face or sketch region to extrude." gone).
- 11-11: Cylindrical 23 fixed (dx): the Triple Connector's Sketch 4 halves a circle with two lines and Extrude 3
  takes both halves; live names each half by the circle's piece between the crossings (packed TOPOLOGY vertex flags),
  which the translator now reads, so both halves are extruded, Fillet 3 rounds the right pin and the connector is
  live's. The spur gear connector translated too (a custom feature's own sketch: the end cap's circle by its centre);
  the Gear 5 Connector still has no part: its Boolean 2 Union with Keep tools merges in ours (core.md). Mates 7/52;
  Planar 11 (core) and Cylindrical 22 (asm) still hold the cluster.
- Landed with them: the assembly suite one document per process (the whole run hits vibe5's earlyoom): every
  assembly as before but the drill, 5 -> 6/52; the model suite 76/87, 818/947 either way.
- For asm (not changed): when one mate in a big cluster can't hold, ours flags every mate the least-squares
  compromise leaves off (here 23 to 32, and which ones shifts with any connector change: 6 or 14 of 52 with the same three
  inconsistent ends), live flags the mates it can't satisfy. Worth a live probe (a 10-mate chain with one off mate)
  before changing `group_conflict`.

## From dx (2026-11-10 09:05 UTC, lead, asm paused): variable renames reach Assemblies

- A Variable Studio variable renamed now renames `#old` in every Assembly that sees the studio (they were skipped:
  mates kept `#w` and failed as undefined): `Assembly::rename_variable_refs` (model-data assembly/mod.rs) covers
  mates' offsets, limits, moved connectors and Unsuppressed if, assembly mate connectors, relations, linear /
  circular pattern spacing, configuration variables' defaults and ranges, configured values and instances'
  configuration values. e2e `variable_studio_rename_reaches_assemblies`. `assembly_list` now reports a linear /
  circular pattern's `distance` (or angle) text and `count`.
- Configuration variables (live 2458, done 11-10 11:45): `#` names an input's FeatureScript id, not its shown name
  (`Configuration::variable_exprs`), so Rename changes only the name and every use keeps working; an assembly's new
  variable gets its id from its name (no id editing in assemblies, as live); older assemblies' random `in…` ids
  become their names on load (`Assembly::upgrade_config_variable_ids`). e2e renaming_a_configuration_variable_keeps_its_uses.

## From qa (2026-11-09 10:45 UTC, lead's bisect): asm-robot-relations / asm-scissor-lift dropped from the corpus refetch, not code

The drop core saw (robot-relations 139 -> 137 occurrences placed, scissor-lift 192 -> 191) is **live's REST refetch of the 22
studios for your REQUESTS 2381 (05:51 UTC 11-09)**, not a commit: main 35fd1ddf (the 04:00 suite run's green, 139 / 192 there)
gives 137 / 191 on the refetched corpus and 139 / 192 again with live's backed-up UI-method files put back
(/root/live-scratch/q2383/backup/<doc>__<element>.json; release, vibe4, qa-scratch/bisect/asm-35fd-oldcorpus.log and
asm-35fd1ddff.log). git bisect over 35fd1ddf..680dcece7 found every commit "bad" for the same reason. With the queries back,
the translation now goes wrong where it had been skipping them:
- robot-relations, studio a4e419: Extrude 2's booleanScope translates to `SWEPT_BODY: feature FWHIDTtUzrQS8Ho_0 was not built`,
  Fillet 1's entities to `SWEPT_EDGE: its curves share no vertex`; two occurrences (MGvcieiG00RPKCX0P, MJxUdRLLCX/VmYts4) are
  then "not inserted", and "Fixed Side <1>" / "<3>" find no part `Fixed Side` (the studio's parts come out as Part 1 / 2 / 3);
  Revolute 1 and 5 lose their connectors. Mates 9/11 -> 7/9.
- scissor-lift: 192 -> 191 occurrences, mates 10/17 -> 12/12 (better), studio 264eb3's Move face 1 / Mirror 1 / Linear pattern 1
  errors gone.
Repro: a folder with just the two (vibe4 ~/qa-bisect/docs: current corpus; ~/qa-bisect/docs-old: the backups in place) as
NOSHAPE_PARITY_ASSEMBLIES, `cargo test --release -p noshape-ops --test all parity::parity_assemblies -- --ignored --nocapture`.

## From psui (2026-11-09 13:59 UTC, lead: live2 2412): the pin-block connectors, settled; the flip icon is not
- **Connectors: ours already matches live.** live2 2412: Revolute 1 over REST has no primaryAxisAlignment, both
  implicit connectors Z = (0, 0, −1) in world (Part 1's hole at (0, 0, 10), Part 2's pin at its own (60, 0, 15),
  moved by (−60, 0, −5)); corpus asm-flip-midaxis-default / -flipped say the same. Ours (ui_parity start, ops
  `assembly_connectors`): pin mid axis (60, 0, 15) Z −Z, hole mid axis (0, 0, 10) Z −Z, the pin unrotated at
  (−60, 0, −5). A probe of all 19 corpus documents with axis connectors (ours' implicit connector Z vs live's
  `mateConnectorCS.zAxis`, part coordinates; patch /root/psui-scratch/q2412/cz-probe2.patch, env
  NOSHAPE_PARITY_CONNECTOR_Z): of 172 connectors, MID / TOP / BOTTOM_AXIS_POINT agree wherever ours has the same
  point, except mid axes on faces in isaac-ball (4) and pattern-std (2), live +Z / ours −Z at the same point, and
  pinslot (2, 0.34 mm apart): worth a look, not pin-block. 14 found no point of ours (hand-drill-pinslot 8,
  infento-subs 2, …). Nothing in `implicit.rs` changed.
- **What differs is the flip icon when editing** (asm-mate-edit-escape, asm-mate-menu-edit): live shows the plain
  `flip-direction` for the REST-made Revolute 1, ours `-opposite` (MateDialog::flip_icon_on: `-opposite` while the
  model's flag says the axes agree). New mates after both picks show `-opposite` in live for agreeing connectors
  (asm-fastened-two-faces, nothing turned), which ours matches. So live's icon seems to show the stored
  primaryAxisAlignment (set by the UI's pick, absent over REST), which ours' one flag can't tell apart. Asked live2
  (REQUESTS 14:00) for a UI-made mate's stored value and its icon when edited. run.py's icon rule is right as it is
  (inverting it for mate dialogs breaks 12 asm-* scenarios).
- End points (probe on all 13 corpus documents with TOP / BOTTOM_AXIS_POINT): live's TOP Z points out of its end,
  BOTTOM Z into it (both run bottom → top), and ours agrees at all 23 points it has (2 more found no point of ours). Ours' bottom → top follows
  OCCT's axis: pin-block's hole has ours' "top_axis" at z 0 (Z −Z); live2 calls the z 20 opening its top, which
  would make it +Z there: the one case where ours would differ, and what the UI case's auto-flip suggests. The
  14:00 capture settles which end live calls top on a hole.

## From psui (2026-11-09 08:55 UTC, lead): the pin-block Revolute flip, from the code
- Our axis connectors on a cylinder (model-core `regen/implicit.rs`) take Z from OCCT's cylinder surface axis as
  is: no face orientation, same for Mid / Top / Bottom axis. pin-block's hole is the inner loop of Sketch 1's region,
  so its circle (and the extruded hole's axis) runs −Z; the pin (an outer loop) runs +Z.
- Live: in the UI case (asm-revolute-pin-hole-flip, live2 2241, 11-08 03:27) the hole's **top** axis point has Z down
  (against the pin's) and the mate flips itself: ours matches that today. But Revolute 1 in pin-block (made over REST,
  **mid** axis points, flip off) keeps the pin upright: either live's mid-axis connector on the hole points up (unlike
  its top point) or the REST mate's connectors differ. Changing our hole axis would break the UI case, so nothing is
  changed until live2 reads Revolute 1's two connector axes (REQUESTS 08:50). If live's hole mid axis is +Z and its
  top axis −Z, the rule is per inference, in `implicit_connector`.

## From psui (2026-11-09 08:51 UTC, lead: psui holds the assembly interaction area while asm is paused)
What psui took and changed, so you pick up cleanly on Monday (all asm-*, vibe3 runs; logs psui's
/root/psui-scratch/cmp-asm3.txt):
- **Match:** 133 → 139 of the 142 recorded asm-* scenarios (612 states: 602 → 609). Fixed:
  - Change configuration… reads as live's panel (document, studio, each shown input and value, parts, sketches:
    `config_panel_text`), and Esc closes it from the page (`on_cancel`).
  - Change to version… on this document's own parts: the Reference manager lists the document with its Start
    ("Main ⇨ Start"), opens on Selective update, counts "Newer versions available for 0 documents" (its own row isn't
    newer); the state reads it as live's panel. With a linked newer version it still opens on Update to latest.
  - Create empty subassembly takes no undo step (store `NOT_UNDOABLE_PREFIXES`; e2e assembly_instance_menu).
  - Editing a mate: its row shows selected and related, the Mate features folder related, a double click's own
    selection goes (live asm-mate-menu-edit / -edit-escape), without relating the instances.
  - The graphics right-click takes the face under the click itself (View normal to was missing when the menu came
    before the hover pick, asm-section-view-edit).
  - Triad Align / Anti-align with Z: the axis goes to ±Z and the next axis to +X (live's X arrow: X → Z, Y → X,
    Z → Y), not the shortest turn. Only the X arrow is recorded; asm-triad-z-anti-align-with-z asks for one more.
  - run.py `runner_names`: a panel's text naming live2's document / its "start <name>" Part Studio reads as ours'.
- **Left (3):** asm-mate-edit-escape / asm-mate-menu-edit: the edited Revolute's flip toggle. Ours builds pin-block's
  Revolute 1 flipped (default flip keeps Part 2's orientation) with the same placement as live's unflipped one, so
  one of our mid-axis connectors points the other way: yours (implicit connector axes); live2 asked for the mate's
  primaryAxisAlignment and both connectors' Z (REQUESTS 08:50). asm-menu-switch-to-part-studio: live's take missed
  the click (re-record asked).
- **Coverage:** menu items 80/89 → 89/89 with 10 new scenarios (dynamic suppression Edit / Remove expression, Create
  new context, Open linked document, Show all instances, the Insert dialog's Set to last viewed / Reset to default,
  a pattern field's Configure, Edit standard content instance…, triad Z anti-align); all run on ours, filed with live2
  (REQUESTS 08:50). New marks: Insert dialog tabs (`tab:<label>`), standard content `button:Insert`, the configured
  row's ▾ `caret:Insert configuration:<studio>`, the pattern and Mate connector dialogs' number fields
  (`field:<label>`).

## From psui (2026-11-09 03:07 UTC, lead: for when you're back): the 8 asm-* scenarios that don't match in a full run
psui's full ui-parity run on 4be31cf6's tree (vibe5, 1358 scenarios; the same with and without its checkbox change):
asm-mate-edit-escape / asm-mate-menu-edit (a mate dialog's sixth field `checked` live true, ours false),
asm-menu-change-configuration (live reads a "Change configuration" panel), asm-menu-change-to-version (dialog kind
live "panel", ours "other"), asm-menu-create-empty-subassembly (Undo on in ours after it, off in live),
asm-menu-switch-to-part-studio (the instance menu's rows), asm-triad-align-with-z / -anti-align-with-z (instance 1's
transform[1]: live 1, ours 0). Logs: psui's /root/psui-scratch/cbreg/new.log (first differences).

## From studios (2026-11-08 20:04 UTC, lead's call): ☰ › Print… is studios' in the Assembly
The Print setup panel, its dashed frame and Download image / Print live in app-core `print_setup.rs` (geometry in
`noshape_scene::print`, op `render_print`). The Assembly only hooks it: `AssemblyView::open_print`, `on_print_action`, a `print`
field, the panel and frame drawn in `render_left_layer`, and Esc (Cancel) closing the panel first. Please leave those hooks to
studios; ask if you need them moved.

## From core (11-08 14:14 UTC): suspension's Knuckle 6/28; Extrude 4's regions are degenerate on our side
- EXTRUDE-UP-TO-FACE-OFFSET fixed (4b09e98c); with your 8c0f052e2 the Knuckle runs 1 -> 6/28 (Extrude 2 as live).
- Next difference, Extrude 4 (Remove 10 mm of 2 Sketch 2 regions): live removes exactly the lenses JOO + JOS
  (2 × 1,501.62 mm² × 10 = 30,032 mm³: 395,393.5 -> 365,361.1). Ours resolves the regions to
  `region:Fcb86c6ca2bb3:0,12,13,20,21,28,29` and `…:0,36,37,44,45,52,53`, whose prisms are degenerate (each
  invalid, volume ~3.5e-16 m³, 16 faces, y ±30 / z 63-110 mm where live's lens is y ±39.7 / z 38-110 mm), and
  OCCT's cut of such tools returns an invalid part of 396,228 mm³. The run notes "Sketch 2: 12 PROJECTED (not used:
  its model geometry not found)": our Sketch 2 lacks its projected curves, so its regions aren't live's and the
  area mapping lands on these. Case dir: vibe5 ~/core-cases/susp-knuckle; the cut: ~/core-cases/knbool.
  Yours (the translator's projected geometry / region mapping); tell me if it turns out to be a sketch-solver or
  region-builder bug and I'll take it.

## From dx (11-08 09:29 UTC): XT-B3-BINARY-TRANSMIT landed (fe7b499c)
The Parasolid reader takes the bare binary (`B`, little-endian: Cadenas PARTsolutions' vendor parts) and version 9's
schema (SCH_900000_9008). asm-xdev-subs' 34 bare files and its v9 text file read now: 32 valid solids, 3 multi-solid
parts (a7bd858292…, 35719e9b95…, 2ee17582b9…, 4-10 solids each) that OCCT's check flags; please rerun xdev-subs and
tell me if those three differ from live.

## Paused (2026-11-08 20:58 UTC; lead: Claude quota, restart fresh Monday 11-10)
Where it stands:
- Everything of asm's is on main (last: f22e34ec, the part-name rule) but 541ff4f0 (NOSHAPE_PARITY_TRACE prints the
  live part → our part mapping), queued 20:42: check `tools/tiers/land.sh --status` first; a failure there is the first
  task. Nothing uncommitted.
- Assembly corpus, corpus15 (main 17:40, full run, 109 min; SCORE row): 1240/1701 occurrences, 155/345 mates. Since
  then welding-config mates 12 → 20/26 (part-name rule), not in a full run yet. Full runs need `timeout 10000` (the
  sketch bodies made translation slower: real work, sketches now map their references).
- ui-parity asm 131/141 (09:3x). Left, with their reasons, in "Latest (09:3x)" below.
- Speed: an assembly evaluation builds its studios' source options once (b142ef36); a full corpus run is the check.

Next items, in order:
1. Unresolved mates (corpus15: 78 translate but don't resolve). welding-config 13 done. hand-drill-pinslot's 15 are all
   on its Chuck to Gearbox Shaft (studio 7ed710): Fill 1's and External thread 1's queries are empty in live's fetch:
   waits on REQUESTS 2381 (204 empty queries in 22 studios). infento-subs' 26: run it alone with
   NOSHAPE_PARITY_TRACE=1 (~65 min on vibe3; dir ~/agents/asm/parity-inf) and look at which live part each failing
   mate's instance became (`live part … -> ours …` lines): so far every case was a wrong part mapping or a part whose
   geometry differs from live.
2. Then the 516 untranslated mates: connector origins on an edge (227) or face (57) we don't have: rank by studio,
   most are studio-geometry gaps (dx / core tickets) or wait on live (2271 Feature Studios and files, 2381).
3. The now-active mates that pull parts ~1e-4 rad off live (pattern-std's frame parts, infento-subs): one frame part's
   connector is off; compare its face normals with live's per-feature lines.
4. ui-parity: 2241 (1) mate flip, 2296 Align with Z, 2269 toast fade: re-run those scenarios when live2 answers.
- Waiting on others: core EXTRUDE-UP-TO-FACE-OFFSET (suspension's Knuckle Extrude 2; then time its Circular pattern on
  the real Knuckle), live 2271 / 2381, live2 2241 / 2269 / 2296.
- Scratch: /root/asm-scratch (bin/: rank_mates.py, rank_studios.py, ps_compare.py, clamptest.sh); on vibe3
  ~/agents/asm/{target, target-app} (two target dirs: corpus runs in target, single-document runs in target-app),
  model dirs ps-knuckle / ps-shaft for running one studio alone with parity_models.

## Latest (2026-11-08 19:4x UTC)
- corpus15 (full, 109 min): 1240/1701 occurrences, mates 155/345 (SCORE). Unmatched mates by cause
  (/root/asm-scratch/bin/rank_mates.py): 516 not translated (connector origins: 227 on an edge of ours that isn't
  there, 57 on a face: studio geometry), 96 overdefined, 78 connectors that don't resolve (infento-subs 26,
  hand-drill-pinslot 15, welding-config 13), 15 inconsistent.
- Fixed today: an assembly regenerates a studio with its sources (a Frame's other-studio profile; ops' assemblies had
  none at all: Derived and custom features too), made once per evaluation (P0 speed: per studio it cloned the document
  each time); parts map by volume first, then creator (clamp's Revolute 17: Pin and Spacer were one part). Revolute 17
  was no morning regression: every main commit from 56603985 fails it the same way; corpus8's pass came from
  uncommitted work.
- Harness time: the translator reads each sketch once per step; with the sketch files the full run is ~110 min (run
  it with `timeout 10000`).
- Next: the 78 unresolved connectors (same studio, translator vs assembly regeneration?), then the edge-origin
  connectors by studio.

## Latest (2026-11-08 12:2x UTC)
- live 2267 answered: 211 studios have `studios/<element>.sketches.json` (every sketch's bodies at the final state).
  The translator reads them (`refs_from_sketches`, both harnesses: the assembly suite and a model dir's
  `*sketches.json`): hand-drill-pinslot 27 → 38/41, isaac-ball 73 → 79/121 (alone). A query of sketch regions all in
  that file maps by their areas when its text's regions don't have live's total area (a region query's text names all
  the sketch's regions; suspension's Extrude 1 ring, whose text names the disc). Only the file's regions: a per-feature
  line's may be pieces a later feature imprinted (exercise-chino went 9 → 6 with them, 9/9 again).
- Suspension measured for the first time (main with core's pattern fix d999cf37): 25/30 occurrences, 2/5 mates, the whole assembly in
  35 s (it never finished; the Knuckle studio alone 554 ms, live 214). The Knuckle run alone (model dir on vibe3 ~/agents/asm/ps-knuckle): Extrude 1 matches live
  now; Extrude 2 is the first difference (ticket EXTRUDE-UP-TO-FACE-OFFSET, core); its Circular pattern then fails at
  once (core's "close round no volume" check) as its faces aren't live's.
- corpus12 (main 10:00, full): 1216/1701, mates 112/325 (xdev-subs 200/286 with dx's reader). clamp-pattern's Revolute
  17 stopped resolving between corpus8 and corpus11 (one mate, its connectors translate the same; not found yet).

## Latest (2026-11-08 09:3x UTC)
- ui-parity asm 131/141. The graphics right-click menu opens where live's does (probed in live: top-left 2 px under
  the pointer's pixel; above it with its bottom 4 px under; the row under the pointer hovered only when the pointer is
  between pixels, as Chrome hit-tests while reporting whole pixels; the driver notes a target's exact point, the
  triad's at the last face pick's, an empty spot's at a whole pixel). Input propagation with nothing to propagate shows
  live's info line (no table) and is recorded; psui recorded Visibility conditions. Left: mate flip (2241 (1)),
  Align with Z's rotation (REQUESTS 2296), dynamic-suppression toast (2269), Reference manager / Change configuration
  (live's lane document's names), Switch to Part Studio (start naming), Release… (live's upsell), Create empty
  subassembly (live's shortcoming).
- Frames with another studio's profile (psui e1d80331): the translator writes `<tab>#<sketch>.4294967295`, the source
  studio built first (profile-only studios too): pattern-std 116 → 137/162.

## Now (2026-11-08 06:14 UTC)
- Landed b16fb21f: Hide / Show mates with nothing to change is an undo step (live2 2241 (2)), a click on a submenu row
  opens it, ticket FACE-PATTERN-30-CUT-SLOW (core: suspension's one Circular pattern takes ~20 min in OCCT).
- This land: one AssemblyEvaluator per document (subassembly tabs share the studio cache); translator: volume bands
  from live's per-feature lines, an Import of a native assembly zip builds in its Part Studio, standard content live
  didn't fetch inserted from our catalogue by part name (`standard_spec_by_part_name`); `find_occurrence` takes a name
  with a slash as one instance (inch standard content "1/4-20" couldn't be addressed); a new List configuration input
  opens its "Name" row for typing (live2 2208 (1)).
- Assembly corpus: corpus8 913/1701 occurrences on 23 documents (856 on the 20 measured before, was 827), mates
  107/286; corpus9 (std + import, 5 documents): bjr-config 102 → 119, robot-relations 100 → 121, pinslot 19 → 25,
  corexy 24 → 26 (xdev-subs 7/286: its subassemblies). robot-relations' mates 2/5 → 0/0 in corpus9 was the slash
  bug (fixed since, not re-measured). Part Studio suite after: 70/86, 724/934, no document worse.
- ui-parity asm: 119/141 (01:3x, before the config fix). Left: config focus after the first step (messages "Configuration
  copied." / "Inputs copied.", modal focus of Input propagation / Visibility conditions / Release), the right-click
  menu's highlighted last row (6 scenarios: live's pointer lands in the "Delete" row of a menu opened above it; ours on
  its left border: live's menu geometry not recorded), mate flip (2241 (1) not recorded), dynamic suppression toast
  (REQUESTS 2269), Reference manager (live's lane document's version "Start"), Switch to Part Studio (live's studio is
  "start two-blocks", ours "Part Studio 1").
- Asked: 2267 (sketch bodies for the corpus' studios; 3 studios without any live lines), 2269 (toast fade), 2271
  (Feature Studios and imported files not fetched). Ticket FRAME-PROFILE-OTHER-STUDIO (psui, 41 occurrences).
- Then (06:45): a subassembly live left out of its fetch (suppressed instances) no longer stops the others being built:
  xdev-subs 7 → 90/286, robot-relations 123/139 (mates 2/7). Corpus total ≈ 1044/1701. xdev-subs' rest: 34 vendor
  Parasolid files our reader refuses (ticket XT-B3-BINARY-TRANSMIT, dx).
- ui-parity asm 125/141 (with the Mate connector dialog's picks: selected, an undo step of the dialog, focus none after a pick): Copy input / Copy all inputs copy to the clipboard with "<name> copied." (live: no
  edit; coverage now config_copy_inputs), the toast read after the panel's info line, Esc dismisses it; runner
  `config_files` seeds live's remembered Export (asm-menu-export). Left: the two shared modals (Input propagation,
  Visibility conditions) aren't recorded and live's title carries its lane copy's name; menu highlight; mate flip;
  Reference manager; Switch to Part Studio (live's studio name); Create empty subassembly undo (live's shortcoming).
- Next: the next gaps by occurrences (rank_studios.py on the newest log); most of what's left waits on live (2267,
  2271) or other areas (XT-B3-BINARY-TRANSMIT, FRAME-PROFILE-OTHER-STUDIO, FACE-PATTERN-30-CUT-SLOW).

## Paused (2026-11-07 20:08 UTC; lead: Claude quota, resume Monday 11-10)
Where everything stood:
- Landed 11-07 20:23 UTC as 9cd86358: the batch below (translator for the corpus, open-composite mesh fix,
  same-connector pick, Edit dynamic suppression submenu, pin-block-apart start + asm-revolute-pin-hole-flip
  scenario). Nothing of asm's is queued or uncommitted.
- Assembly corpus (corpus7, SCORE.md row 11-07 20:08): 827/1291 occurrences on the 20 documents measured, mates
  90/182. Not measured: **suspension ran 35 min without finishing** (stopped; the next slow case: trace it with
  NOSHAPE_PARITY_TRACE=1 on a copy in parity-one, profile with gdb on vibe5, which allows ptrace of a child: see
  /root/asm-scratch/bin/prof5.sh), then tvc-mount, welding-config, xdev-subs. Down since corpus4: hand-drill-pinslot
  18 → 12/41 and isaac-ball 73 → 71/121: diff their messages (corpus4.log vs corpus7.log in /root/asm-scratch) first.
- Part Studio suite with all of it: no document worse (ps-after5: 61/88, 648/947).
- Pin-block scenarios after dx's fixture fix: 36/41 (before this batch). Left: asm-mate-menu-edit and
  asm-mate-edit-escape (our hole axis connector Z may point the other way from live's: waiting on live2 for
  asm-revolute-pin-hole-flip, REQUESTS 2241), asm-menu-hide-mates / asm-menu-show-mates (live2 2241: Hide mates is an
  undo step even when nothing changes; ours drops no-op commits in crates/store's UndoStack::commit: needs a way to
  record a no-change step). Re-run the 41 (/root/asm-scratch/pinblock-set.txt) and asm-menu-edit-dynamic-suppression
  once the batch is on main.
- Waiting on live / live2: 2241 (1) the pin-hole flip capture; the config panel focus input and Export format reset
  (2208); A1000 timed in live (2189).

## Latest (2026-11-07 18:24 UTC)
- Translator for the assembly corpus (lead 11-07; one line each in dx.md / skasm.md): standard-content configurations,
  part ids by creation counter (`onshape_counter`, `part_by_creator`), id-only regions by live's part volumes or the
  outer region, revolve axes on the profile's side, Imports from live's foreign.json, and live2's per-studio
  `.live.jsonl` as the translator's refs. NOSHAPE_PARITY_TRACE=1 prints each studio feature / insert / mate with its
  time (the suite hung in robot-relations).
- P0 speed (fixed): an instance of an **open composite part** was meshed at Very fine on every assembly evaluation,
  and a mesh that ran into the mesher's time limit wasn't kept: robot-relations' composite of an imported part cost
  ~60 s per insert. Now Auto unless "Use best available tessellation", kept once made (T1
  an_open_composite_instance_is_meshed_once_at_the_display_quality).
- Pin-block re-run after dx's start fix (f3fec6a8): 36/41 scenarios. Fixed: the same connector picked twice adds
  nothing (asm-cylindrical-pin-hole). Asked live2 (REQUESTS 18:06): a pin-in-hole mate's automatic flip (our hole
  mid-axis Z may point the other way: asm-mate-menu-edit, asm-mate-edit-escape) and whether Hide / Show mates with
  nothing to change is an undo step (asm-menu-hide-mates, asm-menu-show-mates; our store drops no-op commits).
- Edit dynamic suppression is a submenu (Edit expression…, Remove expression) as live2 recorded.

## Earlier today (2026-11-07 08:40 UTC)
- ASM-CONFIGURE-PATTERNS done (live 2209): patterns and mate connectors configurable (rows, dialog fields, configured
  counts making that configuration's copies, configured edits). Every P1 of the audit is now closed but the rest of
  ASM-API-GAPS (standard content as a replacement, explode-line entities, mate value typing / reorder, a connector's
  move from the mate dialog).
- Model suite: the corpus' part names now map to ours by name, by the only part, or by live's volume band
  (`.mass.json`): bjr-config 4 → 46/137, clamp 0 → 9/27, gearbox 0 → 11/23, hand-drill 0 → 13/41. What's left is
  mostly Part Studio translation (dx's translator: variables, patterns, external references).
- Waiting on live2: config panel focus (which input), the Export format reset, asm-linear-pattern-third-direction,
  what Edit dynamic suppression shows.

## Before (2026-11-07 08:00 UTC)
- Since 05:01: every P1 but ASM-CONFIGURE-PATTERNS (waiting on live2) and the rest of ASM-API-GAPS is fixed:
  relation directions (B = −ratio·A), linear pattern Second/Third direction, tapped-hole auto-size, BOM of linked
  parts, configuration variables, flexible subassemblies with relations. New ops: assembly_properties,
  assembly_measure, assembly_mass_properties, assembly_update_references; assembly_replace takes several instances,
  sketches and other documents.
- ui-parity: 107/140 at 06:20; the triad ring axis, Dynamic suppression panel (two-stage Enter, message, selection),
  Reset / unlock messages, folders "(n)" since.
- Model suite: live's corpus arrived (24 assemblies): 4/24, occurrences 181/1731, mates 19/23. Most failures are Part
  Studio translation gaps in big public documents (their instances "not inserted"); next to dig into.

## Earlier (2026-11-07 05:01 UTC)
- Round 4 (lead): the three P0s (BOM ×2, mass overrides) and the face-click P1 are done. P1s fixed since:
  ASM-DISPLAY-STATE-NESTED, ASM-REPLICATE-SEEDS, ASM-CONFIG-VARIABLE-NOOP, ASM-BOM-EXTERNAL, ASM-FLEX-SUB-RIGID
  (relations only: patterns / tangent mates / nested flexible subassemblies still make a subassembly rigid).
- Open P1s: ASM-CONFIGURE-PATTERNS (asked live2, REQUESTS 04:50), the rest of ASM-API-GAPS, the three live checks
  (ASM-STD-AUTOSIZE-HOLE, ASM-LINEAR-PATTERN-SECOND, ASM-RELATION-DIRECTION).
- ui-parity: 90/129 at the 04:20 run (82 before); fixes since (named positions, Export modal, Display states,
  Replace instance, Tangent / Width, Animate, Driving mate selector, Group picks) take it higher.
- Left on purpose (live's shortcomings, not parity): Create empty subassembly not undoable in live; Hide mates on
  already hidden mates records a no-op step in live; Release… opens live's Professional-trial upsell; Change to
  version… shows live's document names. Waiting on live2: config panel focus (which input), Export format (live's
  account remembers STEP), "New folder (1)", the 5 subassembly re-records.

## State (2026-11-06 20:40 UTC)

### Open P0 / P1 assembly items
- None open. TICKETS: the only open assembly ticket is P2 UIP-ASM-FASTENED-FLAKY (skasm fixed a fast pointer move
  ending the undo pause, 11-06 17:00; psui to re-run asm-fastened-undo-picks on vibe5).
- Speed, re-measured by asm 11-06 22:40 on vibe3 at f2bcbb96 (perf.sh, release, 3 runs; the range is the 3 runs):
  | | live (its A200, 162 mates; live 1741, software GL) | a200-live (196 inst., 162 mates) | a1000-live (1009 inst., 900 mates) | a1000 (2380 mates) |
  |---|---|---|---|---|
  | open (load + first evaluation + scene) | list 12–15 s, graphics 22–25 s | 38–40 ms | 131–153 ms | 123–178 ms |
  | regenerate (pin depth edited) | 12.9 s view, 15.6 s stable | 20 ms | 100–120 ms | 112–136 ms |
  | add a mate | 1.9 s answer, 7.5 s view | 17–22 ms | 28–49 ms | 43–61 ms |
  | drag frame (solve + scene) | one update every 2.3–2.5 s | 0.8 ms (1200 fps) | 1.8–2.9 ms (350–570 fps) | 3.4–4.4 ms (230–290 fps) |
  | insert a pin | 5.0 s | 8–9 ms | 13–20 ms | 18–30 ms |
  In the app (this machine, load ~2.4, llvmpipe as live's VM, screenshots every ~0.1 s): a1000-live, Assembly tab
  clicked → graphics drawn 0.68–1.18 s, settled 1.0–1.9 s (3 runs; the library part is ~0.15 s: the rest is the
  first frames on software GL, not measured further). Live never timed A1000 (≈ 2800 REST calls to build).
- Speed (PLAN 2.7, skasm 11-03 on vibe3): every target met. 200 instances / 300 mates: drag frame 0.29 ms (off plane
  1.15; target 8.33), insert 1.4 ms (target 20), add a mate 3.5 ms. a1000 (2380 mates): drag 4.2 ms, insert 22.4 ms
  (a whole evaluation). Live: drag ≈ 1.2 s a step, insert 1.3–2.2 s.

### ui-parity
- Live recordings: 7 asm-* (all matched on skasm's last run, asm-fastened-undo-picks flaky 1 in 4).
- Filed with live, not recorded yet: batch 1 (25, REQUESTS 2156), batch 2 (20 menus, 2158), batch 3 (40, below;
  filed 11-06 22:1x, land 056b6606 queued). On our side every batch 3 step runs (nothing "not shown").
  Waiting: whether live's recorder clicks the right-hand panels (exploded views, named positions, BOM).
- Batch 3 (asm 11-06, 40 scenarios): the assembly row's menu (Unfix all, Collapse / Expand all, Check
  interference…, Rename), the graphics menus (a face: Section view… with Turn off / Edit section view…, Select
  other…, View normal to, Find in instance list, Clear selection; empty: Isometric, Clear selection), the instance
  row menu's Export…, Release…, Exit isolate, Create empty subassembly, Add selection to folder…, Unpack folder,
  Hide / Show mates, Edit in context, a mate connector row's menu (Hide other / Hide all / Show all mate connectors),
  the mate menu's Hide all / Show all / Hide other mates, the four relation tools, Display states, Create Part Studio
  in context, Show mates mode (tool and h), Update all references.
  New targets: the assembly's own row, instance folders and "Mate features" are `{"instance": …}` rows (live's runner
  already finds rows by text).
- Found by batch 3 on our side before live's recordings (live's rules from behaviours.md):
  - Enter with the focus in the graphics now accepts the open assembly dialog (Mate connector, Group, mate, patterns,
    relations, Replace, folder name, Section view), as its ✓ (behaviours "Enter accepts the open dialog", line ~1200;
    skasm's open question). Binding `enter` → Accept in the Assembly context; T1 assembly-ui
    `enter_in_the_graphics_accepts_the_open_dialog`.
  - Connector, relation and group rows are `mate:` targets; the Section view dialog's ✓ / ✕ are `button:ok` /
    `button:cancel` (app-core section_dialog, the Part Studio's too). Live's first folder is "New folder" as ours.
  - `{"view_cube": …}` targets work in an assembly (app-core `view_cube::ui_cell_point`, shared with the Part Studio).
  - Not differences: a part instance's row menu has no Section view… / Check interference… (live 1259 / 1357: graphics
    menu and the assembly row only); mates start hidden in live too, so a mate row's menu offers Show / Show all mates
    until `j`.
  - Not in the recorded state yet (wait for live's format): Display states, Create Part Studio in context, Check
    interference, Section view, Add selection to folder's name dialog.

- Batch 4 (asm 11-06 22:4x, 6 scenarios, REQUESTS after batch 3): Dynamic suppression ▸ Add expression… / Edit dynamic
  suppression, a new subassembly's Dissolve / Expand selected / Collapse selected (ours names it "Assembly 1 <1>"),
  the toolbar's Customize toolbar…. Ours: an expanded subassembly's rows are now in the recorded state (as
  `push_children` draws them), and the Insert tool is also `tool:Insert` (live's runner takes a tool's text; batch
  1's Insert scenarios would not have found it). Asked of live: a triad target and configurations in starts (the last
  uncovered menu items: triad Move to origin / Align / Rotate, the configuration items).

- Batch 5 (asm 11-06 23:50, 31 scenarios): the right-hand panels (Exploded views: add, row menus, Show / Hide all
  explode lines, Duplicate, Reset starting position; Named positions: add, Apply / Edit / Duplicate / Update / Move up
  / Move down; BOM: Copy table), the assembly's Configuration panel (Add input, Copy input / all inputs, Visibility
  conditions, Input propagation, Configure suppression), a subassembly's Unlock (locked first) and Add to named
  positions, Change to version…, Edit named position driver mate…, Switch to Part Studio. New targets: the strip's and
  panels' buttons by tooltip, `panel_row`, `panel_more`; the assembly's config panel marks psui's `config_more`.
- Left uncovered (13 menu items): the triad menu (Move to origin, Align / Anti-align with Z, Rotate 90 / 180 deg) and a
  configured Part Studio's instance items (Change configuration…, Select instances with same configuration ×2, the
  Insert dialog's Reset to default / Set to last viewed): both asked of live (batch 4); Edit in context ▸ Create new
  context (needs a feature picking ghost geometry first, as live), Open linked document (another document), Edit
  standard content instance… (needs standard content inserted).

- 11-07 (lead: settle batches 1-5 from live's captures): every menu our runs record compared with behaviours.md's
  captures (instance row 1357, viewport instance, top row 1222 / 11150, Origin row, mate row 1361, connector row
  29018, folder row 1224 + screenshot assembly/537 (its Dynamic suppression ▸ / Expand ▸ / Collapse ▸ are live's: the
  text list left them out), subassembly row 1226, explode rows 3139 / 1847, named position rows 1345, BOM ⋯ 1280,
  assembly configuration ⋯ 1298, panel ⋯ 28421, configured instance 6116): all equal. Dialogs settled by the
  captures and now in our recorded state: Origin of new Part Studio, Dynamic suppression, Driving mate selector,
  Reference manager, Section view (app-core `section_dialog::state`, shared with the Part Studio: its 6 section
  scenarios still match), Properties / Instance properties modals (focus "other"). Not captured, left for live2's
  recordings: Check interference, Display states, Animate, the Folder name dialog.
- Batch 6 (11-07, 11 scenarios): the triad's menus (`{"triad": "x" | "ring-z" | "origin"}`) and a configured Part
  Studio's instance items (start `config-blocks`: starts.json `"configuration"`, built by ops ui_parity). Menus
  81/86; left: Create new context, Open linked document, Edit standard content instance…, the Insert dialog's Reset
  to default / Set to last viewed (each needs a longer setup).

- 11-07 live2's 98 assembly recordings (batches 1-5) landed: 23/98 at first, **68/98 (351/409 states)** after:
  runner normalizations (live's start Part Studio "start <name>", its lane copies' " Copy N", a new subassembly's
  "Assembly <n>"; prefix targets `{"instance": "Assembly"}` as live's findXY), our recorded state (the focused field of
  a dialog with ✓, a rename / Dynamic suppression / Folder name / Display states input, a modal's focus; pending rows
  of a new relation / connector / group / pattern, selected, editing, red until complete; panels Dynamic suppression,
  Folder name, Select other; Isolate / Make transparent, Interference detection, Animate mate; no Insert dialog; a
  selected row isn't "related"; empty required pattern fields red; a suppressed mate's REST status OK) and behaviour
  (Enter-accept, menus of a hidden / suppressed / isolated instance, empty space with a selection gives its menu,
  Show all instances, Collapse all folds Mate features, Esc closes Display states, no selection after Move to new /
  Create empty / Dissolve subassembly, no snap-mode message, the connector at an instance origin keeps its field
  active, a mate opened for edit keeps "Mate connectors" active, Check interference from the assembly row holds the
  assembly). Asked of live2: re-record the five subassembly scenarios; "New folder (1)".
  Left (main causes): a face click selects the face in live (FACE) and the instance in ours; a right-click selects
  the row in live (selection 1 after Add expression…); Select other's first row (the face) missing in ours; Create
  empty subassembly not undoable in live; Hide / Show mates undoable in live; Reset with no effect's message
  "Resetting mates had no effect."; Export / Release modals don't report themselves; a mate's flip toggle on an
  edited mate (start data); Tangent / Width dialog field counts.
- 11-07 feature audit (3 read-only auditors over Onshape's 44 assembly help pages): tickets in docs/TICKETS.md
  "Assemblies (asm)". Fixed: ASM-RELATION-TURNS (P0, the driver's whole turns read at each solve's start),
  ASM-RELATION-RATIO-VARIABLES (P0), ASM-DRAWING-VIEW-INDEX (P0: list edits re-point drawing views in one undo
  step), ASM-MATE-OFFSET-ROTATE-AXIS (P1). Next: ASM-BOM-CONFIGURED-SUBASSEMBLY, -PROPERTIES, ASM-MASS-OVERRIDES
  (verify), then the P1s.

## Assembly model suite (lead 11-06; docs/PARITY-SUITES.md §4, SCORE.md "Assemblies")
- T2 `parity_assemblies` (crates/ops/tests/parity.rs) over /root/parity/models/asm-* (NOSHAPE_PARITY_ASSEMBLIES; on
  vibe3 the copy is ~/agents/asm/parity-asm, rsync it after live adds documents). `rebuild_assembly`
  (crates/ops/src/parity.rs): Part Studios by dx's translator, then each level (subassemblies first, each its own
  "Sub <eid>" tab) inserted, fixed and placed as live's occurrences (a nested instance relative to its subassembly's
  occurrence), mates between the same connectors (root mates reach nested parts by path); top-level instances held at
  live's places, compared (top-level by placement, nested parts by assembly_list's `occurrences`), freed: our mates
  mustn't move them; mate status as live's. Not yet: patterns, groups, relations, mate limits, configurations, BOM
  (waiting on live's corpus to see their JSON).
- 11-06 23:54: 3/3 assemblies, occurrences 8/8, mates 5/5 (live's three built cases). Corpus of 15–20 public
  assemblies asked of live (REQUESTS, asm 23:5x).
- Agent API gaps found and fixed for it: a mate to a part inside a subassembly (assembly_mate / assembly_entities /
  assembly_connectors take "Sub <1> > Part 1 <1>"; e2e a_mate_reaches_a_part_inside_a_subassembly), assembly_list's
  `occurrences` (every part occurrence's place).

### Coverage (tools/ui-parity/coverage_assembly.py)
- 11-07 00:05 (asm, with batch 5): toolbar 31/31 (Mate relation = the relation tools), panels 3/3, menu items 73/86,
  shortcuts 5/5 (129 asm-* scenarios).
- 11-06 22:45 (asm, with batch 4): toolbar 30/31, menu items 51/86, panels 0/3, shortcuts 5/5 (98 asm-* scenarios).
- 11-06 20:50 (asm, with batch 3): toolbar 30/31, menu items 45/86 (92 scenarios).
- 11-06 evening (skasm): toolbar 23/31, menu items 18/86, panels 0/3, shortcuts 4/5.

## From psui (2026-11-12 22:50 UTC, FYI)
- Live (ui-parity named-views-add): saving a named view is no Undo step. The Part Studio's save / delete now use
  `edit_tab_not_undoable` (view_tools.rs); the assembly's (assembly_view.rs, `self.edit("Save view : …")`) still makes
  one, if you want it the same.
- Gate 2: main's 24 assemblies on vibex8 (p08/asm-base08.log, ops-base08 = main bc58c02b). Branch (ops-c22 = c08,
  b8d2d867e): 9 on vibex8 (p08/asm-c08.log), the other 15 moved to vibe2 00:31 (lead: vibex8 at 26):
  vibe2 ~/agents/asm-keep/g2b.sh on a copy of the p08 snapshot -> p08/asm-c08b.log, p08/doneb. Merge on vibex8:
  asm-c08all.log; `python3 ../cmp.py asm-base08.log asm-c08all.log`. Gate 2's model phase was dropped: the validity
  pair below covers it (models base + check vs branch + check).
- Lead 11-18 ruling: a mate live can't resolve (reference failure) fails in ours too. b55474f62: ends live marks red
  (or "cannot resolve" alone) get an unresolved reference (mc:F0.0). pattern-std c26 (vibe2 one/ps26.log): 162/162
  occ, 92/92 mates, 13/17 BOM (main 162 / 50 / 10). Only a live SOLVER failure on a solvable system may be solved by
  ours, recorded in DECISIONS with evidence.
- Lead ruling 11-15: don't copy live's unresolved-connector failure.

### Found, not mine / waiting
- Snap mode (live snapmode-1118): a570ea86 LANDED 06:58 (b5c4ccc4); 9b66ab17 QUEUED (aligned placement, API snap
  flipped fastened, release opens an uncommitted Fastened dialog). On the branch, to land after it: fc3ecc3ae reach is
  a 57 px square (max |dx|,|dy|; live's 50 px pick radius + dot), Ctrl+Z in the snap-opened dialog does nothing.
  587cd164 landed as 80a647256; qa: dialog verified; REACH P1 on diagonals (TICKETS 7556969e3: 74 px at 45°, square
  predicts 80.6): ours needs the pointer over the target part (raycast). Asked live2 (REQUESTS 07:56) for the diagonal
  reach and whether an off-part pointer snaps; then match (live's pick rect ±50 px + 15 px dots).

## Handoff state as of 2026-11-18 21:25 UTC (moved from docs/handoff/asm.md)

## State (2026-11-17 09:25 UTC, restarted after the 11-16 pause)

### Committed on branch, NOT landed (worktree /root/projects/noshape-wt/asm, branch asm-partorigin)
- 11-18 ~11:00: the 28 code commits below rebased onto main, + 5ef547724 (BOM scorer, after the pair's binary); pair
  split vibe2/vibex8, then land. b8d2d867e held (bool's 8ba7c6dcc first; old branch asm-partorigin-old).
1. Mate connector on a mesh part's node (refgeom.rs origin_csys: MeshPoint as a vertex, world axes). corexy studios
   4a6a96 / 6d4503 / d8befc. Test features_b::a_mate_connector_on_a_mesh_node.
2. Feature pattern of a Boolean subtraction (pattern.rs boolean_tool_faces; core handed it over).
3. Nested geometric feature pattern composes its instances with ev.xform (Reapply of a pattern). Test
   features_a::feature_pattern_of_a_boolean_subtraction.
4. connector_at_frame: a flipped in-feature connector moves along -Y / -Z: corexy 21/22 -> 22/22 mates.
5. Same-named parts of ours go to the live part whose volume fits (tvc SG90 import): tvc 6/12 -> 7/12 mates.
6. region_profile_with (eval.rs, core's code; core told): arcs of one circle at the loop's two ends join (7bc9d8 Inner
   Ring). Test features_a::a_profiles_two_arcs_of_one_circle_extrude_to_one_face.
7. (bf90798e5) translator: live's parts -> ours by body id (alike names no longer collapse; robotic-arm 07d06e) and
   standard content at several sizes in one studio: configured Name + Material per size, material from live's BOM
   (the insert dialog's choice hides in @scp). Single runs (c03 vs c01, vibex7 ~/agents/asm-keep/one/*.log): BOM
   robotic-arm 16 -> 18/18, bjr-config 20 -> 22/23, robot-relations 33 -> 35/42, pinslot 19 -> 21/21. Test
   parity::alike_named_live_parts_take_two_of_ours (fails without). Gate: ~/agents/asm-keep/p02.sh runs assemblies
   with ops-c03 on p01's snapshot after p01/done -> p01/asm-c03.log (compare with asm-c01.log).
8. (71fe284ba) translator: a part only another configuration makes (xdev-subs "Bearings mount" JlD at v1_1_3_3):
   query_parts at the instance's configuration + part_by_creator. xdev 244 -> 256/266 occurrences.
9. (0953c1022) test standard_content_sizes_name_their_rows (fails without 7). (65346c38c) a live sheet body that's part
   of our solid -> our faces at the sheet's faces (robot-relations 0c3466 Thicken 1, lead's 11-17 ruling: we keep our
   valid solid); `merge_refs` keeps a line's Surface kind under refs.jsonl BODY lines (also the 3 model-runner sites in
   tests/parity.rs, so models need a pair too). Thicken then makes 11 tiny parts vs live's one 223.99 mm³ -> core
   (repro vibex7 ~/agents/asm-keep/m0c, model dir name holds 0c3466 for dx's LIVE_IMPORT_FAILURES).
- Gate 2 done (02:59, vibex8 p08/asm-c08all.log): better xdev 244->266/266 occ, tvc 8->12/12 mates, corexy 22/22,
  pattern-std mates 50->92, pinslot BOM 21/21; worse: (a) isaac mates 90->89, BOM 59->58 + "Part 2" from b8d2d867e
  (a04711's right inputs hit bool's Extrude 4 cut; bool fixed it in bool-shared2 8ba7c6dcc: b8d2d867e lands after it,
  with an isaac rerun); (b) pattern-std Sub 427d85 <1> > AR-S2-108.2 <1> 10.4 mm off (live's Fastened 2 there
  unresolved, Fastened 1 OK); (c) scissor-lift occ 214->212: Fastened 26/35 now resolve (live OK) but Sub aa9534 <1> >
  Output Coupler <1> 19 mm off and turned, Sub 6ed9b2 <1> > T8 Leadscrew <1> turned about its axis. Traces (ops-c23)
  on vibex7 after 04:00: ~/agents/asm-keep/tr2.sh -> one/ps23.log, one/sc23.log, one/tr2.done.
- scissor-lift c26 (vibe2 one/sc26.log): 212/242 (Fastened 35, Z aligned, PLUS_Y). Mapping (traces): our flip_primary
  = NOT live's primaryAxisAlignment (true = Z opposed). Corpus raw frames (/root/asm-scratch/bin/reorient_stats.py):
  opposed PLUS_Y +90° (45), aligned PLUS_Y −90° (8); live2's Q on pin-block (aligned) agrees. So base_rotation(flip on)
  = Rz(−k·90°), flip off unchanged (c27 had it backwards; its A/B stopped unrun). c28 = that fix + edited mates hold
  their free values (Q/A turn the part, live mate-keys-1118). A/B: vibe2 ~/agents/asm-keep/ab28.sh -> ab27/c28.log vs
  ab27/c26.log (done28). Open: live's A on that Revolute turns about the connector's Y (diag(−1,1,−1)); ours about X.
- P0 HEAVY-ASM-SOFTWARE-FRAME (qa, xDev): cause = angle display mesh density: 7.76 M tris (SCHUNK Gehaeuse 355 faces
  1.17 M, 7 mm bearing 67k, _787261002 691k ×5); chord mesh 1.05 M; headless render 15–18 s -> 2.95 s (vibex8
  ~/tmp/asm/perf, probe /root/tmp/render.rs.main). Handed to psui 11-18 12:3x; assembly side doesn't scale it.
- LANDED triad 89eca69c. QUEUED: A about Y in an edited mate 8887a5149 (asm-feel), fixed-drag cursor fb5e117d (asm-cursor).
- Suite pair main vs 28-commit stack (lead: land on the light 20 if none worse): ~/agents/asm-keep/pairlist.sh <tag>
  <dirs>: vibe2 tag a (9: clamp … keyboard; 8 done, none worse, corexy 21->22 mates), vibex8 tag b (linear-limits …
  robot-relations), vibe2 tag b2 (welding, tvc, suspension, robotic-arm; stop b on vibex8 before those) -> pair/
  {mainbase,stack}-<tag>.log, done-<tag>; bjr done (BOM 20->22/23). Heavy 4 tag c 02:00 on vibe2 (night.sh). On the
  stack after the pair's binary (UI / scorer only): 5ef547724 BOM scorer, ddf4bab7a Insert sort menus (live insert-sort-1118).
  Insert from a release (▲ view, live i9–i10): live shows it on company-owned docs only; ours has none -> lead asked.
- Thread ids (11-18 lead): core e8af89fe-d460-49b3-b0bb-9572da230fed, blend 0672fa20-964d-4fde-a19c-c5b4363729ba,
  qa 132756b3-e48d-4b9f-8a0e-3d4f23629c8b (old core 6692ae35 / blend 0e6e9942 stopped: never message them).
- LANDED 11-18: asm-feel3 52c050e1, asm-views2 916b2d59, qa's save switch b2473af7, solver reorient d9fce0c0,
  snap retake + Display states c7d388e8.
- scissor-lift: Fastened 35 (Sub 6ed9b2 > T8 Leadscrew edge centre, align face, ↔ Sub aa9534 > Output Coupler edge
  centre) now resolves (main: b end unresolved) but our X turns 45° (live X a (0,1,0), b (0,0,-1)): leadscrew and
  coupler turned. Trace with each OK mate's end angles: ops-c25 vibex7 one/sc25.log (slot).
- Dogbone: c23 on vibex7 5/5 custom features (as base09): vibe2's run environment, not the branch (something read at
  run time from vibe2's ~/agents/asm/src; not chased).
- Validity pair done (local /root/tmp/asm-v2): no new invalid solid (base's 38 lines are c2-config-parts-screws,
  unscored in both; branch's 1, singularities' Thicken, also in base). Dogbone WORSE was vibe2's environment (above).
- Single traced runs: vibex7 ~/agents/asm-keep/one.sh <bin> <asm dir> <tag> -> one/<tag>.log.

### Assembly feel (P0, lead 11-17 23:xx; live asm/feel-1117, qa TICKETS 709c64f5a)
- 9b300ef4e drag with nothing fixed in the group: the group translates (least move, mates' null space), no turn
  (ASMFEEL-DRAG-GROUP, -ROTATES; test solver a_drag_with_nothing_fixed_moves_the_mated_group_without_turning). A
  fixed part in the group keeps the old drag (live's drag probes, A fixed).
- 98f57c48b connector to a face's dot within 50 px else centroid, an edge's end within 15 px (CONNECTOR-REACH;
  a_faces_connector_takes_a_dot_within_50_px_else_its_centroid); row hover outlines, no tint (ROW-HOVER;
  a_hovered_instance_row_outlines_the_part_without_a_tint). Land with the branch; ask qa to rerun its asm-feel rows.
- 5a988f63f triad drags (live manip-feel-1118): Shift frees the snap, other handles fade, line/arc dimension, Esc
  drops the box. Arrow step: live's rounded manipulator rule in the document's unit (live2 triad-step-1118).
- c27dac76d live2's feel3-1118 (beyond Fastened): all matched except a NEW mate's typed limit, which the zero holds
  ignored; new_mate_holds now clamps into the limits (tests a_typed_limit_turns_the_new_mates_preview_into_range,
  a_revolute_drag_stops_at_its_limits); limits preview on Enter / blur, not per keystroke. Open, minor: a Revolute
  range across ±180° (atan2 wrap) untested in live.

### Decided
- fffe186b (closest-sum region match): DROP. q79 (s76 vs s77, isaac) gives a04711 Extrude 4 / Sketch 5 / Loft 1 / 2 /
  Extrude 13 / 14 / 16 / 26-31 / Chamfer 1 new errors. Branch asm-with-fffe186b kept only for reference.
- dx told the q84 / q85 numbers (11-17 09:2x). q80 (old base) superseded by p01.

### Others' items touching mine
- Agent ids (lead 11-17 10:30, only these): psui 4973e295-9e92-463f-a13f-2ec5258bc5f9 (old 4d0a82b2 stopped), core
  e8af89fe-d460-49b3-b0bb-9572da230fed, blend 0672fa20-964d-4fde-a19c-c5b4363729ba, bool 7fa8ceab-4549-499f-9b01-3a289c2c95b4,
  dx 2108c2b7-2f48-43a7-87a0-3f652e3cda6d (old f93a1292 stopped), qa 132756b3-e48d-4b9f-8a0e-3d4f23629c8b, asm (me) d8d597e0-675c-497b-a804-544ceab99bbd,
  skasm 18a8ce79-5f2e-4089-9ad8-cc9d1182f0e6, bool2 e98465f5-5cc9-4d4f-b67e-aae1d5e6d2e0, studios
  58e9bca8-346c-4847-8012-e15006ae61ef, live e8549719-ef9a-42de-960c-e24b29f142a6, live2 79ae5cdb-42a4-4025-b43a-da61a4f92ad7 (old 3b9b1e66 stopped).
- P0 SCISSOR-LIFT-BOM-ROWS: culprit core 41f62884a (pattern/Mirror Add joins surface copies; fed22d Fillet 18 fails; bool corrected 11-17). core
  reverted it (ddfea0eb, verified: BOM 59/87, Fillet 18 OK). When it is on main: rerun asm-scissor-lift (BOM back to 59/87, no "Motor Mount" row)
  and asm-pattern-std (one.sh on vibex7).
- c2-impeller-loft regression from my 57de87f0: fixed by core on main (`shares_whole_region` in parity.rs query).
- bool 9d68c081 (36b90f Extrude 11 cylinder sectors) landed 11-16 21:06: p01 shows pattern-std's effect.
- blend: gearbox Fillet 2 (6a912b / a470167 feature 5, 12 mm³, repro vibex6 ~/agents/asm-keep/mgb); scissor-lift fed22d
  Fillet 3 / 4 / 5 / 15 (repro vibex7 ~/agents/asm-keep/ms).
- core: 7bc9d8 Hole feature 8 (Motor Mount 10/12/3 vs live 8/8/0) and feature 22 (Inner Ring), then Mirror 3; repro
  vibex6 ~/agents/asm-keep/m7b.
- dx keeps infento (1dc32b, 74d3d6) and bjr-config (5d8bc1); tell dx before touching the derivedFrom /
  ORIGINAL_DEPENDENCY path in the translator.
- robot-relations 0c3466 Import 1: live makes 6 SHEET bodies (no solid), ours one invalid solid (28 free edges); dx took
  it to the lead as a decision (import an open shell as sheet pieces), tells me when it lands -> rerun robot-relations
  (BOM 35/42 rest).
- isaac on main + dx's GearLab fix (c07, rebased stack): 117/120 occurrences, 59/62 BOM (Helical 40T in), mates 91 -> 90:
  Fastened 34 (Part 1 <38> / <36>) "cannot resolve mate connectors" new vs c03 (old base). Check in the gate whether c05
  vs b01 loses it (then mine), else main's (find the studio of Part 1 <36>). Left: 1e81ca GearLab fillet (blend), Helical
  13T.
- bjr-config OPG006: Wire clip FS imports element 90442c40… not in the corpus; isaac 8f5622's GearLab imports
  76ad54d4…: asked live to fetch (REQUESTS.md 11-17 10:29). isaac 2d7dc1 has GearLabFeature.fs without those 16 imports
  (unknown feature type, its mates untranslated): live2 copied 8f5622's 02:22 (17 studios): rerun isaac on main after landing. isaac 1e81ca GearLab's opFillet FILLET_FAILED -> blend
  (repro vibex7 ~/agents/asm-keep/m1e).
- pinslot washers in Bearing Assembly 0.3 mm off along the axis (4 occurrences): live's occurrence differs from the
  sub's own placement; unexplained, low.
- isaac (c16 11-17 21:2x: 117/120 occ, 90/122 mates, 59/62 BOM). Our instance names differ from live's (duplicate
  live names renumbered): map by assembly_list sources, not live names. 8 unresolved ends by studio (22:3x):
  a2e4a2 (Ball 7, Fastened 33; also the 7 inconsistent + ~16 overdefines): Chamfer 2 TWO_OFFSETS 5.5/6 removes 608 mm³
  more -> blend (repro vibex8 ~/agents/asm-keep/ma2). e54410 (Ball 13/14, Revolute 17): Chamfer 1 TWO_OFFSETS 2/5
  fails -> blend (me5); its Extrude 22 µm sliver -> bool (lead + live capture). a04711 (Revolute 6/11, Ball 13): fixed
  ef18dc749 / b8d2d867e (region sums: slivers, nearest group); next Extrude 4 cut non-manifold: core says our
  Boolean's OCCT path (plain OCCT gives live's), sent to bool; main passes it only with a wrong Extrude 1 (watch isaac
  in gate 2). 850efe (Fastened 34): Extrude 5 union 6 faces more at live's volume, Fillet 2 garbage, Extrude 7/8 270 s
  / 61 s (P0 speed) -> bool (m85). c3fdd4 (not in isaac's failures) Extrude 7 fixed, Fillet 1 -> blend.
- tvc-mount now 10/12 mates (Cylindrical 1 / Parallel 1 wait on 7bc9d8, core).
- pattern-std: 36b90f far from live (no live volume bands; parts collide in mapping); geometry first (bool/core).

- REGRESSION on main: asm-rack-pinion mates 8/8 -> 4/8, bisected to core 747c2bf0d (sketch on a Transform-moved face
  keeps the face's old frame): ab25c5 Sketch 4's frame rotated 22.5°, Extrude 2 misses the tooth gaps (22 -> 9/29).
  Sent to core as P0 11-17 ~15:00 (repro vibex7 ~/agents/asm-keep/mab); core's fix queued eb3c2bd4 (ab25c5 9 -> 18/29;
  11-16 had 22/29: Extrude 6 centroid 0.16 mm off now, check). Rerun rack-pinion mates when it lands.

- isaac 8f5622 GearLab (live fetched its 16 Feature Studios 11-17): compiles; fails at run time "Precondition of Fill
  failed" -> dx fixed qLoopEdges of a region (queued bc58c02b; then 1 part 363/842/480 vs live 283/762/480, 8.1 s vs
  1.15 s: dx next). Rerun isaac when it lands.
  Repro vibex7 ~/tmp/asm/mfs (links to ~/agents/asm-keep/m1e/8f5622). bjr 5e35bf Wire clip: imports a Feature Studio of
  a document live can't open (403): a data gap, not fixable.
- robotic-arm on refetched assembly.json (live2 16:19; "nắp sensor" partId "", a live defect): c07 31/31, 37/37, 18/18
  as live. Left: studio 21ab69 Fillet 1 and eed029 Draft 1 errors (old, also in b01); repro vibex7
  ~/agents/asm-keep/mra (run.sh <bin tag>): 21ab69's custom Timing Belt Pulley 14200 vs live 21160 mm³ -> dx;
  eed029 Fillet 1 two edges short (then Draft 1 fails) -> blend (both told 11-17 16:5x).
- pattern-std 50/92 mates: 36b90f's AR-S1 / AR-S2 / AR-UP-LID all went to our Part 9 (live.jsonl volumes are
  numbers, no band, so by_maker gave none). Fixed on branch: by the line's volume (test
  parts_of_one_extrude_are_ours_by_live_lines_volume, fails without). vibex8 ops-c08 (one/ps8.log): mates 50 -> 92/92,
  BOM 10 -> 13/17, occurrences 162 -> 161 (Sub's AR-S2-108.2 <1> 10.4 mm off: our AR-S2 is 10470 mm³ short of
  live's 332112, a studio tail). Its Extrude 12 (17 faces vs live 14, same volume): not the Boolean (bool, OCCT-only too) -> core 11-17 (repro vibex8 ~/agents/asm-keep/mps).

### Next, in order
0. live2 truth (behaviours "asm (lead 11-18 ~13:32)", live/asm/truth-1118/), worked 11-18: pattern-std BOM: live's
   Linear pattern 5 ERROR drops its instances from live's BOM -> scorer live defect (5ef547724). pinslot washer 0.2985
   mm: MIRROR fixed by skasm (270e489b); next rollback in std studio 26bb0b Sketch 1 is CENTERLINE #ClearanceHole 1.632
   mm (its config / setData not in the corpus: our std variables, mine; vibex7 asm-keep/pinslot-main.out). bjr OPG006 Description: 5e35bf's "Wire clip 1" imports an FS missing from the corpus -> REQUESTS
   13:55. bjr grubs (UJ <2> 4 mm): live's 103_06_ASM flexible inside each flexible UJ (per-copy angles); ours keeps a sub
   holding a flexible sub rigid (eval.rs prepare_subassembly), `nested` one level -> nested flexible = work item (lead).
   robot-relations ×6: 6 sheets vs our solid, as ruled (11-17). scissor Top <3>: fed22d model side (lead; vibe2 asm-keep/trace-scissor.out). isaac
   Helical: GearLabFeature unregistered -> FS owner. infento Wheellock: f0eedd sketch/fillets, model side. welding
   "Part 2"/"Part 6": ours one part fewer in 9c7704, tracing (vibex8 asm-keep/trace-welding.out; one.sh <bin> <dir> <out>).
2. Lost mates still mine: tvc (c10 on vibex8: 11/12 mates, 26/26 BOM; alike-volume parts now settled by their mate
   connectors, 62043ea70). Left: Cylindrical 1's edge on ".2_Peça <1>" is on no SG90 body of ours; endcheck/find_ent in vibex8 ~/tmp/asm),
   xdev-subs (c16: 262/266 occurrences, BOM 74/74 and no extra rows). 59e7fd03d: a nested flexible subassembly
   whose parts agree on one frame is placed by them (SFRRGA3-29-P25 turned over in Latch pusher linkage <1>); live's
   subassembly metadata (studios/<element>.asm-metadata.json, live 11-17) gives exclude-from-BOM and BOM behavior.
   Test a_nested_subassembly_is_placed_where_its_parts_land. c541261fd: three levels deep (FXAA3-7-F5-SET <2> in
   linkage in Latch pusher linkage) the parts' frame now comes from the holding tab's own nested places, deepest paths
   first: xdev-subs c17 266/266 occurrences, 7/7 mates, 74/74 BOM (all as live). The 3-level case in that test fails
   without it. Configuration checked: live's features list is linkage's Economic_version=true one; suppressed
   Cantilever pins drop their mates' ends.
   isaac (16 overdefined, 8 unresolved, 7 inconsistent, 10 untranslated), infento-subs 3, scissor-lift 6 (after
   core's revert), rack-pinion 4 (after core's eb3c2bd4). pattern-std, keyboard, config-assembly, pinslot: all as live.
   endcheck.py (vibex6 / vibex7 ~/agents/asm-keep, /root/asm-scratch/bin) says whether each failing mate end's entity is
   on its instance in a kept document.
3. Thread lengths: done on the branch: option lists for all 83 components (6f95a9bc0) and live's rule (14b6458be): keep
   the previous Thread length while offered, else the first option; threadDefaults removed (they were that rule's
   leftovers). Remembered picks (ebf597c8e): prefs::StdMemory in standard_content.json, each level's last child and
   each component's last spec, kept as a picker changes (not while editing an instance); the dialog reopens on it.
   Also cccd03972: a massproperties-at-rollback capture's volume counts on its last row only (robotic-arm's 4 studios).

### Tools (main machine /root/asm-scratch/bin, copies in vibex6 ~/agents/asm-keep)
- feats.py <features.json> <from> <to>: features with op / pattern / boolean summary.
- mate_ends.py <assembly.json> <mate names…>: a mate's connector ids (grep them in a traced log).
- endcheck.py <traced log> <kept .noshape> <noshape-cli> <mate>: each end's entity on its instance or not.
- dupnames.py (run in ~/parity/models): studios with same-named live parts.
- noshape-cli on vibex6: ~/agents/dx/target/debug/noshape-cli (batch; feature_rollback exists in the source but not
  in that older CLI build).

### Others' items touching mine
- dx keeps infento (1dc32b, 74d3d6) and bjr-config (5d8bc1). dx: derivedFrom + ORIGINAL_DEPENDENCY (top-level EDGE)
  queries resolve to faces / sketch regions in the translator; dx covered 1dc32b's Chamfer 4 / Fillet 5 with live's
  refs, not a general fix: tell dx before touching that path.
- core: 1dc32b's Chamfer 3 (dx) brings back 14 infento occurrences; Hole 2 (2cc476fe) is core's.
- blend (20:3x): 3c5c58 Fillet 1's input matches live; OCCT fails on the 14 edges together, the by-groups fallback splits
  two rounds; third in blend's queue.
- dx (19:3x): assembly studios take the Feature Studios in studios/<element>.fs their sources import (bjr-config
  5d8bc1); lands near my contextEntities loader lines in crates/ops/tests/parity.rs: whoever lands second rebases.
- Lead ruling 11-18 (supersedes DECISIONS' 11-15 line on unresolved connectors, not yet recorded there): a reference
  failure live shows fails in ours too.

## Scores (last measured)
- Assembly suite, same-base A/B (vibex7 ~/agents/asm-keep/s01): isaac-ball base29 113/121 occurrences, 97/103 mates
  as live; config-assembly 18/18 mates; suspension 6/6 mates; infento-subs 144/167 occurrences, 176/182 mates (61 -> 3
  parts our mates move off live's place); corexy, xdev-subs, clamp-pattern, robotic-arm, bjr-config,
  hand-drill-pinslot, keyboard-pattern unchanged by 36ebccbc.
- Model gate (all models, ops-s28 / s29): 76/87 documents, 881/947 features, custom 103/107 at base24; 80/87 and
  895/947 at s29 (the gain is main's hole fixes via the rebase).
- asm-* ui-parity: 213/214 (only live's crashed asm-cylindrical-limits take).

## How to run
- Hosts (lead 11-17 17:00): builds, crate tests and assembly suites on vibex8 (`NOSHAPE_RB_HOST=vibex8`; scripts and
  repro dirs copied to vibex8 ~/agents/asm-keep); vibe3 and vibe5 are gone; vibex7 holds the land queue (the p01/p02 gate
  there runs out). Mac only for speed numbers.
- Suite binaries are Linux builds made on a vibe host: `NOSHAPE_RB_HOST=vibex6 tools/tiers/rb.sh bash -c
  'CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo test -p noshape-ops --test all --no-run >
  ~/agents/asm-keep/build-sNN.log 2>&1; f=$(ls -t ~/agents/asm/target/debug/deps/all-* | grep -v "\.d$" | head -1);
  cp $f ~/agents/asm-keep/bin/ops-sNN'`; copy between vibe hosts with `zstd -c | ssh … zstd -d`. Never cut cargo's
  output with `head` (SIGPIPE stops the build): log to a file, grep after.
- Heavy runs (assembly / model suites, gates) through `~/bin/slot <cmd>` on vibex8 (one per host, waits for
  10 GB free), never vibe3 (shut down 11-17 17:15). Long runs started over ssh with `setsid nohup bash script.sh > /dev/null 2>&1 < /dev/null
  &` (systemd user units get oom_score_adj 100+ and earlyoom kills them first; `EXIT 143` = earlyoom, see
  `journalctl -u earlyoom`).
- One assembly: scripts in vibex7 ~/agents/asm-keep (isaac29.sh, cfg29.sh): `NOSHAPE_PARITY_TRACE=1
  NOSHAPE_PARITY_ASSEMBLIES=<dir with one symlinked corpus> ops-sNN parity::parity_assemblies --ignored --nocapture`.
- One studio as a model: `<dir>/<name>/` with features.json, live.jsonl, sketches.json, mass.json, refs.jsonl
  (copied from the corpus' studios/<element>.*) and a `studios` symlink to the corpus' studios; then
  `NOSHAPE_PARITY_MODELS=<dir> ops-sNN parity::parity_models --ignored --nocapture` (ma2 = a2e4a2, mb1 = 1b88ff,
  m90 = GearLab 90f78b, m3c = 3c5c58).
- Model gate: `NOSHAPE_PARITY_MODELS=$HOME/parity/models ops-sNN parity::parity_models --ignored --nocapture`, base
  vs change, per-model diff. The base must be built from the change's own base: land.sh rebases the worktree, so
  rebuild the base after a land (check out HEAD's files, touch, build, restore).
- Traces: NOSHAPE_PARITY_TRACE=1 (each feature as sent, external refs, region picks); NOSHAPE_FS_TRACE=1 (FS
  operations and why a custom feature failed).
- Land: `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` (lead 21:23; vibex7 finishes what was queued there); `--status`.
- Live data: ask in /root/onshape-research/live/REQUESTS.md (times from `date -u`) and message live
  (b89af730-e8c6-4234-b83e-00a9e1ba6acc). live's scripts: asm/q-isaac/refs.js (refs at a sketch's rollback,
  USE_SOURCE=1), fsfetch.js (imported Feature Studios).
- ui-parity asm-*: `tools/ui-parity/run.py --app <noshape> --display :105 <names>` on vibex6/vibex7 (≤ 4 apps).

## Assembly model suite (what it does)
- T2 `parity_assemblies` (crates/ops/tests/parity.rs) over /root/parity/models/asm-* (NOSHAPE_PARITY_ASSEMBLIES).
  `rebuild_assembly`: Part Studios by the translator, then each level (subassemblies first, each its own "Sub <eid>"
  tab) inserted, fixed and placed as live's occurrences, mates between the same connectors (root mates reach nested
  parts by path; instance ids are unique per level, so maps key on (level, id)); top-level instances held at live's
  places, compared, freed: our mates mustn't move them; mate status as live's. Not yet: patterns, groups, relations,
  mate limits, configurations, BOM.
- Connectors: implicit (MID_POINT / CENTER / POINT on a face with a second id = the edge / vertex), explicit Mate
  connector features (flipPrimary, secondaryAxisType, transform -> the mate end's flip / reorient / move; not when
  realigned to other entities), live's matedEntities CS paired with picks by occurrence path.
## State (2026-11-21 18:12 UTC) — RESUME HERE
- Landed today: 407b09fc as 89180ec5 (scissor P0), d5b89d4d as 4a22b296 (Between / Realign in a flexible sub's parent solve, Lxy 0), 5658c8fc as
  4c701d14 (Insert › Other documents graph residuals).
- P0 scissor (asm-scissor-lift 10 s -> 349 s / 18-22 GB): fix LANDED 89180ec5. Causes: (1) my 42f934e10 rebuilt each
  Derived's whole source chain in every studio (0c2c42 feature 6 4.3 -> 37 s); (2) tests/parity.rs' `named` loop
  copied every same-corpus source (with its own sources) into each studio's derivedSources: 8.8 GB before the first
  feature, earlyoom at 18 GB; (3) new data: Plate (0da59a) derives 2d82a0 (178 features, fetched 11-21 04:33), which
  derives 9cbb0e. Fix: `derived_built` shared by the assembly's Translators and nested sources (once each), studios
  ordered sources-first (`current_derived_elements`), the assembly's own tab reused as a source (`source_parts`) when
  a Derived takes it as it is now (`e…::m…`) and it has no configuration; one taken at a version (`d…::v…::e…`,
  97ad5f's Derived 1 of 264eb3: the reused tab gave other bodies, Linear pattern 1 hung) keys `<element>@version`, a
  tab of its own (`derived_key`). vibe2: run 4 (no reuse) 38:25 / 11.5 GB, run 5 (fix) 22:20 / 11.1 GB, both
  207/239, 16/34 mates (34 on today's data), 60/87 BOM; 2d82a0 differences 51 -> 13, all 352 -> 313 (the reused tab has live's refs).
- Deep per-occurrence placement `>= 2` reverted (welding 41/81 either way). Welding: our top-level solve turns
  flexible sub instances on free DOFs off live's (Sub 0eadef, e23695); e23695 Fastened 4 "cannot resolve". Solver.
- Landing with it: parity.rs (tests) compares live's connectors.json via query_datums (c2-cov2-mate-connector-
  inference 21/22 -> VIRTUAL_SHARP in refgeom.rs `virtual_sharp`, test features_b
  a_virtual_sharp_mate_connector_is_at_the_rounded_corner). transform-carry (ops/assembly.rs, mate_flip.rs) HELD,
  out of the worktree: /root/asm-scratch/transform-carry.patch (git apply after the land).
- Scissor user-facing open (saved doc, open_profile, vibe2 17:5x): 100 s one after another, 1.9 GB; the app's parallel
  prewarm leaves 57725f's Derived chain (serial) at 53 s vs live 17-19 s. All failing-slow features (live OK): 2d82a0
  Fillet 13 18.9 s, 9cbb0e Fillet 23, 665cf3 Fillet 4 -> blend P0; Move face b58244 6/8/2, 0139f2 2/3, 665cf3 1 -> core
  P0; 184ad0 Spur Gear (herringbone opBoolean NON_MANIFOLD, helical+double only) -> bool P0 (took it 18:05); ticket
  FS-ERROR-ENUM-VERSION (core) landed da49b2418. isaac open: 86 s serial, slowest studio 15 s (≈ live in parallel).
- isaac a04711: Sketch 9 / 10 translate exactly on live's vertices; volumes as live through live index 22. Extrude 14
  (ADD symmetric 12 mm, scope Part 2): Part 2 ∪ tool drops the tool (OCCT and ours alike; tool's front half apart, back
  inside; live +776.4 mm³). Routed to bool P1 (repro vibex8 ~/tmp/asm/q/id.jsonl on isaac.noshape); blend told. Our
  Part 2 has 19 faces vs live 17 from Loft 1.
- Then: xdev-subs / pinslot reruns (vibex7 ops-mc, before 146/266 and 24/42), suspension rerun, infento traced rerun
  (sub-mate offsets bdf7bf 4.6 mm, b63c40 8.33 / 7.2 mm, dfc972 1.56 mm). bjr Sub c1e15f Fastened 3/4, pinslot
  Revolute 5, tvc 41/43, keyboard BOM 15/16.
- Cleanup: asm-base worktree, vibex7 ops-bis / ops-1120 / ops-bt / ops-mc, vibex8 ops-main / ops-subs / ops-mc,
  vibe2 ops-mc / ops-mc2 / ab1120e-*.out / mc/*.out + rss logs / ~/tmp/asm/ab-1120e.sh, ~/tmp/asm pm / pm2 / q copies.
  Mac target pruned 17:0x (25 -> 12 GB).


## Update (2026-11-23 02:11 UTC) (squashed into a936c3a6)
- cs8 GREEN (clippy + 190 assembly-ui incl. the repicked glyph edit and the flaky dialog test).
- cs9 running on vibex8 (bg; log /root/asm-scratch/cs9.log: CLIPPY / NEWTEST / ASMLIB / EXIT) over these UNCOMPILED edits
  (all in the tree, committed WIP below):
  - eval.rs only_mate block: if the full solve at the preview poses holds back a moved body, revert to poses0 and
    solve_with every mate (`every_mate`, `solved_ix`): an overdefining mate moves nothing, both red (ERR-MATE-SOLVE-MOVES /
    OVERDEF-BOTH; cause: the dialog/ops preview enforced only the new mate and saved the moved pin). Test
    tests.rs an_overdefining_mate_moves_nothing_and_both_mates_are_red.
  - eval: cone_out_of_range -> "Error regenerating." (test at the end of the E11 test); entity_resolves +
    AssemblyResult::pick_resolves; Tangent face gone "Selection is invalid.", same instance "Mate is invalid.", curved
    Tangent in conflict "Mate is not consistent."; has_errors_besides(Option<MateId>).
  - dialog: cone pink + "Enter a value between 0 and 180. Current value is -10.", title suffix; limit_label cone
    "cone angle" (no doubled Maximum); rz tip "Limit axial Z minimum angle: <text>"; ✓ pale on unsolvable status /
    inactive / cone (green for overdefines, not consistent, one-entity Tangent); chips: `unresolved` red "Mate connector",
    `dimmed` grey (suppressed); regen_error pub(crate).
  - view: dialog sync fills unresolved/dimmed (Tangent's unresolved go to `lost` = "Missing entity of"); creating row red
    when its title is; folder ⬇ and root ! ignore the mate being created.
  - feel test a_mate_dialogs_dots…: failure message prints hover/click/infer state (remove it once the flake is understood).
- cs9 green -> squash WIP commits (msg.txt + "an overdefining mate moves nothing, both red; Ball cone range; dialog ✓/chips;
  Tangent words; creating row"), land, sha to qa (SHIFT-RELEASE, CYL-SIDE-OUTLINE, PICKED-REHOVER glyph, PATTERN-PICK-LOOK
  origin, ERR-MATE-SOLVE-MOVES, OVERDEF-BOTH, LIMITS-COMMITTED, BALL-CONE, DIALOG-STATE, TANGENT-WORDS, CREATING-LIST)
  and psui (ring notch). Red -> fix forward; tests that expect "overdefines" for curved Tangents may need the new words.
- Open: Tangent "not consistent" ✓ pale when reopened (needs an is_new flag in the dialog); suppressed title grey italic?
  (mates.md says black; ticket says grey italic: check qa's shot by script); errors-1123 audit #2 #3 #10 #15 part gone #18.
- qa 02:1x (04-07 on green ed11f7c48): VERIFIED ASM-FIXES-NOT-IN-FLOW, INSERT-OK-KEEPS-SELECTION, SELECT-SAME-CONFIG-TRIAD,
  PATTERN-SECOND-DIRECTION-EMPTY. PARTLY INSERT-LAST-VIEWED-TOAST (07 s19 Part Studio row 300x40 at 247,318 + caret box light
  blue, live neither; s20 a 166x25 light-blue box at 374,360), PATTERN-PICK-LOOK (fix in this batch). Open: INSERT-FIRST-FIT-
  BESIDE-DIALOG (~160 px right), TAB-TO-FLIP-FOCUS, CHANGE-CONFIG-PANEL-LOOK, INSERT-THUMB-CONFIG. REOPENED P2
  UIS-MATE-PATTERN-ROW: assembly_panels.rs pattern_row needs a ui-script mark ("mate:Circular pattern 1", 04 s13).
- live 02:2x: Insert Flat patterns row DONE (live/asm/insert-flat-patterns-1123/): absent without sheet metal; ours matches.
- psui told (02:0x): ERR-MATE-HOVER-GLYPH and ERR-LIST-TOOLTIP-CHROME are theirs (row hover highlight, mate_flyout).

## Derived open speed (2026-11-23 06:18 UTC)
- SPEED-ASM-OPEN-SCISSOR row (TICKETS) sent to blend/core/bool. Lead: "profile infento-subs; if a dependency-ordered
  parallel prewarm saves >=2x there, build it".
- cs18 done (log /root/asm-scratch/cs18.log; vibex7 ~/tmp/asm/noshape deleted). infento profile: 14 studio uses,
  66 s one after another; Studio 1dc32b alone 46.6 s (349 features: Extrude 51 5.3 s, Draft 1 5.0, Extrude 42 4.5,
  Boolean 2 3.9, Circular pattern 3 3.2, Fillet 3 2.7 Error), then 2c9baa 8.5, 74d3d6 6.8, f0eedd 2.8, rest <0.3.
  Critical path >= 46.6 s -> parallel prewarm saves at most 1.4x: below the 2x bar, NOT built. Same for scissor
  (30.5 s = its critical path). The cost is one studio's kernel features.
- CLI `assembly list` cold open WALL (CPU ~120%: the CLI path does not prewarm in parallel): scissor 105/98 s =
  its serial profile 104 s (cs14; 57725f 51.7 s incl. its Derived chain), infento 77/76 s ~ 66 s serial + load.
  App with today's prewarm ~ others in parallel + Derived studios after; waves would bring scissor to ~52 s (1.3x),
  infento to ~47 s (<=1.4x). Below 2x both.
- If parallel is ever wanted: prewarm skips needs_sources studios; DocStudios needs per-call ancestor chains + per-tab locks.

