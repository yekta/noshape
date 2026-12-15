# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 12:02 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 11:04 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 7f3e08b2, 868c891d. QUEUED 93b35598 (6 changes: jj4 handle tip 10.5 px; used edge Dimension unless
    construction (aa3b); fillet corners together one radius + Equal; used-side trim leaves no corner point
    (keep_used_ends); held_quad_at (cc192); RIM_TANGENT_CIRCLE_PX 11.5 for circles/arcs (ss2)). QUEUED 2ae2d87f alone
    (skasm-runpy, run.py EMPTY_QUERY_ERROR_SINCE); until on main compare with
    `ssh vibe2 'cd ~/tmp/skasm && python3 uip/tools/ui-parity/run.py --compare-only --out ~/tmp/skasm/rpN <takes>'`.
  - Next: replay cc192/sc194-fillet-two-corners/us172-trim-top/us189 (re-recorded by live2)/sketch-heavy s25 with a
    fresh vibe2 binary (b41.sh); read rp21/rp22; fold live2's sc149-ellarc-below and sc194-cpat-delete-seed takes.
  - Replays: rp20 2/2. rp18 used22-equal-to-used PERPENDICULAR = replay timing (x=40 edge woken by a >60 ms gap on
    loaded vibe2; rp19 matched). rp21/rp22 waiting in vibe2's slot (09:10 binary; b42 rebuilt 10:50).
  - Asked live (REQUESTS.md 12-15): sc149-ellarc-below arc direction (reader end mirrored?), sc194-cpat-delete-seed
    (what the s35 click picks). ea167-trim/us162-trim
    = live's missed Line clicks (12-11 retake drew the line 3/3): seeds need a re-record (REQUESTS 12-12 15:09).
  - Open: l-bracket and on-face-offset-plane (rp16) feature-dialog diffs: route to lead. DEPTH-2021 dr454 needs an OK
    step in seeds (live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
