# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 11:04 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 11:04 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 7f3e08b2 (chain corner / midpoint box / crossing rule). QUEUED 868c891d (yy trim_snap; second-line VERTICAL
    needs no model edges). QUEUED 2ae2d87f alone from worktree skasm-runpy: run.py EMPTY_QUERY_ERROR_SINCE (pre-12-11
    recordings' empty Sketch plane "ok" no longer masks replays). Until it is on main, compare with the patched copy:
    `ssh vibe2 'cd ~/tmp/skasm && python3 uip/tools/ui-parity/run.py --compare-only --out ~/tmp/skasm/rpN <takes>'`.
  - UNCOMMITTED in skasm-mac (t52: handle-tip test green; t51 psui sketch suite 1193 ok; t54 = scene tests + clippy):
    (1) jj4: a spline handle's tip takes its arm within 10.5 px (sketch.rs handle_tip_pick, sketch_mode
    in_handle_tip_square; test a_spline_handle_tip_takes_its_arm_within_10_px). (2) live2 aa3-aa5: a lone used curve
    takes a dimension unless construction (us189 recording stale, re-record asked via lead). (3) sc194-fillet-two-corners:
    corners committed together keep one radius, the rest Equal (after_fillet). (4) us172-trim-top: a trimmed used side
    leaves no point at a corner another used side's end lies on; that end gets a Coincident (keep_used_ends).
    (5) cc192-tangent-ellipse-circle: a quadrant under the pointer at a tool change/chain end doesn't wake until left
    (held_quad_at); a move starting on a quadrant doesn't "pass" it. Commit + land.sh once t54 is green.
  - Replays: rp20 2/2. rp18 used22-equal-to-used PERPENDICULAR = replay timing (x=40 edge woken by a >60 ms gap on
    loaded vibe2; rp19 matched). rp21/rp22 waiting in vibe2's slot (09:10 binary; b42 rebuilt 10:50).
  - Asked live (REQUESTS.md 12-15): sc149-ellarc-below arc direction (reader end mirrored?), sc194-cpat-delete-seed
    (what the s35 click picks). Waiting: aa3b (used-edge controls), ss (arc missing-span tangent). ea167-trim/us162-trim
    = live's missed Line clicks (12-11 retake drew the line 3/3): seeds need a re-record (REQUESTS 12-12 15:09).
  - Open: l-bracket and on-face-offset-plane (rp16) feature-dialog diffs: route to lead. DEPTH-2021 dr454 needs an OK
    step in seeds (live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
