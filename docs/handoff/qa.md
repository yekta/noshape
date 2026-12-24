# QA handoff (agent qa; current state only, updated 2026-12-24 15:15)

qa tests releases and greens against the last release and live, times speed, reruns ui-parity takes, files tickets in
docs/TICKETS.md by owner and tells the owners, and never edits code. Brief: /root/lead-scratch/prompt-qa-1126.txt. Rulings:
docs/DECISIONS.md (read first). History: docs/handoff/archive/qa.md (everything before 12-03 08:3x). Scripts /root/qa-scratch/bin,
results under /root/qa-scratch. Docs commits from /root/projects/noshape-wt/qa (branch agent/qa):
`git -c user.name=yekta -c user.email=ngyekta@gmail.com commit`, `git pull -q --rebase origin main`,
`NOSHAPE_LAND_QUEUE_HOST=vibe2 tools/tiers/land.sh` -> "LANDED (docs only) <sha>". Handoff edits land alone; TICKETS commits separate.

## RESUME HERE (12-24 15:15 UTC)
**CANDIDATE (final, lead 15:0x): release/v0.4.112 = 9dae17cfa8310dffa931bb6aa8d1f563504c1853, CI 51610371931** (= bda0c48643 + d66d4432b1, one condition in shell.cpp). 4ac97bfd1d (with the refusal) is withdrawn, its runs are stopped. compat/cut-pin = 9dae17cfa8. The lead: "No more changes to the candidate unless one of these is red. Verdict to me as soon as it's read", without waiting for CI. The user's rule: a correct release matters more than 17:00.
Everything left runs detached (systemd units qa-*-9dae17cf, all alert in /tmp/lead/qa-alerts as "qa cut ..."). Paths under /root/qa-scratch, scripts in bin/ (last112.sh <sha> <part>).
| left for the verdict | unit, host | log | green = |
|---|---|---|---|
| all 1,688 Mac Shell picks, 5 wide; then every changed or newly Ok body checked | qa-picks-9dae17cf, ymini2 (nohup, qa-cut/qa-shells/new.log) | macpicks/new-9dae17cf-live.{log,txt} (every 90 s), new-9dae17cf.txt, changed-9dae17cf.txt, shellbody/chg-9dae17cf.txt | changed: 0 WORSE, 0 DIFF, NEWOK only from the list below; bodycheck "right" but for motor-mount-jack 1 mm (OPENING CLOSED, known). Error -> HANG or out of time on the loaded Mac: repeat alone in both versions (qa-shells/alone/onepick.py) before it counts: c2-config-parts-sprockets 1 mm (18.2917, -12.2221, 0.0) outwards is the first (Error 55 s -> HANG 120 s, load 65) |
| timing rows (12), features + Ok -> Error (253 documents), MACDIFF | qa-mac-9dae17cf (yhold.sh: ONE ticket, 1798125166.74305, 75 min at most), ymini | compat/abmac-rest-9dae17cf.txt(.tmp); compat/featspeed/9dae17cf.txt, -first.txt, -okerr.txt; compat/mac/<sha>.txt | rows: HOLD only cli-suppress-stall, cli-delete-crash (cli-suppress-segv exempt too); FSOKERR 0; slower lines only the exempt Shells; MACDIFF 0 |
| Linux CLI, then MACDIFF's Linux half and the five private documents | qa-clis, qa-priv, vibe2 (third in the build queue behind psui) | compat/maincli-9dae17cf.log (MAINCLI-OK); compat/mac/early-9dae17cf.log; compat/9dae17cf-priv.txt | private: only dock and AppleWatchDock differ, Error -> Ok of Rib Dip R 1, Rib Dip R Dizi, Halka Dip R. **Not in by the time the picks are read: give the verdict without it and say so** |
| shapes of 257 documents | qa-shapes, after the picks | compat/9dae17cf-shapes-final.txt | 0 lost, the 12 public differences of 15408ccc. Not asked for: doesn't hold the verdict |
| 4 takes again in the candidate and v0.4.111 | qa-takes4, spark (waits in the slot) | compat/67168fa1-takes4.txt | hm1224-fixplane s45 (Shift-click on Front in the tree is refused with "Click a selection field in the dialog first.") and hm1223-edgemid s178 (a midpoint where live takes the edge): the same in v0.4.111 = no hold, ticket for skasm / psui |
| reopen check of the app | qa-reopenapp-67168fa1, spark (waits in the slot) | compat/67168fa1-reopenapp.txt | not needed for the verdict |

**Done for the verdict** (on 67168fa1dd; no Shell involved, the lead says it counts): old look part 1 and 2 (274 takes of part 2: 0 real, 0 partly; part 1 only the 3 known), plane clicks 18 of 18, fillet picks 1,653 and 42 single fillets (2 worse = RAIL-EDGE P2s), knurls 7 of 7, 195 documents ALL-SAME and NETSTORE 7/7 (15408ccc), private documents (2 known), public shapes (0 lost, 12 known), features 253 (0 Ok -> Error), MACDIFF 0, psui's and skasm's takes 8 of 12 (hm1223-feel-bracket s222: box selection left out on purpose; hm1223-edgemid2: tooltip timing; the other two above).
**Done on 9dae17cfa8:** britatap's Shell alone, 5 in turns: median 4.33 s before, 4.31 s now. First 16 Shells by body (shellbody/first-9dae17cf.txt): loftmir-loft 2 mm (8, 10, 20) = v0.4.111's 28 faces, (-8, 10, 20) an error; motor-mount-jack 2 mm all five openings an error (three also with NOSHAPE_BLEND_BUDGET=300); britatap right; crash957's two faces the error. bool runs the 211 cases.
- **Newly Ok, allowed (checked right on 67168fa1 and 9dae17cf):** c2-sm-tablet-stand 1 mm outwards (0, 0, 15.5358) and (52.9842, -35.5, 42.3017); draft-pool-hang-2133 and -b184 1 mm outwards (-30.4021, -3.3864, ..); motor-mount-jack 1 mm inwards (0, 0, 113.494) (walls right, opening closed: the hollow doesn't reach the narrow face).
- **Body check:** bin/shellmesh.py (Mac: the picked part before and after as STL + face) then bin/bodycheck.py <dir> [points] (tri.so from tri.cpp): overlaps, wall thickness, opening. Limits set on v0.4.111's bodies. A change list with bodies: bin/changed.py.
- **For the 05:00 release, to file:** loftmir-loft 1 mm (8, 10, 20) inwards has its rim twice in v0.4.111 too (9 overlapping points of 4,500); motor-mount-jack 2 mm (0, 0, 60.4968), Ok in both versions, has thin spots at 86 of 452 points. TICKETS P0 SHELL-JACK-NOT-OPENED and SHELL-LOFT-RIM-TWICE (d72e817ee4): tick by body on the release.
- **After the tag:** qa-rel0112 (rel0112.sh) already waits for v0.4.112's release run: 3-OS install and update from v0.4.111, compat/rel-0.4.112-install.log.
- Waiter: `bash /root/qa-scratch/bin/wait5.sh` (run_in_background, timeout 7200000; re-arm after each fire). Before the verdict: earlyoom on vibe2 (`sudo -n journalctl -u earlyoom --since "13:40" | grep "sending SIG"`; 0 at 14:22).

**Results on 15408ccc that carry over where no Shell or look is involved** (it and 8540ef55 are withdrawn; TICKETS SHELL-BRITATAP-REFUSED P0, SHELL-CRASH957-ENDLESS P1; both fixed in the candidate):
| check on 15408ccc | state 13:02 | where |
|---|---|---|
| Ok -> Error, 253 documents; feature times | done: 0; slower only the exempt Shells | compat/featspeed/15408ccc-okerr.txt, .txt |
| timing alone, 12 fixed rows | done: 10 ok, 2 HOLD = only the exempt Shells | compat/abmac-rest-15408ccc.txt.tmp |
| fillet picks 1653, single fillets 42 | done: 2 worse = the two known RAIL-EDGE P2s; never tried: 6 edges of c2-config-parts-screws, 2 of c2-loft-paths-guides | compat/15408ccc-picks.txt, -fil1.txt |
| knurls, clicks through a plane, 195 documents | done: 7 of 7; 18 of 18; ALL-SAME | compat/15408ccc-knurls.txt, compat/15408ccc.txt |
| reopened patterns | done: 6 differ, the same six as c41700a5's (5 surfaces on purpose, KNIFE-KEPT-EDGE); the app part waits for a green with it (unit qa-reopen-15408ccc) | compat/15408ccc-reopen.txt |
| private shapes, private Boundary surfaces, MACDIFF | running / queued in vibe2's slot | compat/walks-15408ccc.log, -patches.txt, mac/ |
| old look, 168 takes | replaying its differences on spark since 12:4x, already more "REAL" rows than c41700a5's 8 | spark ~/agents/qa-parity/oldlook-8540ef55/host.log, then suites/oldlook/8540ef55.txt |
| bool's Shell picks (1 and 2 mm) and 211 cases | 0 worse on vibe2, but vibe2's 30 s CPU limit hides Shells the Macs build: 172 picks fail there after 20 s or more in v0.4.111 | |

- **To do before the sha: a dozen ui-parity takes** of psui's and skasm's fixes of today, to replay on the new app (lead: the screens around them are older now). psui: 8a1ef51337 (Delete with a region), 2602161b57 (fastener Undo), ff634f3855 and cd8d323c04 (edge's middle); skasm: 7473db7305 (hm1224-fixplane), 7f463f5306 (hm1224-lineorder-a to -g), fbbf34ab27 (hm1223-polyscan), 4607b15b6b (ev1213-sketch-drag-line-end-1p5-outside-circle-rim), 728026d503, d0f2c2c50e and 3ff312a6f8 (hm1223-feel-bracket), 6124903744 (hm1223-levcirc). db14a6ff8c and 6a4bf89301 are not in the candidate.
- **Old look, tell the lead**: if one of today's 24 takes doesn't match v0.4.111 on the new sha, at once. The 3 of last night, whether anyone could see them: **sketch-tool-insert-image** yes, on purpose (the image library's name is now "Noshape images", 45a23067b8); **doc-help-menu-system-check** (text of the check's lines) and **fs-profile-total-badge** (the profile's times and their shades) look different on every replay in both versions (3 looks each): most likely measured values, not confirmed.
- **design will ask for a command** to compare Classic before each land: `/root/qa-scratch/bin/classic27.sh <commit>` (builds the app on spark, plays the 31 takes in both themes, prints what differs on replay; written, not run yet; the try-out of oldlook.sh with NOCLICKS=1 ran at 13:08, result suites/oldlook/parttest.txt).
- ymini2's load is over the lead's 12 (15 at 13:08, told him); the old half had 117 of about 1760 picks at 13:08, the slowest first.
- bool's new pick scripts are in use since 12:32 (a CLI ended by -15 / -9 is tried once more, then NOT MEASURED): vibe2 ~/keep/qa/picks, bin, store/sig.py; before: keep-copy/picks-old1224. earlyoom on vibe2 ended 4 CLIs at 12:06 to 12:07: look at `sudo -n journalctl -u earlyoom` before a verdict.
- compat/picks/gap-0.4.111-15408ccc-mac.json is from the Mac and lacks 7 documents (copied without their -wal): don't merge it into vibe2's old-0.4.111.json.
**Accepted for this cut**: slower Shells (DECISIONS 9e7d43d781): cli-suppress-stall 3 and 7, cli-suppress-segv 6, cli-delete-crash 1 and 2; also cli-suppress-stall Chamfer 6 and the dock (P2 DOCK-RIB-ROUND-SPEED). RAIL-EDGE-FILLET-ALONE (P2): two 1 mm edges without propagation, linear-rail -91.0196 and cli-draft-segv -20, Ok -> Error: they don't hold the release, but show as "worse" in the picks and single fillets.
**Stopped today**: qa-compat-loop (11:11, for bool's build; start it again after the release: `systemd-run -q --unit qa-compat-loop -p WorkingDirectory=/root/qa-scratch -E HOME=/root -E PATH=$PATH /usr/bin/bash bin/compat-loop3.sh`), qa-sparkold and the picks on spark (they run on vibe2).
**Closed today**: P0 SHELL-LOFT-REFUSED's cause = the wall check of cf0df0bac0 (OCCT's classifier wrong in the middle of a loft's wall), fixed by ac4db7dcc1; the ticket is bool's to close when it lands on main. Core's P0 of the fillets (c61c010a56). Open P2s only in TICKETS: SHELL-LOFT-NEAR-CPU-LIMIT (bool), FILLET-REFUSAL-MINUTES (core).
**Changed today**: pickmatrix.py names picks nobody tried (NEVER TRIED, CAP=<seconds>), shellpicks.sh ends "SHELLPICKS-DONE green / NOT green" and takes MMS=1 or 2; boolfix.sh, abhalf.sh (A/B rows on ymini beside ymini2), shellgap.sh, candalias.sh are new.
**Scripts new today**: depcheck.sh (every kept input on its host), onepick.py (one pick, n times, CPU time), shellpicks.sh (bool's one command for Shell picks, vibe2 ~/keep/qa/picks), shell2.sh, privcheck.sh, maincli.sh, afterbuild.sh, sparkpicks.sh, fil1sum.sh, rel0112.sh. pickmatrix.py: with kept results it runs exactly their picks, up to 400 s a document, 120 s a pick; 4 picks the release needed over 60 s for are left out by name; MM= and TYPES=. pickmatrix.sh's sum of NOT MEASURED read the wrong column until 09:44 (always 0).
**Kept data (~/agents was deleted at 08:32:52, DECISIONS 08:35)**: **~/keep/qa** on vibe2 (picks, reopen, compat-v0443, clis) and spark (apps, picks); second copies here: /root/qa-scratch/keep-copy/{picks,reopen}, /root/tmp/qa-macdocs. Also vibe2 ~/qa, ~/qa-rel, ~/qa-speed, ~/lead-private; ymini qa-keep.
**After the release**: bin/rel0112.sh as a unit (install and update smoke on 3 OSes, baseline); cleanup: vibe2 ~/tmp/qa/reopen (now in ~/keep/qa/reopen), old CLIs in ~/keep/qa/clis, spark ~/agents/qa-parity/oldlook-*.
**Stopped until after the release (about 08:41)**: vibe2's assembly runner and qa-parity1222. Then: the assemblies in vibe2 ~/qa-par/models missing in ~/qa-par/assemblies.log, plus asm-robot-relations, asm-linear-relations, asm-pattern-std, asm-hinge-live (scripts in vibe2 ~/recovered-agents-1224), the exchange suite, the export score.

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

