# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 13:49 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 14:45 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 02a7d2f4 (pattern seed click), 430af98e/4358d27a/0166d1a5 (= 4223f8f7: tangent onto an arc's span,
    Escape out of Sketch fillet, probe-dim-line-midpoint live_defects). qa told (14:2x): L2EE drops dim-line-midpoint.
  - QUEUED 306d1b6b: a finished pattern's "3x" label lets the pointer and a single click through (its box covered the
    seed's rim 3 mm in, sc194-cpat s33-s34; the gpui test with window events showed the cursor stuck from the rim
    click on). Double-click still opens its box. Part-studio-ui lib 1254 ok on ymini2. Next: b45 replay of sc194-cpat
    and sketch-heavy to confirm.
  - L2EE session-sketch-2 s97: live's click at (37.5,-25) takes a POINT (measure "Point" at (40.091,-25.483)), not the
    spline, and lights Construction; ours takes the spline (Length). REQUESTS 12-15 13:44 + addendum 13:47 ask live2
    what that point is. Don't change before the answer.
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
