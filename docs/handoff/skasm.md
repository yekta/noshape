# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 13:18 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 13:18 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED 7f3e08b2, 868c891d, 93b35598, 2ae2d87f. QUEUED ffb9ad00 (2 commits: a click on a circular pattern's seed
    takes the pattern, selection field `selected_pattern` + `pattern_selected`, Delete drops only the pattern, ui_state
    counts none (live2 sc194-cpat-delete-seed); sc149-ellarc-below live state end flipped to (0,-7.89) (live2: the
    reader flipped a clockwise elliptical arc); `tangent_onto_arc_span` skips a circle already touching the arc's circle
    (qa EV1214-SKETCH-DRIFT-L2EE probe-below-profile-hover / sketch-heavy s25)).
  - RUNNING on vibe2 (slot): rp23 (20 takes, b44 binary 12:44 with the pattern change, us189 seed+live copied from
    main: cc192, sc194-fillet-two-corners, us172-trim-top, us189, sketch-heavy, sc149, sc194-cpat, rp22's 11 misses,
    ev1214-session-phone-stand) and rp24 (qa L2EE: probe-below-profile-hover, probe-dim-line-midpoint,
    session-sketch-2, sketch-fillet-glyph-tile-r1). Read: `ssh vibe2 'grep -a -E "^[a-z0-9].*: |^score" ~/tmp/skasm/rpN.log'`.
  - TODO psui ask: ev1214-session-phone-stand s15: 6th line clicked at (20,10) from (37.31,62.54): live square to the
    previous segment (2nd PERPENDICULAR, end (21.33,9.68)), ours aligns level with chain point (30.01,10.05), no
    constraint. Read rp23's snap-trace at s15: is (30.01,10.05) woken (the earlier chain click)? Answer psui.
  - TODO L2EE probe-dim-line-midpoint: Dimension tool click on a line's midpoint: live selection 0 and NO dimension
    after the (15,-8) click (nor after the (10,0)+(10,-8) pair: live count 0 then 1, no dimension); ours takes the
    line and places LINEAR 30. Check live2 shots (click-mid/place-mid/place-10) before changing; maybe ask live2.
  - TODO L2EE sketch-fillet-glyph-tile-r1 s27 selection 0/1, session-sketch-2 s97 tool Construction/null (rp24).
  - Pattern hover: live lights all 3 circles on hovering the seed (n9); ours only the seed. In the 09:10 replay our
    click at the rim after the pattern hit nothing (hover None); see rp23's sc194 stderr.
  - REQUESTS 12-15 12:25: sc194 follow-ups (a copy's rim, shift+click, linear pattern, a second click).
  - rp21: sketch-heavy s25 (= the tangent fix), hover-on-selected s44 EDGE/POINT. rp22 26/37: row 48 hover family
    10 misses + hovered-circle-then-near-tangent-line s18.
  - ea167-trim/us162-trim = live's missed Line clicks: seeds need a re-record (REQUESTS 12-12 15:09).
  - Open: l-bracket and on-face-offset-plane (rp16) feature-dialog diffs: route to lead. DEPTH-2021 dr454 needs an OK
    step in seeds (live2).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
