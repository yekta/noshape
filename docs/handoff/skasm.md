# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 13:49 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 15:16 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 02a7d2f4 (pattern seed click), 430af98e/4358d27a/0166d1a5 (= 4223f8f7: tangent onto an arc's span,
    Escape out of Sketch fillet, probe-dim-line-midpoint live_defects). qa told (14:2x): L2EE drops dim-line-midpoint.
  - QUEUED 306d1b6b: a finished pattern's "3x" label lets the pointer and a single click through (its box covered the
    seed's rim 3 mm in, sc194-cpat s33-s34; the gpui test with window events showed the cursor stuck from the rim
    click on). Double-click still opens its box. Part-studio-ui lib 1254 ok on ymini2. Next: b45 replay of sc194-cpat
    and sketch-heavy to confirm.
  - L2EE session-sketch-2 s97: live2 (14:5x): live's click at (37.5,-25) took the spline's END HANDLE point
    (40.091,-25.483) = end - derivative/9 (start handle = start + derivative/9; derivative (45.52,49.57), 4 points),
    2.6 mm (9.5 px) from the click; ours took the curve. Ours makes handles at "a third of the natural end
    derivatives" (sketch.rs add_fit_spline_with_handles): check ours' handle spot and whether it is pickable with the
    spline unselected. live2's takes (a)-(d) (4th point, no polygon, polygon first, mid-curve + handle click) are
    running: wait for them before changing.
  - REQUESTS 12-15 14:49 (queued behind those): does a 0.8 s rest on a line's END wake the line for PARALLEL? (row 48
    part 2: live PARALLEL in line2-end takes; ours woken [4] = the end point only; but the 40px-ref end-rested-moved-
    straight-off take gives none at 5.9 deg). Our replay pointer leaves line 2's end 9 px off it at the first sample,
    so no on-line wake by our rule (ends_or_middle box 7.5 px). Takes (a) sideways off, (b) along off, (c) no rest.
  - b45 built (vibe2 ~/agents/skasm-mac/target/debug/noshape 15:03, with 306d1b6b). rp26 queued in vibe2's slot behind
    bool's gate (15:14): ~/tmp/skasm/rp26.log, results `grep -a -E "^[a-z0-9].*: |^score" rp26.log` (sc194-cpat-delete-
    seed, session-sketch-heavy, probe-below-profile-hover, fillet-glyph-tile-r1, sc194-cpat-count, sc194-lpat-delete-copy).
    Report its score to the lead. 306d1b6b still queued at 15:1x; tell the lead if it fails (fix forward in skasm-mac).
  - Next (lead 15:1x): TICKETS sketch rows, top P0/P1 first (only P1 SUITE-REGRESSIONS-1107/1108 skasm lines open).
  - rp23 (b44): 6/19; phone-stand matches 147/147 (told psui: s15 not reproduced).
  - Row 48 hover family (10 ev1213-sketch-hover-* misses in rp23) has two parts:
    (1) first-line-start takes: live's new Line start aligns HORIZONTAL with the last line's (line 2's) end from 45-65 mm
    away at 1.5-1.78 mm off level; ours wakes `last_line_end` only within LAST_LINE_END_PX 15 px. Evidence against any
    distance: circle-centre-level-with-line-endpoint (Circle, 10 mm away, ~1 px off: none). Line vs Circle, or the
    hover before? Undecided: fit across all 36 ev1213-sketch-hover-* live takes before changing.
    (2) line2-end takes: hovering line 2's end 0.8 s wakes line 2 for PARALLEL (live end moved 1.6 mm onto parallel);
    ours wakes only the point (woken [4]). Live: 2.0 mm off level does NOT align with that end (ours: within reach).
  - REQUESTS 12-15 12:25: sc194 follow-ups (a copy's rim, shift+click, linear pattern, a second click).
  - rp21: hover-on-selected s44 EDGE/POINT. rp22: hovered-circle-then-near-tangent-line s18 (16.25 vs 19.38).
  - ea167-trim/us162-trim = live's missed Line clicks: seeds need a re-record (REQUESTS 12-12 15:09).
  - Open: l-bracket and on-face-offset-plane (rp16) feature-dialog diffs: route to lead. DEPTH-2021 dr454 needs an OK
    step in seeds (live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
