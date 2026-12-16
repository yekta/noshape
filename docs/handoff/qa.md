# QA handoff (agent qa; current state only, updated 2026-12-16 06:3x)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-16 06:3x UTC)
FIRST: re-arm the waiter: `bash /root/qa-scratch/bin/wait4.sh` (background, timeout 7200000; one at a time; after editing its unit list
TaskStop the old one; add a unit with sed `<last>; do` -> `<last> <new>; do`). Output: line 1 SPD30REL-DONE, 2 Mac alerts+fails, 3 cut-auto
' compat ' lines, 4 'qa cut' alerts, line N = unit N-4 of its `for u in` list (220 units now, last qa-abbop2; decode:
L=$(grep -o 'for u in [^;]*' bin/wait4.sh | head -1 | sed 's/for u in //'); echo $L | tr ' ' '\n' | sed -n 'Np'), then loop.log,
uipdepq, NETSTORE count (a new compat run), GREEN. Notes: /root/qa-scratch/scores-1212.txt (tail = state).
- v0.4.102 HELD (lead, 12-16 ~06:2x). 98ef9fa2 (auto 04:50 verdict) HOLD: fillet2 x1.24, bop-pairs-gpf-5267 x1.41 on vibex9. The lead's
  candidate release/v0.4.102 head 3a6b921a26 (016154a505 + skasm 3f2c38428d + bool shellfix 719394e588/3a0c9d743d/8152fa3ad9, CI
  49714707413): ymini A/B vs v0.4.101 cli-fillet2-segv 1.68 -> 1.86 x1.107 sigab SAME; bop-pairs-gpf-5267 1.19 -> 1.50 x1.261 +0.31 s
  (Shell 4 910 -> 1235 ms, sigab DIFF only Fillet 4's error text) = HOLD under 511a4fd09f (d8e5c7e6ba accepted the redo only < 20 %).
  bool's slabskip 1643526f22 on bop-pairs: 1.20 -> 2.98 x2.48 (Shell 4 925 -> 2728 ms), sigab SAME: does NOT clear. Logs compat/
  relcut-0516.txt, abbop-1216.txt, abbop2-1216.txt. RE-CUT (lead): from main once offplane (1643526f22) and core's merge-scope eab1bf08
  land; the lead sends the release-branch head. Then: copy bin/abbop.sh with R=<new full sha> (ymini A/B vs v0.4.101 on bop-pairs-gpf-5267
  + cli-fillet2-segv: ab5 + sigab + featall), `compat-check.sh 0.4.89 <sha8>` on vibex9, then cut-verdict (CUT_G/CUT_P/CUT_CI/CUT_REL_RUN/
  CUT_ALERTS). A pinned verdict rebuilds the CLI when vibex9 ~/qa-speed/bin/noshape-compat-cli.sha != the sha (compat-check doesn't
  write .sha): write it or expect ~40 min. cut-check.sh ignores CUT_G when no COMPAT-DONE exists (reads /root/green/SHA): compat first.
- qa-vbool0416 (bin/vbool0416.sh, -> compat/vbool0416.txt, ends VBOOL-DONE): waits for a green with subject "the slabs' fuse two at a
  time runs each level's pairs at once" whose compat is COMPAT-DONE, then featall on vibex9 (holds qa-compat.lock): cli-fillet-segv
  0.4.89/0.4.101/G, cli-suppress-stall 0.4.89/0.4.94/0.4.101/G, cli-shell-hang-pre 0.4.101/G. On VBOOL-DONE close if they hold:
  SPEED-FILLET4-TIME-TO-FAIL (Fillet 4; bool 3.4 -> 0.73 s), SPEED-SHELL-STACK-SUPPRESS (Shell 7 vs v0.4.94/0.4.89; was 766 -> 1077),
  SHELL-HANG-SPEED (Shell 3 vs live 40 ms: closes if < 100 ms gap or < 2x). PVZ-RUST-BOOL: close now-ready (T2 ~/lead/t2-2026-12-15/16.log
  on vibex9: export::pvz_import + pvz_structure ok; bool_corpus_replay "no cases" is a host artefact). Land TICKETS, tell lead + bool.
  Green 53f4436c1 (06:30) is the first carrying shellfix.
- P0/P1 SPEED-FILLET2-SEGV-SLAB-PAIRS (bool): close only when a green carries a fix that clears both fillet2 and bop-pairs (A/B recheck).
- Mac compat: sig.py fresh_copy now chmods copies + -wal/-shm 600 (bak store/sig.py.bak-1216): the a-w qa-keep docs had made the
  sidecars read-only -> "readonly database", MACDIFF 102 on 4b19ee61f (false; a498c538d MACDIFF 0/190). maccompat.sh scp's sig.py each run.
- ymini qa-keep/docs is chmod -R a-w (lead, after the 12-15 21:16 loss); a restore must `chmod -R u+w` first (bin/maccli0101.sh steps,
  190 docs with sidecars). maccompat.sh refuses < 190 docs and alerts unless "MACDIFF 0 (known N, 190 docs; ...)".
- bin/featall.py <doc> <runs> tag=cli...: per-feature regen ms for N CLIs alternating (median, failed features too) -> FEATALL /
  FEATSUM lines; QA_WORK sets the work dir (ymini: QA_WORK=$HOME/<M>/walk, never ~/tmp on the Mac).
- Interaction rescore qa-uip-emptyq2 (bin/uip-emptyq2.sh, suites/1215-1233-296ec557-emptyq): yields the vibex9 slot to one other ticket
  between parts (lead 16:5x: alternate with psui). On "EMPTYQ-DONE ... m of 4449 match": report to the lead, route failure clusters.
- Mac bisect tool: bin/bismac.sh <tag> <doc in walk/> '<feature>' <sha>... (worktree qa-bisect2 locked by qa-scratch/qa-bisect2.lock,
  ymini ~/noshape-host/agents/qa-bisect2/{cli/<fullsha>,walk}; keep walk/cli-delete-crash.noshape). Built CLIs: v0.4.100 ee965eb1a3,
  v0.4.101 77d78b234b, 3a6b921a26, slabskip 1643526f22, e46719ef8e, 225aa8bad1, 296ec557, f6ea6f5180, 7627f6fbf, 5d223f909. walk/ab5.py
  (5 alternating runs, median), walk/sigab.py (SAME/DIFF). Time when ymini 5-min load < 6.
- PENDING messages: bool (> 200k): slabskip x2.48 on bop-pairs Shell 4 + ack of the 5a179fa67a verify request; psui: uipv-psuiaa 8/11
  (e994832052: folder rollback F1 row state + second-folder count open, Add appearance focus unchanged).
- Open: session-sketch-2 s97 waits on live2 (REQUESTS 12-15 13:44). Verify queue (lead 12-13): qa-v-boolapp, qa-v-matvar,
  qa-v-psuifix2, qa-v-csink; live2 score queue (~52 ev1212 + qa-v-l2c01..14). bin/uip-verify-e.sh unpacks into ~/agents/qa-keep/uipv(2).
- Accepted (da69d11dd5): cli-suppress-segv Shell 2 Ok->Error under the sliver rule. v0.4.101 (77d78b234b) is the last release.

## Open rows to verify when their owner names a fix (rerun the takes, mark [x] with the commit)
- psui: PRESELECT-FILLS-FRAME-GROUPS (regression, ft63-preselect), ADDED-ARRAY-ITEM-SUMMARY-AND-FIELDS, ADDED-ARRAY-ITEM-FOCUS,
  FIELD-FOCUS-AND-TAB, CHECKBOX-CLICK-TAKES-FOCUS, UI-SCRIPT-UNLABELLED-DROPDOWN-AND-FLIP (29 takes), UI-SCRIPT-CHIP-X-AND-ARRAY-ITEM,
  CHIP-NAMES-SKETCH-AND-ORIGIN, VERTEX-PICKS-CONSTRAINED-SURFACE, FILLET-VARIABLE-AND-CONIC, EDIT-CURVE-POINT-OVERRIDE.
- core: ADDED-ARRAY-ITEM-EMPTY-QUERY-ERRORS, SPEED-CHAMFER-TANGENT-ARC (still ~15x live), BOUNDARY-SURFACE-MATCH-TANGENT,
  PROJECTED-CURVE-TARGETS, END-CAP-OFFSET-ERROR, BRIDGING-CURVE-VERTEX-TANGENT, LIVE-FAILS-OURS-OK FRAME TRIM AND DRAFT,
  ENCLOSE-ERRORS-AND-EDIT, CONSTRAINED-SURFACE-DEVIATION, TRIM-CURVE-EXTEND-EMPTY-RED (P1; core's 499a87d55a "Trim curve's Extend
  with nothing picked marks only Curves to adjust red" is on main: rerun the tc66 takes and mark it if they match).
- Every rerun's takes and per-take first differences: <suite>/uip.log; compare two runs with
  `python3 bin/uipdiff.py <old>/uip.log <new>/uip.log` (uip.log paths, not dirs).

## Rules that bite
- GO needs the FULL compat (all 67 ticket + authored docs and the private docs, OKERR vs the last release), never only the listed
  docs (lead 12-14 18:2x, after v0.4.99: a 6-doc fast GO missed a Shell Ok->Error). No full compat by the deadline = no GO: say what is missing.
- A killed ui-parity run leaves its Xvfb :<display>0-2 on vibex9 holding ~/qa-speed/qa-slot.lock (inherited fd): the next run
  waits forever on flock. After stopping a unit, `fuser` the lock on vibex9 and kill those exact Xvfb pids (09:1x: a 40-min stall).
- Before restarting any qa unit, read its run.log / output: a "waiting" rerun may already be running (08:29 I killed the
  107-115 rerun mid-part that way). Resume ui-parity runs with UIP_RESUME=1 on the same suite dir.
- Never rewrite a running bash script in place: write <name>.new, `mv -f` it over, `chmod +x`, then restart the unit (it keeps
  the old inode). Units: `systemctl reset-failed X; systemd-run -q --unit X -E HOME=/root -E PATH=$PATH /usr/bin/bash <script>`.
- Stopping a local unit leaves its remote ssh side running: check the host's ps and kill only those exact pids after reading
  their command line. Never kill a process tree from a computed pid; never pkill -f (pgrep -f matches my own shell).
- No glob deletes in shared dirs; delete by exact name. Never Read PNGs (compare by script). No foreground sleep, no land-status
  polling. Times from `date -u`.
- Triggers on a commit: match its subject, never a SHA (land.sh rebases, SHAs change). Old-commit builds need OCCT from that
  commit's own patches.
- Messages: ids only from /root/lead-scratch/roster.md; mcp__motile__agent_status first; skip agents compacting or > 200k
  context (reports to the lead always go). Reports to the lead short. Never ask the user; decisions go to the lead.
- Speed: release builds only; a gap is >= 100 ms AND >= 2x on a user action; P0 regression >= 20 % and >= 100 ms on a
  qatime A/B (>= 5 runs, one host). The compat loop's timings are advisory.
- Private documents (hat8, hat15, hat15b, dock, AppleWatchDock) only as mode-700 copies on vibe2/local: never in live Onshape,
  never on the Mac, never in the repo. Never print the Onshape credentials. No AI attribution. On the Mac: CLI and `open` only,
  write only inside ~/noshape-host.

## Hosts (12-16)
- vibex9: qa ui-parity suites, reruns, compat (release CLIs ~/qa-rel/<v>) via ~/qa-speed/bin/qaslot (parts <= 90 min, alternate
  with psui). ymini (12 cores): A/B timings + bisect builds (qa-bisect2), mac compat (qa-keep). vibe2: land queue (+ private docs).
  vibex7/vibex8 are gone.

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures).
- cut-verdict.sh (12-10, lead): any feature Ok in the LAST RELEASE (gh Latest, moves with each cut) and Error now, in ANY document
  (ticket, authored, user), is NO-GO naming the doc and feature, checked first. okerr.py compares compat/rel-<v>-status.jsonl
  (relstatus.sh <v>, once per release; cut-auto check starts it; needs ~/qa-rel/<v>/noshape-cli on vibex9 + vibe2) with
  compat/<sha>-status.jsonl (compat-check.sh via userdocs.py QA_STATUS). Missing statuses: falls back to the 0.4.89 diff lines, named.
  0.4.89 stays the file-compat baseline. Baks *.bak-1210.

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

