# QA handoff (agent qa; current state only, updated 2026-12-25 22:59)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-25 22:59 UTC)

**THE 05:00 CUT (lead 22:59; the candidate comes from main around 04:00).** New since v0.4.115: skasm b6 and b7, tooltips, uncut shadows and the 40 px title bar, live2's level lines, OCCT patch 0047 with the standoffs fix (46da86ae16), and whatever lands before.
- **Now, on a green main (8918c6a875 or later):** sectline's two takes, b7's takes, tooltips and title bar in the app; Classic unchanged (only tooltips may differ). Done so far: sectline, loopcheck and tooltips on 89fd1dede8; title bar and shadows on 8918c6a875 (/root/green/noshape). Open: sectline and tooltips on 8918c6a875 or later; b7's takes and Classic (both queued on spark, on 89fd1dede8, see below).
- **vibe2 is bool's until bool says its gate is through;** use spark. compat/hold-vibe2 holds my own scripts back.
- **About 03:30: tell the lead what is red or unchecked, one line each.** If bool's gate isn't green by 04:00, the lead cuts from the last commit before bool's stack: **keep one checked build from before it** (vibe2 app main89fd1ded, spark main89fd1ded once built; both are before the stack).
- 01:45: stop unit qa-nightly if bool's gate still runs, and tell the lead. 03:30: would the 03:45 cut timer meet the gate on vibe2?
- Candidate: `bin/start116.sh check`, then `bin/start116.sh <sha>` (its takes and look runs go to vibe2: only when that is free).

**v0.4.115 is out (22:54:15) and GO on all three systems:** installs, updates from 0.4.114 and 0.4.113, the page's sentence, exports the same (sent to the lead 22:57). The next candidate's baseline is ready (`bin/start116.sh check`). Every release from now on: `bin/updfrom.sh <new> <two versions back>` as a unit (docs/TESTS.md). compat/cut-defer is removed; compat/hold-vibe2 is set until bool's gate is through (**remove it then**, and look at 03:30 whether the 03:45 cut timer would meet the gate on vibe2).
Afterwards restart qa-compat-loop (command below): it builds on vibe2, so not before.
**New look on green 8918c6a875, in the app, light and dark:** title bar 40 px, logo, name, menu and document on its middle line, card shadows fade out uncut on all sides (tmp-em/newlook/shadow.py; bin/tipapp.sh starts an app here on its own display).
**restC is in:** part 1 (7 takes) 1 match, the rest as their first takes or to compare with v0.4.113 (unit qa-baseC, queued on spark), then `python3 bin/first114.py` again.

**Done:** the 45 section and detail takes on v0.4.115 (35 match, the rest as in v0.4.114; sectline only plays to the end on v0.4.115, because of the loop), sheet switching (same in both), b6 0f18f2f710 in the app (lowlevel's seven steps and edgemid as live), the misses filed one row per cause (70e768c22f).

**On spark:** unit qa-b6 waits for restC's two parts (part 2 plays since 20:23, part 1 in the rel115 takes' ticket) -> suites/main1224/7d4b8303-restC.txt; then `python3 bin/first114.py` (FURTHER = worse). Unit qa-older: 49 older takes on main9092bc31 -> suites/main1224/9092bc31-older.txt. Then v0.4.113's older takes (againslot.sh, bin/againread.sh) if still wanted.

**vibe2 (lead 22:33): bool's gate for the 05:00 cut goes first; nothing of mine in the slot there until bool says its five parts are through, and nothing outside the slot.** Then again: `systemd-run -q --unit qa-oldlook-<sha8> -p MemoryMax=2G -p MemorySwapMax=0 -E HOME=/root -E PATH=$PATH /usr/bin/bash /root/qa-scratch/bin/lookv3.sh <sha>` (stopped before it began), if spark's old look isn't enough. **qa-nightly (02:00 on 12-26) uses vibe2: if the gate still runs at 01:45, stop that unit and tell the lead.** v0.4.114's 195 documents: OKERR 0 against v0.4.113; copied as v0.4.115's.

**The loop's mend is good on main 89fd1dede8** (vibe2 app main89fd1ded): the four sectline takes play to the end (240 of 252 states, the rest ticketed), loopcheck 0/0/0; tooltips filmed: ok (compat/89fd1ded-tips.txt).
Unit qa-missgreen: part 1 of the missed takes (46) plays on vibe2 -> suites/main1224/89fd1ded-misses.txt; parts 2 and 3 went to spark, so they read "not played" there.
**spark, by themselves:** qa-loopgreen's ticket builds 89fd1dede8 (build-src.sha; its command line still names 1f271f33) and plays tmp-em/after-misses.list (160: takes new since v0.4.114 and the moved ones) -> loop-main89fd1ded/misses.txt; qa-aftermiss the rest -> suites/main1224/89fd1ded-{misses,aftermiss}.txt (**it overwrites vibe2's -misses.txt: read that first**); qa-loopafter; qa-lookgreen: the old look against v0.4.115, three tickets (only tooltips may differ).
**Also queued on spark:** qa-edgeshort (keep-takes/qa1225-edgemid-short, 103 steps, on five apps; run `bin/edgeshort.sh <app>` for every candidate if it tells the versions apart), qa-loop115 (loopspark on v0.4.115), qa-baseC (restC on v0.4.113's stand-in).
restC part 2: 7 takes, 0 match, nothing yet that v0.4.113 is known to do better (its play is qa-baseC).
**Once v0.4.115 is out, by themselves:** qa-drwexport (PDF, DXF, DWG, pictures of the same drawing from both CLIs; every release: bin/drwexportrel.sh <new> <old>), qa-base115 (the macOS CLI to both Macs). **The next candidate: `bin/start116.sh check`, then `bin/start116.sh <sha>`**
(baseline v0.4.115 = 9092bc31's results, the model code is the same; still missing: v0.4.115 itself and its macOS CLI). start116 now runs lastround116.sh: loopcheck, tiprun.sh (tooltips on film), new-116.list (206 takes), touched1 and 2.
vibe2 cleaned: 83 % to 77 %.
Unit qa-shapegreen: 252 public documents' shapes, main 1f271f33 (skasm's b7 in it) against v0.4.115, waits for ymini2's slot (compat/walks-1f271f33.log).
The 45 changed fillets at 2 and 0.5 mm: volumes right (filvol, 0 wrong). Alerts read up to line 3118 of /tmp/lead/qa-alerts; the waiter is bin/wait5.sh.
**Commands (lead 21:2x):** in Bash calls never `rm` with a variable in the path: full paths written out, one rm for all; fixed scratch names instead of mktemp.

**Order (lead 20:3x):** v0.4.115's installers before everything else once they are up, then restC, the 49 older takes. The lead passed the new tickets on to psui and skasm.

**v0.4.114's verdict:** 49 changed takes 0 worse. 80 new: 64 measured, 12 as live, 43 the same or v0.4.113 earlier, 7 explained, **2 worse, accepted by the lead (DECISIONS 12-25 16:26): hm1224-lowlevel t1 and t2** (s107, s133: a level line across an upright one gets PERPENDICULAR, live HORIZONTAL; skasm has it first for the next release). hm1224-crossway t1 and t2 match live. `python3 bin/count114.py` calls a cut play that is the same "better": take first114's word.

**Passed (9092bc31ff, carries over):**
- CI green on all systems. Undo/redo 5 of 5. 12 documents reopened the same. Plane clicks 18 of 18.
- Ok to Error: Mac 0 of 253, Linux 0 of 195, network folder 7 of 7. 4,288 features none slower. Private documents the same (hat8 12.04 -> 12.27 s).
- Shells: all 1688, 0 worse, 2 newly Ok, 10 that hung now answer. 81 slower-looking ones in turns on ymini: none over the bar (draft-pool-hang-b184 1 mm 1.12 and 1.12 s in 12 pairs). The 0.3 s allowance is for fillets only.
- Linux: 1477 quick Shells, 0 worse. Fillets 0 worse; 2450 picks: 11 Ok before and not now, all exempt (store/exempt33.json).
- Takes touched2: 15 as v0.4.113, 5 better, edgemid t2 open. touched1: 2 better, 4 the same.
- Look, all 6 parts: 13 real differences, all known (below) or a blinking cursor (fs-ed-ctrl-click-definition 10).

**Known, not faults:** pictures doc-help-menu 04, fs-profile-total-badge 14 and 16, docs-import-modal-options dark 06-12 (clock, measured times, or v0.4.113 differs from itself); sm-hem-edge 06 is as live (psui's 1d5c8f90b4). 1844be5804's compare: 10 real, all these, 1665 the same, plane clicks 18 of 18.
ymini2 qa-cut is a link to qa-cut-keep (mac-prune.sh skips links).

**Results (main b1e3f689 against v0.4.113)**
| check | result |
|---|---|
| Ok to Error, 195 documents (Linux, lib0042) | 0 |
| shapes, 257 documents with the 5 private ones (new libraries) | 0 differences, 0 lost |
| Boundary surfaces | clean, 16 public; the private documents have none |
| private documents' states (lib0042) | the same; hat8 14.3 -> 16.5 s on a loaded host: time it again when calm |
| 2450 picks at 1 mm (Mac) | 6 Ok before and not now, all exempt; 61 fillets and 1 Shell newly Ok, 23 fillets with another body; the lead's 2 s rule: nothing worse |
| 43 picks never tried before | no Ok to Error; the sprocket Shells above. **Once more on the candidate** (`bin/sizes.sh <sha> never43 300`) |
| 322 refused fillets at 2 and 0.5 mm | 0 worse, 0 hang, 37 newly Ok, 8 other bodies, all 45 closed |
| 42 single fillets | 0 worse; the three open ones are the same in v0.4.113 (FILLET-OPEN-BODIES-0113) |
| bodies of the 84 changed fillets | only neg972 open; the new Shell (cf-transform-pattern) is right |
| slower refusals alone, five times | extension-spring 0.06 -> 0.31, crash957 0.03 -> 0.25, screws 0.50 -> 1.17 s |
| feature times, 4288 features (Mac) | 1 slower: cli-draft-hang Fillet 4 |

**Running:** the picture compare of main **1844be5804** (29 commits with app code since b1e3f689: psui, skasm's stack, core's wide chamfer), unit qa-look-main (bin/lookmain.sh builds the app on vibe2, then lookv3.sh; result suites/oldlook/1844be58.txt). v0.4.113's 336 pictures are complete. hostv3.py runs at most two apps while vibe2's load is over 40 (the lead). No new timings on vibe2 until its two land checks are done. **The results below are b1e3f689's; core's e7e1591b4e (chamfer) came later and is only checked with the candidate.**

**vibe2's slot:** look-base again5 and again6.sh, bool's two; the older takes only after the cut.
- **72 older takes:** stopped, 13 or more have results. After the cut: `bash ~/keep/qa/againslot.sh` on vibe2 queues what is left (needs left.list), then start bin/againread.sh (unit qa-againread) -> suites/main1224/fb6ed549-again.txt.
- qa-nextapp (main's app once the takes are through) is stopped too: the candidate's app comes from lastround.sh.

**For the candidate:** `bin/start114.sh check`, then `bin/start114.sh <full sha> <CI run>` (v0.4.113 as baseline; cand1225.sh, last113.sh, lookv3.sh). At 07:08 only the look pictures were missing. ymini2's Shell pick set is rebuilt (qa-cut/qa-shells, 55 documents, 1688 picks). New takes on main since v0.4.113: suites/main1224/new-1225.list (42), not played. compat okerr against rel-0.4.113-status.jsonl (complete, 0 against v0.4.112). Since 09:09 start114.sh also starts qa-cand43-<s> (core14, slow11, never43 with 300 s, sizes) and lastround.sh plays new-1225.list first. `check` says BASELINE ready (09:12).
- The candidate must be built after 07:25 (0043-0046).
- Exempt picks: 33 of core's list (DECISIONS 12-25); the 34th, the standoffs' circle, stays open.

**After the release:** the older takes, the compat loop (qa-compat-loop, bin/compat-loop3.sh), my own scratch by exact name (vibe2 ~/keep/qa/del1.sh <src|cli|app> <name>; ~/tmp/qa/neg; ymini2 qa-shells/alone/fil-*).

**Measured for v0.4.113's verdict**
- The 49 newest takes: 22 match, 27 differ; 26 of those on v0.4.112 (suites/main1224/fb6ed549-on112.txt, -on112b.txt): 19 miss at the same step, 7 later in the candidate, 0 worse. skasm's 12 the same as v0.4.112. Tickets TAKES-1225-SELECT and -TOOLTIP (psui), -SKETCH (skasm).
- 244 Shells alone: only the six are slower. Screws refusal five times: not slower. Knurls 7 of 7, reopen 12 of 12, 16 Boundary surfaces clean, shapes 257 documents alike, 4,288 features none slower.
- Not measured yet: the 72 older takes, tonight's nightly speed run (stopped 04:46 for bool's gate; it had run at load 10-54 beside look 3, so no SCORE row for 12-25; the unit is armed for tomorrow 02:00).

**Learned today**
- **Dark compares:** a take's "theme": "dark" leaves the UI kit light. Take it out and set "config_files": {"preferences.json": {"darkMode": true}}, for both builds (design). hostv2.py still has to change, and vibe2 ~/keep/qa/look-0.4.112's *.dark pictures must be played again. After that close CLASSIC-LOOK-1224.
- bin/patchwalk.sh waits for "25x and 252" documents in the walks' log, which now says "257 and 257": fix before the next release (bin/patchwalky.sh is the ymini version without the wait).
- The runner of ae5faece97 crashes comparing takes whose constraints name no entities; compare them with a newer run.py. lastdiff.py counts takes the old version didn't play as not measured since 03:35.
- vibe2: my queued runs must count my apps themselves (q113g.sh does): eight at once drove the load to 108.

**After the release:** install and update smoke on three systems (bin/rel0113.sh runs); the compat loop again (`systemd-run -q --unit qa-compat-loop -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH=$PATH /usr/bin/bash bin/compat-loop3.sh`); the assemblies in vibe2 ~/qa-par/models missing in ~/qa-par/assemblies.log, plus asm-robot-relations, asm-linear-relations, asm-pattern-std, asm-hinge-live; the exchange suite, the export score, qa-parity1222 (its script still uses spark); cleanup of my own things by exact name (vibe2 ~/tmp/qa, old CLIs in ~/keep/qa/clis, ~/agents/qa-parity/takes-*; ymini2 qa-cut leftovers).
**Kept data:** vibe2 ~/keep/qa (picks, reopen, compat-v0443, clis, apps, look-0.4.112, pylib, pdf, calm.sh), second copies in /root/qa-scratch/keep-copy; also vibe2 ~/qa, ~/qa-rel, ~/qa-speed, ~/lead-private; ymini qa-keep (read-only).
**Proofs kept, "the part unchanged but right"** (the picked part is a disc exactly as thick as the wall, opened at its flat top): cli-72L-died 1 mm, draft-pool-hang-2133 2 mm, draft-pool-hang-b184 2 mm. motor-mount-jack 1 mm (0, 0, 113.494) is a closed hollow and right.

**0. Old look, clicks, Boundary surfaces: how they work**
- **Clicks through a plane** (suites/oldlook/planeclick.py, runs inside bin/oldlook.sh on spark): 18 of 18 on v0.4.111 and on main 30263e8bd8 (12-23 23:20). look's fix is on main as **e47f4488b8** (19:48; 46cb4d5224 was its id before the rebase). c29aee5811, which is older, had 6 WRONG, so the check finds the fault. No script looks for either id.
- **Old look against v0.4.111, pixel for pixel** (host.py, takes.list = 168 takes, light and dark, about 30 min or more in spark's slot). The 6 pictures that differed on main c29aee5811 were read 23:2x: **no change in the look**. Four are a text cursor's blink (Sheet properties' name, the Feature Studio's editor, the DXF dialog, Chamfer's field); two (Plane, Hem) are the 3D view's first rough frame: software drawing shows a 1x frame and the smooth one 150 ms later (render/worker.rs SETTLE); both looks occur in both versions (4 of 242 pictures in v0.4.111, 7 of 242 on main). The other 101 differ within one app too.
- host.py since 23:23: waits 0.5 s after every step (1.5 s in a replay) and compares the picture after the wait; only replays decide (REAL = none of A's among B's, PARTLY = some; read both one by one); a bare cursor bar counts as the same. Tried here: same app 12 of 12 the same, new look against old all REAL, a recoloured cursor isn't let through.
- 12-24 00:44 (lead): self-test and the 43-take replay withdrawn, the candidate's own compare replaces them (all 43 are in takes.list). bin/oldlook.sh now builds the app inside the same slot ticket (spark's cargo queue knows no SLOT_FIRST); for this candidate the lead allows it first: start with `-E OLDLOOK_FIRST=1`.
- **Boundary surfaces in every saved document**: bin/patchwalk.sh (core's patches.py, 252 public documents on ymini2, five private on vibe2); result compat/<sha8>-patches.txt. Tried on 04e2763054: finds the pipe's Bottom, 720 -> 2,402 mm2.
- After the release: delete spark's ~/agents/qa-parity/oldlook-* and ~/keep/qa/apps.

**1. v0.4.111 = 30663c7e600156bb19ac15cf4b25d4df585df498: published 12-23 18:38 UTC; install and in-app update v0.4.110 -> v0.4.111 GO on Linux, macOS and Windows** (18:52, reported to the lead; log compat/rel-0.4.111-install.log, evidence compat/rel-0.4.111-evidence).
- compat/cut-pin is removed; the Linux baseline is recorded (REL0111-DONE 20:24).
- **ec116-reedit-swap**: done 15:58, matches 3 of 3 on both apps, no ticket; lead told, spark copies removed.
- **All measured on it, against v0.4.110**: Shell 3s 1328 -> 1326 and 382 -> 381 ms; 253 documents, 4,288 features, none slower; Ok -> Error 0 (195 Linux, 253 macOS); MACDIFF 0 (191); A/B 9 ok; shapes 257 documents, only the impeller's Fillet 47 differs (known); knurls 7 of 7; network drive 7 of 7. Takes on 04e2763054's app: 73 of 130, 49 of the 57 misses the same on v0.4.110 (suites/cand1223/rel110.score); in TICKETS "qa 12-23 15:4x".
- **The first candidate 04e2763054 was a NO-GO**: fba3c3da7f made c2-surf-workshop-pipe's Bottom patch 720 -> 2,402 mm2 (live 618), the solid +43 %, with every status unchanged, only in the corpus copy (import of 11-28), not in the parity copy. shapes.py now flags solids that grow over 10 % too, not only ones that shrink. core takes the change off main; it comes back with this document as a test.

**2. vibe2: the lead calls it open again (18:5x), but at 18:53 both land slots were testing at load 115.** Unit **qa-vibe2idle** alerts "qa cut vibe2 idle" when the load is under 24 with no land tests. Then:
- Done 12-23 19:03: hold-vibe2 lifted, the compat loop runs again.
- **qa-uflow-watch**: `systemd-run -q --unit=qa-uflow-watch -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH="$PATH" bash /root/qa-scratch/bin/uflow-watch.sh`.
- **Assembly runner** (vibe2 pid **1398472**) goes on since 00:46 with 10 assemblies left, then the exchange suite; the older 1196398 was ended (same folder). cand1224.sh pauses it (bin/asmpause.sh, prints a withdrawn document); after the candidate `kill -CONT 1398472`. asm-linear-relations was withdrawn: run it again from vibe2 ~/qa-par-again (its model and the test binary are kept there), with asm-hinge-live, and add both to the totals.

**3. Scripts, new or changed 12-23**: compat-again.sh (up to 4 builds, alerts a failed one), macfirst.sh (macOS CLI beside vibe2's build), featspeed.sh FIRST="<docs>" (those alone first), pubagain.sh (the public half of walks.sh again), prevapp.sh <run dir> <commit> <list> <tag> (the same takes on another commit's app, on spark), twoapps.py and prevscore.py (is a miss new?), repeat3.sh, udshard.sh. **After editing a script that runs on the Macs, parse it with their Python 3.9** (shapes.py failed on all 252 documents over a nested f-string).
- PENDING core: their fresh impeller (c2-impeller-loft) is in the test set on vibe2 and both Macs since 12:02.

**Looks-only differences are no longer filed** (user 12-23, docs/DESIGN.md); which state shows when still is.

**After the release**
- **Baseline (lead, done 12-23 05:5x)**: cut-check, cut-auto, cut-verdict, compat-loop3 and cand1223 take it from bin/lastrel.sh: gh's latest release, with its CLI on vibe2 (~/qa-rel); none = NO VERDICT. A check made against an older release is run again. Explained volume changes (same topology) are listed with their reason in compat/accepted-volumes.txt (bin/volfilter.py); an unlisted one is still a NO-GO. Tested on copies of a0e5be88's result; not yet in a real cut.
- cut-verdict.sh itself doesn't read featspeed / FSOKERR: cand1223.sh does, before the verdict form is run.
- The impeller's P2s stay open: volume check 48 1621 -> 2079 ms on the import (DECISIONS 08003bb2be), a knurl's volume 4.62 -> 5.41 s, knife Fillet 8 82 -> 166 ms.

**Samples**
- **The sample is complete** (SCORE d8f18e1499): 89.3 % ± 1.8, 1097 of 1220 takes on 5cb14ec2fd (89.5 % without three outdated recordings). Part 5's misses are in TICKETS (qa 12-23 07:5x). live2's 19 new recordings: 15 match, the rest in TICKETS. un414-inch-type-units (004b4382d2): replay it on the first green that has it. The index row isn't written (index.py reads a whole suite).

**vibe stays free (user, DECISIONS 7cb755fa3f)**: shape walks and knurls = `bin/walks.sh <last release> <full sha>` (public documents and knurls on ymini2, the five private ones on vibe2 as a mode-700 copy). cand1223.sh calls it. shapes.py walk, knurl*.py, volpair.py, featspeed.py and ab5.py refuse to start on vibe; the old scripts are in bin/retired. maccand.sh takes the A/B's macOS CLI instead of building a second one; MACDIFF counts 191 documents.

**4. Hosts**
- **vibe2**: 30 GB, no swap. No second memory-heavy job of mine while both land slots test; nice 19; only the 05:00 checks go ahead. A run of mine that ends with SIGTERM was stopped by the memory guard: start it again. Paused there: my assembly runners (section 1); then rerun **asm-hinge-live**.
- **spark**: replays run 6 apps at a time (DECISIONS ed7cd66965; compat/uishards-part.sh does it by itself there; vibe2 3). A take that differs while a build ran beside it is replayed before it counts. Since 23:50 its lanes take takes from one shared list, longest first, and bin/uip-pack.py puts takes over 1,000 steps in tickets of their own, six side by side (lead); tested with a stand-in runner only: look at the first real part (lit1222 or sample-3).
- **This server** also runs live2's browser: anything of mine that can grow runs as a unit with MemoryMax and MemorySwapMax=0 (19:20: my knurl took 11.6 GB and cost live2 two takes). NOSHAPE_BOOL_FALLBACK=0 keeps OCCT out of a Boolean test.

**5. Running units**
- **The release's units**: section 1.
- **lit1222** (done 02:51 on 08003bb2be: 6 of 13, 910/1012; sent to skasm). After the cut: rerun sketch-mirror-box-select and ev1214-sketch-three-lines-selected-toolbar-coincident on the first green with skasm's batch a07643bb, then tick the rows that match. sn152-near-horizontal waits for 6f18f21ee4, the hm1220-zreach preach-36 takes for 8cbd762f69 (rim branch, sha in the relay; their start tooltip is the recording's). hm1222-userflow5 s178 is an open P3.
- **qa-sample-spark / qa-samplerest-spark**: done (09:34), suites/sample-1222.
- **qa-uflow-watch**: USER-FLOW-1 and -4 on each green whose code or takes changed (231/231, 534/534), -5 with its start copied (221/249), -3 only when vibe2 is quiet until psui's 0a30895930 is green (then drop its own rule from uflow-watch.sh), all but 3 per candidate. One loop only. 12-22 23:54: its run on vibe2 was stopped for load 79 (counts as HOST BUSY); it tries again when the load is under 24 twice. 
- **qa-parity1222** (assemblies, exchange, then the export score; PARITY1222-DONE).

**6. Waiting for others**
- **hooksnap s629 / s649**: 8482f3e686 does NOT fix them (green 751cc13dc0: t1 648, t2 650 of 668, as v0.4.109). skasm sends the sha for s629 -> replay both takes; s649 waits for live2's SLOT-RIM-DRAG. Open until my replay matches (lead).
- skasm: e638462613 (hooksnap s629) and 72dae78d2c (sk547 s14) are on skasm-next: replay hooksnap t1, t2 and sk547-line-rubber-hover-mid when they are green.
- psui's three drawing takes (tolerance-max, -min, text-above-below) and its branch fixes 16f6697118, 4f8ceb8d1c, 32bdb6767c: rescore when landed. Also drw-ordinate-reset-menu and drw-revision-table-hide-callouts-ok on a green with c7dcf45f96 and 6558af553c.
- bool: KNURL-10X71-CP30-FAILS (last good v0.4.52, first bad v0.4.53, first suspect 6f2fe7b9e9). skasm: ASM-SLIDER-FILLET-ORIENTATION-BACK is verified and closed. core: #43 / #47 volumes -> walk the saved impeller again (bin/i43shapes.sh <sha>).
- live2: retakes in REQUESTS "qa 12-22 19:48" (check the entry is still there: its save dropped the first one) and the three doubtful sketch recordings; replay each when it lands. Append to REQUESTS with >>, never rewrite it. **KEEP-TOOLS-SEED-STALE**: live2 corrects 13 Boolean takes (its c5566261); replay them when that is on main; until then they aren't counted against us (lead 20:47).
- **Drawing takes**: 414 of 417 scored or matching (the 7 never-scored ones match, 89 of 89 states, four after evening out the tab's name; SCORE not updated for them yet).
- **Before the roll**: suites/parity-1222/roll-first.list (11 ev1212 takes of two old verify units that could never fire; stopped 12-22).
- **Then the roll**: `bin/uip-run.sh <run dir> roll <list> roll` (45 min parts, only when the slot is idle): first the 2,526 "not run" of
  suites/1208-0625-4c486a54/uip.log, then takes without a result, then the oldest (suites/uip-results.json: result, green, time per take).
- **uiscore.sh** (12-23 03:55): each replay keeps its own copy of its takes on vibe2; before, another run of the same takes ending first removed them ("no scenario file").
- **"Not measured" is never a pass** (lead 12-22; docs/TESTS.md; old copies in /root/qa-scratch/bak-1222): the gate scripts hold on anything missing. cut-verdict.sh wants at least 194 (okerr)
  and 190 (macOS) documents: if a document is removed on purpose, lower those counts.
- **A build of an old commit on the Mac** never goes into agents/qa-bisect's folder from another tree: old file times would leave stale code in the next candidate CLI. Own folder, target cloned
  with `cp -cRp`, both removed after (bin/impab.sh).
- **Queue time and limits**: a time limit around a Mac or vibe2 slot run also counts the wait. uiscore.sh, abmac.sh, abymini.sh, featymini.sh and cand1222b.sh have longer ones now; maccand.sh's build is still 2 h.
- **T2 of 12-22**: every failure triaged by side (ours, the reference, the test) in TICKETS "qa 12-22 05:20"; a ticket says the side before its priority (lead). P1:
  EYE-BOLT-DIN444 (core), SPEED-KNURL-DECLINED (bool). The two Fuse cases, replayed alone on spark, are invalid again (in the ticket).
- **spark** (DECISIONS): ~/bin/slot there is for replays, suites, gates and timing, one at a time; crate tests and builds go through `cargo` directly, outside the slot. No private
  documents, no speed numbers against other hosts. Its tunnel drops at times: start jobs detached there and poll for a file.
- Never source the Mac's ~/noshape-host/env.sh just to look around: it takes a ticket in the build queue and waits. Read ~/noshape-host/slotq and slot1.d/pid instead.
- nightly.sh waits for an active qa-cand* unit until 05:00, then skips the night (12-23 was stopped at 05:32: no row).
- vibe2 ~/qa-rel keeps 0.4.109 (compat reference until v0.4.110 is out), 0.4.108, 0.4.107, 0.4.89, 0.4.43 (hat15). ~/agents/qa-bisect was removed 12-22 (lead); a compat check builds its CLI there again.
- SCORE rows never repeat (bin/score-row.py: a run in the table or older than its last row = no row / "not measured").
- SCORE.md: nightly trend-break note at 12-22 landed (20e1dc3414).
- **vibex9 GONE for good (lead 12-21 19:3x, DECISIONS)**: every qa route is vibe2 via ~/bin/slot, timing on the Macs (tlock). Done:
  compat-check.sh H9=vibe2 (one slot ticket); relstatus.sh all docs one slot ticket; cut-verdict.sh A/B rows marked m=1 go to abmac
  (Mac), Linux side vibe2; compat-loop3.sh starts bin/maccand.sh per checked candidate (qa-mac-compat stopped); uflow-watch runs once
  per new candidate (cut-pin or cut-pick), after its compat check and MACDIFF, on the newest green (uis-q -> vibe2 slot; restarted); uipparts.sh default vibe2 ~/bin/slot; nightly.sh saved
  docs = vibe2 ~/qa/corpus (vibex9's ~/qa-parity/saved is lost). Baks *.bak-1221. Main's watcher: light (T0) on vibe2.
- 09:05 ALERTs closed (bis1221 on ymini): cli-delete-crash Fillet 3 = core 7525043671 (live ev1214), cli-suppress-stall Mirror 10 =
  psui 4406b37d03 (live missing-sel-1210); both in compat/accepted.txt.
- Cut tools: compat/cut-pin (full sha, < 6 h) pins the candidate (used 12-21: a cut-window check skips the corpus, so a newer green
  checked then is a COVERAGE NO-GO); removed after the verdict. abmac-rest.sh's ymini half needs the CLI on ymini: when it reports
  "not on ymini", rerun the rows with bin/abrest3.sh (ymini2 only). bin/prelr.sh <LR> prebuilds the macOS LR CLI for abmac.
- **Worktrees (DECISIONS 949dbaaabf, max 3, done 12-21 05:53)**: qa (handoff/docs, read-only git queries), qa-uip (replays,
  suites), qa-bisect (every release-CLI build: compat-check vibe2, abmac/abymini/prelr ymini, maccand ymini + vibe2; checkout +
  build under /root/qa-scratch/qa-bisect.lock). MACDIFF per candidate: bin/maccand.sh (from compat-loop3).
- **USER-FLOW-1 closed**: 2/2, 462/462 on fff2016908 (psui, skasm, bool fixes). Regular runs: unit qa-uflow-watch (bin/uflow-watch.sh):
  every hm*-userflow* take once per cut candidate (compat/cut-pin); a take in compat/uflow-match.txt that stops matching -> qa-alerts REGRESSION. 25db42c32e: 462/462.
- **USER-FLOW-2** (f2325a0e8b; hm1221-userflow2--t1/t2, 317 states each): first count on green 05ceaf5c1f **221/317 x2** (sent
  12-21 07:3x): skasm s52 HORIZONTAL/PERPENDICULAR, s85 fillet R5->R3 moves the wrong line (-> s100 measure, s205 Chamfer FACE/EDGE);
  psui s19 tooltip, s68 Horizontal hidden (toolbar overflow), s306 features.related; s287 Mirror ruled known. skasm ef2639c8 fixes
  s52/s85/s100/s205 (299/317 on its branch): unit qa-uis-z*51uflow2b recounts on the first green holding it -> lead, skasm, psui.
  qa-uflow-watch replays it once per cut candidate. Per-step: bin/stepkeys.py tests/ui-parity/live/<take>.json <out json> (scored keys
  only: those in score-local.log "differences by key").
- crash979-before-shell Shell 1 "slower than 0.4.89" (cut alert, vibex9 load) CLOSED: ymini2 tlock 3 pairs, released 0.4.89 22 ms vs
  main 35 ms (bin/featy2.sh <shaA> <tagA> <shaB> <tagB> <kind> <doc> [runs]; old trees can't build on the Mac: use the released CLI).
- **Open, waiting on owners (no rerun until asked)**: psui hovsk3 s354 (POINT-ROW-DELAY 5e4014b781 on main), slot3 s193; live2 pointpick s842 retake.
  skasm's (snapk2, sktools3 cparc/intersect/use, unwake) all match on its own spark replay of 21e0728b44's sketch code (t1 each); skasm updates the tickets and replays 97 more sketch takes itself: don't queue those.
- Old unit qa-uis-z*45sktools2b still gated. uis-q's last arg = number of takes; its ERE must match whole take names.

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

## Hosts (12-22)
- vibe2 (via ~/bin/slot, land queue first): compat, baselines, ui-parity suites/replays, private docs. ymini/ymini2: A/B timings
  (tlock.py), bisect + macOS CLI builds, mac compat. vibex7/8/9 are gone. spark: replays, T2 (rules above).

## Expected userdocs differences (not regressions)
- dock B Govde 85/206/126 -> 83/200/122 since 61295b96f (Rib Round 1's tori one face each; accepted by the lead 11-20 15:0x;
  cut-verdict.sh skips exactly these two signatures).
- cut-verdict.sh (12-10, lead): any feature Ok in the LAST RELEASE (gh Latest, moves with each cut) and Error now, in ANY document
  (ticket, authored, user), is NO-GO naming the doc and feature, checked first. okerr.py compares compat/rel-<v>-status.jsonl
  (relstatus.sh <v>, once per release; cut-auto check starts it; needs ~/qa-rel/<v>/noshape-cli on vibe2) with
  compat/<sha>-status.jsonl (compat-check.sh via userdocs.py QA_STATUS). Missing statuses: falls back to the 0.4.89 diff lines, named.
  Since 12-23 the file-compat baseline is the last release too (bin/lastrel.sh). Baks *.bak-1210.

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
- Speed: mac/opentime.py, mac/modeltime.py (vibex7 copies in ~/keep/qa), bin/nightly-sum.py, mac/live-regen.json.
- Live's times (live 11-17): bin/livetime.py reads <models>/<doc>/live.jsonl: the last "fresh-copy" line (median of 3
  fresh copies) else "open-sum" (no timing_kind); per_feature_ms by name or featureId, mapped to names. The nightly rebuilds
  mac/live-regen.json from it (its 84-doc set kept; .kinds beside it) and the SCORE row says "live: N of 84 fresh-copy";
  speed-gaps.py uses it too. live is re-timing the ~30 slowest documents, so live's totals move: the knife 408 -> 622 ms.
  livetime.asm_open(<doc dir>): live's "assembly-open-solved" (open_solved_ms, the assembly's tab clicked in the open
  document until the Instances (N) count is final; 5 of 24 at 14:20, e.g. corexy 6125 ms). Ours isn't timed yet: the
  assembly suite saves no documents (NOSHAPE_PARITY_SAVE is Part Studios only); decision asked of the lead 14:20. qa-w7-nightly restarted 11:29 to take it.

