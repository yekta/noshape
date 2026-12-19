# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-19 17:03 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-19 17:03 UTC (newest; supersedes the blocks below)
- Stack (skasm-mac, not landed): 3e0db2369b hooksnap s126, 5ec9c56f1b came_from, 60d306c24c second-line VERTICAL,
  49eaf6ad7c unwake; then skasm-trim cf6cabce62 (trim s196). Lead: land once ticket 2 is clean, then cf6cabce62.
- Ticket 2 = vibex9 ~/tmp/skasm/rp119 (log ~/tmp/skasm/rp122.log). First half: all fails also fail on green (qa:
  unwake plain/shift s46 PARALLEL, unwake2 chain2 s51, chain3 s55, ctrl s63): no regressions. Second half (preach
  s9-s12, extend 1-3, trimdrag, fillet, backwards-3deg) in the slot since 17:02. Then rp123 (auto, after rp119): sktools2
  point/split/spline t1 on stack + green (~/tmp/skasm/rp123, rp123g).
- 17:5x LEAD DECIDED: 5ec9c56f1b DROPPED (backup branch agent/skasm-mac-pre-drop). skasm-mac = 3e0db2369b, 979de276ca,
  aab51e3fc6 (scene 538/538, clippy clean, app built 17:54). rp124 (vibex9 ~/tmp/skasm/rp124, log rp124.log; one slot
  ticket): trimdrag, fillet, backwards-3deg x3, preach-s10-hov, sk553 on the stack; extend/extend2 on green (rp124g).
  Clean -> land.sh from skasm-mac, then `git rebase --onto agent/skasm-mac 49eaf6ad7c` in skasm-trim and land
  cf6cabce62; tell qa the shas. Refit came_from separately (checks: preach-s10-hov s25, sk553 s25).
- Ticket 2 second half DONE (rp119): preach s6-s12, s8-off, s10-off, extend3 match; preach-s10-hov s25 live VERTICAL /
  ours PERP (likely 5ec9c56f1b came_from: replay on green to confirm); extend s151 / extend2 s144 selection.count live 1
  / ours 0 (check green; selection = maybe psui). trimdrag, fillet, backwards-3deg x3 have no run log: rerun them.
- OPEN, decide before land: sk553-trim-drag-slow-fit s25 regresses on the stack (live VERTICAL, ours PERP; green passes
  s25, fails s35): from 5ec9c56f1b came_from (h (3,10)-(37,10), `l` on h's end, walk 37 deg off h to (28,3), click
  (28,27)); preach-s8 (walk ~11 deg off the line) needs PERP. No separating rule yet -> "decision needed: drop
  5ec9c56f1b or hold" to the lead if none.
- wakefirst (live2 hm1219-wakefirst a-i, live2-scratch/l24/rt/out): the first move off the point at `l` wakes it. NOT
  woken: a (line 1 (0,0)-(0,10)), f ((5,5)-(5,15)), g ((5,0)-(5,15)), i ((0,5)-(0,15)); woken: b ((5,0)-(5,10)), c (a with
  line 2's start out of reach), h ((5,5)-(5,10)). Origin rule overturned (b, f, g all snap line 2's start H to the
  Origin). Height-15 cases have a 1 px seed confound: g2/f3/i2 retakes due ~17:45. Lead: hold the fit. Code + test
  (a_line_start_level_with_the_origin_...) uncommitted in skasm-chain; b fails with it.
- WAKEFIRST NEXT (lead, 2cc2df6779 = 32 takes, g2/f3/i2 confound-free): a 10 mm line 1 wakes (b, c, h), a 15 mm one
  doesn't (f, g, i, g2, f3, i2), any start/x; a (10 mm, start snaps to Origin) is the exception, keep it as a check. Fit
  line 1's length or the pointer's px distance from line 1's end on the walk to line 2's start; DROP the Origin-only
  rule (start_woke unwake in the Line first-click branch) in skasm-chain; land with the chain work.
- unwake s46 (older diff): live wakes line A by a 900 ms rest on its end then a 14-step walk 21 deg off its reversed
  direction (PARALLEL later); ours blocks it in left_end (sketch_mode.rs ~3410, d04b242b27 ev1213 hover-first-line-start).
- 17:08 chaincorner IN PROGRESS (skasm-chain, uncommitted, together with the held wakefirst code: split before
  committing): ctx.jumped (editor field `jumped`, set in pointer_move: last move > 2 INFERENCE_PX on screen); inference.rs
  chain rule returns ctx.jumped && far end not at the Origin (PERP). Test
  a_chain_corner_jumped_to_is_perpendicular_unless_the_chain_starts_on_the_origin (a-d + ev1212 walked). Run
  ~/tmp/skasm/tcc.sh via rb.sh (scene lib, sketch); expect the wakefirst test b to fail until that fit is redone.
  Then replay chaincorner a-d + ev1212-sketch-chain-* + preach + sk553 on the built app before committing.
  RESULT: its test passes, but jump-alone is too broad: 5 older live-backed tests break (a_chain_square_to_its_level_
  segment_is_vertical, a_chain_closing_level_onto_a_model_edge_is_horizontal, a_line_drawn_from_anothers_end_stays_...,
  drops_onto_curves_points_and_an_own_start_as_live, line_strokes_after_a_line_match_live2_takes). Their seeds jump to a
  corner and get V; check whether they lack chaincorner's 500 ms hover rest before the click (the rest may be the factor).
- Lead order next (in skasm-chain, stacked): chaincorner 9fa706fcfa (PERP except V when the chain starts ON the Origin;
  older walked ev1212-sketch-chain-* takes are V off the Origin: check), snapk2 be38452899 (entry-lit target stays lit;
  k2 s284), splhandle 75640da0ad (unselected case passes: test an_unselected_splines_end_handle_drags_alone uncommitted
  in skasm-chain; selected case = sktools2 spline s148: live keeps the start tangent and slides the ends), transform3
  5f6f4a0d (typed move pending until the sketch's check mark, Escape discards, only x kept), sktools3 202cb0bb24 rows.
- Also queued: dimdraw t2 s25 extra VERTICAL (qa, 2nd line twin of the first), wake s155 (green too: a jump off line
  A's middle after a 400 ms hover wakes it in ours), sktools2 point/split s27 (V vs PERP, crossing line 2), k1 s556,
  k3d s104.

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: scripts in local ~/tmp/skasm/rpNNN.sh, scp to vibex9 ~/tmp/skasm, run detached: `ssh -f vibex9 'cd ~/agents/skasm-mac/src
  && setsid nohup bash -c "bash ~/tmp/skasm/rpNNN.sh" > ~/tmp/skasm/rpNNN.log 2>&1 < /dev/null &'`; wait with pgrep -f "skasm/rpNN[N]".
  Crate tests: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat script)"`.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
