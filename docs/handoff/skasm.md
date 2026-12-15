# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 16:35 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 16:35 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 7627f6fb (= 306d1b6b, pattern label pass-through). QUEUED f35fba2c (2 commits): woken arc/circle tangent
    + best_h/best_v alignment combo (inference.rs; fixes session-sketch-heavy/probe-below-profile-hover s47) and a
    picked pattern lights no feature row (behaviors.rs related_features; sc194-cpat-delete-seed s35). psui lib 1254 ok.
    Tell the lead if it fails; fix forward in skasm-mac.
  - TICKETS row EV1213-SKETCH-DRAG-END-AND-MODEL-EDGE-DIM closed (90b5d4f9; rp27 4/4).
  - IN skasm-mac, UNCOMMITTED (row 48 part 1): sketch_mode.rs start_point_pending / last_move /
    POINT_AT_START_REST 250 ms: the point under the pointer as a drawing tool starts wakes once the pointer rests on
    sketch geometry before the first click (live2 ev1215 (f)-(h): level only with the pointer on line 2's end at l AND a
    0.8 s rest on the first line's start or inside; not after a rest on empty, nor with the pointer elsewhere at l).
    Test the_point_under_the_pointer_at_l_wakes_after_a_rest_on_geometry_as_live2_ev1215; t70 scene sketch_mode:: 457
    ok, clippy clean. Next: b46 (vibe2, ~/tmp/skasm/b46.log, built from f35fba2c + this) then
    `ssh vibe2 'cd ~/tmp/skasm && ~/bin/slot bash rp29.sh > rp29.log 2>&1'` (13 seeds: the 4 first-line-start misses,
    6 hover controls, sketch-heavy, probe-below, sc194-cpat-delete-seed). If clean: commit + land.sh.
  - rp28 (b45, 34 row-48 seeds): 24/34. Misses: 4 first-line-start (the fix above); 5 line2-end-then-start-* (PARALLEL:
    live2 15:28 (d)/(e) also gave none, neither H1 nor H2 holds; live2 re-takes the original as a control: wait);
    hover-line-middle-then-end-above-it s26 (ours wakes line 2's midpoint on the glide from its end, 4.5 px off it,
    end levels at 24.23; live 22.17, but the click is ~7.4 px from that level: wake or reach unclear).
  - s97 / spline (lead 16:3x): live2's answer in /root/lead-scratch/relay/live2-c153-0750.md section "16:3x":
    Construction lights only when the first pick after drawing the spline is its end handle (KFkC). Read it next.
    Ours' handle spot ~= live's (end - derivative*(1-u[n-2])/3 = /8.97 here vs /9).
  - P2 skasm sketch rows left: 48 (above), 85 L2EE (s97), 873 DEPTH-2021 (needs an OK step from live2).
  - Older: REQUESTS 12-15 12:25 sc194 follow-ups; rp21 hover-on-selected s44; hovered-circle-then-near-tangent-line
    s18 (16.25 vs 19.38); ea167-trim/us162-trim need re-records; l-bracket/on-face-offset-plane diffs to the lead.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
