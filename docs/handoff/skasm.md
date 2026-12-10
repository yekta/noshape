# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-10 23:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 12-10 23:18 RESUME HERE (newest; older blocks hold where this doesn't say; 20:40 and older moved to the archive).
  - QUEUED 08a4285d = 4c25b307 (menu/Select other) + 6c6724093c (s38: sketch menu's Curve/surface analysis… opens the
    CurveSurface panel on the right-clicked curve, Esc clears the sketch selection; s34: Make transparent/Isolate over
    a sketch reads as the dialog over it, and the sketch's Cancel capture (sketch.rs ~8000) closes it first).
    Mac psui 124 green. Code worktree skasm-mac clean.
  - EDGE-WAKE: misread (used edge is reference_only). The real hover-face s11 gap: the 3-point arc's 2nd click aligned
    with the line midpoint adds a listed point + MIDPOINT (link_woken_mids, sketch_mode.rs ~2426); live none. Waiting
    on live2 ARC-MID-ALIGN (REQUESTS 22:41, live/skasm/dim-arc-1210/).
  - bk471 BK471-DIM-TWO-PICKS (qa ticket 9c0da33fc5): waiting on live2 (same request).
  - GLYPH-ISO PARKED: a unit probe with the take's camera (dir (-0.433,0.75,-0.5), up (-0.25,0.433,0.866),
    0.275365 mm/px), lines via the Line tool, the 3rd VERTICAL and Front selected acts as live (click (10,10) keeps
    line 2); our tile offset 10+10(|nx|+|ny|) along the normal matches live's tiles. Only the full replay differs
    (ours drops both lines at s27); needs a replay that dumps ui.glyph_boxes / a shot at s26 to see what is hit.
- 12-10 21:57 RESUME HERE (newest; the 21:42 block below holds where this doesn't say).
  - ALL UNCOMMITTED in skasm-mac (nothing landed yet this round). Order: Mac tests green -> one commit -> land.sh.
    The hover-face hunks are NO LONGER parked: live2 answered, they go in this commit (sm-face.diff obsolete).
  - In the tree: the 5 menu fixes + 2 tests (21:42 block); Hide all sketches: SketchEditor.hidden_here + psui
    sketch_hidden_here() so the edited row reads hidden (test hide_all_sketches_hides_the_edited_sketch);
    Select other in a sketch (sketch_select_other): imprinted region = "Face of Sketch 2" listed right after the
    sketch's curves, regions no longer at plane depth, planes PARALLEL to the sketch dropped (was: own plane), no part
    rows in a sketch (behaviors start_select_other), edge-on planes within reach (model-core planes_along_ray gets
    `tol`; unit test extended); test select_other_in_a_sketch_on_a_face (multiset + first row, like the sel27 tests).
    Text from behind: sketch_hover_pick, seen from the plane's back (forward . normal > 0) the sketch's own
    non-imprinted region under the pointer beats a part FACE (is_imprinted_region helper). EDGE-WAKE: pointer move
    wakes a plumb/level model_lines edge within 9 screen px of a Line's anchor (no rest), so the parked
    square_to_woken_level_edge gives PERPENDICULAR; scene test a_line_square_to_a_woken_plumb_model_edge_is_perpendicular
    extended (0.8 mm -> perp, 3.65 mm with no rest -> horizontal).
  - 22:05: the first Mac run failed only hide_all_sketches_hides_the_edited_sketch (a NEW sketch isn't in the studio; its
    row is ui_script's hard-coded new-feature row): that row now reads sketch_hidden_here(), the studio assert dropped.
    Rerun: mac-all.sh in flight (~/tmp/skasm/mac-all.out).
  - Runs in flight 21:57: Mac ~/tmp/skasm/mac-ps.sh (old filter) then run ~/tmp/skasm/mac-all.sh
    (`NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh bash -c "$(cat ~/tmp/skasm/mac-all.sh)"`: model-core interaction::,
    scene sketch_mode::, psui filters incl select_other/hide_all). vibe2 build + rp3 (now 12 takes incl
    sketch-hover-face, sketch-hover-construction-states, face-menu-select-other, sel27-other-keeps-pick) ->
    ~/tmp/skasm/rp3.log. Before rp3: 4/8, 340/383.
  - Expected leftovers: Select other ORDER among the block's faces/edges differs between live's two sketch takes
    (used-line s28: F, Front plane, F, F, E, E; face-edge s27: Front plane, F, F, E, F, E): not derivable, multiset only.
  - live2 answers (live/skasm/*-1210/index.md): GLYPH-ISO: in iso every tile is 1 glyph; line 1's HORIZONTAL tile
    sits 11.5 px BELOW its anchor (lo (0.31,1.08)), VERTICAL glyphs anchor at the line ENDS (point tiles), so (10,10)
    hits the line. Ours puts a 2-glyph row on line JFB (likely the VERTICAL on the line row): next fix, in sketch.rs
    `line_side` branch (~6425). SPLINE: live varies take to take (3 vs 5 HORIZONTAL with the same clicks; end stays
    at the click y -4.57): hover-spline s18 is live variance, not a target; HORIZONTAL is a point + external (origin).
- 12-10 21:42 RESUME HERE (newest; the 20:40 block below holds where this doesn't say).
  - cg573-stack MATCH on the 394ab6c3 tree (vibe2 replay 20:59). c963ae27 + 394ab6c3 queued (lead reports).
  - UNCOMMITTED in skasm-mac (besides the parked hover-face hunks, ~/tmp/skasm/sm-face.diff: `git apply -R` it
    before committing, re-apply after), live2 gap-take fixes, Mac part-studio-ui filtered 70/70 green 21:3x:
    - app ui_script.rs: `field:X` falls back to `button:X` (text dialog Bold toggle).
    - sketch.rs menu `item`: Zoom to fit/selection, Select other…, Align view, View normal to(+ sketch plane), Hide
      other/all sketches leave the right-clicked entity unselected (live2 sketch-used-line-menu-rows; Extrude…,
      analysis keep it). Test a_right_clicked_line_joins_the_selection_only_for_rows_acting_on_it.
    - sketch.rs view_sketch_normal_from_menu (+ viewport animate_to_direction_keeping): the menu's View normal to
      sketch plane centres on the sketch outline box (text: its box, not letter outlines; edit at 21:3x NOT yet
      compiled), empty sketch turns about the right-clicked point. Live matched exactly (22.511, 7.71) in
      background take. Test view_normal_from_the_menu_keeps_the_right_clicked_point_or_centres_the_outline.
    - ps ui_script.rs: a Section view in a sketch reads as the dialog, dialogs [sketch, section] (planes-section MATCH).
    - behaviors.rs hide_sketches: Hide all sketches hides the edited sketch too (used-edge-hide-revolve s12).
    - tests/ui-parity/sketch-background-menu-normal-confirm.json ours_on: (3.5,4) then (15,12) (background, not a glyph).
    - Next: compile (Mac mac-ps.sh filter "right_click menu section normal"), replay ~/tmp/skasm/rp3.sh on vibe2
      (a run was in flight 21:4x, log ~/tmp/skasm/rp3.log), commit (yekta), land.sh from skasm-mac.
  - Open after that (rp3 21:26): Select other… lists in a sketch (used-line s28, face-edge s27): live has "Face of
    Sketch 2", Front plane, no "Part 1"/Top plane; behaviors.rs start_select_other (many takes, careful). text take
    s35: after View normal flips to the back, ours' rclick (15,12) hits the part face, live the text (edited sketch
    picked through the part from behind?).
  - REQUESTS (no answers yet 21:42): GLYPH-ROW-ISO-SELECTED, SPLINE-HORIZONTAL-PAIRS, MODEL-EDGE-WAKE-PASS.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
