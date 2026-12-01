# QA handoff (agent qa; current state only, updated 2026-11-30 18:0x)

qa tests releases and greens against the last release and live, times speed, files tickets in docs/TICKETS.md, and never
edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings: docs/DECISIONS.md (read first). History (all before
11-30 08:4x, including every scored run): docs/handoff/archive/qa.md. Scripts /root/qa-scratch/bin, results under
/root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa, landed with `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`.

## Rules that bite
- Never rewrite a running script in place (sed -i / cp+mv make a new inode: restart its unit). Stopping a unit leaves remote
  ssh waiters: kill them by exact pid after checking the command line. Never pkill -f, never glob deletes in shared dirs.
- Watcher: bin/wake.sh with run_in_background (timeout 7200000); restart it after each firing and after adding a unit to its lists. It also wakes on each new 'qa cut verdict' line in qa-alerts: read it at once.
- Hosts: vibex9 = qa suites/reruns via ~/qa-speed/bin/qaslot (one qa ticket); vibex8 = compat (private docs stay there), asm
  reruns, one qa ticket; vibex7 = 02:00-04:05 speed window only; vibe2 = land queue only; Mac blocked until 11-30 10:00.
- Speed: release builds only, absolute numbers only in the 02:00 window on vibex7; a gap is >= 100 ms AND >= 2x.

## NOW (11-30 08:4x)
- COMPAT LOOP -> 3-PLATFORM GREEN (lead 08:4x): bin/compat-loop3.sh 0.4.76 checks the newest main commit whose ci.yml run has
  T1 green on 3 OSes (cut-auto's pick), binary = the watcher green when it is that commit, else the CI Linux artifact as vibex8
  ~/agents/qa-keep/cand/noshape-cand-loop; no corpus 02:15-04:50 / 14:15-16:50 so it is done before the cut timers. Alerts as
  compat-loop.sh (accepted.txt filter). One-off unit qa-compat-switch (bin/compat-switch.sh, compat/switch.log) waits for the
  old loop's 175bc6c4 check (pid 3215890) to end, then restarts qa-compat-loop on compat-loop3.sh (out compat/loop3-0476.out).
  First pick then: 07962969 (CI 46347312000). cut-auto.sh reads the baseline from compat-loop3?.sh (bak .bak-1130b).
- CUT TIMERS: qa-cut-1545 / -0345 = cut-auto.sh check (newest 3-platform green, pick in compat/cut-pick); qa-cut-1650 / -0450 =
  verdict (cut-auto.sh -> cut-verdict.sh -> cut-check.sh). Log compat/cut-auto.log. v0.4.78 cut by the lead from 834cf5673 at 16:57.
  16:50 verdict was a false HOLD: cut-check.sh read the baseline with `compat-loop.sh` (not loop3) -> "no compat baseline" taken as
  sha "compat". Fixed 17:0x (baks *.bak-1130/-1130c): cut-check takes CUT_P from cut-auto (else matches compat-loop3?.sh), cut-verdict
  refuses a first line that isn't "green <sha> vs <release>" (NO VERDICT). Dry runs on 834cf567 (cut-verdict alone and the full
  cut-auto.sh verdict, alerts to tmp/cut-dry-alerts): GO, no missing must-carry, speed OK, CI green.
  CRASH957 (compat ALERT 21:47 on d6eab08a): first bad core 64fceb4f22 (qa-bisect957, bin/bisect957.sh: release CLIs of 64fceb4f22
  and d6eab08a; parent e6ace2bc clean). Lead ruling 22:4x (correct flip) WITHDRAWN 01:4x: live's
  mirror-line-touch-1130 gives INFO BOOLEAN_UNION_NO_OP with 2 parts, not an error; core has it as P1. The 3 rows are out of
  compat/accepted.txt again (bak .bak-1201), so the alert tracks it until core's fix lands (ticket doc: doesn't hold the cut).
  RESCORE ARMED 02:08 as qa-fix957 (bin/fix957.sh, log tmp/fix957.log, ends FIX957-DONE): core's fix e4ed5288 ("core: an Add whose
  parts only touch along a line keeps them as two parts") by subject on main -> its release CLI vs 0.4.78 on the doc; expect
  Mirror 2 INFO no-change, 2 parts (b33 crescents stay ERROR). Shares qa-bisect with qa-drill9b via flock qa-scratch/qa-bisect.lock.
  Compat baseline is v0.4.78 since 19:35 (qa-relbase done: release CLI SHA256 ok -> vibex8 ~/qa-rel/0.4.78; qa-compat-loop runs
  compat-loop3.sh 0.4.78, out compat/loop3-0478.out; cut-check reads 0.4.78 from it; last-checked e6ace2bc).
- HAND DRILL NEXT (lead 23:4x): ARMED 23:57 as qa-drill9b (bin/drill9b.sh, log tmp/drill9b.log, ends DRILL9B-DONE): waits for
  bool's ThreadScopes fix (9b8cd8334d in bool2; subject "bool: a recovered kernel fault no longer leaves a unify's keep map") on
  main AND bool's Split edge fix f1527fcfe9 ("bool: Split puts a cut's edge on a many-turn thread face back in the turn of its
  neighbours"; bool 00:4x: ThreadScopes queued alone as 8eee16de, f1527fcfe9 after it), runs origin/main then; then for qa-isaacrel (same qa-bisect worktree), then asm-hand-drill-pinslot release then debug on vibex8; expect 67/67 on
  both; logs tmp/drill9b-{rel,dbg}-asm-hand-drill-pinslot.log; removes vibex8 qa-bisect target after. qa-isaacrel DONE 23:59 (release
  e8c9da7289): 126/129 mates, 60/62 BOM as bool said; the turned mate is Ball 9 itself (row stays open per bool). NEW vs live in
  a04711: Extrudes 27/40/41/42 "non-manifold body" (live OK) + Fillets 7/8/10/12 errors: core's 64fceb4f22 or bool's e8c9da7289;
  bool, core, lead told 00:00; bool 00:4x: the Extrude errors are core's eval.rs refusal, bool rechecks Fillets 7/8/10/12 after core's fix. Log tmp/isaacrel-asm-isaac-ball.log (earlier debug run 781893ec90: drillrescore-asm-isaac-ball.log).
- HAND DRILL: DONE 12:50. Release ops build of 781893ec90 (has bool's 2fa6ed43a9) 67/67 -> ASM-HAND-DRILL-UNIFY-CONNECTORS [x]
  (3c171ec1b9). Debug build of the same commit 42/67 (+9 Part Studio fillet/chamfer errors): P1 ASM-HAND-DRILL-DEBUG-BUILD (bool),
  bool + lead told. Rescore when bool names a fix: bin/drillrescore.sh pattern (debug, vibex8 step-one.sh) + bin/drillrel.sh <sha>
  (release, step-one-rel.sh; rm vibex8 ~/agents/qa-bisect/target/release after: 8.8 GB).
- ISAAC BALL 9: broke at bool f06939ddf6; debug 125/129. bool 20:0x queued 29227417 (Extrude 14/16/23 fixed; bool: mates 125 -> 126,
  BOM 60/62; Ball 9 still fails at Extrude 26: keep its row open). qa-isaacrel (bin/isaacrel.sh, tmp/isaacrel.log, ISAACREL-DONE)
  waits for its subject "bool: an Add that changed nothing is fused again" on main, then asm-isaac-ball on a release ops build (vibex8).
- BATCH 30 (live docs/parity/speed-live-1130.json, copy tmp/speed-live-1130.json; psui times the UI side: read its findings
  first, no duplicates):
  - Scenarios: bin/gen-spd30.py speed/spd30/sc 5 /home/ngyekta/agents/qa-keep/spd30 -> spd30-{cov2,step}-r1..5 + speed/spd30/labels.json
    (cov2 78 steps / 72 s of waits, step 56 / 46 s). Docs (vibex8 + vibex9 ~/agents/qa-keep/spd30): cov2.noshape (parity
    save; 14/116 as since 11-26: f14 Transform connectors ERROR, 10 parts vs 11: note on earlyok) and step-flat.noshape
    (v0.4.76 CLI import_files with combine = live's Flatten assemblies: 148 parts as live, tab "8bf0237f68d19914af3307ae").
    step.noshape (no combine: 102 parts + 74 Assembly tabs) is NOT live's import: unused.
  - psui's release timings (09:4x, /root/psui-scratch/b30sc, resp/b30t.log; new `drawn` metric lands in 07148c87): no single
    input over the bar (cov2 hover 178/152, click 83/87, rollback to B6 31; STEP hover 677/718, click 106/118; wheels 9-17):
    don't file those. psui's rest (10:0x): Loft open 22/92, close 22/79, rollback up 21/99, back 25/80 (live 560/1800, 60/1420, 690/940, 580/1660): batch 30 single inputs all done, none over the bar; the 02:00 run scores the drags/spins after_ms + earlyvalue/earlyok. rbback in gen-spd30 = rel_px [0, 400] (the Loft
    row is off view after the rollback; psui's rollback_to it failed).
  - The scenario dir needs a starts.json ({}; gen-spd30 writes it): the first dry run died on it at 11:52 (out in dry-1).
  - Dry runs: step-r1 all 56 steps ok (13:57). cov2 failed steps 56-76 twice: (1) the parity-save cov2 had 62 rows -> qa-keep/spd30/cov2.noshape
    is psui's full doc (116 features; old one cov2-parity.noshape, vibex8 + vibex9); (2) 17:57 on it: a wheel finds its row once,
    and after the 15-notch spin "T src" is off view. gen-spd30.py (bak .bak-1130c) now runs cov2's list as psui's chain: "T src 2
    sketch" x100, "B6" x100, Loft open/close, rollback to B6 and back, "Body draft edges" -x100 to the top, the T src edit, then
    scroll1/scrollspin from the top (81 steps). Dry run 3 (bin/spd30-dry3.sh, unit name qa-spd30dry2 so qa-spd30rel waits for it)
    -> speed/spd30/dry3 DONE 21:37 (green 695d6afa0, no wheel timing yet): dlgopen/dlgclose/rbtop/rbback now run; 7 steps from the
    early edit on failed (T src not shown: 100 notches up from row 101 don't reach the top). Fixed 21:4x: up-wheels on B1/M1/D4/CP face
    base/CP seed/T dst 2 after it (an off-view row fails only its unlabelled step); cov2 87 steps, sc + labels regenerated before
    qa-spd30rel's copy (its release build of 101ffc6f81 started 21:38). No dry run 4 (qa-speed worktree busy): 02:00 run is the check.
  - WHEEL FIX: DONE 17:17. psui's 0fb5c72415 on main has the same wheel timing (interval_ms, timed at the last notch): qa's
    branch qa-wheel-1130 (3cd5000738) dropped, nothing to land.
  - SCORED RUN armed: qa-spd30rel (bin/spd30-rel.sh 495, speed/spd30/rel/run.log, SPD30REL-DONE): after qa-spd30dry2 (same
    worktree), the first green holding 0fb5c72415 built with release.yml's `cargo build --release --locked -p noshape` on vibex9 ->
    vibex7 ~/qa-speed/spd30/noshape-rel; docs + sc copied to vibex7; all 10 spd30-* scenarios at 02:00 (skip after 03:15). Score with
    bin/spd30-cmp.py speed/spd30/rel/out speed/spd30/labels.json (drags/spins: ours' idle after the last input vs live after_ms;
    others frame/idle vs first/settle; GAPS line) and file rows by owner (psui UI/viewport,
    core regen). If the build misses 02:00, it runs the next night.
- RUNNING / ARMED (score each when done, rows by owner; wake.sh lists them): qa-mf39 (39 + 69 + 71 rerun on vibex9; 69 DONE
  08:35: 85 steps, SAME as 11-25 (step 77 fails as before); 71 rerun 11:48 failed s14 again: the CELL's fault (bare {"field": ""}; psui bc72425089 made a Hole's unlabelled boxes
  field #n) -> hm2/wf/71 now index 0 (bak hm2/71-*.bak-1130), qa-mf71 reran it: DONE 13:05, SAME as 11-25 with no failed steps (wfreg), no row),
  39c rerun (qa-mf39d) DONE 17:25 on cfff62aa4: 56 steps, none failed (wfreg NEW: its first complete run), no row.
  qa-mf39c (39 with capped waits, after MF39-DONE); uip.lock queue on vibex9: dep16b, dep19, dep20, dep21, hole17, lv0774, ps289,
  skdim18, skdim18b (ver2 DONE 21:08, scored, TICKETS 38ce0d42d9); armed on presence in green: qa-dep2324, qa-dep25, qa-dep26,
  qa-dep2728, qa-dep29 (tmp/dep29-files.txt blobs), qa-dep31 (sk31), qa-b30wait. Score uip suites with bin/uipsteps.py.
- qa-dep3233 (bin/uipdep3233.sh, display 513): live batches 32+33 (17 b32-* Booleans + 15 b33-* sketch to solid; 270da9bb72,
  781893ec90) once green holds them stably -> suites/uipdep3233-1130; also compare live's docs/parity/boolean-live-1130.json and
  sketch-solid-live-1130.json (parts/faces/volumes/bboxes per step). qa-dep3436 (bin/uipdep3436.sh, display 514): batches 34-36
  (41 sk34/sk35/sk36 takes, entity positions per step; data docs/parity/sketch-{solver,constraints,tools}-live-1130.json) on
  presence -> suites/uipdep3436-1130. qa-dep37 (bin/uipdep37.sh, display 515): batch 37 (14 sk37 takes, live 0c63ef5e47) on presence in green -> suites/uipdep37-1130. qa-dep38/39/40 (bin/uipdep38|39|40.sh, displays 516/517/518): batch 38 (13 sk38 takes, on main 5e37bbf156/31abcf439e), 39 (sk39, on main 555affc356) and 40 (asm40, on main 2fbdafbf0f; also compare live's docs/parity/assembly-mates-live-1130.json); qa-dep41/42 (displays 519/520) for asm41 / asm42 (relations, patterns, Replicate), queued at live: each starts on presence in green -> suites/uipdep<n>-1130. qa-dep43/44 (bin/uipdep43|44.sh, displays 521/522): batch 43 (11 asm43 takes, on main 1cf4ed984a) and 44 (exp44/imp44/app44/mea44, on main 20:58; also compare live's docs/parity/export-import-live-1130.json). Compat loop switched 09:29 (newest 3-platform green 175bc6c4 already checked: no new alerts). Open to the lead: qa-land-footer (branch agent/qa-footer kept).

## Open items
- **Speed (P0)**: owners got their slower-than-live documents 11-15 (blend, core, bool, bool2, dx, skasm; archive has the
  list). Re-list what is still slower after each valid nightly row.
- **Speed rule**: DECISIONS 9e5b481d4 (>= 100 ms and >= 2x on a user action; P0 = >= 20 % and >= 100 ms, A/B >= 5 runs on one host).
- Agent ids: only /root/lead-scratch/roster.md (read before every message_agent). No qa script holds agent ids.

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures). hat15 vs 0.4.43 always DIFFs (Fan Riser +5.83 mm³, STEP reference 51188.66 -> .65): known.

## Tools
- userdocs.py <cliA> <tagA> <cliB> <tagB> <doc>...: fresh 600 copies in ~/tmp/qa/ud-<pid>, per Part Studio feature status /
  message and parts (faces, edges, vertices, volume); prints SAME / DIFF. Uses store/sig.py + bin/nscli.py.
- Latency (/root/qa-scratch/lat/hat): mkscen.py <out> <doc> <face x,y,z> <feature> <field> <value> <rounds> <filter>;
  split.py <name> [tabs] (one round per file: the runner's 180 s cap); lat-priv.sh <doc name> <scenario prefix> <open rounds>
  (APP, XD, DOC env; NOSHAPE_FRAME_LOG + NOSHAPE_PERF=1); lat-open.py <dir>; ../lat-steps.py <scenario> <frames log>.
  quitv.sh <runs> <scenario> <app>... (XD, SD env) for crash loops; quit scenarios qa-asm-a / qa-tabs / qa-edit.
- One feature's own result: bin/feat-at.sh <doc> <feature> <cli>... (on a vibe host: later features suppressed on a copy, status, ms, parts).
- A/B: bin/ab-feat.py (2 CLIs), bin/abn-feat.py <runs> <cli,cli,..> (n CLIs; full paths, no ~), bin/ab-sum.py <jsonl> [live-regen.json].
  Since 11-17 10:50 both write "parts_same" (each CLI's final parts on a fresh copy, outside the timed runs; scp sig.py + nscli.py
  beside them, else None). parts_same False = the builds model different geometry: no regression claim from such an A/B.
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/agents/qa-keep), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.
- Private documents (hat8, hat15, hat15b, dock in vibe5 / vibex7 ~/lead-private) only as mode-700 copies in ~/tmp/qa on a
  host, deleted after; never in the repo or tickets.

## Hosts
**11-18 13:15 (lead): suite stages take the slot per step (suites-rest.sh: the build, each assembly, the exchange suite; suites-models.sh:
the build and the run), never for a whole stage (it held vibex8's slot 10:26-13:10). vibe2 OOM'd at 12:35 (30 GB): one qa build there at
a time (tabrel.sh builds with 4 jobs). Run 1118-0505's assembly stage re-runs per assembly (unit qa-rest-redo2, then the loop restarts).**
**11-18 08:00 (lead): ui-parity suite stages never on vibex7 (core / blend's build host; my shards held its slot 05:06-08:00):
vibex8 (<= 3 apps, slot) or vibe2. qa-suites.sh UH defaults to vibex8 now. vibex7 keeps the 02:00-04:00 window, compat and
the private-document runs. Binary uploads go to <path>.new + mv (an scp onto a busy binary fails).**
**11-17 21:23: land queue on vibe2 (user's server; `NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh`); vibex7 drains its
queued changes. land-footer lands through vibe2. No suites on vibe2. Private docs stay on vibex7 ~/lead-private.**
**11-17 17:45: hosts renamed (user): vibex6 (watcher), vibex7 (land queue, ~/lead-private: hat8, hat15, hat15b, the dock),
vibex8; vibeN names are the user's own servers. qa's scripts, units and this handoff use vibexN.**
**11-17 17:20: vibe5 gone for good (lead), vibe3 gone; no qa script names either (the lock is qa-scratch/qa-host.lock).
vibex7 ~/lead-private has all four user documents (hat8, hat15, hat15b, the dock). One-off vibe5 scripts in bin/retired; the
local lock is still named vibe5.lock. Older host notes: archive. Heavy runs through `~/bin/slot` (DECISIONS 11-15).

