# QA handoff (agent qa; current state only, updated 2026-12-02 05:0x)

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
  RESCORED 07:41 (qa-fix957 DONE, log tmp/fix957.log): core's fix landed as fbcf559f94 but does NOT change this doc: release CLI
  at fbcf559f vs 0.4.78: Mirror 2 still Error non-manifold, 1 part (12/34/22, 65613.29 mm3; live: INFO no-change, 2 parts);
  Chamfer 3 still Error. Core 08:0x: correct as is: Mirror 2 merges over area (Part 1 has two bottom faces at z 0) and
  pinches along the y 20, z 0 edge, so non-manifold is right, Chamfer 3 / Fillet 2 follow; fbcf559f covers line-only touches.
  No core change; crash957 dropped from the fix957 expectation. Lead asked whether to re-add the 3 rows to accepted.txt (.bak-1201).
  Compat baseline is v0.4.78 since 19:35 (qa-relbase done: release CLI SHA256 ok -> vibex8 ~/qa-rel/0.4.78; qa-compat-loop runs
  compat-loop3.sh 0.4.78, out compat/loop3-0478.out; cut-check reads 0.4.78 from it; last-checked e6ace2bc).
- HAND DRILL RESCORED (qa-drill9b DONE 11:37, logs tmp/drill9b-{rel,dbg}-asm-hand-drill-pinslot.log): main 5a92aa3c87 with both bool
  fixes: release AND debug 40/40 occurrences, 67/67 mates, 20/20 BOM as live (debug was 43/67). bool + lead told 11:3x.
  qa-isaacrel DONE 23:59 (release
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
- CUT 05:00 12-01 (lead): v0.4.79 from e41063e65 (CI 46515938505, user docs ALL-SAME, speed level). a61c066d HOLDs on speed:
  +23% on all 4 user docs vs 0.4.78 (hat15/15b/8 ~12.6 -> 15.6 s, AppleWatchDock 5.76 -> 7.07; compat/a61c066d.txt, speedtab.py).
  Cause (bool): e8c9da7289's Cut film check measured volume on every Cut; fix e624f79744 (bool-filmspeed, "bool: a Cut measures
  its part's volume only when a piece of it is under 2 um thick"). ARMED: qa-filmtrack (bin/filmtrack.sh, tmp/filmtrack.log):
  once on main, the compat loop's first finished check of a green holding it -> its speed line to the lead.
  Compat baseline is v0.4.79 since 12:17 (qa-relbase479 DONE; qa-compat-loop runs compat-loop3.sh 0.4.79, out
  compat/loop3-0479.out; last-checked 2232d6ec). 08:56: stopped qa-cut-0345/0450's leftover a61c066d re-checks (started 04:58 and
  06:04, after their verdict), which held the switch; check cut-auto.sh for why it re-runs a check after the verdict.
  qa-abe8c9 DONE 04:54: hat8 parent c60426c8 17.82 s vs e8c9da7289 21.59 s (+21%, median of 5, SAME): cause confirmed; lead + bool told.
  SPEED 12-01 evening: d715aad2's HOLD (hat8 +25%, AWD +38%) was a false one: compat timed an APP binary (CI artifact / watcher
  green) against the release's noshape-cli, on a loaded vibex8. Like for like (tmp/bis2/abci2.log, 18:11) d715 is LEVEL with 0.4.79:
  CI app vs CI app hat8 12.46 -> 12.1 s, AWD 5.78 -> 5.69; release CLI vs CLI 12.57 -> 12.62, 5.73 -> 5.72. Lead: may cut d715 as v0.4.80
  tonight. Removing the non_manifold checks changed nothing (tmp/ab715/ab.log); per-feature regen_ms level (tmp/ftimes). a61c066d's HOLD
  was real (release-CLI A/Bs). COMPAT FIXED 18:0x (lead): compat-check.sh builds the candidate's release noshape-cli in qa-bisect on
  vibex8 (~/qa-speed/bin/noshape-compat-cli, qa-compat.lock) and times every document with it vs the release CLI; build fails = no
  verdict.
- HOSTS RULING (DECISIONS 12-01 22:xx, lead/user):
  - (1) ui-parity parts run 3 app instances in one slot ticket. bin/uipparts.sh is 3-wide (UIP_SHARDS=3, displays <display>0..2,
    UIP_PART=75, UIP_RESUME=1 skips done out/<take>.json; bak .bak-1201). qa-dep5060switch: after dep5060's part 3, it stops dep5060
    and resumes the last 5 takes 3-wide (bin/uipdep5060r.sh). Each part logs which green's app it used: parts copy the newest green
    app, not the rerun's.
  - (2) A timing run holds its host: ~/qa-speed/bin/qatime <what> <cmd> on vibex8/9 (bin/qatime) = a SLOT_QUIET_OK qa ticket +
    ~/.slot-quiet (the cargo wrapper refuses builds) while it runs; builds already running get <=45 min; the mark goes on exit or
    hang-up (tested). Used by the cut compat checks (cut-auto.sh sets COMPAT_TIMING=1) and A/Bs (hb15.sh).
  - The per-green compat loop stays on a plain qaslot ticket (lead 22:1x): its speed numbers are ADVISORY. No speed alert or HOLD
    from them without a qatime A/B first (quiet host, like for like); the loop alerts on feature changes only.
  - compat-check.sh: no app binary at all now (COMPAT_BIN, the green/artifact upload and the green==G check are gone; it builds
    G's release CLI). compat-loop3.sh and cut-auto.sh no longer download CI artifacts. Baks *.bak-1201b. vibex8's
    noshape-compat / noshape-cand* deleted.
  - v0.4.80 published 21:43; the compat loop runs on 0.4.80 since 22:14 (compat/loop3-0480.out). a684ebda's alerts: 3 crash957 rows
    (01:29: lead/core cleared Chamfer 1 + Fillet 2, Shell 1/2 per core 19:2x: all four in accepted.txt for 0.4.80) + Move boundary 3's text ("outward" dropped, core ab60af0ef8: intended, in
    accepted.txt for 0.4.79 and 0.4.80, 22:28).
  NEXT (lead 18:5x): (1) DONE 19:01: qa-suites stopped after ui part 1/5 of 1201-1648-f8d9f243 (parts 2-5 dropped, no orphans)
  and runs bin/qa-suites-loop2.sh (depth reruns first; ui parts <= 450 scenarios). (2) crash957 DONE (below).
  (3) qa-relbase480 (bin/rel-baseline.sh 0.4.80): baseline switch once v0.4.80 (d715) publishes. (4) cut timers 03:45/04:50.
  qa-hb15 DONE 20:05: hat15b level like for like (0.4.79 13.85 s, 27e9fd3dbe 13.80 s, runs 12.9-16.5 s): spdnm's +19 % was load
  noise; lead told. bin/hb15.sh + ab5.py kept for a rerun (v0.4.80 point = d715aad2ed; the tag is a release commit off main).
  DEPTH 61-69 DONE 22:45 (3-wide on e5f9e8215, 113 takes in 47 min; suites/uipdep6169-1201, steps.txt): 56/113, 1947/2480 states;
  TICKETS b9ed937e71 (8 psui + 7 core rows); psui, core, lead told 22:4x.
  DEPTH 70-74: qa-dep7073 (bin/uipdep7073.sh, display 526, suites/uipdep7073-1201): takes [a-z]+(70..74)-*; 70-72 (fs70, ic71, iso72) on main, waits for ec73 + a *74 take (live 23b89721).
  DEPTH 75-77: qa-dep7577 (bin/uipdep7577.sh, display 527, suites/uipdep7577-1201): [a-z]+(75|76|77)-* + ahc68-*below* retakes
  (live bdf8b91d); waits for a *77 and an ahc68 below take on main, then green holding them 30 min.
  Plus ch53-tangent-propagation, mi54-feature-fillet, fv51-asymmetric, gu57 x4: live's Fillet 4 mm / Gusset 20 mm were account
  leftovers (live 22:3x, remembered added in b76eb6bef5); the unit waits for green's ch53 take to have "fillet" in remembered.
  01:32 core accepted crash957 Fillet 1 (c1fee9fd53, live FILLET_OVERLAP) + cli-fillet2-segv Fillet 4, cli-chamfer-hang-pre Shell 4,
  cli-delete-crash Shell 2: all in accepted.txt (0.4.80); e7c0e9cb's alert fully cleared, lead told.
  Plus batches 50-69's 36 curves-fillet takes (cv50, ec67, tc66; suites/uipdep7577-1201/extra.txt): core's start-loader fix
  (queued 2314ebbf, "core: ui-parity start splines take the end derivatives ...") changes that start. qa-dep7073 and qa-dep7577 both
  wait for that subject in green's log (stopped/edited/restarted 22:5x). core: ft63-face-flip and en60-part-body are live failures
  (live 352a4fb8ae, landing with batch 78: live_defects from s13 / s4); rc68's 0 mm after Process is psui's. psui, core, live, lead told 22:3x.
  qa-spdnm (bin/spdnm.sh, tmp/spdnm.log): core's one-check fix 3e0eb13a02 vs 0.4.79 on hat8/AWD/hat15/hat15b once on main.
  crash957 DONE 19:11 (44feae2a54, sent to core): Shell 1 Warning (shells), Shell 2 Error in 650 ms, 12100.56 mm3; doc 33.06 -> 3.88 s.
  core 19:2x: ticket Chamfer 3 (ours 1075 ms on the shelled body) only if live is >= 2x and >= 100 ms faster. Asked live
  (REQUESTS "qa 12-01 19:15 UTC: chamfer3-957", input qa-scratch/live-in/c3-957/pre-chamfer3.x_t); the waiter watches for it.
  dogbone DONE 20:35 (sent to core): cf-sheet-metal-overcut-dogbone 10/10 (was 2/10), custom 5/5; wt-x9 removed.
  Cut timers qa-cut-0345/0450 (and 1545/1650) armed daily.
  CUT 12-02 05:03: GO to lead, c31708d4 vs 0.4.80, correctness only (lead 04:2x: its check was 3rd in vibex8's slot queue).
  bin/compat-split.sh (user docs on vibex8 at nice 19 outside the slot: private docs never to a third host) + compat-split2.sh
  (tickets + authored on vibex9 at nice 19 outside qaslot, which my ui part held); userdocs.py QA_NOTIME=1 skips retiming.
  Out compat/c31708d4-correct.txt: user docs ALL-SAME, ticket rows = e7c0e9cb's accepted rows. The timing checks (loop's qaslot,
  cut-auto's qatime) stay queued on vibex8. Old split's vibex9 flock waiter (ssh gone) dies on its first write.
  DEPTH 78-87: live 5dbc2b7f (queued 04:53; wr83 cp84 rb85 th86 cc87 + 78-82): new rerun group once on main, not made yet.
  DEPTH 96-97 (Transform, Circular pattern; live, queued after ae13ae71): qa-dep9697 (bin/uipdep9697.sh, display 531,
  suites/uipdep9697-1202) waits for a *97 take on main + green holding them 30 min. 88-95 landed as ae13ae71 11:4x.
  DEPTH 88-95: live a460e0e7 (queued 09:2x; df88 mf89 fb90 fl91 rf92 sw93 pl94 mc95, 96 takes, docs/parity/<tool>-live-1202.json):
  qa-dep8895 (bin/uipdep8895.sh, display 529, suites/uipdep8895-1202) waits for a *95 take on main + green holding them 30 min.
  MCB (core 11:1x): ops_harness moveCurveBoundary fix-forward de735440cb -> rerun takes on starts curves-fillet, spline-parts,
  spline-fillet-asm (134; batches 70-77 left to qa-dep7073/7577): qa-uipmcb (bin/uipmcb.sh, display 530, suites/uipmcb-1202) waits
  for green containing de735440cb. Score vs the previous runs of the same takes; tell core.
  psui acaa3729b8 (rc68 replay: std buttons get a ui_script mark) lands after 2373651c; rescore rc68 after it.
  HAND START 12:4x (lead: triggers hadn't fired, green cca6f633e lagged main): qa-hand7095 (bin/run-hand7095.sh, log
  tmp/hand7095.log, HAND7095-DONE) runs bin/hand{8895,7887,7577,7073}.sh in order, each its suite dir (88-95: tree main ee28fec474,
  app green cca6f633e, no ui-parity tool change between). qa-ab1151c (bin/ab1151c.sh, log tmp/ab1151b/log): main ee28fec474
  (has f078bc846b) release CLI vs 0.4.80: done, see SLOW1151. The old qa-dep7073/7577/7887/8895 and qa-ab1151b units are stopped.
  SLOW1151 CLOSED 13:0x: core's f078bc846b on main ee28fec47: slow1151-pre 1.018x, -before-extrude 1.018x vs 0.4.80 (qatime ab5,
  tmp/ab1151b/log); SPEED-CHAMFER-CONVEX-PIECES verified, TICKETS 84be62cad1.
  VERIFY DONE 09:1x (skasm for the lead): long press (7892fe749), origin corner marker and spline placed points (0abdfb955)
  all VERIFIED, TICKETS 04411516e3; skasm and lead told.
  70-77 triggers: core's start-spline commit 3f21f74153 rides in core-tag 2f63f3fb (requeued 07:20); the units match its subject.
  DONE 14:55 (TICKETS 6eaabb70e5, core/psui/live told 15:0x): uipmcb 95/134 scenarios, 1709/1993 (6 up, 7 down: P1
  TRIM-CURVE-EXTEND-EMPTY-RED core, regression of 59efb3c35f; bin/uipdiff.py old new compares uip.logs); 88-95 36/96, 1740/2485
  (live: no "remembered" in df88/fb90/pl94/sw93, 26 takes; psui: ui_script dropdown:* + unindexed Opposite direction, 18 takes;
  core 4 rows). hand7095 now on 7887, then 7577, 7073: score each, file by owner, tell them + lead.
  SUITE LOOP YIELDS (lead 14:5x: it starved the reruns): qa-suites-loop2.sh pending() also waits while qa-hand7095 is active;
  qa-suites-pause (bin/suites-pause.sh) stops qa-suites at the current run's "run done" and restarts it on the new script.
  Waiter: bin/wait4.sh (run_in_background, <=115 min, re-arm): SPD30REL, cut-auto.log, qa cut lines, the count of " done " lines in
  tmp/hand7095.log, units qa-hand7095 qa-dep96102 qa-chk481.
  15:5x: 7887 SCORED (first run of 78-87, no older run): 87/122, TICKETS 89506ca2b7 (P1 GUSSET-FRAME-CORNER-ERRORS core 10 takes;
  bc82 x12 = live's missing remembered; Wrap/Composite curve/Move boundary/Ruled rows core+psui); core/live/psui + lead told.
  bin/uipshow.py <suite> <take> <step> prints live vs ours at a step (uip.log steps are 1-based = states[step-1]).
  CUT BASELINE 0.4.81 (15:48, qa-relbase481: the switch had never run, loop was on 0.4.80): vibex8 ~/qa-rel/0.4.81 SHA256 ok.
  qa-chk481 = compat-check.sh 0.4.81 ee28fec4 (COMPAT_TIMING, no corpus; writes cut-pick ee28fec4); qa-loop481 then sets
  last-checked ee28fec4 and restarts qa-compat-loop on 0.4.81 (I stopped its redundant 7c811e8a check). 0.4.80 results kept as
  compat/{ee28fec4,7c811e8a}-vs0480.txt. 16:50 qa-cut-1650 = cut-auto.sh verdict on ee28fec4 vs 0.4.81 (CI 4aafef9f still running).
  16:36 CUT VERDICT GIVEN: GO ee28fec4 vs v0.4.81, correctness only (bin/compat-split3.sh = qa-split481: user docs vibex8 nice 19,
  tickets/authored vibex9 nice 19 outside qaslot; compat/ee28fec4-correct.txt). TICKETS ef9e48ded0: SHELL-GPF-CRASH957-GEOMETRY (bool,
  not messaged: 212k) + RELEASE-CLI-NOT-ITS-COMMIT (lead P1: v0.4.81 artifact = 0.4.80 on cli-delete-crash, qa's c31708d4 build not).
  16:5x: 75-77 + 70-74 SCORED (first runs; hand7095 DONE 16:48): 7577 48/81, 7073 24/60, TICKETS 6136b25530 (live: 73-74 seeds
  lengths under "" not "length:Millimeter"; psui: ISO-CURVE-ADD-CURVE ui_script array add button, MIRROR-FEATURES-ORDER; core:
  OFFSET-CURVE-TYPE-SWITCH-RED, BODY-DRAFT-*, 3D-FIT-SPLINE-EDGES, FIT-SPLINE-MAX-DEVIATION, core not messaged: 231k, lead asked
  to relay). live + psui + lead told. 73-74 seeds fixed by live 590935c377 (lands after batch 105): qa-dep7374 (bin/uipdep7374.sh,
  display 532, suites/uipdep7374-1202, 24 ec73/os74 takes) waits for its subject on main and in green, then reruns.
  qa-addbtn DONE 06:30 (app 601dbed6c): psui 1bac57294f verified, 2/24, 388/740; next diffs TICKETS 0d15289dd2 (ADDED-ARRAY-ITEM-*). psui took
  MIRROR-FEATURES-ORDER; SWEEP-FAILS-IN-LIVE (core, sw93 x3) filed bd27430dcb from psui's finding.
  SPEED-CHAMFER-TANGENT-ARC (core 0bff3624 queued, 226 -> 108 ms): qa-ch3time (bin/ch3time.sh) waits until the compat loop has
  checked a commit holding it, then qatime A/B on vibex8 (crash957 rolled back after Draft 2, 2 mm tangent chamfer on the arc at
  (51.829,0,-1.867), Chamfer 4's feature_list regen_ms, 5 x A/B; compat/ch3time.txt). Pre-fix, untimed: 4aafef9f 209-273 ms
  (12121.459 mm3), v0.4.81 525 ms (12120.065). Live 7 ms.
  Lead 20:1x: also c2-curve-pattern-composite Curve pattern 1 after core 53d59808 vs live 318 ms: qa-cptime (bin/cptime.sh, same
  trigger, doc vibex8 ~/tmp/qa/cp/src.noshape from a parity run; compat/cptime.txt). Pre-fix untimed 4aafef9f: 5.9-6.3 s (Replace
  face 1 343-369 ms). Report both to the lead in one line each. crash957 Chamfer 3 geometry row closed (93fa951b7f, no live rebuild).
  22:02: v0.4.82 CONFIRMED (compat/rel482-confirm.txt REL482-DONE 22:01; reported to the lead): cli-delete-crash Shell 2 Warning,
  Part 1 41203.21 (75 faces); cli-shell-gpf Part 2 53628.96 (112 faces), Parts 1/3 56213.73; crash957 Part 1 12102.81 (54 faces).
  Baseline: vibex8 ~/qa-rel/0.4.82, qa-compat-loop = compat-loop3.sh 0.4.82 -> compat/loop3-0482.out.
  qa-ch3time / qa-cptime use the 0.4.82 CLI as A; report each re-time to the lead in one line (median vs live 7 / 318 ms).
  01:0x 12-03 DEPTH 96-106 + RESEEDED DONE: 143/240 (5296/6773), suites/uipdep96106-1202; filed ebf7f92de5 (section qa 12-03 01:0x:
  psui 7 rows incl. regression PRESELECT-FILLS-FRAME-GROUPS (639e2d6001), core 5 rows + ENCLOSE / CONSTRAINED-SURFACE sub-bullets;
  DEPTH-73-74-REMEMBERED-UNITLESS and BRIDGING-CURVE-REMEMBERED verified); psui, core and the lead told.
  Re-times DONE 07:02 (601dbed6c release CLI vs 0.4.82, told lead + core, TICKETS c749ac96a4): Chamfer 4 110 vs 203 ms (live 7);
  Curve pattern 1 852 vs 4418 ms (live 318), Replace face 1 18.5 vs 223. The cp doc now lives in vibex8 ~/agents/qa-keep/cp (~/tmp pruned).
  qa-dep107112 (bin/uipdep107112.sh, display 531, suites/uipdep107115-1203): batches 107-115 (108 takes; 107-111 on main 05:0x, 112-115
  queued as live's a4325021) once 'depth batch 115:' is on main + green.
  Waiter wait4.sh: qa-dep107112 + 'qa cut' alerts (re-arm after each fire). Batch 116 (ec116, live d7995f9b) goes into the next depth rerun.
  qa-tabwatch (bin/tabwatch.sh, since 11-18; guard for the fixed P0 DOCK-TAB-SWITCH-TRAILING-FRAMES): lead 12-03 07:2x narrowed it to
  psui commits touching tab_thumbs.rs, workspace.rs, app-core tab_thumbnail.rs / start_thumbnail.rs / ui.rs (paths, not subject words);
  tabrel.sh A/B vs v0.4.53 on vibex7 unchanged. Last: 601dbed6 89-92.5 ms vs v0.4.53 93-93.5 (live tab switch 2.3-2.7 s).
  04:50 qa-cut-0450 verdict: GO e46739b2 vs 0.4.82 (all user/ticket/authored SAME, SPEED OK; compat/cut-1203-0450.txt); told the lead.
  03:45 check c814637e: corpus britatap 12/21/11 -> 14/25/13 = core's intended 0dbd7a4e26. ch3time/cptime now wait on core's commit
  subjects (not SHAs: a rebase changes them). NEXT: re-times, Add-button rerun, 107-112 as their commits reach main + green.
  01:0x disk (lead): qa-scratch 15 -> 5.8 GB by exact name (suite app copies, uncited loose shots/docs > 12 h, rel/0.4.75-76, 3 uncited
  old suites, 2 uncited maker-flow outputs); kept all TICKETS/handoff-cited paths and suites/last (1201-2246-e7c0e9cb).
  19:2x accepted cli-delete-crash Shell 2 0.4.81 Error -> Warning (0039; compat/accepted.txt). v0.4.82: macOS re-run, not out at 20:0x. 36 cv50/ec67/tc66 takes as uipmcb (uipdiff 0 up/down).
  16:50 qa-cut-1650 auto verdict: GO ee28fec4 vs 0.4.81, SPEED OK (compat/cut-1202-1650.txt). qa-compat-loop on 0.4.81.
  RELEASE-CLI-NOT-ITS-COMMIT closed not a bug (lead 16:4x: /opt/occt had 0039 ahead of its land; 52907b1b9e). v0.4.82 cut from
  ee28fec474: qa-relbase482 (rel-baseline.sh 0.4.82: CLI + compat loop baseline once published) and qa-rel482c (bin/rel482-confirm.sh:
  0.4.81 vs 0.4.82 on cli-delete-crash/cli-shell-gpf/crash957; expect Warning + 41203.21, 53628.96/112 faces, 12102.81/54 faces;
  compat/rel482-confirm.txt, REL482-DONE) -> confirm to the lead.
  Seeds reach any parameter (apply_remembered sets all saved values, hint or not). qa-bisect worktree users take flock qa-scratch/qa-bisect.lock.
- DEPTH 50-60 DONE 22:24 (parts 1-3 green 37c1e7927, last 5 3-wide on e5f9e8215; suites/uipdep5060-1201, steps.txt): 90/125
  scenarios, 2776/3163 states; TICKETS 6f02d927d2 (8 psui + 3 core rows; dp59 x6 = ui_script opens two-blocks' asm tab). core:
  fb55-bnd-uv fixed in a change landing tonight. DEPTH 61-69: see NEXT (pc61..cl69, ahc68, retakes 66694ad269). RULE (lead 17:0x): one rerun per new batch group, newest first;
  old reruns dep19..dep44 DROPPED (units stopped 17:0x; their takes run in the next full ui-parity suite). Depth reruns go ahead of
  qa-suites: bin/qa-suites-loop2.sh waits while an active qa-dep<N> has its green and no -DONE; qa-suites-swap (bin/suites-swap.sh,
  tmp/suites-swap.log) moves qa-suites onto it when the running iteration ends (never mid-run). Kept: qa-dep5060.
- DEPTH 45-49 DONE 21:29 (green aa4cf0fb3 of 07:20): 17/41 scenarios, 1335/1551 states; 13 psui rows in TICKETS (8ba26867a4,
  "qa 12-01 21:3x"), psui told. DEPTH 50-60 running since 19:18 (parts 1-3 of 4+).
- BATCH 30: DONE 02:47 12-01, GAPS none (alert 02:4x). Release 101ffc6f81 (vibex7 ~/qa-speed/spd30/noshape-rel), 02:00 window,
  5 reps per model vs live docs/parity/speed-live-1130.json (copy tmp/speed-live-1130.json). cov2 (116 features): ours <=25 ms to
  the first frame, <=615 ms settled (earlyok; live 3990); step board (148 parts): <=14 / <=121 ms vs live 40-3230. Results
  speed/spd30/rel/all (step from rel/out, cov2 from rel/out2). One cov2 app run hit the app's 180 s ui-script watchdog (r2-r5 no
  recording; r1 just fit): gen-spd30.py (bak .bak-1201) now writes cov2 as -p1 (view, 48 steps) and -p2 (list, 45 steps) from a
  fresh open each; spd30-cmp.py folds -pN into the model. Rerun bin/spd30-cov2b.sh (sc2c, NOSHAPE_UIP_LOGS=1) 02:31-02:47: 10/10.
  Regenerate: bin/gen-spd30.py speed/spd30/sc2 5 /home/ngyekta/agents/qa-keep/spd30; score: bin/spd30-cmp.py <out> speed/spd30/labels.json.
  The "load" line in run logs is blank (ssh quoting); psui's single-input timings agree (no input over the bar).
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

