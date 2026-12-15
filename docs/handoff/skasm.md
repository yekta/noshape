# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 18:13 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 18:13 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED f35fba2c (woken arc tangent + alignment combo; picked pattern lights no row). QUEUED 5ea25aa9 (4 commits,
    folds f73beafd): row-48 part 1 (start_point_pending / POINT_AT_START_REST 250 ms; rp29 on b46: all 4
    first-line-start seeds + 6 controls + sc194 match); a picked spline handle reads "Point" at its tip
    (Sketch::spline_arm_tip; L2EE s97, live2 jj4); spline + handle read "Min dist" from the tip (live2
    spot-repeat-selfix s133); the replay dump's "wokenKinds". Tell the lead if it fails; fix forward in skasm-mac.
  - Spline/Construction (live2 13:44 re-take with fixed sel.js, spot-repeat-selfix): lit only while the end handle is the
    whole selection; Escape x2 keeps it; 2nd click toggles off; add to the spline: unlit. rp32 (take as scenario in
    vibe2:tmp/skasm/sc32, --scenarios) matched all of it on b47 except s133's readout (fixed above). Old "first pick
    only" was a sel.js artefact (withdrawn by live2). (jj)/(ll) selfix re-takes pending from live2: nothing of ours
    rests on them.
  - OPEN s47 (session-sketch-heavy, probe-below-profile-hover): ours PERPENDICULAR + HORIZONTAL at x 20.1017, live
    TANGENT (arc) + HORIZONTAL at 19.9917. rp33 (b48 wokenKinds): the arc IS woken (6:Arc; circle 11 too, 3 = bottom
    line, mid 17). noshape_sketch::infer with the app's ctx (SI, 3 deg, snap wpp*7.5, cursor (19.964, 4.956) = the
    pointer's pixel, all 7 woken) puts the tangent combo first (6.749 px vs 6.767): so sketch_mode::infer drops or
    outranks it. Not yet ruled out: ctx.screen (square_view / Perpendicular to line 3 via square_near), anchor_point,
    start_aligned, the crossing step (crossing_in_reach / direction_onto). Next: dump the top 5 of `all` (and the
    crossings) at the click in inference_dump, rebuild, rerun rp33 (vibe2 rp33.sh), then fix. Fit only what s47 shows.
  - Side bug seen (not fixed): the woken circle/arc tangent block pushes `u` (base + off) even when the pointer is near
    base - off (inference.rs ~711): circle 11 gives TangentTo at (15.39, 1.64), the wrong side. Harmless here; check
    LINE-TANGENT-WHICH-SIDE tests before touching.
  - L2EE row: fillet s27 fixed on main (4358d27a); dim-line-midpoint matched (rp24); s97 fixed (queued); probe-below
    s25 to check with rp30 (vibe2 rp30.sh, 4 L2EE seeds) after 5ea25aa9 lands; then close TICKETS row 85.
  - Row 48 left: 5 line2-end-then-start-* (PARALLEL; live2 16:4x control re-take: the original still gives PARALLEL;
    live2 checks a stepped move, wait); hover-line-middle-then-end-above-it s26: live's 12-08.10 recorder walk passes
    line 2's midpoint in ONE 4 ms sample 5.65 px off and doesn't wake it, ours does (distance-only wake): asked live2
    REQUESTS 12-15 16:57 (frame needed vs reach < 5.7 px). Don't change until answered.
  - P2 skasm rows left: 48, 85 L2EE, 873 DEPTH-2021 (needs an OK step from live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
