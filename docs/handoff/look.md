# look: handoff (2027-01-01, 23:52 UTC)

Older text: docs/handoff/archive/look.md and this file's history. Scratch `/root/look-scratch` (S). Thread 79032dce. The new look shows only with
`NOSHAPE_THEME=light|dark`. My worktrees: S/next, S/stackland, S/thinland, S/thinland-gate.

## In flight, in order
1. **Solder joints (fold cure)**: on main as ad7ba9a78d + a8eccb122a (00:0x UTC 2 Jan); the release candidate
   f34d81c675 carries the same two (04:57 UTC). Left: picture check of one joint and one board on the release; P2 MESH-FOLDED-LOFT-CORNER.
2. **Grooved board face** (MESH-TOUCHING-OUTLINES): `agent/look-near` 025bded75d on main a8eccb122a (S/thinland). Views of the 893 bodies: 2,679 meshes, none differs, 0 gaps.
   User's tracks: 1,693 of 1,693 and 3,380 of 3,380 faces. Mac: clippy 0, red run seen, brep 173, kernel 31. Gate started 00:04 2 Jan (`S/near-start4.sh`, `S/neargate.log`),
   behind bool's Shell tickets. Then the board's opening time (`K/groove/seen/board.py`, cli-look against cli-slow), land without asking.
3. **P1 STL-EXPORT-SLOW-PART-NO-GAIN**: `agent/look-stl-slow` 446066b904 (on 2). Infento Part 17 in the same debug build: 9.3-9.6 s without, 0.4-0.6 s with, files byte-identical.
   Bodies: 2,538 of 2,541 meshes compared, none differs; the other 3 are one broken, kilometres-wide body that runs out of memory with and without the cure (1 Jan 23:58). Public documents' STL runs on vibe2 (`S/slow-pub.log`). Then the public documents' STL gaps, ticket
   `S/slow-ticket.md`, own gate, land after 2 and before 5. Not in the 04:57 release.
4. **Look stack** `agent/look-stack` 4bed242d46 (S/stackland): lead approved faults 2-4, the light arrows with a dark outline, the title's hover fill and the "Where used…" icon.
   Queue it when its tests are green (`S/stk20.log`, spark), without asking. Of the six hover tests that failed in Light three were the app (the ink under a dialog's preview, the
   small marks' rings), two the test, one (`a_flanges_picked_edge...`) is open. Uncommitted in the tree: a picture dump in sm_feel_tests.rs (revert it); docs/THEMES.md comes
   back from spark. The list goes to the lead, one line per test. Then 176bfd3608's checks (`cargo test -p noshape-theme`, joint pictures), tell design.
   Hover tests in Light run with `NOSHAPE_TEST_OTHER_LOOK=1 NOSHAPE_THEME=light`.
5. **Smooth surfaces on the fold cure**: `agent/look-smooth-fold` 6c31cd16ba (S/next, the last commit not compiled). No new gaps or open edges over the 893 bodies. Left: turned
   sides in two bodies' sliver strips (1.6 um wide): the mesher's own triangles are clean, `tidy_triangles` turns the narrow ones one by one; trying to leave triangles under
   1e-5 of the body's size as meshed (`S/next/zz_s/kmesh-env.rs`, NS_H, `S/slv3-go.sh`); 1423725e very, face 227 (a cone, 0.1 mm high triangles); two zero-area cylinder faces, 4 meshes timed in
   turns, the real joints' counts, slow picks, red runs (`S/S-brt.log`), the pick matrix, gate. No pick over 20 % and 0.1 s. MANY_CELLS 4000 brings cli-draft-segv to 0.19 s.
6. P2 ASM-HANDLE-FIELD-OFF-VIEW (new). Thin torus: red run seen; its ticket closes when 5 lands. Loose edge (spark); foam's first picture and orbiting; slow frame proofs when a
   Mac is free.

## Orders that stay
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer (5e628222), then me at 200 %.
- Never loosen a test, a limit, the smoothness or the "boundary node off the surface" check.
- vibe2: one job of mine at a time, 12 GB free first, stop below 8 GB; builds without the slot, runs in it. spark: through its queue, nothing private,
  never the gate. Macs: only `~/noshape-host`, one ticket each, 40 min at most.
- Private: goggles, patchy-surface, the dock, the 893 bodies, the ESP32 board: mode-700 copies on vibe2 or here, deleted when done. Numbers only in tickets.
- Exit 143 on vibe2 is a run ended from outside, not a red.

## To delete when its work is landed
S/loft and vibe2 `look-keep/{loft,esp32,seam}`, `look-keep/bodies/{board*,run-fold}`, spark `~/agents/look-loose`, vibe2 `~/agents/thinland-gate`,
branches `agent/look-stack-pre`, `-pre2`, ... `-pre6`.
- 19:08 1 Jan: core has a cure for the loft's fold on branch core-step (not built); the triangle limit lands anyway. MESH-FOLDED-LOFT-CORNER (P2, text in /root/look-scratch/corner-ticket.md): look again after core's cure is on main.
