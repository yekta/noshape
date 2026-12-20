# Handoff: skasm (sketch solver, sheet metal, frames, the parity translator's sketches): current state

Updated 2026-12-20 10:17 UTC. Read docs/DECISIONS.md
first; history is in docs/handoff/archive/skasm.md (read it only when a line here points there).

## NOW

### STATE 12-20 10:17 UTC (newest)
- 30482c778e landed (main 505a234663). NORMAL QUEUED b94980b8 (worktree skasm-normal, remove by name once landed);
  replay rp141: all 7 hm1220-normal2 + normalvar a/b/c1/c2 match.
- skasm-chain stack over 30482c778e: 411e18c10b wip wake (runner floors fractional atExact + walks from it; centre
  arc end keeps its centre's H/V; Line first move wakes a point at any distance, centre wakes only on an event) ->
  5fae297029 (= NORMAL, rebase drops it once landed) -> b2bd134509 DEBUG use prints (NEVER land; drop) ->
  6548694b8a wip runner walks toward a sketch point's exact pixel (drag_move to atExact, last move at the floor) ->
  UNCOMMITTED: 0.01 px tolerance on that `to` filter + a DEBUG `SKDBG walk` eprintln in ui_script.rs approach
  (drop the eprintln before land). Squash the wips into one commit, drop DEBUG, run tests, land.
- rp142 (walk-to-exact build, 26 match): fit-wake-50 + wakefirst f/f3/g/g2/i now match. STILL WOKEN in ours (live
  not): fit-wake 54/in/in-nc/out/out-nc (constraints[1|2] live VERTICAL / ours HORIZONTAL at s29). By arithmetic
  54's first move (6 moves, from (1101.15,482.7) to (1132.12,526.94)) floors to (1106,490): 8 px under L1's end
  (481.5) -> outside r 7.5 -> should sleep. Unknown why it wakes. rp144 (vibex9, local bg job b6nem6yp9 waits for
  rpchain2 CHAINDONE then runs it) replays 54/50/in on the 15:45 build with `SKDBG walk` lines: read
  ~/tmp/skasm/rp144/hm1220-zreach-fit-wake-54--t1.json.stderr (from/to/at/moves/first/exact/ptr per step).
  If the walk is right, the wake comes from elsewhere (click moves? the 'l' step? hover tag?).
- rp142b (same diffs on noshape-base) + rp143 (sktools3-use with NOSHAPE_UIP_DUMP) run in rpchain2 now: compare the
  ev1213 hover diffs (live PARALLEL / ours VERTICAL s26; hovered-circle tangent s18; equal-length s18), concentric
  s160, sc17 s6, snap590 s18 with base before calling them regressions.
- use s70: SKDBG (rp140) shows step 69's click at (20,0) never reaches the Use branch (no 'use click' line; the
  904-px line is a later click on (12,0)). Something takes the press first: likely the used line's glyph at its
  middle (pressed_glyph/label, part-studio-ui sketch.rs ~7142) though Show constraints is off. rp143's UI-DUMP says
  what is under the pointer before the press; if it's a glyph shown with constraints off, it may be psui's.
- hooksnap s327 (rp142, timeout 2400 needed): geometry[8].points[1][0] live 32.3523 / ours 31.3076. snapk2 s297:
  ours starts the line on the sketch line end (39.108,1.155), live on the model corner (40,0) (jump in at dpx -4).
- rp141 old diffs unchanged: extend s151, extend2 s144, splhandle s103, wake/wake2 s155; dimdraw needs timeout 2400.
- fit-wake-54 also differs at its start: live levels L2's start with the Origin 7.5 px below it (pixel point), ours
  doesn't (in_h bottom edge out). Not fitted yet.
- zreach start-out: L2's end walk passes 1 px from L1's midpoint (wakes it in live too); live keeps L2's own VERTICAL,
  ours VERTICAL to a midpoint point (link_woken_mids + MIDPOINT). Check what our end click infers (rp139/140 logs).
- INTERSECT s47: INTERSECT_MISSES already exists; s47 is which face the front-top edge pixel picks (front in live, top
  in ours). intersectface takes are in rp137.
- Then: use s70; hooksnap s327, extend s151 / extend2 s144, snapk2 s297, splhandle s103 / s148, dimdraw t2 s25, wake
  s155, sktools2 s27, unwake s46, k1 s556, k3d s104.
- psui owns the sktools4 refused-pick rows (coincident, parallel, perpendicular, equal, tangent, symmetric).
- Known old diffs (not regressions): trimdrag s149, fillet s203, sk553 s35, short-hover s18, wake/wake2/wake3 PARALLEL
  s155/s135, unwake2-chain2 s51, chain3 s55, ctrl s63; transform3 s78 focus.kind (psui's).
- rp128 outputs kept in vibex9 ~/agents/skasm-keep/rp128; scenarios (with starts.json, cornerturn and p26far takes) in
  ~/agents/skasm-keep/rp127sc; rp131.sh is rp128.sh with a new take list (p26far, narrow, snapk2 now on main).

## How to run
- Crate tests on the Mac: `cd skasm-mac && touch -c $(git diff --name-only) && NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh
  bash -c "$(cat ~/tmp/skasm/mac-ps.sh)"` (psui menu set; mac-all.sh = model-core interaction::, scene sketch_mode::, psui).
- Replays: scripts in local ~/tmp/skasm/rpNNN.sh, scp to vibex9 ~/tmp/skasm, run detached: `ssh -f vibex9 'cd ~/agents/skasm-mac/src
  && setsid nohup bash -c "bash ~/tmp/skasm/rpNNN.sh" > ~/tmp/skasm/rpNNN.log 2>&1 < /dev/null &'`; wait with pgrep -f "skasm/rpNN[N]".
  Crate tests: `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh bash -c "$(cat script)"`.
- Older notes (20:40 and before): docs/handoff/archive/skasm.md, "Moved from the handoff 2026-12-10 23:18".
