# look: handoff (2026-12-28, 06:02 UTC)
## 0000000. 28 Dec 06:02 UTC (wins over everything below where they differ)
**Orders (lead, 05:55):** 8f2726d6 lands within the hour; if it fails, fixing it comes first. 0.4.120 is tagged, spark's pause is over. While spark works
through its line, go on: the mesh stack for bool's gate (kernel tests first), then look-marks and look-last, then open tickets. My spark tickets are in
`~/lead/order1227.txt` there (picture slot 2035421 third, build 2032596 second): nothing to ask. Send the 3D pictures once checked at 200 %, light and dark.
No other reply needed.
- **look-coarse is queued as `8f2726d6`** (two commits). Corpus old against new in turns, 143 public documents, 651 bodies, 3 rounds: 0 over 20 % and 0.1 s;
  faces left out 14 / 2 / 0 / 10 / 2 -> 0. (The 05:21 run opened 17 documents only, the copies were read-only: not valid.)
- **Mesh stack = `agent/look-mesh2` `0d802a1454`**: the three commits of agent/look-mesh (9addee6312) rebased unchanged onto 8f2726d6; look-mesh-gate is
  detached there (untracked `.y/`: kmac2.sh, mt.py, zz_meshtime.rs; never commit; don't check anything else out there while kmac2 or the gate waits).
  - look-kmac2 (ymini2, after bandtime): kernel mesh tests, brep --lib, clippy of both, then times over the public bodies against 8f2726d6's kernel
    -> `kmac2.finished`.
  - look-gate2 (vibe2): starts `tools/bool/gate.sh agent/look-mesh2 --host vibe2` only if every part of kmac2 is green and SLOW is 0 -> `gate-stack.finished`
    ("not started: …" says what was missing). cr19.sh, cr20.sh, aftergate.sh name the old commit: don't use them.
  - After a PASS: cr13b.sh (all 873 bodies, private, vibe2 only; check which binary cr13run.sh uses first) gives `ordloc/ar-cr12o.out`, which tickgen.py
    and tickland.py need; then the tickets (tickets-mesh.diff; COARSE_SHA = 8f2726d6's sha on main; MESH-OPEN-242A83FE is closed), land, sha to lead and psui.
- **The commit to build is `91fac241cf`** (agent/look-onto = agent/look-strengths; look-sketch detached there): 38 commits rebased unchanged on design's
  `5ce2722bd7` (the older base missed an import in crates/ui) plus a test of the width of a dialog's picks and of the context's lines
  (`a_dialogs_picks_and_the_contexts_are_the_themes_lit_lines`, `behaviors::picked_edge_lines`, `in_context::context_ref_line`); the lit width tests set a
  width of 4.25 first, as the theme's 3 was also the number typed in before. App built green at `df4a1d4e82` (05:31), the last commit isn't compiled yet;
  its source is on spark under the waiting tests. Next rebase: `git rebase --onto <design tip or main> 5ce2722bd7 look-onto`.
- spark: look-sp6pics (22 pictures -> `win/sp6/`), look-sp6b (`win/sp6b/`), look-sp6 (tests and clippy -> `sp6.finished`, fixes taken out -> `sp6-cr.finished`),
  look-sp7 (one: six must fail, two: one, three: THREE now -> `sp7.finished`), look-sp7pics (`win/sp7/`). The app binary of df4a1d4e82 is right for the pictures.
- ymini2, one ticket at a time: look-bandtime3 (the outline -> `bandtime.finished`; its ticket was first at 06:00), look-kmac2, look-cuttime2 (starts cuttime.sh:
  cut outline and ink marks, limit 1 ms -> `cuttime.finished`).
- **look-marks** (`fc8dd491b1`, worktree look-faults): rebases onto today's main without a conflict (tried in the clone, 9 of 9 unchanged). When bandtime says not
  slower: delete `crates/render/examples/zz_band.rs` and `.y/` there, `landv.sh look-faults`.
- look-last lands after design's branch. Then: scenes and pictures of combined states on parts in context, a wire body, phantom edges.
- Scripts kept: `/root/look-scratch/meshtime/` (corp.sh builds, corp2.sh bodies and times); public bodies on ymini2 `~/noshape-host/look-corpus/brep`.
- No test, on purpose: the removed face's outline (mod.rs `lit_line(2.0)` into `silhouette_data`). Left typed in on purpose: analysis scales, appearance
  palettes, environment maps, the drawing's paper, ink and white gaps, guide lines at rest, `DIMS_SHOWN_AMBIENT`, a picked face's shading shares in
  shaders.wgsl, debug geometry, the picture's white ground. Changed for every preview: it is lit like the part it becomes; show one.
## 00000. 28 Dec 04:32 UTC (wins over everything below; mk6, mk7 and mk8 are gone, replaced by sp6 on spark)
**Orders since 04:15 (lead):** spark is back since 04:03 (all old tickets dead). Tests of look-asm and look-onto run there
(NOSHAPE_RB_HOST=spark NOSHAPE_RB_ONLY=1, goes of at most 20 minutes, behind design, core and bool). Coarse-mesh tests stay on ymini2; the
outline timing too (quiet machine, old and new in turns). While waiting: go through the 3D view for what docs/DESIGN.md asks and what still
uses a typed-in colour or Classic's values, list it, fix it. **One line to the lead when mk6's pictures are ready to look at** (they are
`win/sp6/` now). At most 40 lines cut at 160 characters per command; end the turn at 180k with "compact me".

**The commit to build: `agent/look-onto` = `agent/look-strengths` = `68c5660af4`** (look-last + look-asm rebased on design's `60faf405b1`,
plus two commits of tonight). Worktree look-sketch is detached there; only `.y/` untracked. NOT compiled yet: only the theme tests (24 passed),
the style guard (2 passed) and rustfmt's syntax check ran. Commits are made in the clone `/root/look-scratch/next` (branch look-strengths) and
fetched into the repo. agent/look-last and agent/look-asm (`b559f715ee`) are the same work on the old base: contained, keep until landed.

**Running (units; all wait in queues, spark's order is the lead's: my tickets sit in `~/.build-q-aside`, 403756 is the live one, 153931 is dead):**
- look-sp6 (`sp6.sh`), three steps, each syncs look-sketch when it starts: app -> `sp6-app.finished`; tests and clippy -> `sp6.finished`;
  counter-runs (every one must FAIL, else the test proves nothing or GPU tests skip on spark) -> `sp6-cr.finished`.
  The app step synced `3d01ca5cc4` (without the last commit), the later steps take what look-sketch has when they start.
- look-sp6pics (`sp6pics.sh`): 22 pictures -> `win/sp6/`, `sp6pics.finished`. look-sp6b (`sp6b.sh`): mk-dashes (finished sketch under a light
  and a dark part) and mk-hidden (hidden edges visible) -> `win/sp6b/`, `sp6b.finished`. Both scenes are new and may not play as meant.
- look-cof (coarse-mesh tests, ymini2) -> `cof.finished`; then look-bandtime2 -> `bandtime.finished`. mk7's GPU timing of the cut outline
  and the ink marks (`zz_cut.rs`, limit 1 ms) is NOT in any script now: give it its own short ymini2 ticket after bandtime.

**Next step:** `sp6-app.finished` red: fix in the clone, commit, fetch, `git merge --ff-only` in look-sketch, start look-sp6, look-sp6pics and
look-sp6b again. Green: check the pictures at 200 %, light and dark, then the one line to the lead (finished sketch on light and dark parts, hole
callout in dark, dimensions, cut outline, scale in dark); tell design when dark is good. Then sp6 and sp6-cr; look-coarse; look-marks; landing.

**What I went through (3D view, new look) and what became of it:**
Fixed in `b559f715ee`: a mate's texts kept the ink of the old place when a part moved in place (result held weakly, test and counter-run).
Fixed in `3d01ca5cc4`:
- hidden sketch lines and points (behind a part) ignored the two inks: renderer pipelines line-hidden-ink, point-hidden-ink; builder `behind`
- the edited sketch's hidden under-defined lines were `#4040ff` in every theme: `view3d.sketch.under-hidden` (own and other ink)
- "Hidden edges visible" was `#d9d9d9` on a `#d8dadd` part: `view3d.edge.hidden-share` 0.6, by the part's colour (`view_look::hidden_edge`)
- phantom tangent edges were `#232323` on every part: the part's own edge colour unless the user chose one (`view_look::phantom_edge`)
- wire bodies were `edge.shaded`, near black on dark: like a finished sketch, in both inks (`view_look::wire`)
- a very dark part had edges at 1.1:1 in light: light edges as in dark (`dark-part-base`, `dark-part-share`). Changes an approved look: show it.
- 15 typed-in strengths are tokens in `[view3d.faded]`, the region tints in `[view3d.region] front, back, back-shade`; `palette::pick` is gone.
  Classic's values are the same numbers. In the new look the assembly's triad fades like the others (0.275, Classic 0.235).
Fixed in `68c5660af4`: parts round one edited in its assembly skipped the look's colours and had black edges; the midpoint mark's 11/8/5 px follow
`sketch-mark.lit`.
Looked at, right as it is: every Classic constant in sketch tools, triads and handles goes through `mark`, `handle` or `lit`; planes, section caps,
compare, connectors, analysis marks read tokens; no grid is drawn in a sketch, so nothing to do there.
Left, small: the flat pattern's bend centre line takes `edge.shaded` whatever the part's colour (flat_view.rs `flat_parts`); state mix strengths on
faces (0.7, 0.55) are constants in shaders.wgsl, alike in all themes; `DIMS_SHOWN_AMBIENT` 0.035 (builder.rs); the 0.69 of the context slider
(in_context.rs) is live's mapping. Not done: pictures of the combined states on the parts in context, of a wire body and of phantom edges.
New tests: offscreen `hidden_lines_and_points_take_the_ink_of_the_part_in_front`; silhouettes `hidden_and_phantom_edges_and_wires_read_on_a_part`;
new_look_tests `a_finished_sketchs_dashes_read_through_a_light_and_a_dark_part`; more in `a_mates_texts_take_the_ink…`. They have no counter-run yet
except the last one.
## 0000. 23:00 UTC (wins over everything below)
**23:20:** kmac green (44 mesh tests, brep clippy; only bool's gate is left for 9addee6312). Glyph ticket dropped (lead): psui's b7a04217fd did
it; worktree look-glyphs and its branch are removed, the ticket is ticked. mk2's pictures (`win/mk2/`), both themes at 200 %: mk-thin (sharp tip, thin sheet), ds-extrude,
s-section-view-two-planes are clean. mk-asmsel had the picked face's boundary line over the move arrows, in light too.
Two faults found and fixed on look-last (`736cccd184`, `f57d66f7bc`), tests written, **not run yet**:
- the line over the arrows: asm_scene.rs draws picked lines once more on top (live's look for a picked edge); a picked face's boundary is left
  out of that copy in the new look (`under_handles` in shaders.wgsl). Test `handles_lie_over_a_picked_faces_boundary`.
- the purple line under a circle: a tilted sketch line sank by half into the face it lies on, the "occluded" copy showed there, its rim
  didn't. In the new look a line with `pick_plane` follows its plane's depth. The arrow test now asks for the rim on both sides.
- the section view's handle ended in a lump (two filled rings round one point): now one ball, the lit ring over it (`640cb8b618`, assembly and
  Part Studio). Scene mk-ball. Scenes an-curve, an-dev, lit-states corrected (they picked too little).
**28 Dec 04:02, newest (wins over everything): the check of assemblies' and drawings' 3D views is written and committed, not compiled.**
  spark was powered off at 03:58 (UPS installation): jobs there are gone, the lead says when it is back. My units use ymini2 only.
  `agent/look-asm` `a21079ca89` = one commit on look-last `c80cfd30b4`. Only the theme tests ran (24 passed); syntax checked with rustfmt.
  - Assemblies: exploded paths, snap dots, axes, limit and dragged values come in both inks (asm_scene.rs `in_both_inks`); their texts and the axes' letters take one ink each by the part
    under their middle (assembly_value_ink.rs `in_other_ink`, kept while the view turns, a part is dragged or an animation runs). Token `view3d.mate.value`; `assembly.manipulator` is gone.
  - Drawings: all marks were in `[view3d.sheet]` already, tested against white. Fixed: a grip's size hung on Classic's blue (drawing_view.rs); a shaded view's picture had the new look's part colours
    although a drawing prints alike in every theme: `SceneOptions::file_colors`. A picked shaded view's orange edges have 1.0 to 1.4:1 on dark blue and dark grey parts (live's 2.2 and 1.5); its frame shows it: left.
  - Tests: asm_scene `a_sketch_and_the_marks_follow_what_lies_behind_them`, silhouettes `a_part_keeps_the_files_colour_where_asked`, assembly_feel_tests `a_mates_texts_take_the_ink_that_reads_on_the_part_behind_them`, under.rs.
  - `mk8.sh` first does `git merge --ff-only agent/look-asm` in look-sketch, then tests and clippies it (scene, assembly-ui, drawing-ui, model-data). If look-last gets a fix commit before that: rebase look-asm on it first.
  **Rebase tried: `agent/look-onto` `b1ee9680c9`** = my 31 commits on design's newest `agent/design-typed` (`2add2dc10e`, not landed). look-last lies on 16 OLD copies of design's commits (up to `87940d0b42`), so never merge or
  rebase it whole (47 files clash): `git rebase --onto <design's tip or main once landed> 87940d0b42`. One hunk by hand; rerere in the clone has it. Do it in the clone: `rbgo.sh` goes on with the rebase, merging hunks word by word
  (`tokmerge.py`) and printing what is left, `setside.py` puts a text in a hunk. Theme tests on it: 24 passed; nothing else compiled. On main two hunks clash too: assembly_behaviors.rs (folder row: main's `.when(menu_on…)` plus our
  tree_fold/tree_sign) and builder.rs (silhouette_segments with our `view_look::lit_line(2.6)`).
  The clone `/root/look-scratch/next` (branches look-asm, look-onto) stays until look-last has landed.
**28 Dec 03:40 (lead 03:35: commit all, compile and test on the next ymini2 ticket, then the pictures: sketches on light and dark parts, the hole callout in dark).**
  agent/look-last (worktree look-sketch) is COMMITTED, tip `c80cfd30b4`, seven commits since `18e89a96ea`; only `.y/` is untracked (never commit). Not compiled yet: look-mk6's ticket (1798426818.25899) got the tip's sources at 03:39, so mk6 tests all of it.
  Units, one ticket after the other: look-mk6 -> look-mk7 (`mk7gate.sh`: starts `mk7.sh`, app + 22 pictures + GPU timings, only if mk6 is green; its verdict in `mk7gate.out`; if not green: fix, then start mk7.sh by hand) -> look-cof -> look-bandtime2 -> look-mk8 (only what mk6 leaves out: assembly-ui, model-data, hover matrix, counter-runs of the finished sketch and the callout).
  mk6 has three counter-runs which must fail; mk7 one (a rim that sinks into its face); mk7's CT lines: cut outline and ink marks not slower (limit 1 ms).
  84074 and 44288 are withdrawn (processes ended); their empty ticket files are still in `slotq.aside`.
  Differences from DESIGN found, fixes written in look-sketch, committed, not compiled: 1. a finished sketch had one mid grey on every part (1.1 to 1.6:1 on the mid-tone ones): both inks now, greys
  #5c5c62 / #a8a8b0 (builder.rs, themes, contrast.rs); 2. the same for a sketch in an assembly (asm_scene.rs); 3. a hole's callout was light text with a dark rim on a light part in dark (hole_callout.rs,
  value_ink.rs `Callout`); 4. callout, a drawn line's length and the value box lying in the plane were in the drawings' font (`view_look::label_fill/label_width`, font.rs `text_fill_laid`).
Local waiters may be gone after a compaction: look for `/root/look-scratch/{sp5,mk5,bandtime,cof}.finished` first; restart nothing that is still active
(`systemctl is-active look-sp5 look-mk5 look-bandtime look-cof`). Neither the fixes nor the new pictures are proven until sp5 and mk5 are green.
In mk5 look first at mk-asmsel, dim-short, dim-over-lines (rim on both sides of a tilted line), mk-ball (rest, lit), lit-states, an-curve, an-dev, mk-asmsect.
Design stays on hold for dark until they are clean.
Next: read both, `python3 lit5.py mk5` (one sheet per theme, with a picked edge of its own now), pictures at 200 %, paths to the lead, tell design.
agent/look-marks (look-faults) has 736cccd184 too now (`4e09dcc859`): land it when bandtime and sp5 are green.
The Mac's order is the lead's (`mac-order.sh`): leave the tickets alone.
Branches (nothing landed):
- `agent/look-last` (worktree look-sketch) `640cb8b618`: + `7cdb81600e` (Marks' new fields in the hairline test), `8bed9fd1c2` (a cut part's
  ground: `bounds` in ground_shadow.rs clips each caster's box by the section planes; height stays), `7d45ababeb` (hairline test's threshold).
- `agent/look-marks` (look-faults) `98e38b29eb`: the same ground fix and test threshold. Untracked zz_band.rs, .y: never commit.
Results:
- mkmac: scene 6 passed, assembly-ui 91 passed, clippy exit 0 (commit 13a28e06fa's tree).
- spark `gr.finished`: ground test 4 levels with the fix, 43 without (limit then 2, now 6: the cut face casts nothing); **not rerun with 6**.
- spark clippy (clip2) stopped at the hairline test's Marks: fixed, **clippy of look-last has to run again** (`clip2.sh`).
- mk2 on ymini2 (synced before the threshold fix), render: 4 passed, `an_outline_covers_the_picked_faces_boundary_beside_it` FAILED at its
  precondition (blue < 60; a picked face mixes 30 % of the part: 86): threshold now 120, **not rerun, so the hairline fix is not proven yet**.
- part-studio-ui: `a_dimensions_arrow_ends_on_an_unbroken_curve` FAILED (also in the counter-run with RIM_LAYER 29, so that run proves nothing).
  Cause seen in the ZZ pixels (circle top, light part, 1x): the blue curve is whole; under it, on the inside of a closed region, lies a thin
  purple line (9fa2df, 4863eb) and the arrow's rim (layer 9) covers that. Find it (builder.rs, layers 8/9, about lines 1299, 1383), then
  either the rim goes under it or the test measures only the curve. Fix the app if the circle gets thinner to the eye; then the counter-run.
Running: look-mk2 (pictures, both themes: mk-thin, mk-asmsel, lit-states, dim-short, dim-over-lines, ds-extrude, an-curve, an-dev,
s-section-view-two-planes, s-section-view-edit, mk-asmsect → `win/mk2/`, mk2.finished), then look-bandtime (ymini2, whole render crate old
against new, bandtime.finished), then look-cof (look-coarse's kernel tests + clippy; look-mesh-gate is checked out at look-coarse
`aa6b8935c8`; cof.finished). look-kmac (ymini, mesh): its ticket is set aside by the lead, leave it.
Order: 1. mk2's pictures at 200 % (outline at corners and thin sheet, dark hairline gone, arrows in front, no pale patch in the cut views;
one sheet per theme hover / picked / hover on picked). 2. purple line, `zz` out, commit, rerun the three tests + clippy. 3. tell design
(7f55b9e2…) whether dark is good. 4. bandtime → land look-marks. 5. cof → land look-coarse.
## Newest (27 Dec, 20:45 UTC; wins over what is below)
Lead's orders of 20:08 and 20:13: 1. now: the two picture faults of `/root/lead-scratch/relay/design-1930.md`; 2. the mesh stack is for the release after 05:00: kernel tests on a Mac, or on vibe2 after bool's fillet gate
(about 21:00), then bool's gate for it. **Nothing of mine on vibe2 before bool reports that gate through.** The goggles file stays on vibe2 and here. 3. dragged-corner pictures. Mesh debug output into files.

### 00. 21:45 UTC, wins over section 0
- **Closed outline (agent/look-marks, look-faults, tip `11fb30a1d7`)**: spark 21:38: 12 render tests green, incl. closed_from_every_side; clippy of render clean. Still to do: scene + assembly-ui results (same file in the combined build),
  `bandtime.finished` (GPU time against main's; then delete zz_band.rs), pictures, `landv.sh look-faults`.
- **Combined build (spark, unit look-litcheck, `litcheck3.sh`, look-last at `c475d4d90a`)**: everything compiles since the import fix (`renderer::Uploader`, on both branches). Running at 21:45; so far 1 failure:
  `new_look_tests::a_dimensions_arrow_ends_on_an_unbroken_curve` (its panic says which curve, part and how many spots; not read yet: printed at the end of the crate's run, in `spark:~/tmp/noshape-run-XVCrtB/t.log` while it runs, else in
  `litcheck.finished`). It is not known whether the drawing or the test is wrong. First suspects: the arrow's own dark ink lies over the curve where its tip touches (a tip may cover a spot; the rim may not), Ø / R / angle lines crossing
  a curve, a curve recoloured once dimensioned. Then: the rest of the new_look_tests (number_has_its_rim had not reported at 21:45), scene, assembly-ui, clippy.
- **Rims under the curves (agent/look-last, look-sketch)**: `636c481b44` puts every pale rim on `RIM_LAYER` 9, under all curves (10). `56769af1d8`: value texts are drawn after all lines, so they keep their rim; added where it was missing (sketch
  without a part, Offset's distance, a closed sketch's shown dimensions). `a8d4ac5348`: calmer picked plane and region fill in dark, with contrast tests. `3e40dd211f`: last typed-in opacities in the theme. `c475d4d90a`: import. Theme tests
  (24) and the style guard green. Nothing uncommitted but `.y/`.
- **5513 (ymini2, `slotq.aside/1798402187.5513`, set aside by the lead behind three others at 21:39)**: its copy of look-sketch has everything up to `c475d4d90a`. If spark isn't green when it starts, or the arrow fix comes later: withdraw it, fix,
  rsync the changed files and touch them, queue again from a copy of mkmac.sh whose scene list also has `dim-arrows lit-states dim-over-lines` (mkmac.sh rewrites jobs-mk.txt at its start). Never edit mkmac.sh while it runs.
- Pictures from it: `win/mk/<theme>/{dim-arrows,lit-states,dim-over-lines}` at 200 %. For the lead: arrow marks (diameter, radius, angle, short dimension), and one sheet per theme of hover, picked, hover on picked, on a light and a dark part.
  Offset's number head-on is GPUI text and has no test: look at it in dim-over-lines.
- Mesh stack: look-kmac waits on ymini; bool's gate not through; re-arm the cr13 waiter only once that run starts.

### 0. The 3D view's states (lead, 20:18), new look
Code: `agent/look-last` (worktree look-sketch), now on design's `e84af0ca27`, tip = the lit-lines commit; the outline = `dddd9099d3` on agent/look-marks (picked there too). Contrasts: `python3 /root/look-scratch/states.py > states.txt`, then
`grep "<3"`; the pairs that must hold 3:1 are tests in `crates/theme/src/contrast.rs`. H = `highlight.hover`, S = `highlight.selected`; on a part that is light in dark (or dark in light) H and S come from `other-ink`. Light | dark.
| what | plain | pointed at | picked | both | dimmed |
|---|---|---|---|---|---|
| part | `part.*` 1.3 \| 12.9 | outline H, `line.lit` 3 px | `selected-fill` + outline S 3 px, the same through an entity and in mate picks | as picked | `faded.isolated` 78 %, `see-through` 71 % to the ground; assembly `faded.part` 12 %, `snap-source` 30 % |
| face | the part's | boundary H 3 px, on the part 3.1 \| 3.1 | `selected-fill`, boundary S 3 px, 4.1 \| 4.1 | as picked | with the part |
| edge | `edge.part-base` + share, 1 px, on the part 3.7 \| 3.3 | H 3 px, part 3.1, ground 3.9 \| 4.2 | S 3 px, part 4.1, ground 5.2 \| 3.1 | as picked | to the ground |
| vertex | not drawn | H disc `sketch-mark.lit` 10 px | S disc 10 px | H over S | none |
| sketch line | `sketch.*`, 2 px (user's); out of the sketch `inactive`, part 3.1 \| 3.0 | H 3 px (own width + 1 px from 2 px up) | S the same | as picked | none |
| plane | `plane.outline` 3.1 \| 3.1, `plane.width` | border H 3 px | fill `plane.selected`, border S 3 px | as picked | `faded.plane` 4 % |
| region | `region.fill` | outline H 3 px | `region.picked`, outline S 3 px | as picked | none |
| mate connector | `connector.fill`, `rim` 1 px | `hover`, `hover-rim` | `selected`, `selected-rim` | as picked | `placed` 55 % |
Under 3:1 on purpose: pale fills (their line carries it), dimmed things, H against S (1.3: the fill or the pointer tells them apart), an edge between a part and the dark ground (the part itself stands out).
Classic keeps its numbers in `classic-light.toml` (`view3d.line.lit = 0` = its own widths). Widths in the shader: `marked` in `line_vertex`; the pick pass is unchanged. Test: `every_lit_line_is_as_wide` (offscreen.rs).
Outline closed at every angle: `a_picked_parts_outline_is_closed_from_every_side` (block, blades of 40 and 12 degrees, sheet; 12 turns, 1x and 2x).
**State (20:45): written, only the theme tests (24) and the style guard are green; shader valid in naga before the rebase. Render, scene and the studios are NOT compiled, no picture seen.**
- Units: look-rtest (spark, waits for a cargo slot there) -> `rtest.finished`; look-litcheck (spark, after it: clippy and tests of look-last) -> `litcheck.finished`; look-bandtime (ymini, after kmac: GPU ms of the outline,
  new against main's) -> `bandtime.finished`, scratch `look-faults/crates/render/examples/zz_band.rs`: never commit, delete it after; look-kmac (ymini) -> `kmac.finished`; look-mkmac (ymini2, ticket 5513) -> `mkmac.finished`;
  look-inkdrag (spark, ticket 2140942) -> `inkdrag.finished`.
- Next: 1. read rtest and litcheck, fix. 2. When litcheck is green and mkmac hasn't built yet, rsync look-sketch to `ymini2:noshape-host/agents/look-sketch/src/` (else mkmac's pictures have neither the lit lines nor `dddd9099d3`; run it again).
  3. bandtime: the new outline must not be slower. 4. Pictures at 200 %, light and dark: outline, lit edge and face in dark on a light part, connector, isolated parts, plane borders (stronger now). 5. `landv.sh look-faults`, crops to the lead.
- Still typed in: the hovered overlap's box 6 px (`asm_scene.rs`, `highlight.chip`), compared and hidden selected edges 1.5 px (`compare_feature_geometry`, `hidden_edges_dashed` in builder.rs), context references 2 px (`in_context.rs`, twice).
  The first and the last are lit lines: `view_look::lit_line(..)`; the 1.5 px ones to be decided.
- look-last on design's `e84af0ca27`: 3 commits of mine, the two marks commits (drop them once look-marks is on main), the lit lines `2b9da29f5f`. Backups `look-last-2045`, `look-last-2016`.
- Keep output small: at most 40 lines of 160 characters a command.

### 1. The two picture faults: `agent/look-marks`, worktree look-faults, off main, two commits, tip `dddd9099d3`
- Outline: assemblies pushed a selected part's faces out one by one, so corners stayed open. The new look now uses the Part Studio's band round the whole image (`BAND`, `scene.body_outline`).
- Marks: new `crates/scene/src/handle_marks.rs`: one outline round all strokes that touch, the small rings and the triads' heads filled; the pointer still hits the old strokes (a pick-only copy). Also in Part Studio's
  `section_manip.rs` and `triad.rs`. Faded handles stay hollow. Classic keeps its drawing order (read in the code; no picture compared). `handle_marks.rs` alone compiles and passes its 3 tests and clippy
  against stubs (`/root/look-scratch/hmstub`); the rest is not compiled yet.
- Unit **look-mkmac** (`mkmac.sh`, ymini2, ticket 5513, after qa's timing and design's build) builds look-last (old base) + marks, takes pictures into `win/mk/<theme>/<scene>/`, then tests and clippy -> `mkmac.finished`.
  Check at 200 %, light and dark; fix; `landv.sh look-faults`; send the lead the crops.

### 2. Mesh stack: `agent/look-mesh`, worktree look-mesh, three commits, tip `9addee6312` on today's main
- Uncommitted there on purpose, never commit: `mod zz_probe` in kernel tests/all.rs, ZZ_NOFINER in cpp/mesh.cpp, `.zz*`, zz_probe.rs.
- Proven: goggles bodies 207/207, 147/147, 41/41 faces ours, 0 open sides at all four qualities; brep --lib 115 passed. Times at opt 3 are inside the bar on 4 cores (the lead has the numbers); on one core four plates at fine are not.
- Unit **look-kmac** (`kmac.sh`, ymini, from the clean worktree look-mesh-gate, detached at 9addee6312): kernel mesh tests and brep clippy -> `kmac.finished`.
- After bool's gate: `bash /root/look-scratch/aftergate.sh` (starts cr19 kernel tests, cr20 clippy + brep tests + `tools/bool/gate.sh 9addee6312` -> `gate-stack.finished`, cr13b all 873 bodies -> `cr13.finished`, then
  `cof.finished` for look-coarse). If kmac is green, leave cr19 out.
- Then `tickgen.py` on `ordloc/ar-cr12o.out` for the counts in `tickets-mesh.diff` (COARSE_SHA; MESH-OPEN-242A83FE is closed now; new P3 for the ring walls of 020d3fc3, 723bdbe1, 76b75cf7), land with the tickets, send the
  lead and psui the sha. Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed" (no promise of "no gaps").

### 3. The rest
- `agent/look-coarse`: `8d19c5d8b2`, `aa6b8935c8`, kernel only, no bool gate. `coarse-test.sh` (ymini2) again after mkmac: it runs in look-mesh-gate, so check the branch out there first. Then `cof.finished`, clippy, land.
- `agent/look-last` (worktree look-sketch): my 3 commits rebased at 20:16 onto design's `79a03d61fc`, theme tests and guard green, not compiled there; on top the marks commit, to drop once look-marks is on main.
  Lands after design's. Backup `look-last-2016`. To check in pictures: title bar, tab bar with a folder, Configurations' empty note, Section view, drag arrows, analysis marks.
- Dragged corner: unit look-inkdrag waits on spark (ticket 2140942, the lead's aside list) -> `inkdrag.finished`, `python3 /root/look-scratch/dragba.py`, check at 200 %, send with `ink-ba/`.
- Delete at the end: private copies (vibe2 `~/tmp/look-gog`; local `gog/`, `pg/gog1.png`, `ordloc/{gb0,gb6}.*`, `gogck.out`, `g-*.txt`, `gg-*.out`, `hl-*`, `aa-*`, `ck-*`, `wb-*`, `wv-*`), `ordloc/bin-*`, `ordloc/o3-*`,
  `hmstub`, `/tmp/look-82.perf`, branches look-mesh-1945, look-mesh-2005, look-last-2016.
- Left aside: 269c06e4 is a broken input (edge tolerance 2.5 mm); 09489f90 f17/f19 are endless planes; 818552c9, 91923f72 loose edges not looked into.

## Orders in force (lead, 17:18), in this order
1. The picture branch: landed as `5baae8555f`.
2. Dragged-corner pictures (spark, after bool's second half, about 19:30): check at 200 % first, faults fixed before 22:00.
3. `agent/look-last` in a build gap on spark or on ymini2. 4. Body 242a83fe's open sides and the mesher checks on vibe2, one job at a time there.
Deletes: full literal paths only (NO-APPROVAL-PROMPTS). 40 lines at 160 characters per command. End the turn at 180k.

## agent/look-last (worktree look-sketch, on design's 5bdad19d84), 3 commits, HEAD 21042a9f53
- The last typed-in looks as tokens, darker drag arrows in light: clippy, theme tests, guard, render's overlay tests green on ymini2 on this base (last3.finished).
- `21042a9f53`: hover and open fills of the title bar's buttons (`pointed`, new `held`), `note_box` for the blue notes in Configurations, Variable Studio and input propagation, one folder icon, the camera menu's arrow. Guard green,
  syntax checked, NOT compiled: clippy again (`last-build3.sh` is the pattern) and pictures of the title bar, tab bar with a folder, Configurations' empty note.
- One box test fails in design's own screens (circularPattern, hole, sheetMetalStart: fields 2 to 3 px under their names); design fixes it and sends me its final sha. Don't rebase before that; land after design's branch.
- unit look-lastpics: after inkdrag.finished it builds the app on spark -> `lastpics.finished`, `win/last1` (light and dark; arrows against /root/design-scratch/s10l and s10d; Section view's plane button level with its field).
- Looked at for design: the new MBD status icon is right.

## The three mesher rules
- `noswap` and `bent` have a test now: `a_thin_round_between_splines_keeps_its_area_with_few_triangles` (tests.rs, uncommitted in look-mesh); passes, and fails with either rule off (1316 triangles; -19.7 %).
- `hair` (LOOP_HAIR) changes nothing in 873 bodies: take it out if hairchk.sh (last lines of cof.finished) shows 0 lines different on the three private bodies too (they are in vibe2 `~/tmp/look-gog/brep` now).

## 3. The mesh commit (next release after)
- Tests were green at `66bb891ce0` (50 mesher tests, `mesh_repair` 5). Against main, 873 bodies: faces over the allowed error, coarse 101/257, medium 158/547, fine 132/376, very fine 78/95; triangles
  +8.6/+4.5/+1.1/+1.2 %; open bodies in the export 227/228, 227/228, 227/227; the four private files 0 open sides.
- Speed is right now (uncommitted `Bends`: each spline step measured once, arcs by formula): fine +6 %, medium +0 % (bar 10 %), nobody 20 % and 0.1 s slower. Tests 51 + 5
  pass; over allowed 102/159/134/78 (main 257/547/376/95). Never commit `zz_probe.rs`, its `mod` line in `crates/kernel/tests/all.rs`, `.zz*`.
- Then: amend; `muts.sh` (`none` passes; `steps`, `seed`, `off`, `dome` fail a test); 242a83fe's cause (above) into `tickets-mesh.diff` at CAUSE_HERE (its other numbers are the newest ones, `tickgen.py`); tell the lead; gate `tools/bool/gate.sh <sha>`.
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

