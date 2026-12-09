
## live handoff of 2026-12-07 09:06 UTC (moved here 2026-12-09)
# live handoff (2026-12-07 09:06 UTC): RESUME HERE

The live agent records live Onshape behaviour as ui-parity takes (tests/ui-parity/<n>.json and live/<n>.json), docs/parity JSONs,
sections of /root/onshape-research/live/behaviours.md, and answers agents' rows in live/REQUESTS.md. Full history and the latest
STATE block: /root/onshape-research/live/HANDOFF-live.md (not a git repo; read its last "## STATE" block first). Agent ids only from
/root/lead-scratch/roster.md (agent_status first). Reports to the lead at most 5 lines, only on land / failure / decision.

## RESUME HERE
1. Worktree /root/.local/share/motile/worktrees/noshape/776dfea9, branch live-takes3-1126. QUEUED 2b4a893c (batches 443, 444, 445, 446:
   drawings part 2, loft menus, fillet/Boolean clean-start retakes, drawing tab menu "Change to version…" + dr441 retakes). The lead
   reports lands; a failed land is the next task (fix forward, land.sh again). Never poll land.sh --status.
2. In flight 12-07 09:06: unit live-b447b-2 (lane 2, marker "B447B P2 DONE" in l24/rt/run.log): dr443-vprops-dropdown-options
   (l24/b443/js/selopts.js v3: dumps selects + comboboxes in the drawing iframe's View properties panel). Then note (b443/notes.json style),
   b212/apply.py, conv49 that one take, commit alone, land.
3. In flight: unit live-b449-4 (lane 4, marker "B449 P4 DONE"): vw388-rdrag-hold, vw391-rdrag-hold (REQUESTS psui 12-07 05:22: the 150x60
   right drag held still 300 ms before release, drag `to.path_px` + `pause_ms`). Compare the turn against the originals (90.15°), write
   live/psui/rdrag-1207/, answer the row, tell psui. Hardware GL is not available on the lanes (software GL only): say so for the extra check.
4. Answered 12-07: bool sp3-counts-1207 (closed), core boolean-same-1207, fill5-info-1207, bsurf-mag-1207. The fill5 private copy doc
   (Fill 5 back on Add) is kept until core needs nothing more, then deleted.

## Lanes
- Runner: `bash /root/live2-scratch/l24/rt/lane.sh <lane> <list>` runs rt/sc/<n>.json (key `name` names the output) into rt/out/<n>.json
  (Xvfb :12<lane>, CDP 934<lane>), logging "<n> L<lane> rc=… Ns" to rt/run.log. Lanes 2 and 4 are signed in; on a 401 or sign-out:
  /root/live2-scratch/bin/relogin2.sh <lane>. Start runs as units:
  `systemd-run -q --unit <new-name> -E HOME=/root -E PATH=$PATH bash -c 'bash …/lane.sh <lane> <list>; echo "<MARKER> $(date -u +%H:%M)" >> …/run.log'`.
- Drawing UI lives in an iframe (search page.frames()); the feature list is virtualized (scroll to render rows).
- A copied scenario keeps its old `name`: set it, or the copy overwrites the original's rt/out file.

## Batch pipeline
notes.json → `python3 /root/live2-scratch/l24/b212/apply.py notes.json` → in the worktree `python3 /root/live2-scratch/l24/b62/conv49.py <takes>`
→ `bash /root/live2-scratch/bin/commit-batch.sh "<msg>" <takes>` → behaviours.md section → `NOSHAPE_LAND_QUEUE_HOST=vibe2 LAND_BIG_DELETE=1
tools/tiers/land.sh`. Never commit configuration*, version*, o0.png, recent.json, scr-bt.txt (untracked in the worktree).

## REST FeatureScript reads
- `KS=<body.js> node /root/live2-scratch/bin/nrun-r23b.mjs` (run from /root/live2-scratch/bin) runs a body with K (K.use, K.req, K.B(),
  K.add, K.update, K.sketchRaw, K.segLine, K.segArc, K.block, K.extrude) on lane 2's cookies. PL/SKE/NEWPS helpers: lines 15-19 of
  /root/live-pw/uip/fixregion.body.js (see live/core/bsurf-mag-1207/pre.js). Flatten results with fsflat.js (FSFLAT).
- `node /root/live2-scratch/bin/fscap.mjs <lane> <cfg.json>` (cfg {did, wid, eid, after, script, out}) for a rollback-position read.
- FS notes: `TransientId` is not declared in /featurescript scripts; `type` is reserved as a map key.

## Remembered settings
Unchanged since 12-03 (Offset surface 3 mm, Frame profile, End cap 0 mm / None). Restore any remembered value a batch changes and peek.

## Rules kept
Never print the Onshape credentials. Commit as yekta; no AI attribution. Only `systemctl stop` own units, never kill computed pids. No glob
deletes in shared dirs. Never read PNGs. Private user docs only as mode-700 copies. Stop tabs/displays you start. Context cap 200k: update
HANDOFF-live.md STATE and end the turn. Handoff edits land alone (this file from /root/live2-scratch/wt-ho).
