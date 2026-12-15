# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 15:36 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 15:36 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 02a7d2f4, 430af98e/4358d27a/0166d1a5. QUEUED 306d1b6b (finished pattern's "3x" label passes the pointer
    and a single click through; double-click still opens its box). Tell the lead if it fails; fix forward in skasm-mac.
  - rp26 on b45 (reported to lead 15:3x): 3/6, 255/425. glyph-tile-r1, cpat-count, lpat-delete-copy match.
    session-sketch-heavy 50/143 and probe-below-profile-hover 49/122 stop at s47: live TANGENT to the woken arc
    (30.01,10.12) r 10.12 + HORIZONTAL with the construction line's midpoint, end x 19.9917; ours VERTICAL(PERP)+H at
    20.10. sc194-cpat-delete-seed stops at s35: ours lights Sketch 1's row (related) for the picked pattern; live doesn't.
  - IN skasm-mac, UNCOMMITTED, t69 (full psui lib + clippy, ymini2) running: (1) inference.rs: a woken circle's/arc's
    tangent also combines with best_h/best_v alignment at priority 1 (as the chain tangent does), test
    a_line_along_a_woken_arcs_tangent_level_with_a_woken_point_takes_both (fails without the fix); sketch lib 60 ok,
    scene sketch_mode:: 456 ok. (2) behaviors.rs related_features: a picked pattern (ed.pattern_selected) lights no
    row; assert added to a_click_on_a_patterned_circle... Then: commit, land.sh, b46 build (vibe2, b45.sh) AFTER
    rp27/rp28 finish (same binary path), rp29 = sketch-heavy, probe-below, sc194-cpat-delete-seed.
  - rp27 (vibe2 slot): row 60 seeds (rp22 already matched line-to-model-edge, re-recorded 12-15 live 15.30). If all 4
    match, close TICKETS row EV1213-SKETCH-DRAG-END-AND-MODEL-EDGE-DIM (docs-only).
  - rp28 (vibe2 slot): all 34 ev1213-sketch-hover-*/no-hover seeds, for the row-48 fit (summary script
    ~/tmp/skasm/fit48.py prints live's last line per take).
  - Row 48 part 2 (live2 take 1 of 14:49): (a) sideways, (b) along-past-end, each with a 0.3 s hold 3 mm off the end:
    no PARALLEL; (c) no rest: none. Original (rest on end, then straight to the start, leaving into line 2's side):
    PARALLEL. REQUESTS 15:28 asks (d) hold 3 mm toward the start, (e) past the end without a hold: H1 (a rest off the
    end drops it) vs H2 (only leaving into the line's side wakes it). Change nothing before.
  - Row 48 part 1: REQUESTS 15:30 asks (f) pointer off line 2's end at l, (g) rest on an empty spot not crossing a line,
    (h) rest on the first line's inside: which of these still levels the start with line 2's end (28.22).
  - s97 (L2EE): live's click took the spline's END HANDLE (end - derivative/9). Ours' natural_handles gives end -
    derivative*(1-u[n-2])/3 = /8.97 here (centripetal u), so the spot is ~the same; open is whether ours picks a
    handle with the spline unselected. Waiting for live2's (a)-(d).
  - No open P0/P1 sketch rows in TICKETS (1107/1108 skasm lines done 11-19). P2 skasm sketch rows: 48 (above), 60
    (rp27), 85 L2EE (s97), 873 DEPTH-2021 (needs an OK step from live2).
  - Older: REQUESTS 12-15 12:25 sc194 follow-ups; rp21 hover-on-selected s44; hovered-circle-then-near-tangent-line
    s18 (16.25 vs 19.38); ea167-trim/us162-trim need re-records; l-bracket/on-face-offset-plane diffs to the lead.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
