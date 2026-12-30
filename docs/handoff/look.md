# look: handoff (2026-12-30, 05:50 UTC)

The older text is in docs/handoff/archive/look.md and this file's history. Scratch: `/root/look-scratch` (S below). Thread 79032dce. The new look shows only with `NOSHAPE_THEME=light|dark`.

## In flight
1. **P0: patchy organic surfaces** (lead, 30 Dec 03:17; brief `/root/lead-scratch/relay/patchy-surface-1230/BRIEF.md`, private: this machine and vibe2 only). For 0.4.124: queued by 14:00 UTC; one line by 12:00 if the thin
   roundings aren't right (then those stay as on main). Worktree look-mesh-gate, branch `agent/look-mesh-land`: `d12b5afb5c` (distance limit by body size), `4e37e93742` (soft shadows without folds), `1821a512a1` (a declined face
   alone, shared edges' nodes), then uncommitted or on top: `lay_along` (sides across a thin fillet's bend swapped by their normals) and `too_bent`'s `lean` (long low triangles that stand up are cut), test `a_thin_fillet_that_curls_is_cut_by_no_triangle`.
   Fixed means: both thin roundings no further off than on main, no other face worse; the list of all 344 faces goes to the lead, faces that got worse named (other tabs too).
   Tools: `S/patchy/b3.sh <name>` (probe on vibe2 -> `zz-<name>`), `ggloc.sh <binary> <name>` (all tabs), `facecmp.py`, `folds.py`, `lean.py`, `where.py`; `t1.sh <host> <log> <filters>` (brep's lib tests).
   Then: brep mesh tests, clippy; send bool the sha and agree a place on vibe2 (its cures run there until ~13:00); `tools/bool/gate.sh <sha> --jobs 4 --host vibe2` from look-mesh-gate-gate; cli on vibe2, the final list from the
   app's own exports; pictures (`ant2.sh`, `views.sh`, `gog.sh` on vibe2 `~/agents/look-keep/patchy`), New light and dark for the white pocket (point 8: Onshape 4.8 % pure white, Classic 4.2 %), the user's STEP (point 6), STL/OBJ closed and
   volumes, repeated times and memory (shell, assembly, usual large documents), pick/hover recordings on curved edges; queue; sha to lead and psui.
   Tell the lead: point 10 (lens rings) isn't worse than on main; Medium and Coarse previews' 15-30 degree folds still show in the soft shadows.
   Release note: "large trimmed faces and narrow fillet ends no longer show black, missing or collapsed". Never loosen the "boundary node off the surface" check.
2. **Docs commit**: FIRST-TURN-SLOW-FRAME (P3), NEW-LOOK-SLOWER-ZOOMED-IN closed, this handoff. Then delete ymini2 `~/noshape-host/look-turn`.

## Next (New-only faults first)
- **Look stack** `S/stackland`, `agent/look-stack` = `a32a0c59f4`: 82+ commits behind, rebase first; spark's builds need `PKG_CONFIG_PATH` of its sysroot (`/home/noshape/sysroot/usr/lib/aarch64-linux-gnu/pkgconfig`), stop with a clear message
  if missing; `mut12.py` fixes-out, pictures, reviewer, land; `S/ticket-sketch-ink.md`. `e50f089ceb` changes Classic too (show its cost). Check: clippy finished, how many tests ran, the app is from this run, one picture shows the new tabs.
- **Hover answers** `9182381aa6` (`S/next`, `agent/look-lit`): rebase only my commit onto main, `litgo.sh`, `mutlit.py`, pictures, land.
- **Results list** `b1887be7b1` (`S/cards`, `agent/look-list`): `S/listgo.sh`, fix-out check, land; tick INSERT-RESULTS-AS-LIST-DEAD.
- **Thickness picks** `d24fc747dd` (`S/next2`, `agent/look-thickpick`): "out" must fail, "in" and "scene" pass, clippy; land alone.
- `cost.sh` (400 round bosses, Remove's dialog open), `whole.sh` before New becomes the default. New must not get slower than New in the release before.
- `80165a1fe3` on `agent/look-tolerances` waits for live2 (REQUESTS.md, 28 Dec 13:54).

## Orders that stay
- Nothing goes to the user before a separate check of rounding, line widths, parallels and spacing: icon reviewer (thread 5e628222), then me at 200 %, light and dark, whole windows. The lead checks the P0's pictures at 200 % first.
- Different things keep different icons; solids keep two tones. No typed-in colours, sizes, radii, opacities. Faults in Classic are fixed too.
- vibe2: one job of mine at a time, 14 GB free first, stop below 8 GB. spark: small jobs through its queue, no private files. Macs only below `~/noshape-host`.
- Private: goggles, patchy-surface, the dock, the 873 bodies: mode-700 copies on vibe2 or here, deleted when done.

## To clean when landed
vibe2 `~/agents/look-keep/{dock,three,patchy}`, `~/agents/look-mesh-gate{,-gate}`, `~/tmp/bool-gate/models-look-suite`; spark `~/tmp/look/mesh-app`, `~/agents/{next,next2,look-mesh-gate}`; ymini `~/noshape-host/agents/{next,look-mesh-gate}`;
ymini2 `look-turn`, `agents/look-mesh-gate`; here `S/{patchy,syn,lit,dock/priv,gog,tabground,icons-venv}`; branches look-hide-try, look-pieces-try, agent/look-cards; tag look-tab-tested; unit look-pass4.
Mesh tickets to close with the gate's numbers (`tickland.py`, `thinland.py`): MESH-BLACK-BIG-FACE, STL-OPEN-BIG-FACE, MESH-THIN-TORUS-COARSE, MESH-FILLET-PINCH.
