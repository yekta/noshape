# psui (Part Studio UI): current state
Updated 2026-12-16 06:03 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktree /root/projects/noshape-wt/psui, branch agent/psui. Commit as yekta (AGENTS.md), subject "psui: …".
- Crate tests (part-studio-ui, scene, assembly-ui) on the Mac's 6-job slot when free: `NOSHAPE_RB_HOST=ymini2 tools/tiers/rb.sh …`.
- App builds and replays on vibex9 (lead 11-29 13:00; vibe2 is the land queue's alone): `NOSHAPE_RB_HOST=vibex9 tools/tiers/rb.sh
  bash -c "$(cat script)"` until the rb-hosts change (psui* → vibex9) lands; replays through ~/bin/slot there, ≤3 apps, ≤90 min per
  ticket. The script exports OCCT_ROOT=/opt/occt CARGO_PROFILE_DEV_DEBUG=line-tables-only TMPDIR=$HOME/tmp/psui;
  `git diff --name-only origin/main | xargs -r touch -c` first. Scripts in /root/psui-scratch/run*.sh (b18/b19 scripts still name
  vibe2 paths: point them at vibex9). The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
- Land only with `tools/tiers/land.sh` (`--status` for results). Start an rb.sh run, wait until it builds (its sync
  done), then land.sh: land.sh's rebase during an rb.sh sync breaks that build.
- Live: Chrome on :107, CDP 127.0.0.1:9333, helpers /root/live-pw; captures are asked of live2 in
  onshape-research/live/REQUESTS.md (dated `date -u`). Recorded behaviour: onshape-research/live/behaviours.md.
- Private documents: work on a mode-700 copy in ~/tmp, delete it after.
- GPUI tests: platform keys as "secondary-…"; marks (`ui_script::mark`) only record while a scenario runs, so tests
  find controls by `debug_selector`.
- psui owns docs/parity/interaction-feel.md (the feel matrices; all matched as of 11-15): keep it current.
- A new menu label needs its line in crates/ops/src/coverage.rs (`cargo test -p noshape-ops --test all coverage::`).

## Tools (/root/psui-scratch)

- `uip-some.sh <out> <names…>`: release build on the rb host, then the named ui-parity scenarios on one Xvfb (:392).
  Run: `NOSHAPE_RB_HOST=vibex7 tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/ngyekta/… paths). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## STATE 2026-12-17 16:18 UTC

FIRST after compaction: check 5578951f (N recentre) and 6e944cfc (lone point) landed (subjects "psui: N in a sketch on a
plane centres..." / "psui: a lone sketch point dropped..."); then remove worktrees psui-px, psui-pt (+ host copies).
rr11 (psui-rr detached at 5578951f99; pi176-int-delete, sk34-line-and-circle-dims, sk35-tangent-arc-drag-arc,
sk36-trim-circle-diameter, sk37-fillet-then-width-edit, sk37-linear-pattern-then-dim-edit, used22-dim-used-alone,
b33-dim-boss-zero-width, sketch-used-click-line) was running: /root/psui-scratch/rr11.out. It confirms the N
recentre end to end, incl. the arc case (live's box hugs the arc's true extent = entity_bbox; lead closed that item).
Then: the remaining pi176/sk34-38 n-takes (qa's /root/psui-scratch/nt/ncam-rows.jsonl lists all 151) after 5578951f.

Landed today: 0becfead51, 37d38559d5, 24f5ec2b81, 79d0f134d1, 5e0d4811c0, b22e353878, b4ffe27259 (lmid),
c997751f43 (Sweep on a preselection fills only its profiles, never the path; live2 hm1217-sweep-pre 2 takes f7152297fe).
Queued: 5578951f NORMAL-TO-RECENTRE (P1, qa 13dc032f8d): N in a sketch on a plane centres on the sketch's outline
(`sketch_outline_centre`, shared with the menu's View normal to sketch plane); on a face the face's box as before;
empty sketch keeps the target. Live: 122/129 recentred takes match the point box, the 7 others the true arc box; the
22 "kept" are later presses on an unchanged box. Full part-studio-ui suite green.
6e944cfc: a lone sketch point dropped on a point stays its own + COINCIDENT (hms1215-none-f s64); scene suite green.
17:00 cut only if green before qa's GO.

Open: hm1217-flow t1/t2 s123 (rr10): Dimension tool, inner circle picked, click 7.77 px inside the outer circle:
live places the diameter (value box open), ours picks the outer circle (in_sketch_reach: Dimension 8.5 px).
live2 probe hm1217-dimreach (5 seeds x 2 takes, /root/live2-scratch/l24/c286): (a) first pick of a circle rim: picked
5,6 px outside / 5 inside; not 7+ outside, 6+ inside (nominal; rim renders ~1.1 px high). Wait for b (line), c1/c2
(2nd pick after a circle: circle / line), d (2nd pick after a line) before changing the reach; one test.
UIP-CLICK-PIXEL-TOL (qa P1): on our replay hm1217-flow passes s78 (click_placed_points' 2 px already covers it);
after N recentre lands, re-check whether any free-click flips remain before touching run.py.
REQUESTS row (lead, after dimreach): "psui ...: `n` outside a sketch after a pan and zoom" hm1217-nout-* (face
selected + second n, Front plane selected, nothing selected with 2 parts off-centre); compare target/scale on arrival.
rr9 (9 hms1215 seeds) and rr10 g seeds all match.
Open (look): a hovered/selected shown-sketch line drawn through the face in live, not ours.

Next: dimreach fix, nout check, cm1216 *--t2 takes, none-g *--t2/t3/jr1 takes, Boolean-in look, material retakes,
r3a/r3b, flange s126.
