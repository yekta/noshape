# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 20:4x UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 20:4x RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - COMMITTED in skasm-mac, NOT yet queued: 50ad07c114 on top of the 5ea25aa9 stack (5ea25aa9 FAILS: fe551cb28d broke
    psui a_spline_arm_clicked_reads_its_length_as_live; 50ad07c fixes it). Lead OK'd folding: after the b53 replays are
    clean, `tools/tiers/land.sh` from skasm-mac (read `git diff --stat origin/main...HEAD` first) so the old job folds.
    50ad07c: (1) before a tool's first click, a stop within MID_WAKE_PX 3 px of a LINE (distance to the line, not the
    midpoint; not with the pointer on a point, live2 06d42861 "end" case) wakes its midpoint, no minimum stop (live2
    19:3x grid: 2.8 px off woke, 3.7 never; 4/8 px along woke); after a click a Midpoint snap wakes as before; a click
    on a midpoint wakes it. (2) `woken_mid_ends`: the woken line's ends join ctx.woken only when anchored (a line's
    END levels with the nearest of start/mid/end: grid y 20.24); not for the start (06d42861 "middle": no VERTICAL at
    the start). (3) sketch_mode crossings: a tangent-line crossing ranks over a perpendicular one (s47 probes);
    inference.rs comment fixed. (4) Offset lone-point pick (hexagon s126 JF1). (5) spline arm: `tip_picked` /
    `note_arm_pick` (psui click handler records handle_tip_pick): tip pick reads Point, along the arm Length.
    Tests t82 (Mac): inference 26/26, scene sketch_mode 460/460; t80: psui spline 31/31, clippy clean.
  - Tangent "side bug": NOT a bug. live2 8 takes (ev1215-sketch-line-tangent-from-outside-{circle,arc}-{upper,lower}
    --t1/t2; circle at the ORIGIN r 10.1894, start (-29.7394,0)) end ON the touching point (COINCIDENT+TANGENT), which
    ours takes on either side already; the far tangent direction stays right-side (LINE-TANGENT-WHICH-SIDE 12-12).
    Test a_line_from_outside_a_woken_circle_ends_on_the_touching_point_the_pointer_is_near. Told the lead.
  - RUNNING (local task: b53 build on vibe2, then rp41 + rp40 under slot; logs vibe2 ~/tmp/skasm/rp41.log, rp40.log):
    rp41 = scenarios dir sc41 (45: s47 seed + 6 s47 probes + hover-line-middle 6 + midpoint grid + 8 tangent takes);
    rp40 = rp37 (29 midpoint seeds) + rp38 (13). Read with `grep -av ": match"`. On b51 (rp39) the grid + 6 takes all
    matched; the s47 takes still differed at step 47 (ours never woke the construction line (40,0)-(55,6.2)'s midpoint:
    the pointer walks off its end near-parallel; the 3 px line rule should fix it). On b50 rp37: ev1212-sketch-line-end-
    on-line-middle s17 and sk547-line-rubber-hover-mid s28 gave HORIZONTAL where live gives MIDPOINT: check on b53.
  - THEN (lead 20:4x): replay ea167-trim (seeds 65109a98: tests/ui-parity/ea167-trim-reads.json, ea167-trim-line-first
    .json; queued, take them from origin/queue/776dfea9-65109a98) and dr454 (d877e92e: dr454-hole-table.json,
    dr454-hole-table-types.json) on b53. live: the line (0,-4.82)-(0,15.01) is VERTICAL both orders; Trim at (-14.2,5.74)
    deletes the WHOLE elliptical arc leaving orphan points (-20.10,0) and (0,8.12) (line-first: only (-20.10,0)). dr454:
    OK (plain click) closes the panel, tool stays Hole table, one sheet click places the table and ends the tool.
  - Hexagon (offset-pick-hexagon-selfix): s101 spline handle drag (live moves the END point + re-solves fit points;
    ours the tip) not fixed; s134 click in space: live no offset + clears selection, ours offsets: asked live2
    REQUESTS 12-15 19:19 (construction? polygon-owned?). Don't guess.
  - L2EE row: rp30 (vibe2 rp30.sh, 4 L2EE seeds incl. probe-below s25) once the refolded stack lands; then close
    TICKETS row 85.
  - Row 48 left: 5 line2-end-then-start-* (PARALLEL; live2 checks a stepped move).
  - P2 skasm rows left: 48, 85 L2EE, 873 DEPTH-2021 (needs an OK step from live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
