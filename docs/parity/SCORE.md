# Parity score (qa, daily; docs/PARITY-SUITES.md)

One line per day (UTC date, the green it was measured on): models matched / total and features matched / total
(dx's T2 `parity_models`), scenarios matched / total (psui's runner against live's recordings), then the five biggest
causes of difference, each with its ticket.

User flows (whole sessions, two takes each; replayed for every release candidate), 2026-12-22, states matched of all on green 10ac94bf (USER-FLOW-3: on d7aa2bd3):

| flow | take 1 | take 2 | note |
|---|---|---|---|
| USER-FLOW-1 | 231/231 | 231/231 | |
| USER-FLOW-2 | 315/317 | 315/317 | first difference s19, the New sketch tooltip's second line |
| USER-FLOW-3 | 474/481 | 474/481 | first difference s109, the same tooltip; on 8482f3e6 not measured: both takes ran into the app's own time limit, being replayed |
| USER-FLOW-4 | 534/534 | 534/534 | was 260/534 on d7aa2bd3; skasm's fixes a41e9d2d, 037f02c4, 1c7ea553, b96fee35 |
| USER-FLOW-5 | 221/249 | 221/249 | on 02cc9b97, its first count: 21 states are the hinge at its 90° stop (skasm, P2), 7 how a drawing's selection is read (psui, asked of live2) |

| date | green | models | features | scenarios | biggest causes (tickets) |
|---|---|---|---|---|---|
| 2026-12-23 | 5cb14ec2 (qa: the first weekly sample, 1,220 of 9,849 scenarios with a live recording, docs/parity/sample-2026-12-22.json; its 60 drawings on 44fd6cfa; models not run) | not measured | not measured | **89.3 % ± 1.8** (sample, areas weighted by size): 1097/1220 takes, 31940/32928 states. asm 57/60, doc 55/60, drw 55/60, fs 60/60, ps 763/860, ver 56/60, vs 51/60 | misses by side and owner in TICKETS ("the sample"), part 6's and most of parts 3 and 4's still being replayed; three takes were outdated recordings (without them 89.5 %) |
| 2026-12-22 | 44fd6cfa (qa: models from parity-1222; scenarios not measured) | 164/189 | 2566/2681 (custom 123/127) | not measured | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 20/33 from fill "Fill end"; 3. c2-cov2-sm-hem-jog 3/13 from sheetMetalHem "Hem straight opposite closed"; 4. c2-genesis-trunk-hanger 63/73 from fillet "1.5" (TRUNKHANGER-15-TJUNCTION-CONIC (core)); 5. c2-surfaces-lofts-projected 35/45 from fill "Fill 5" (FILL-PLATE-EDGE-KINDS (core)) |
| 2026-12-20 | f805605c (qa 03:36: models from models-1210-f805605c0 on f805605c, scenarios from 1208-0625-4c486a54 on 4c486a54; most differing states: .assembly.instances[].transform[] 4420, .sketch.geometry[].points[][] 1967, .features.rows[].related 567) | 157/189 | 2528/2681 (custom 123/127) | 3928/4401 run (88108/91841 states; 2527 of 6928 unrun) | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 17/33 from boundarySurface "Boundary surface - Top" (WORKSHOP-PIPE-BSURF-RELAXED (core)); 3. c2-cov2-curves-project-bridge-fit-offset-helix 14/29 from fitSpline "Fit spline edges approximate" (OFFSET-CURVE-ROUND-EXTEND-TRIM (core)); 4. c2-cov2-transform-curvepattern-split-moveface-draft-loft 104/116 from loft "Loft thin midplane"; 5. c2-genesis-trunk-hanger 62/73 from fillet "3.7" (TRUNKHANGER-15-TJUNCTION-CONIC (core)) |
| 2026-12-18 | f805605c (qa 03:45: models from models-1210-f805605c0 on f805605c, scenarios from 1208-0625-4c486a54 on 4c486a54; most differing states: .assembly.instances[].transform[] 4420, .sketch.geometry[].points[][] 1967, .features.rows[].related 567) | 157/189 | 2528/2681 (custom 123/127) | 3928/4401 run (88108/91841 states; 2527 of 6928 unrun) | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 17/33 from boundarySurface "Boundary surface - Top" (WORKSHOP-PIPE-BSURF-RELAXED (core)); 3. c2-cov2-curves-project-bridge-fit-offset-helix 14/29 from fitSpline "Fit spline edges approximate" (OFFSET-CURVE-ROUND-EXTEND-TRIM (core)); 4. c2-cov2-transform-curvepattern-split-moveface-draft-loft 104/116 from loft "Loft thin midplane"; 5. c2-genesis-trunk-hanger 62/73 from fillet "3.7" (CUT-FADING-TOOL-ADDS (bool)) |
| 2026-12-16 | f805605c (qa 04:14: models from models-1210-f805605c0 on f805605c, scenarios from 1208-0625-4c486a54 on 4c486a54; most differing states: .assembly.instances[].transform[] 4420, .sketch.geometry[].points[][] 1967, .features.rows[].related 567) | 157/189 | 2528/2681 (custom 123/127) | 3928/4401 run (88108/91841 states; 2527 of 6928 unrun) | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 17/33 from boundarySurface "Boundary surface - Top" (WORKSHOP-PIPE-BSURF-RELAXED (core)); 3. c2-cov2-curves-project-bridge-fit-offset-helix 14/29 from fitSpline "Fit spline edges approximate" (OFFSET-CURVE-ROUND-EXTEND-TRIM (core)); 4. c2-cov2-transform-curvepattern-split-moveface-draft-loft 104/116 from loft "Loft thin midplane"; 5. c2-genesis-trunk-hanger 62/73 from fillet "3.7" (TRUNKHANGER-15-TJUNCTION-CONIC (core)) |
| 2026-12-14 | f805605c (qa 03:29: models from models-1210-f805605c0 on f805605c, scenarios from 1208-0625-4c486a54 on 4c486a54; most differing states: .assembly.instances[].transform[] 4420, .sketch.geometry[].points[][] 1967, .features.rows[].related 567) | 157/189 | 2528/2681 (custom 123/127) | 3928/4401 run (88108/91841 states; 2527 of 6928 unrun) | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 17/33 from boundarySurface "Boundary surface - Top" (WORKSHOP-PIPE-BSURF-RELAXED (core)); 3. c2-cov2-curves-project-bridge-fit-offset-helix 14/29 from fitSpline "Fit spline edges approximate" (OFFSET-CURVE-ROUND-EXTEND-TRIM (core)); 4. c2-cov2-transform-curvepattern-split-moveface-draft-loft 104/116 from loft "Loft thin midplane"; 5. c2-genesis-trunk-hanger 62/73 from fillet "3.7" (FILLET-RUN-ON-CLOSE-DIRECT (core)) |
| 2026-12-12 | f805605c (qa 03:12: models from models-1210-f805605c0 on f805605c, scenarios from 1208-0625-4c486a54 on 4c486a54; most differing states: .assembly.instances[].transform[] 4420, .sketch.geometry[].points[][] 1967, .features.rows[].related 567) | 157/189 | 2528/2681 (custom 123/127) | 3928/4401 run (88108/91841 states; 2527 of 6928 unrun) | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 17/33 from boundarySurface "Boundary surface - Top"; 3. c2-cov2-curves-project-bridge-fit-offset-helix 14/29 from fitSpline "Fit spline edges approximate" (OFFSET-CURVE-ROUND-EXTEND-TRIM (core)); 4. c2-cov2-transform-curvepattern-split-moveface-draft-loft 104/116 from loft "Loft thin midplane"; 5. c2-genesis-trunk-hanger 62/73 from fillet "3.7" (FILLET-RUN-ON-CLOSE-DIRECT (core)) |
| 2026-12-10 | f805605c (= v0.4.92; qa 18:38: models from qa run models-1210-f805605c0 on vibex9, release; scenarios from the last full ui-parity run 1208-0625-4c486a54 on 4c486a54, 2527 of 6928 unrun by a qa runner bug since fixed, the full rerun in progress; most differing states: .assembly.instances[].transform[] 4420, .sketch.geometry[].points[][] 1967, .features.rows[].related 567) | 157/189 | 2528/2681 (custom 123/127) | 3928/4401 run (88108/91841 states) | 1. c2-impeller-loft 29/48 from fillet "Fillet Stevenrohr zum Halter" (IMPELLER-HALTER-F29-MITRE (core)); 2. c2-surf-workshop-pipe 17/33 from boundarySurface "Boundary surface - Top" (core group 4, docs/handoff/core.md); 3. c2-cov2-curves-project-bridge-fit-offset-helix 14/29 from fitSpline "Fit spline edges approximate" (core group 2, curves); 4. c2-cov2-transform-curvepattern-split-moveface-draft-loft 104/116 from loft "Loft thin midplane" (core group 3, in flight); 5. c2-genesis-trunk-hanger 62/73 from fillet "3.7" (FILLET-RUN-ON-CLOSE-DIRECT (core)) |
| 2026-11-20 | 4e51cce3 (qa 12:1x: re-baseline on live's new index (9b382ec56 + bc95b3943), models on vibex7 alone, 29 min incl. build; scenarios from the 04:07 run 81d23c9b) | 99/152 | 1505/2051 (custom 116/127) | 2141/2172 (15311/15361 states) | **the jump in totals is coverage, not regressions**: 26 documents new to the suite (2 match); on the 126 already scored 97 match (04:07: 96), 8 better (car Derived 1, knifehandle, britatap, workshop mutualtrim 8/8) and 1 worse: c2-impeller-loft 29 -> 27 (SUITE-IMPELLER-FILLET3, blend / core). New documents' first differences: SUITE-NEW-INDEX-1120-SKASM (9 sheet metal), -CORE (12: frames, wrap, thicken, rib, sweep, thread, projected curve), -DX (2), -BLEND (1) |
| 2026-11-09 | 4e549553 (qa 16:26: the 12:21 run, models on vibe2) | 76/87 | 787/947 | 1336/1435 (7802/8010 states) | no new failure; c2-extension-spring scored only up to Linear pattern 2 from b39adb72 (a scoring change); speed beside vibe2's T2 hang |
| 2026-11-09 | 72e620b0 (qa 12:23: the 08:00 run, models on vibe2) | 75/87 | 764/951 | 1282/1403 (7818/8077 states) | c2-impeller-loft's later features fail on its now-correct loft (SUITE-REGRESSIONS-1108); speed on a loaded vibe2 |
| 2026-11-09 | 35fd1ddf (qa 08:05: the 04:00 run, models on vibe2) | 75/87 | 763/951 | 1229/1401 (7728/8069 states) | no new flags; first run with speed by the features' own regeneration time (psui 5516428a0), measured on a loaded vibe2: re-measured on a quiet host next |
| 2026-11-09 | 19036006 (qa 04:08: the 23:24 run, models on vibe2) | 75/87 | 760/951 | 1151/1331 (7375/7722 states) | speed not comparable: vibe2 loaded by day-old T2 processes; the old (wall) speed definition, the last run with it |
| 2026-11-08 | d6904caf (qa 23:35: the 18:54 run, models on vibe2) | 75/87 | 760/951 | 1082/1285 (7042/7407 states) | speed fell with vibe2's load (median ×1.21); flags in SUITE-REGRESSIONS-1108 |
| 2026-11-08 | 4b09e98c (qa 19:20: the 14:11 run, models on vibe2) | 75/87 | 756/951 | 984/1285 (6852/7400 states) | first run with studios' message / focus recording (95 scenarios better, none worse by it); flags in SUITE-REGRESSIONS-1108 |
| 2026-11-08 | 0cb8ba5d (qa 14:25: the 09:43 run, models on vibe2) | 74/87 | 754/951 | 886/1275 (6417/7310 states; 252 new scenarios) | flags in SUITE-REGRESSIONS-1108 (c2-hunting-knife 3.5 s, drw-sheet-properties, plane-line-angle) |
| 2026-11-08 | 8f6f6fd2 (qa 09:48: the 04:50 run, models on vibe2) | 72/87 | 740/951 | 741/1029 (5084/6039 states; 165 new scenarios) | cf-part-draft 13/13 is partly a corpus correction (live's high-accuracy gear volume, core 06:10), not only code; flags in SUITE-REGRESSIONS-1108 |
| 2026-11-08 | 3950e447 (qa 04:55: the 00:34 run of qa-suites.sh, models on vibe2) | 70/86 | 724/934 (custom 97/107) | 729/864 (4874/5239 states) | the run's flags: SUITE-REGRESSIONS-1108; 51 of 85 documents regenerate slower than live (c2-rings-loft ×26.8, cf-snap-hook ×22.0, learning-center-michael ×21.6) |
| 2026-11-03 | dx 21:29 (run 45; 3 dead-studio documents unscored; prize-wheel-tim refetched, its Hole as live) | 26/55 | 303/480 (custom 7/109) | – |
| 2026-11-03 | dx 22:49 (run 47: valuesSortedById in feature order, cf-parameter-pattern 9/9; old studios' lowercase types, id-only faces by tessellated area: cf-o-ring-generator 10/11) | 27/55 | 308/480 (custom 12/109) | – |
| 2026-11-03 | dx 23:17 (run 48: pinned studio imports, opSplitFace edges / leaveOpen / makeSolid in the host: cf-setback-fillet runs; custom-failing documents 8 → 6) | 27/55 | 308/480 (custom 12/109) | – |
| 2026-11-04 | dx 05:56 (run 53: a pattern instance id past the pattern's last is its seed (stef-radijator 3 -> 5/6); speed now compares features' times) | 29/55 | 321/480 (custom 17/109) | – |
| 2026-11-04 | dx 08:12 (run 56: live 1903's sketch wire bodies and REST ids for the 29 cf-* documents; a sketch line by id is that line (exercise-chino 9/9); the host runs cf-fill-pattern's Fill patterns (custom-failing documents 10 -> 8)) | 29/56 | 331/482 (custom 18/111) | – |
| 2026-11-04 | dx 08:28 (run 57: on main with core's latest (knob-jason 11/11); qCreatedBy's face creators cached, attributes indexed) | 30/56 | 332/482 (custom 18/111) | – |
| 2026-11-04 | dx 08:50 (run 58: a mate connector on a sketch region, a written CAP_VERTEX, a part pattern of a sketch region (cf-transform-pattern 14 -> 20/21); opThicken joins a sheet's faces (cf-belt 3/3)) | 32/56 | 340/482 (custom 22/111) | – |
| 2026-11-04 | dx 11:29 (run 63: attribute-based corner breaks, a localized Boolean's edges and vertices, attributes go with their entity (cf-sheet-metal-overcut-dogbone 2 -> 9/10, cf-fill-pattern 8/11); the qCreatedBy and name lookup caches) | 33/56 | 355/482 (custom 26/111) | – |
| 2026-11-04 | dx 12:19 (run 65: opPattern of a solid's faces repeats them in the body; ties between equal faces go to live's part (cf-fill-pattern 11/11)) | 34/56 | 358/482 (custom 28/111) | – |
| 2026-11-04 | dx 12:54 (run 67: each studio compiles against the std of its own pin (54 releases shipped, FS-OLD-STD-COMPAT)) | 35/56 | 369/482 (custom 33/111) | – |
| 2026-11-04 | dx 15:37 (run 69: 93 std releases shipped (39 more from live; TYPED_SINCE 2473); std's units / vector operators natively from 2506 (cf-o-ring-generator 11/11)) | 36/56 | 370/482 (custom 34/111) | – |
| 2026-11-04 | dx 15:56 (run 70 on main 539b4d6f6 + FeatureScript maps as short vectors: cf-circular-pattern 9 -> 13/13, cf-linear-pattern-with-seed-location 8 -> 12/12, cf-curve-pattern-normal 4 -> 5 (main's); pulley02-maxwell 7 -> 2 (Fillet 1), clamp-hms 14 -> 11 (Extrude 5): from main since 14:53, not dx's (the same without it; core.md)) | 37/56 | 371/482 (custom 38/111) | – |
| 2026-11-04 | b3acf8a5 (dx daily 16:48, live's corpus resynced; every document as run 71; 7 of 41 slower than live, run 70 had 9) | 37/56 | 371/482 (custom 38/111) | – | 4× extrude: faces / edges / vertices (clamp-hms Extrude 5 since main ~14:53, core); 2× fillet: faces / edges / vertices (pulley02-maxwell Fillet 1 since main ~14:53, core); 1× cf-spur-gear #teeth teeth: parts; 1× custom feature not built (cf-curve-pattern-normal Surface Tangent Plane 1, PARITY-CUSTOM-RUN-FAILURES); 1× Could not split with selected edge (overcut Fold SM 1 on std 1188, FS-OLD-STD-COMPAT) |
| 2026-11-05 | dx 04:23 (run 97: query results in live's order, Up to Part's end in one edge, std 1431-2559 evaluateQuery, CENTER on a rounded corner, the translator's blended faces and caps: cf-sheet-metal-overcut-dogbone 9 -> 10/10, clamp-hms 14 -> 15/15; cf-fix-pcb's Fix PCB 2 runs) | 42/55 | 393/471 (custom 47/109) | – | 1× driveTrainGen: volume; 1× extrude: faces / edges / vertices; 2× fillet (faces / edges, status ERROR "Unfilleted edge overlapped by fillet."); 1× fixPCB: face types |
| 2026-11-05 | dx 05:05 (run 101: MID_POINT with a secondary edge (live 2050), qBodyType of qEverything keeps only those bodies, an affine map of a planar body keeps its planes: cf-transform-pattern 20 -> 21/21, cf-fix-pcb 11 -> 12/12) | 44/55 | 395/471 (custom 49/109) | – | 1× driveTrainGen: volume; 1× extrude: faces / edges / vertices; 2× fillet (faces / edges, status ERROR "Unfilleted edge overlapped by fillet."); 1× hoseRouting: centroid (live's approximate, REQUESTS 04:41) |
| 2026-11-05 | dx 06:10 (run 105: opExtendSheetBody up to a surface, opFitSpline's centripetal knots, the UI fetch's boxes as outer ones and live's centroid bands; live's corrected model-plus counts and a new document, train-joe: cf-sheet-metal-shaped-flange 5 -> 9/10, cf-hose-routing 12 -> 16/16, cf-sheet-metal-model-plus 8 -> 9/14) | 45/56 | 415/483 (custom 54/109) | – | 2× newSketch: status (a missing external reference); 1× driveTrainGen: volume; 1× extrude: faces / edges / vertices; 2× fillet (faces / edges, status ERROR "Unfilleted edge overlapped by fillet.") |
| 2026-11-05 | dx 06:40 (run 107: opEdgeChange joins run-on edges, a Derived feature's source built from derived/<element>/, part patterns' Add with an empty merge scope: cf-sheet-metal-hem 4 -> 5/6, cf-sheet-metal-shaped-flange 66/152/88 of live's 65/149/86) | 45/56 | 416/483 (custom 54/109) | – | 2× newSketch: status (a missing external reference); 1× driveTrainGen: volume; 1× extrude: faces / edges / vertices; 2× fillet; 1× transform: status ERROR (a derived part's vertex unmapped) |
| 2026-11-05 | dx 06:59 (run 109: bend reliefs beside a tapered wall, missing external references as live's: cf-sheet-metal-shaped-flange 9 -> 10/10, train-joe 11 -> 12/12, clamp-guillem 23 -> 24/25) | 47/56 | 419/483 (custom 55/109) | – | 1× driveTrainGen: volume; 1× extrude: faces / edges / vertices; 3× fillet; 1× transform: status ERROR (a derived part's vertex unmapped); 1× sheetMetalFlange: parts |
| 2026-11-05 | dx 09:27 (run 115: Flange 1 as live (a moved sheet edge keeps its name on its old segment, a curved bend stops at its wall's pulled side, free ends inside a neighbouring bend's pull-back go with it), packed CAP_VERTEX queries, opThicken's caps, opCreateOutline on curved faces and as the tool's shadow on planes, live's refs on the build host: cf-sheet-metal-model-plus 9 -> 13/14, cf-sheet-metal-hem 5 -> 6/6) | 49/56 | 425/483 (custom 56/109) | – | 1× driveTrainGen: volume; 1× extrude: faces / edges / vertices; 1× extrude: area (SM-CURVED-OUTLINE-SHADOW); 1× fillet: faces / edges / vertices; 1× fillet: status ERROR "Unfilleted edge overlapped by fillet." |
| 2026-11-05 | dx 10:34 (run 119: a curved sheet metal outline as the tool's shadow; tracking queries 3x faster: cf-sheet-metal-model-plus 13 -> 14/14, 2.5 -> 1.2 s) | 50/56 | 426/483 (custom 56/109) | – | 1× driveTrainGen: volume (live's blank, REQUESTS 09:59); 1× extrude: faces / edges / vertices; 1× fillet: faces / edges / vertices; 1× fillet: status ERROR "Unfilleted edge overlapped by fillet." |
| 2026-11-05 | dx 10:51 (run 120: a part's volume also passes within 1e-6 of live's exact one (volume_high, evVolume HIGH: massproperties' band misses it on the drive train's 62- and 50-tooth gears, live 2058): cf-drive-train-generator 1 -> 2/2) | 51/56 | 427/483 (custom 57/109) | – | 1× extrude: faces / edges / vertices; 1× fillet: faces / edges / vertices; 1× fillet: status ERROR "Unfilleted edge overlapped by fillet."; cf-setback-fillet / cf-straight-spline (core) |
| 2026-11-05 | dx 15:58 (run 125: sheet metal's face point queries cheaper, results unchanged (a bend's inward side and edge convexity by the face classifier, a thickened cap's foot on its sheet, cached split-piece tests, a box check before Up to Part's distances): cf-sheet-metal-model-plus 1153 -> 870 ms, live 917) | 51/56 | 427/483 (custom 57/109) | – | as run 120 |
| 2026-11-06 | dx 10:55 (run 139 on main cf7d3c6c + thicken caps by history: live's c2 REST features.json (2132 partly in), cf-fill-pattern 4.5 s / live 4.7, cf-wave-spring 335 ms / live 740, faces_cross bounded by work) | 58/72 | 530/753 (custom 54/55) | – | 2× fillet: #/#/# faces/edges/vertices; 2× translation incomplete: status NOT BUILT; 1× deleteFace: #/#/# faces/edges/vertices; 1× extrude: #/#/# faces/edges/vertices; 1× extrude: centroid [#, #, #] mm |
| 2026-11-06 | dx 13:05 (exchange suite, PARITY-SUITES §3, batch 1 of 12 documents: ours imports live's STEP / Parasolid / IGES / STL 19/36, live imports ours 19/33 (15 not imported yet), ours reads ours back 43/48; fixed today: multi-part Parasolid export (Onshape rejected every one), swept surfaces and G1 rings in Parasolid, STEP rings split at a seam; drawings: 16/16 drw-* (94/94 states), coverage tools 30/58, menu items 4/119, shortcuts 5/14, export formats 4/10 with batch 3's 20 scenarios queued for live) | 58/72 | 530/753 (custom 54/55) | – | exchange: IGES faces split (ours 62 for live's 48 on clamp-hms), cf-spur-gear STEP volume −0.3 %, cf-o-ring-generator spun surfaces +0.06 %, sheet metal STEP faces |
| 2026-11-06 | 7031aa22 (psui 08:30: the whole interaction suite, tools/ui-parity/shards.sh on vibe5; models / features: dx's next run) | – | – | 308/310 (1960/1962 states) | 2× drw-*: a hovered view live's recorder reports as selected (drw-dimension-radius, drw-hole-table; dx, live's recorder). Measured with the keys live records that ours didn't (dialog ✓ state, Parts heading, focus dialog, autocomplete row texts, sketch dimension expressions): they showed 3 differences, fixed on main after this green (the value box's typed length kept as the dimension's expression, psui) |
| 2026-11-06 | 70e75ac4 (qa 21:20: both suites on this machine, qa-scratch/bin/qa-suites.sh, every 4 h from now; /tmp/lead/suites-status) | 58/86 | 593/924 (custom 56/113) | 462/486 (2966/3001 states) | models: 4× custom feature not built, 4× translation incomplete (Extrude without its region), 2× custom feature failed to run, 2× extrude and 2× fillet face / edge / vertex counts; scenarios: 3× drw-* (dx: export formats, hole callout, note delete), 5× sketch-* / sketch row (skasm: circumscribed polygon, horizontal key, mirror, offset, copy-paste onto Front), 2× sm-* (bend, form tools), 11× part studio dialogs and menus (psui: analysis-thickness, the dialog right-click menus, external thread, suppress menu, fillet measurement list, loft, mirror face type, offset surface, part menu release, line-angle plane) |
| 2026-11-07 | 727f5b09 (qa 09:57: the 09:40 run of qa-suites.sh; /tmp/lead/suites-status) | 59/88 | 638/936 (custom 62/113) | 619/762 (4091/4361 states) | models: 4× custom feature not built, 4× translation incomplete (not built), 2× custom feature failed to run, 2× fillet counts, 2× fillet failed; scenarios: 21× drw-* start state (view scale not ready in the 6-shard run, UIP-DRW-START-FLAKY, dx), 15× other drw-* (panels not opened, sheet duplicate naming, selection after note edits: dx), face-menu-select-other (UIP-SELECT-OTHER-LIST, psui) |
| 2026-11-07 | dx 15:01 (2132 rerun: the 20 c2-* by REST with sketch bodies; vibe5, main 46e48dc6 + dx's queue) | 59/88 | 638/936 (custom 62/113) | – | c2 first differences in docs/handoff/dx.md (skasm: c2-duct-multipart Extrude 3 non-manifold, c2-sm-louver Louver / Sheet metal model 1; core: fillets, sweep, shell, loft; dx: Derived / Import translations) |

dx 11-03 18:15: three documents are left out of the model score (tests/parity-models/unscored.json, printed as "not
scored" by `parity_models`): cf-ansi-washers, cf-socket-head-cap-screw-creator and cf-thread-creator. Their Feature
Studios import studios of documents that are no longer public (live gets 403 fetching them, REQUESTS 1885), so their
custom features can't be built in noshape or anywhere else; they measure nothing about us.

qa 11-03 05:55: the scenario column counts the scenarios with a live recording at compare time (112 of 162 runs; live was
re-recording); the evening run replaces today's numbers. Scenario differences are psui's (its runner reports its own
score), first-difference keys today: dialog field kinds / labels (toggle vs boolean, "Distance 1" vs "Distance"), feature
row states, selection after a step.
qa 11-03 08:04: scenarios on green 7d35f2cb against live's 184 recordings: **101/184 scenarios, 720/945 states**
(qa-scratch/uip-score3.log). First-difference causes: the sketch plane pick as an undo step (33 scenarios, SKETCH-UNDO-REDO-STATE
reopened), dialog field kinds (enum vs boolean), feature row states, a new dialog's Undo (NEW-DIALOG-UNDO-STEP).
qa 11-03 14:30: on green f5707754 against live's 63 re-recorded scenarios: **61/63 scenarios, 463/465 states**; the two left
are SKETCH-TOOL-PICK-SELECTION (P3).
qa 11-03 19:22: on green c4d5d8af against live's 128 recordings: **116/128 scenarios, 892/932 states** (psui's 17:30
run 114/128). Left, all already owned: 7 fillet-* (live's runner leaves Entities to fillet empty: REQUESTS 1850 / 15:05),
sketch-circle-at-origin-coincident (now VERTICAL vs our COINCIDENT at step 5), sketch-construction-toggle, sketch-fully-defined,
sketch-extend-to-line (stale recording, re-record asked) — skasm.md; extrude-end-type-up-to-face (live's start) — psui.md.
qa 11-03 21:16: the 12 left re-run on green ece6c4c8 against live's re-recordings (tests/ui-parity/live): sketch-construction-toggle
matches now (→ 117/128); sketch-fully-defined now differs only at step 13 (focus: live none, ours other); the 7 fillet-* re-recorded at
20:25 still open with Entities to fillet empty in live (REQUESTS 1850 / 15:05 stays open).
qa 11-03 23:02: on green 9cb98b67 against live's 136 recordings in tests/ui-parity/live: **124/136 scenarios, 967/997 states**.
Left: 7 fillet-* and extrude-end-type-up-to-face (live's recordings, as before), sketch-extend-to-line (stale, re-record asked),
sketch-fillet-corner (fixed by skasm 2e0485c2, after this green), sketch-delete-line, sketch-equal (psui's notes to skasm).
qa 11-04 04:14: on green ad60edf9 against live's 286 recordings: **259/286 scenarios, 1734/1818 states** (undo-rename
counted after a re-run: the first run's app couldn't connect to the X display at start, a harness hiccup; it matches, 6/6). Left:
fillet / chamfer "error" titles (10, incl. new-fillet-then-dblclick-other, undo-new-fillet: live's preselected edge, REQUESTS
1850), hole-* (6: live's account remembers M6x1.00 ↧ 15 mm, behaviours 1849 item 1, a neutral start pending), measure-fillet-face
(POINT vs EDGE), sketch-delete-line / -vertical-constraint / -extend-to-line (selection), revolve-dialog-axis, face-rclick-menu,
mass-properties-part (Mass override enabled), section-view-front (focus), extrude-end-type-up-to-face (live's start).
dx 11-05 16:35: the 8 drawing scenarios (drw-*) against live's recordings (2063, /root/parity/ui/live): **2/8 scenarios, 37/45 states** (first run 0/8, 2/45). Left: the Insert view's scale on a No views sheet (2:1 live, ours 1:1: REQUESTS 16:12), what the selection pixels mean (hover or selection: REQUESTS 16:27, 4 states), drw-create-of-part's step 4 recorded while live still created the drawing (re-record asked).
dx 11-05 20:43: drw-* against live's re-recordings (2068): **7/8 scenarios, 42/45 states**; left: Insert view's default scale (drw-insert-front-and-right, REQUESTS).
dx 11-06 01:08: all 16 drw-* against live's recordings (batches 1-2, 2131 / 2133 / 2134): **14/16 scenarios, 92/94 states**; left: two hovered frames live's recorder reports as VIEW (drw-dimension-radius step 4, drw-hole-table step 3).

psui 11-06 12:08: the whole suite on main 0d395f78 (vibe5, shards.sh) against live's recordings of coverage batches 1-4:
**377/382 scenarios, 2450/2463 states**. Coverage (tests/ui-parity/README.md, coverage.py): toolbar 25/76, sketch tools
43/55, menus 27/117, shortcuts 59/89; batch 5 (17) is with live. Left: sketch-horizontal-key, sketch-offset
(SKETCH-SCREEN-SPACE-REACH, skasm), sketch-circumscribed-polygon (SKETCH-POLYGON-CONSTRAINTS, skasm), part-menu-properties
(our Properties modal isn't in the recorded state yet, psui), sketch-mirror-tool (one entity reads selected after a mirror,
psui).

psui 11-06 14:47: the whole suite on 5ab5b13a (queued; vibe5, shards.sh): **378/382 scenarios, 2452/2463 states**
(the Properties modal in since 12:45; paste rows are compared only in scenarios that copy something: live's session
clipboard carried a sketch into 6 older recordings). Live's first recordings of batches 5-7 (not on main yet,
/root/parity/ui/live): **23/34 scenarios, 201/222 states** (9/18 before today's fixes); left: account memory (Hole
settings, 2), live runner artefacts (a menu pick by prefix, 3: REQUESTS), Mirror's Face mirror focus (asked live),
Export as DXF/DWG's modal (EXPORT-DXF-DIALOG), the server round trip after Suppress, a measurement's chip "Unknown of".
Coverage: toolbar 47/76, sketch tools 43/55, menus 62/117, shortcuts 59/89 (batches 6-9 with live).

psui 11-06 16:49: the whole suite with live's batches 5-9 on main (447 recordings), on 21064380 (queued): **417/447
scenarios, 2770/2849 states**. Left in the Part Studio: account memory (Hole, 2), live runner artefacts (menu pick by
prefix, 3; a new sketch's owner, 1), the server round trip after Suppress, Mirror's Face mirror focus (asked live), a
number field's right-click focus (psui handoff), "Unknown of" chips, skasm's three sketch ones, the mirror line
(SKETCH-MIRROR-LINE-SELECTED), the flaky asm-fastened-undo-picks (UIP-ASM-FASTENED-FLAKY); the rest are drw-* (dx).

psui 11-06 19:58: the whole suite with live's batches 5-9 (487 recordings) on ffe5d877: **451/487 scenarios, 2946/3027
states** (432 before today's fixes from them); since, abe55ca3 makes fill-tool, boundary-surface-tool,
part-menu-copy-here and the two folder submenu scenarios match too (5 more, checked alone). Left in the Part Studio:
account memory (Form's Circle emboss, External thread's 13/16), the free plan (Thickness analysis, Release's upsell),
questions with live (Surfaces collapsed?, Bend's title, Face mirror focus, a checkbox's right-press focus), the number
field's right-click focus, the server round trip after Suppress, "Unknown of" chips, a new sketch's owner, skasm's
three sketch scenarios, SKETCH-MIRROR-LINE-SELECTED. Coverage: toolbar 76/76, sketch tools 55/55, menus 92/117,
shortcuts 78/89 (batches 10-14 with live).

psui 11-08 19:44: the Part Studio scenarios (538 with a live recording) on main 4cd99fe9 + my queued commits (vibe5):
**518/538, 3096/3138 states**; since, plane-line-angle (the open dialog's info bubble no longer times out after 5 s:
live keeps it 12 s through an edit) and config-input-menu-visibility-conditions (Save / Cancel read as buttons, as
run.py now reads live's) match: 520/538. New left, live's side: config-variable-edit-definition (re-recorded from the
Assembly tab), shortcut-shift-slash (an 11-04 recorder that read no modal), appearance-face-row-remove (asked again);
sketch-dim-menu-unconfigure step 16 a toast's timeout (the runner doesn't wait live's seconds between steps).

psui 11-08 10:05: the Part Studio scenarios (area psui, 530 with a live recording) on my tree at 09:28 (main 065c55f7's
changes; vibe5, uip-psui.sh): **514/530 scenarios, 3040/3069 states** (11-08 01:08 on 11-07's binary: 493/530, 2994/3069).
Since, config-depth-configure matches too (queued). Left, not ours: analysis-thickness ×3 (live's free account),
external-thread / sm-form (account memory), fillet-chip ×2 (live's "Unknown" start), part-menu-release (Release
paywall), feature-menu-suppress-unsuppress (live hides the sketch row after its server round trip),
feature-menu-edit / remove-expression step 7 and appearance-face-row-remove step 2 (live's timing, its recordings
disagree), sketch-row-copy-paste-onto-front (live's recorder's owner), dialog-number-rclick-menu (live runner),
mirror-face-type (a live DOM detail).

skasm 12-10 17:26: the replay walks the pointer in 10 px steps between button-up moves, as live's 12-08.10 recorder
did (A/B over every take, before/after on one binary). Flips to match, all sketch: sk550-trim-wide-drag, cp465p-as-is,
cp465p-hover-1500-900, cp465p-hover-963-300. No flips to fail (ec499-line s15 once, then 4 of 4 reruns match both ways).

## Parity index (qa, daily; docs/parity/INDEX.md, `tools/parity/index.py` over one suite run)

| date | green | index | part studio geometry | part studio + sketch interaction | assembly results | assembly interaction | drawing interaction | drawing export | data exchange | speed against Onshape | feature studio | variable studio | versions / history / release | documents / tabs / start / preferences |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-11-07 | 843a9357 (20:34 run) | 57.5 | 71.2 | 93.2 | 25.5 | 87.5 | 73.8 | 79.2 | 75.0 | 62.0 | 0.0 | 0.0 | 0.0 | 0.0 |
| 2026-11-08 | 3950e447 (00:34 run) | 61.6 | 77.5 | 93.6 | 53.4 | 87.8 | 75.1 | 83.3 | 75.0 | 61.3 | 0.0 | 0.0 | 0.0 | 0.0 |
| 2026-11-08 | 8f6f6fd2 (04:50 run) | 64.7 | 77.8 | 93.7 | 54.6 | 87.3 | 80.9 | 100.0 | 75.0 | 62.7 | 0.2 | 0.0 | 33.1 | 0.0 |
| 2026-11-08 | 0cb8ba5d (09:43 run) | 74.4 | 79.3 | 94.7 | 71.2 | 89.5 | 84.4 | 100.0 | 75.0 | 69.6 | 36.9 | 28.0 | 43.6 | 51.7 |
| 2026-11-08 | 4b09e98c (14:11 run) | 78.7 | 79.5 | 96.8 | 72.9 | 91.0 | 85.6 | 100.0 | 74.0 | 70.8 | 52.5 | 58.1 | 70.4 | 58.9 |
| 2026-11-08 | d6904caf (18:54 run) | 79.6 | 79.9 | 97.0 | 73.1 | 90.7 | 85.8 | 100.0 | 77.1 | 63.5 | 64.4 | 65.7 | 73.2 | 65.1 |
| 2026-11-09 | 19036006 (23:24 run) | 81.8 | 79.9 | 97.5 | 72.9 | 91.1 | 85.2 | 100.0 | 77.1 | 58.4 | 91.9 | 95.3 | 76.4 | 67.5 |
| 2026-11-09 | 35fd1ddf (04:00 run; speed by feature time, loaded vibe2) | 87.0 | 80.2 | 97.6 | 73.0 | 91.6 | 85.7 | 100.0 | 88.5 | 83.1 | 91.9 | 96.4 | 94.8 | 82.4 |
| 2026-11-09 | 72e620b0 (08:00 run; loaded vibe2) | 87.6 | 80.3 | 98.0 | 72.9 | 97.1 | 86.0 | 100.0 | 90.6 | 78.0 | 92.9 | 98.8 | 95.0 | 88.7 |
| 2026-11-09 | 4e549553 (12:21 run; vibe2 with the T2 hang) | 88.7 | 83.1 | 98.1 | 72.9 | 99.2 | 89.0 | 100.0 | 91.7 | 79.1 | 92.5 | 98.5 | 93.9 | 88.8 |
| 2026-11-09 | 4e549553 (the model suite alone on vibe2 from load 1.0, 16:26–16:57; speed by feature time; the other areas from the 12:21 run) | 88.7 | 83.1 | 98.1 | 72.9 | 99.2 | 89.0 | 100.0 | 91.7 | 79.4 | 92.5 | 98.5 | 93.3 | 88.8 |
| 2026-11-10 | 4f5863a2 = v0.4.41 (07:02 run; models / assemblies / exchange on vibe3 from load 0.7, vibe2 retired; speed by feature time on vibe3) | 90.4 | 86.2 | 98.1 | 72.8 | 97.2 | 90.4 | 100.0 | 91.7 | 84.3 | 92.5 | 98.5 | 93.5 | 95.4 |
| 2026-11-10 | e3a19f63 (15:02 run; its vibe3 stage redone 16:43–19:23 after a link failure, models from load 3.3 beside other agents' jobs, ~7 % slower than 10:59) | 90.5 | 86.3 | 98.1 | 72.8 | 97.9 | 94.4 | 100.0 | 92.7 | 81.9 | 92.5 | 98.5 | 93.9 | 95.7 |
| 2026-11-10 | e3a19f63 (15:02 run; speed re-measured on vibe5's EPYC under load, 1-min load 4.1–11.8, median 9.8 per document, debug build as the suite; the other areas from the 15:02 run) | 91.4 | 86.3 | 98.1 | 72.8 | 95.7 | 94.4 | 100.0 | 92.7 | 90.2 | 96.6 | 98.5 | 93.9 | 95.7 |
| 2026-11-11 | e3a19f63 (15:02 run; speed in the lead's clean vibe5 window 02:01–02:08, load 1.0–2.6 per document, debug as the suite; release 91.6 %; the other areas from the 15:02 run) | 91.4 | 86.3 | 97.8 | 72.8 | 95.7 | 94.4 | 100.0 | 92.7 | 91.3 | 96.6 | 98.5 | 93.9 | 95.7 |
| 2026-11-11 | 6364f3c4 (00:54 run: models on vibe5, assemblies / exchange on vibe4; speed from the clean 02:00 vibe5 window on the same green, load 1.0–2.6; the run's own speed, vibe5 at load up to 18.9 after the window, 88.3 %) | 91.7 | 86.6 | 98.1 | 72.8 | 96.0 | 94.4 | 100.0 | 92.7 | 91.7 | 96.8 | 97.7 | 94.7 | 96.2 |
| 2026-11-11 | 96359491 (07:57 run: interaction on vibe5, 6 shards; models on vibe5; assemblies / exchange redone on vibe5 (vibe4 at load 40, then a SIGTERM after 17 of 24: the 7 left run again and merged); speed under vibe5 load 9.5–24.7, median 14.7: the clean figure comes from the 02:00 window) | 91.2 | 86.7 | 98.1 | 73.1 | 96.1 | 93.6 | 100.0 | 92.7 | 87.7 | 96.7 | 97.7 | 94.5 | 95.0 |
| 2026-11-12 | e3552a6d (19:57 run; speed from the 02:00 vibe5 window, load 2–8, median 5.7: someone's build ran there; vs 96359491b: assembly results 73.1 -> 84.6 % (dx's suite placing subassembly instances and configurations, 1266 -> 1465 occurrences), speed 87.7 -> 91.8 %, geometry 86.7 -> 87.2 %, versions / documents / drawing interaction up) | 93.0 | 87.2 | 98.1 | 84.6 | 96.6 | 95.1 | 100.0 | 92.7 | 91.8 | 97.1 | 97.9 | 96.8 | 96.6 |
| 2026-11-13 | 91a90caf (**speed on vibe7 from here: a new baseline**, the 02:00 window, load 0.9–1.9; models and speed from it, debug as the suite; the other areas from the 11-12 15:57 run, 52121e8b. Side by side in the same window: v0.4.46 (e06b09c83) 93.7, speed 91.2 % (77 of 97), geometry 89.5; release builds: head 92.0 %, v0.4.46 91.7 %, 81 of 97 each) | 93.8 | 90.0 | 96.4 | 85.8 | 96.8 | 95.1 | 100.0 | 92.7 | 91.4 | 97.8 | 99.2 | 98.2 | 98.4 |
| 2026-11-20 | f689de1bb65a3ed2a2e8f9eacebb61bface4f9a4 (13:35 run; models release on vibex7, 99/157 documents on live's new index (was 96/126): geometry 84.9 -> 72.6 is coverage (1516/2087 features), not regressions; scenarios from 1120-0407, assemblies / exchange / export from 1119-1302) | 87.9 | 72.6 | 97.6 | 74.2 | 97.7 | 96.1 | 97.6 | 90.0 | 81.7 | 100.0 | 100.0 | 99.9 | 99.9 |
| 2026-11-21 | 8feaade1 (09:35 run; models 108/174 documents; 1120-2308-8feaade1) | 90.6 | 75.3 | 97.7 | 97.6 | 98.0 | 94.7 | 100.0 | 97.7 | 79.6 | 100.0 | 100.0 | 100.0 | 98.6 |
| 2026-11-22 | 17157c2f (16:23 run; models 130/188 documents; 1122-0657-17157c2f) | 89.5 | 75.3 | 96.6 | 96.4 | 97.3 | 93.0 | 96.4 | 96.9 | 86.1 | 77.3 | 98.6 | 100.0 | 99.7 |
| 2026-11-23 | b37201ea (06:56 run; models 131/188 documents; 1122-1947-b37201ea) | 90.0 | 75.7 | 96.8 | 89.2 | 97.6 | 94.9 | 100.0 | 96.4 | 80.7 | 100.0 | 100.0 | 100.0 | 99.9 |
| 2026-11-24 | b8b27ec6 (00:22 run; models 131/188 documents; 1123-2005-b8b27ec6) | 90.4 | 78.5 | 96.8 | 88.9 | 98.5 | 87.9 | 97.6 | 91.0 | 84.3 | 100.0 | 100.0 | 99.7 | 99.9 |
| 2026-11-25 | b93ec1e8 (08:03 run; models 131/188 documents; 1124-2341-b93ec1e8) | 90.1 | 78.5 | 96.8 | 88.9 | 98.2 | 87.9 | 97.6 | 91.0 | 81.7 | 100.0 | 100.0 | 100.0 | 99.9 |
| 2026-11-26 | 111a6633 (20:43 run on live's refilled corpus; models 131/189 documents; 1126-1417-111a6633; speed LOADED (peak 19)) | 91.0 | 80.4 | 95.8 | 89.7 | 98.0 | 87.9 | 97.6 | 92.3 | 86.0 | 100.0 | 100.0 | 100.0 | 99.9 |
| 2026-11-27 | 70ab1b23 (17:47 run; models 135/189 documents; 1127-1056-70ab1b23) | 78.9 | 82.0 | 94.8 | 0.0 | 90.2 | 96.2 | 97.6 | 0.0 | 81.4 | 100.0 | 100.0 | 100.0 | 99.9 |
| 2026-11-28 | 8c1284bc (04:10 run; models 138/189 documents; 1127-1747-8c1284bc) | 92.2 | 82.5 | 93.4 | 98.2 | 96.5 | 92.2 | 97.6 | 99.2 | 85.0 | 100.0 | 100.0 | 100.0 | 99.9 |
| 2026-11-29 | 8bb81f86 (09:50 run; models 138/189 documents; 1128-2322-8bb81f86) | 77.1 | 83.7 | 85.8 | 0.0 | 84.1 | 93.0 | 97.6 | 0.0 | 84.6 | 100.0 | 79.7 | 100.0 | 99.9 |
| 2026-12-01 | 781893ec (16:48 run; models 138/189 documents; 1130-1154-781893ec) | 90.6 | 84.5 | 85.7 | 96.4 | 94.4 | 93.0 | 97.6 | 99.2 | 81.1 | 100.0 | 90.2 | 100.0 | 99.9 |
| 2026-12-02 | e7c0e9cb (15:13 run; models 141/189 documents; 1201-2246-e7c0e9cb) | 90.6 | 90.2 | 89.1 | 74.6 | 93.6 | 93.0 | 97.6 | 92.3 | 83.4 | 100.0 | 90.2 | 100.0 | 99.9 |
| 2026-12-04 | 9d4c75da (12:01 run; models 140/189 documents; 1203-1329-9d4c75da) | 55.1 | 0.0 | 92.4 | 74.5 | 93.6 | 93.0 | 0.0 | 87.7 | 0.0 | 100.0 | 90.2 | 100.0 | 99.9 |
| 2026-12-06 | 30e3d19d (18:29 run; models 140/189 documents; 1205-0608-30e3d19d) | 89.8 | 90.3 | 93.7 | 66.4 | 93.6 | 92.9 | 97.6 | 92.3 | 74.8 | 100.0 | 90.2 | 100.0 | 99.9 |
| 2026-12-08 | 0134dbe3 (04:27 run; models 153/189 documents; 1206-1829-0134dbe3) | 89.2 | 92.9 | 93.1 | 74.3 | 93.4 | 93.3 | 79.8 | 92.3 | 66.9 | 98.4 | 90.4 | 100.0 | 99.6 |

## Speed window (qa, 02:00–04:00 UTC; vibe7 from 2026-11-13, a new baseline; docs/parity/INDEX.md "Scoring changes")

### Nightly, vibex7 02:00 (qa-w7-nightly, every night; the newest release's Linux CLI)

Each night's row is added by the unit: model suite documents faster than live (median of 3 regen_ms against live's), the sum
of our medians (live 41.1 s), and the user documents' cold open (median of 3; the hats' Mac mini hat tab, the dock's 8 tabs), as
11-14's like-for-like run below. Load is vibex7's during the model timings.

**From 2026-12-22 the trend breaks (not a regression):** vibex9 is gone with the model suite's saved documents
(~/qa-parity/saved), so the model timings come from vibe2's copy of the compat corpus (~/qa/corpus). Rows from 12-22 on compare
with each other, not with the rows before.

| night (UTC) | release CLI | load | models faster than live, of 84 | sum of ours | hat8 cold | hat15 cold | hat15b cold | dock cold | dock reopen |
|---|---|---|---|---|---|---|---|---|---|
| 2026-11-14 | v0.4.48 | 2.3–3.4 | **52** | 54.7 s | 5.12 s | 5.17 s | 5.25 s | 17.73 s | 4.02 s |
| 2026-11-15 | – | – | not run (the one-night unit had ended) | | | | | | |
| 2026-11-16 | v0.4.53 | 4.5–8.3 (qa's GUI fuzz used ~2 of 8 cores alongside; paused in the window from 11-17) | **58** | 68.3 s | 6.26 s | 6.05 s | 5.97 s | 16.00 s | 4.61 s |
| 2026-11-17 | v0.4.55 | 0.5–0.5 | **1** | 0.0 s | 5.09 s | – | – | – | INVALID: CLI pair path unexpanded, 1 of 84 docs timed (fixed for 11-18) |
| 2026-11-18 | v0.4.57 (v0.4.56 alternating: 55.7 -> 54.8 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.4–3.5 | **60** | 54.8 s | 5.15 s | 5.16 s | 5.19 s | 7.51 s | 3.46 s |
| 2026-11-19 | v0.4.59 (v0.4.58 alternating: 56.9 -> 55.2 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.9–3.8 | **58** | 55.2 s | 5.66 s | 5.72 s | 5.74 s | 7.93 s | 3.61 s |
| 2026-11-20 | v0.4.61 (v0.4.60 alternating: 79.8 -> 77.4 s, 10 docs > 1.25x slower); live: 84 of 84 fresh-copy | 4.5–16.7 | **42** | 77.4 s | 12.87 s | 12.44 s | 10.67 s | 11.21 s | 1.84 s |
| 2026-11-21 | v0.4.63 (v0.4.62 alternating: 52.7 -> 53.8 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 3.1–14.2 | **56** | 53.8 s | 8.41 s | 5.45 s | 5.97 s | 9.85 s | 1.14 s |
| 2026-11-22 | v0.4.65 (v0.4.64 alternating: 49.9 -> 50.7 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 2.2–4.9 | **59** | 50.7 s | 4.88 s | 5.00 s | 5.01 s | 6.53 s | 0.62 s |
| 2026-11-23 | v0.4.67 (v0.4.66 alternating: 60.6 -> 62.1 s, 2 docs > 1.25x slower); live: 84 of 84 fresh-copy | 4.1–9.7 | **50** | 62.1 s | 10.34 s | 6.91 s | 6.64 s | 8.23 s | 0.86 s |
| 2026-11-24 | v0.4.67 (v0.4.66 alternating: 47.3 -> 48.0 s, 2 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.8–4.0 | **60** | 48.0 s | 4.75 s | 4.79 s | 4.82 s | 6.12 s | 0.59 s |
| 2026-11-25 | v0.4.68 (v0.4.67 alternating: 47.7 -> 48.0 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.9–4.8 | **60** | 48.0 s | 4.34 s | 4.34 s | 4.35 s | 6.02 s | 0.52 s |
| 2026-11-27 | v0.4.72 (v0.4.71 alternating: 47.7 -> 76.2 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.5–4.0 | **60** | 76.2 s | 4.28 s | 4.35 s | 4.33 s | 5.97 s | 0.60 s |
| 2026-11-28 | v0.4.73 (v0.4.72 alternating: 103.7 -> 75.4 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 8.5–16.4 | **44** | 75.4 s | 6.51 s | 5.87 s | 5.84 s | 8.43 s | 0.88 s |
| 2026-11-29 | v0.4.74 (v0.4.73 alternating: 79.1 -> 71.3 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 7.9–17.3 | **42** | 71.3 s | 5.85 s | 5.85 s | 5.92 s | 8.02 s | 0.79 s |
| 2026-11-30 | v0.4.76 (v0.4.75 alternating: 67.7 -> 65.8 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 4.6–17.2 | **48** | 65.8 s | 5.84 s | 5.86 s | 5.86 s | 8.08 s | 0.87 s |
| 2026-12-01 | v0.4.78 (v0.4.77 alternating: 74.5 -> 74.4 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 4.5–17.7 | **43** | 74.4 s | 6.14 s | 6.29 s | 6.21 s | 8.19 s | 0.90 s |
| 2026-12-02 | v0.4.80 (v0.4.79 alternating: 74.6 -> 77.7 s, 5 docs > 1.25x slower); live: 84 of 84 fresh-copy | 4.3–19.7 | **40** | 77.7 s | 5.91 s | 6.02 s | 6.06 s | 9.20 s | 1.02 s |
| 2026-12-03 | v0.4.82 (v0.4.81 alternating: 75.1 -> 75.7 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 5.7–10.7 | **44** | 75.7 s | 5.89 s | 5.99 s | 6.01 s | 8.20 s | 0.86 s |
| 2026-12-04 | v0.4.83 (v0.4.82 alternating: 54.8 -> 55.3 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.8–9.4 | **56** | 55.3 s | 4.58 s | 5.04 s | 8.29 s | 8.45 s | 0.73 s |
| 2026-12-07 | v0.4.88 on vibex8 (v0.4.87 alternating: 45.5 -> 41.7 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 2.6–5.0 | **62** | 41.7 s | 3.73 s | 3.74 s | 3.76 s | 5.16 s | 0.56 s |
| 2026-12-08 | v0.4.89 on vibex8 (v0.4.88 alternating: 54.3 -> 59.3 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 6.4–14.7 | **53** | 59.3 s | 4.79 s | 4.67 s | 4.86 s | 6.72 s | 0.79 s |
| 2026-12-09 | v0.4.91 on vibex8 (v0.4.90 alternating: 53.9 -> 54.0 s, 3 docs > 1.25x slower); live: 84 of 84 fresh-copy | 7.1–14.4 | **51** | 54.0 s | 5.57 s | 4.70 s | 4.63 s | 6.23 s | 0.75 s |
| 2026-12-11 | v0.4.93 on vibe2 (v0.4.92 alternating: 75.4 -> 77.2 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 17.0–32.7 | **44** | 77.2 s | 6.78 s | 6.79 s | 7.28 s | 9.38 s | 1.24 s |
| 2026-12-12 | v0.4.95 on vibe2 (v0.4.94 alternating: 88.1 -> 91.3 s, 5 docs > 1.25x slower); live: 84 of 84 fresh-copy | 7.2–67.5 | **27** | 91.3 s | 6.19 s | 6.05 s | 6.76 s | 9.26 s | 0.87 s |
| 2026-12-13 | v0.4.97 on vibe2 (v0.4.96 alternating: 89.1 -> 90.1 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 6.8–36.2 | **36** | 90.1 s | 6.98 s | 6.85 s | 6.90 s | 10.53 s | 0.89 s |
| 2026-12-14 | v0.4.98 on vibe2 (v0.4.97 alternating: 74.2 -> 76.4 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.8–53.6 | **40** | 76.4 s | 8.40 s | 8.64 s | 8.66 s | 8.03 s | 0.70 s |
| 2026-12-15 | v0.4.99 on vibe2 (v0.4.98 alternating: 82.7 -> 79.6 s, 2 docs > 1.25x slower); live: 84 of 84 fresh-copy | 8.6–60.0 | **37** | 79.6 s | 10.32 s | 10.14 s | 10.26 s | 9.43 s | 0.81 s |
| 2026-12-16 | v0.4.101 on vibe2 (v0.4.100 alternating: 84.9 -> 84.1 s, 2 docs > 1.25x slower); live: 84 of 84 fresh-copy | 12.4–66.9 | **27** | 84.1 s | 6.12 s | 6.23 s | 6.25 s | 9.85 s | 1.19 s |
| 2026-12-18 | v0.4.102 on vibe2 (v0.4.101 alternating: 70.8 -> 65.9 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 3.0–17.0 | **44** | 65.9 s | 6.20 s | 6.28 s | 6.31 s | 9.03 s | 0.70 s |
| 2026-12-19 | v0.4.104 on vibe2 (v0.4.103 alternating: 79.1 -> 75.4 s, 4 docs > 1.25x slower); live: 84 of 84 fresh-copy | 15.7–83.8 | **27** | 75.4 s | 6.79 s | 8.09 s | 7.69 s | 9.61 s | 0.83 s |
| 2026-12-20 | v0.4.104 on vibe2 (v0.4.103 alternating: 67.5 -> 64.6 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.3–5.9 | **45** | 64.6 s | 5.85 s | 5.82 s | 6.01 s | 9.09 s | 0.68 s |
| 2026-12-21 | v0.4.105 on vibe2 (v0.4.104 alternating: 71.6 -> 69.7 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 4.0–62.8 | **34** | 69.7 s | 6.15 s | 6.14 s | 6.53 s | 9.36 s | 0.77 s |
| 2026-12-22 | v0.4.107 on vibe2 (v0.4.106 alternating: 73.2 -> 73.7 s, 0 docs > 1.25x slower); live: 84 of 84 fresh-copy | 28.0–68.8 | **33** | 73.7 s | 6.73 s | 7.23 s | 7.38 s | 10.82 s | 1.20 s |
| 2026-12-24 | v0.4.111 on vibe2 (v0.4.110 alternating: 68.9 -> 67.9 s, 1 docs > 1.25x slower); live: 84 of 84 fresh-copy | 1.8–9.7 | **43** | 67.9 s | 5.91 s | 6.41 s | 6.41 s | 9.36 s | 0.74 s |
| 2026-12-26 | – | – | not run (stopped before its start: the land queue needed vibe2 for the 05:00 release's fixes) | | | | | | |

2026-11-13, vibe7 load 0.1–1.9, nothing else running; v0.4.46 (e06b09c83) and main's head (91a90caf) built there, run back to back.

| user document, tab | cold open v0.4.46 | cold open head | reopen v0.4.46 | reopen head |
|---|---|---|---|---|
| hat8, Mac mini hat (137 features) | 4.49 s | 4.45 s | 0.27 s | 0.28 s |
| hat8, Mac-mini-2024 | 0.46 s | 0.46 s | 0.23 s | 0.22 s |
| hat15, Mac mini hat (140 features) | 4.42 s | 4.44 s | 0.27 s | 0.28 s |
| hat15, Mac-mini-2024 | 0.47 s | 0.46 s | 0.23 s | 0.24 s |

Medians of 3, each a CLI `feature list` of the tab on a fresh copy; cold: an empty result store, reopen: the same store.

| model suite, documents faster than live (our regeneration vs live's) | v0.4.46 | head |
|---|---|---|
| debug (the suite's build) | 64 / 84 | 65 / 84 |
| release | 68 / 84 | 68 / 84 |

| furthest behind live (head, debug) | head | live | head / live | v0.4.46 |
|---|---|---|---|---|
| c2-impeller-loft | 12750 ms | 2773 ms | 4.6 | 13357 ms |
| c2-rings-loft | 2934 ms | 1557 ms | 1.9 | 3608 ms |
| c2-hunting-knife | 1189 ms | 408 ms | 2.9 | 1212 ms |
| cf-part-draft | 1848 ms | 1241 ms | 1.5 | 1849 ms |
| cf-snap-hook | 755 ms | 274 ms | 2.8 | 781 ms |
| cf-surface-pattern | 4656 ms | 4178 ms | 1.1 | 4526 ms |
| c2-sm-louver | 5327 ms | 4987 ms | 1.1 | 5270 ms |
| c2-variable-fillet-faceblend | 390 ms | 58 ms | 6.7 | 384 ms |
| c2-valve-config | 479 ms | 175 ms | 2.7 | 478 ms |
| c2-sm-corner-break | 2261 ms | 1972 ms | 1.1 | 2352 ms |

### The Mac, v0.4.116 (qa 2026-12-26 08:43)
As v0.4.107's run below: the released macOS arm64 CLI on ymini, 6 threads, `feature list` on a fresh copy, median of 3, alone under the timing lock.
Other work loaded the Mac more this time (load 5.5 to 7.2, that run 2.5 to 3.0), so the two sums aren't a trend.
cf-wiring is in this time (6.3 ms, live 12): its features are in its second Part Studio, and the script had read only the first, which is empty.

| | v0.4.116 | live |
|---|---|---|
| documents faster than live, of 84 | **77** | – |
| sum of the 84 | **20.6 s** | 36.8 s |
| ours / live per document, median | 0.31 | – |
| c2-impeller-loft | 7.03 s | 2.57 s |
| c2-hunting-knife | 0.82 s | 0.61 s |
| c2-helical-sweep | 87 ms | 40 ms |
| motor-mount-jack (level) | 72 ms | 55 ms |

### The Mac, v0.4.107 (qa 2026-12-22 05:14)
v0.4.107's released macOS arm64 CLI on ymini (Mac18,5, 12 cores), **6 threads** (the build slot's cap), nice 15, alone under the Mac's timing lock, load 2.5-3.0.
The model suite's saved documents (qa's copies of 12-16), `feature list` on a fresh copy each time, median of 3 runs' regen_ms against live's.
cf-wiring is left out (its default tab has no features).

| | v0.4.107 | live |
|---|---|---|
| documents faster than live, of 83 | **79** | – |
| sum of the 83 | **17.9 s** | 36.8 s |
| ours / live per document, median | 0.29 | – |
| c2-impeller-loft | 5.58 s | 2.57 s |
| c2-hunting-knife | 0.74 s | 0.61 s |
| c2-helical-sweep | 66 ms | 40 ms |
| motor-mount-jack (level) | 55 ms | 55 ms |

Not a trend against the 11-13 table below: that run had all 12 threads, and live's total was another (41.1 s for its 84).

### The Mac (the user's Mac mini: Apple M6, 12 cores, 16 GB; 2026-11-13 07:22, v0.4.48's macOS arm64 CLI)

The released CLI (SHA256SUMS verified), one process per call, everything in ~/noshape-host/qa (private copies deleted after).
vibe7 is the 02:00 window's baseline (main 91a90caf, the suite's own builds; hat15b and the dock not timed there). Mac load
1.5–2.4 for the hats, 4.7–5.7 for the dock (re-timed after Spotlight was kept off the folder), 6–10 during the model timings
(the CLI's own threads, 12 cores).

| user document (median of 3) | Mac cold | Mac reopen | vibe7 cold | vibe7 reopen |
|---|---|---|---|---|
| hat8, Mac mini hat | 2.37 s | 0.11 s | 4.45 s | 0.28 s |
| hat15, Mac mini hat | 2.42 s | 0.11 s | 4.44 s | 0.28 s |
| hat15b, Mac mini hat | 2.44 s | 0.13 s | – | – |
| the dock, all 8 Part Studios | 7.85 s | 1.08 s | – | – |

| model suite, documents faster than live | Mac (v0.4.48 CLI) | vibe7 release | vibe7 debug |
|---|---|---|---|
| of 84 | **73** | 68 | 65 |
| sum of our regenerations (live 41.1 s) | 25.2 s | 45.7 s | – |

Mac / vibe7 per document: median 0.57. Faster than live on the Mac but not on vibe7: bracket03-mattie, c2-housing-draft,
c2-rings-loft, c2-sm-corner-break, cf-part-draft; none the other way.

| furthest behind live on the Mac | Mac | live | Mac / live | vibe7 release |
|---|---|---|---|---|
| c2-impeller-loft | 6498 ms | 2773 ms | 2.3 | 12689 ms |
| c2-hunting-knife | 628 ms | 408 ms | 1.5 | 1166 ms |
| c2-variable-fillet-faceblend | 226 ms | 58 ms | 3.9 | 384 ms |
| c2-valve-config | 301 ms | 175 ms | 1.7 | 441 ms |
| c2-helical-sweep | 110 ms | 40 ms | 2.8 | 121 ms |
| cf-snap-hook | 328 ms | 274 ms | 1.2 | 725 ms |
| c2-tpd-fillet-variable | 86 ms | 44 ms | 1.9 | 122 ms |
| learning-center-michael | 113 ms | 96 ms | 1.2 | 203 ms |
| cf-lighten | 129 ms | 114 ms | 1.1 | 229 ms |
| c2-bottle-split | 49 ms | 40 ms | 1.2 | 92 ms |

Like for like (lead 11-13): the same v0.4.48 CLI (Linux build) and the same scripts on vibe7 (8 cores), 11-14 02:01–02:11, nothing
else running (load 0.5–3.1 for the opens, 2.3–3.4 for the models: the CLI's own threads). An earlier run under load 7–24 (11-13
07:24) is dropped.

| v0.4.48 CLI, median of 3 | Mac cold | vibe7 cold | Mac reopen | vibe7 reopen |
|---|---|---|---|---|
| hat8, Mac mini hat | 2.37 s | 5.12 s | 0.11 s | 0.31 s |
| hat15, Mac mini hat | 2.42 s | 5.17 s | 0.11 s | 0.31 s |
| hat15b, Mac mini hat | 2.44 s | 5.25 s | 0.13 s | 0.31 s |
| the dock, all 8 Part Studios | 7.85 s | 17.72 s | 1.08 s | 4.02 s |

| model suite, v0.4.48 CLI | Mac | vibe7 |
|---|---|---|
| documents faster than live, of 84 | **73** | 52 |
| sum of our regenerations (live 41.1 s) | 25.2 s | 54.7 s |

Mac / vibe7 per document: median 0.43. The ten furthest behind live on the Mac, vibe7's time: impeller 14783 ms, knife 1425,
faceblend 454, valve 685, helical sweep 148, snap hook 820, tpd fillet 168, michael 267, lighten 317, bottle split 129.

### Interaction latency (qa 2026-11-14 05:30; live/feel/latency.json "calibrated_2026-11-14T03:40Z")

Ours: v0.4.49's Linux app. (a) On live2's host and harness (16-vCPU Xeon VM, Xvfb, software rendering: llvmpipe for ours,
SwiftShader for Chrome; xdotool, x11grab 60 fps), each trial's xmessage calibration move subtracted, as live2's re-run.
(b) The app's own input -> first presented frame (`NOSHAPE_FRAME_LOG`), vibe7, load 9-13, release build of the same code. Median
of 5 after a warm-up; block 40x30x10, Extrude 1 10 -> 15 mm. Ours (a)'s calibration drifted within trials (0.3-1.2 s), so
(a) is ± ~100 ms. Toolbar items' settle includes the tooltip (pointer left on the icon), so only their first change counts.

| item | Onshape, calibrated (ms) | ours (a) screen, calibrated | ours (b) input -> first frame / settled |
|---|---|---|---|
| tool click -> dialog: Extrude / Fillet / Sketch | 950 / 1083 / 933 (Extrude in-page 317) | 139 / 108 / – | 43 / 81 / – |
| sketch enter / exit | 884 / 1133 | 138 / 149 | 77 / 80 |
| ✓ -> model, first / settled | 650 / 933 | 371 | 60 / 180 |
| undo -> model | 850 | 272 | 99 / 240 |
| right-click -> menu | 184 | 194 | 81 |
| hover -> face highlight | 600 | 514 | 214 / 392 |
| view cube Top / Front, settled | 1500 / 1600 | 960 / 1094 | 1189 / 1202 |
| tab switch settled: Drawing->PS / PS->Asm / Asm->Drawing | 2975 / 1691 / 2450 | – | – |
| configuration Small -> Large | 2650 (regenerates) | – | – |
| document open (a click on the name in the documents page): toolbar / interactive | 3.8 s / 15.4 s (in-page; live2's lane document) | block 0.53 / 1.9 s, c2-valve-config 0.47 / 2.1 s, c2-impeller-loft 0.60 / 2.2 s (warm: the result store kept from the warm-up open) | – |

Ours opens a document in a new window (Onshape: the same tab). Not timed yet: tabs and configuration (armed for the 02:00 vibe7
window), and the Mac (NOSHAPE_FRAME_LOG through the app's UI-script runner, no
OS input permission needed; waits for a release with the frame log, v0.4.50 if it lands before the cut).

### Per-edit timing vs live (qa 2026-12-15 05:41; live2 (gg) seeds ev1214-timing-*; v0.4.99's Linux app, vibex9 load ~40)

Ours preview / accept against live's, per edit, on phone-stand (2 runs), flange, enclosure and bracket (1 run): 45 edits, ours
faster on all 45. Faster, under 2x (not a P0: a speed P0 is ours slower than live by >=100 ms and >=2x): flange fil-1 preview
592 vs 1092 ms, enclosure ext-1 accept 616 vs 820, enclosure ext-3 preview 424 vs 814, bracket leg-1 accept 504 vs 881.

## Own Boolean's share (bool, daily; `tools/bool-share.sh`)

Of the recorded Booleans (each distinct call once), the share noshape's own Boolean takes instead of OCCT, by count and
by the OCCT time those calls cost (OCCT run on vibe4, each once). Parity: the 56 parity documents' 594 Booleans
(recorded 11-05 17:25 from `parity_models` on main, vibe4 ~/agents/bool-corpora/parity56). All: those and bool-corpus,
corpus5, the shell recordings (shfall, sh-new2, shv, shell6) and the knurl sweep (7 cases, 360 s of OCCT's 790 s).

| date | main | parity: count | parity: OCCT time | all: count | all: OCCT time | all but knurls: OCCT time |
|---|---|---|---|---|---|---|
| 2026-11-05 | 38f9abc52 (17:29) | 318/594 (53.5 %) | 43.3/73.0 s (59.4 %) | 1855/2498 (74.3 %) | 495/790 s (62.7 %) | 135/430 s (31.3 %; shfall's 191 Shell fuses, 266 s, 4 % taken) |
| 2026-11-06 | 6d2434999 (00:42) | 350/594 (58.9 %) | 78.2/102.4 s (76.4 %) | 1887/2498 (75.5 %) | 520/824 s (63.1 %) | 186/490 s (38.0 %; shfall 46/191, 12 of 277 s) |
| 2026-11-06 | 628204762 (18:22) | 350/594 (58.9 %) | 60.9/80.1 s (76.0 %) | 1893/2498 (75.8 %) | 532/790 s (67.4 %) | 143/401 s (35.7 %; shfall 51/191, 10 of 240 s; vibe4 loaded, OCCT's times ±20 %: the counts are the measure) |
| 2026-11-06 | dx 21:39 on 8a073492 (exchange suite, 12 documents: ours imports live's STEP / Parasolid / IGES / STL 40/48 (34 at 20:20), live imports ours 23/48 (the five multi-part x_t re-import asked, P0 fix 9b48a753), ours reads ours back 44/48; fixed: multi-part Parasolid attribute chains, STL / OBJ / 3MF a part per mesh with hollows, IGES revolved faces as tori, seam-split B-spline copies one edge (motor-mount STEP); drawings: batch 3 30/35 scenarios, coverage tools 42/58, menu items 14/119, shortcuts 10/14, sheets 10/13 with batches 4-5 (22 scenarios) queued for live) | – | – | – | exchange: IGES edges / vertices of merged periodic faces (pulley 8/0, live's IGES 10/4), the o-ring's B-spline torus quarters (live 1 face), hose STEP 12/12/0 (live's STEP import 12/16/8, its model 12/12/0), cf-spur-gear STEP / IGES volume within the files' precision; drawings: export formats (re-record), hole callout and note selection (asked) |
| 2026-11-29 | d695ac4a31 (10:27) | 514/594 (86.5 %) | 41.2/53.3 s (77.4 %) | 2184/2400 (91.0 %) | 492/560 s (87.8 %) | 120/188 s (63.6 %; shfall 60/93, 6.5 of 48.4 s, its largest decline "a piece's point on another solid's face" 4 calls, 17.4 s; parity's largest: 30 "short section from a corner", 10.5 s; corpus5's 17 Shell slabs of 50 µm tolerance, 10.4 s; OCCT run on vibex9) |
| 2026-12-10 | 890fd717d1 (01:23 + the slot change; one-off run, the lead's) | 2204/2398 (91.9 %; parity56 re-recorded) | 250.9/282.4 s (88.8 %) | 4519/4915 (91.9 %) | 695.5/809.0 s (86.0 %) | 551.5/664.9 s (82.9 %); "all" has no k25 corpora; parity's largest decline 30 "a short section from a corner" (13.8 s), shfall 64/93, 16.0 of 68.3 s ("a piece's point on another solid's face" 4 calls, 28.3 s) |

## Assemblies (asm, daily; T2 `parity_assemblies` over /root/parity/models/asm-*, docs/PARITY-SUITES.md §4)

Per assembly: rebuilt through crates/ops, each occurrence placed where live has it and held while its mates are added,
then freed: matched when ours places it within 1e-6 m / 1e-6 of live's and our mates don't move it; each mate's status
as live's; the BOM rows (once live's corpus has bom.json). `cargo test -p noshape-ops --test all
parity::parity_assemblies -- --ignored --nocapture` (NOSHAPE_PARITY_ASSEMBLIES for another folder).

| date | main | assemblies as live | occurrences | mates | BOM rows | biggest causes (tickets) |
|---|---|---|---|---|---|---|
| 2026-11-06 | 0dfa4c2da (23:54) | 3/3 | 8/8 | 5/5 | – | only live's 3 small built cases so far; the public corpus (15–20 assemblies) asked of live |
| 2026-11-07 | 2cbc4192e (08:00) | 4/24 | 181/1731 | 19/23 | – | live's corpus is in (24); 9 big public ones lose their Part Studios' features in translation (no mates rebuilt, "0/0 mates"): the translator's gaps, next; the suite now names parts from the assembly when live sent `.mass.json` only (it skipped every such studio before) |
| 2026-11-07 | d987386b5 (08:45) | 4/24 | 530/1731 | 51/58 | – | live's part names map to ours (by name, only part, or `.mass.json` volume band): scissor-lift 167/242, pattern-std 76/162, isaac-ball 71/121; what's left is Part Studio translation (variables, patterns, external references: dx's translator) and xdev-subs' subassemblies (4/286) |
| 2026-11-07 | 0adb0644d + translator batch (11:08) | 4/24 | 600/1731 | 56/81 | – | asm's translator fixes without live geometry (standard-content configurations, part ids by creation order, id-only regions by `.mass.json` volume or the outer region, merge scopes by part count, revolve axes on the profile's side): robot-relations 9 → 66, config-assembly 1 → 16, gearbox-std 23/23, scissor-lift 140/242 (a studio with one part no longer takes every instance by luck); Part Studio suite unchanged (59/88, 638/936). Left: blob imports, id-only face/edge queries (~900), variables, studios live didn't fetch (REQUESTS) |
| 2026-11-07 | 9d727b993 + asm batch (20:08) | 20 of 24 measured | 827/1291 on those 20 (was 546) | 90/182 (was 43/64) | – | live2's per-studio geometry (`.live.jsonl`) as the translator's refs, imported files, parts by their creation counter, an open composite's mesh kept (robot-relations hung on it): infento-subs 18 → 97/167, pattern-std 76 → 116/162, bjr-config 49 → 102/137, scissor-lift 140 → 186/242, corexy 2 → 24/62; down: hand-drill-pinslot 18 → 12/41, isaac-ball 73 → 71/121. suspension ran 35 min without finishing (stopped; tvc-mount, welding-config and xdev-subs not measured). Part Studio suite: no document worse (61/88, 648/947) |
| 2026-11-08 | 9c4d84710 + asm batch (05:19) | 23 of 24 measured | 913/1701 (on the 20 measured before: 856/1291, was 827) | 107/286 (95/256 on those 20, was 90) | – | one assembly evaluator per document (a studio regenerated once for all assembly tabs), parts' volume bands from live's per-feature lines: infento-subs 97 → 109/167, robot-relations 88 → 100/139, config-assembly 18 → 20, isaac-ball 71 → 73, hand-drill-pinslot 12 → 13; first measured: tvc-mount 9/43, welding-config 41/81, xdev-subs 7/286; nothing worse. hand-drill / isaac-ball's earlier drop: studios translating more correctly (Delete part resolves) left studios whose extrudes pick sketch regions by id without a solid; live's per-studio captures have no SKETCH bodies (706 unmapped queries, REQUESTS 2267). suspension not measured (FACE-PATTERN-30-CUT-SLOW, core: one pattern takes ~20 min). Left by occurrences: pattern-std's Frames from another studio (FRAME-PROFILE-OTHER-STUDIO, 41), Feature Studios and import files not fetched (REQUESTS 2271). Then (corpus9, 5 documents): standard content live didn't fetch from our catalogue by part name and an Import of an assembly zip in its Part Studio: bjr-config 119, robot-relations 121, pinslot 25, corexy 26 (+46 → 959/1701); with suppressed subassemblies (left out of live's fetch) no longer blocking the others: xdev-subs 7 → 90/286, robot-relations 123 (mates 2/7) → 1044/1701. xdev-subs' rest: 34 vendor Parasolid files we refuse (XT-B3-BINARY-TRANSMIT, dx) |
| 2026-11-08 | 14444d4fd (07:50, full run, 101 min) | 23 of 24 measured | 1099/1701 (was 913) | 115/321 (was 107/286) | – | one full run on main with today's asm fixes and other areas': hand-drill-pinslot 13 → 27/41, robotic-arm 11 → 27/32, robot-relations 100 → 123, xdev-subs 7 → 90, bjr-config 102 → 118, pattern-std 116 → 130, keyboard-pattern 12 → 18, pinslot 19 → 25, rack-pinion 1 → 4; clamp-pattern's mates 6 → 5/23 (the only one down). Since (not in this run): Frames with another studio's profile (pattern-std 137 measured alone), dx's Parasolid B3 reader (xdev-subs' 34 vendor files). suspension not measured (core P0 FACE-PATTERN-30-CUT-SLOW) |
| 2026-11-08 | 1f2b7d0e9 (10:00, full run, 93 min) | 23 of 24 measured | 1216/1701 (was 1099) | 112/325 | – | dx's Parasolid reader for vendor parts (XT-B3-BINARY-TRANSMIT): xdev-subs 90 → 200/286; psui's Frames from another studio: pattern-std 130 → 137 (its 7 new frame-part Fastened mates don't resolve yet: 24/24 → 17/24). Since (not in this run): live's sketch bodies read (hand-drill-pinslot 27 → 38/41, isaac-ball 73 → 79/121 measured alone), and suspension measured for the first time with core's pattern fix: 25/30 occurrences, 2/5 mates, 35 s (it never finished before; its Knuckle 554 ms, live 214) |
| 2026-11-08 | 290f45193 + b142ef36 (17:40, full run, 109 min) | 23 of 24 measured | 1240/1701 (was 1216) | 155/345 (was 112/325) | – | live's sketch bodies read (2267): hand-drill-pinslot 27 → 38, isaac-ball 73 → 79, robot-relations 123 → 139/139, scissor-lift 187 → 192; an assembly regenerates studios with their sources (Frame profiles, custom features, Derived) and parts map by volume first: clamp-pattern mates 5 → 11/23, infento-subs 22/128 → 35/105, pattern-std 17 → 24/24. Down: infento-subs 111 → 103 and pattern-std 137 → 130 occurrences (the mates now resolving move parts off live's place: connectors ~1e-4 rad off), config-assembly 20 → 19. Unmatched mates by cause: 516 not translated (227 connector origins on an edge we don't have, 57 on a face), 96 overdefined, 78 connectors not resolved, 15 inconsistent |
