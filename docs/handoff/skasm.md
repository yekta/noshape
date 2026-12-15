# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-15 10:04 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW
- RULE (lead 12-01): handoff edits never ride in a code stack. Edit the handoff only in /root/projects/noshape-wt/skasm-handoff
  (branch agent/skasm-handoff, `git checkout -B agent/skasm-handoff origin/main` first) and land it alone as a
  docs-only commit (land.sh from that worktree). The code worktree's copy of this file is stale: never commit it there.
- RULE (lead 12-09 12:3x): hand off at 180k context (update this file, end the turn).
- 2026-12-15 10:04 RESUME HERE (older blocks: archive, "Moved from the handoff 2026-12-15 10:04").
  - LANDED ddce8d6f (Escape/Zoom window). QUEUED 0fefca05 (chain corner square within 9 px of the end at any
    length; midpoint box 7.5 px along / 7.75 across; a square corner crossing a line holds only within a point's
    reach along it (sketch_mode direction_onto_curve Line arm); CONSTRAINT_NEEDS_SKETCH bubble kept to sketch close).
  - skasm-mac LOCAL on 0fefca05, uncommitted, t50 (Mac) running: (1) yy: Hints.trim_snap marks Trim's Coincident at a
    fit spline's new end (tools.rs mark_trim_snap); ui_script dump adds a COINCIDENT per marked one (live 2 -> 4);
    test trim_takes_a_splines_part_cut_by_a_line_as_live2_ev1214. (2) second-line VERTICAL (sketch_mode ~5050) needs
    no model edges in the plane (live sk547-two-selected-esc-tool, ev1214-session-hover-on-selected: none; every
    no-part seed: one); test case "model". Land after t50 green.
  - Asked live2 via lead 09:5x: (aa3b) us189 none vs aa3 LENGTH: symmetric block / shift+7 / edge above the plane,
    one at a time (ours: a lone used curve takes no dimension, sketch_mode ~7935); (jj4) which of KFkC/KFZB/KFVB is
    spline/arm/tip (s96 at (37.5,-25) picks KFkC 15 px from live2's "tip"; jj3 6-10 px KFkC, 11-13 KFZB); (ss) arc
    missing-span rim tangent control (sketch-heavy s25: ours TANGENT 3.2 px off on the full circle, live none).
  - uf answered: live follows upstream at once, its reader is stale: ours right; used22-upstream-follow needs a re-solve
    step before the read (live2).
  - Replays on vibe2 (~/tmp/skasm/rpN.log, "RPN-DONE"): rp17 0/31 all at step 1 Sketch plane "error" (load during the
    09:10 build, likely; recheck in rp21/22); rp18/rp20/rp21/rp22 queued in the slot with the 09:10 binary (no crossing
    rule, still the 5 deg cap): rebuild (b41.sh, NOSHAPE_RB_HOST=vibe2) and replay zz/phone-stand if they differ.
  - Open: l-bracket and on-face-offset-plane (rp16) are feature-dialog diffs: route to lead. DEPTH-2021 dr454 needs an
    OK step in seeds (live2). Handoff trimmed to state only.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: `ssh vibe2 'bash ~/tmp/skasm/rp3.sh'` -> vibe2:tmp/skasm/rp3/<take>.json; live states tests/ui-parity/live/.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
