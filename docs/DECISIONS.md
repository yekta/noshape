# Decisions

Standing rulings by the lead. Every agent reads this file at the start of a session and after a compaction. One line
each: date, ruling, reason. Newest at the bottom of its section. A ruling here wins over older notes in a handoff.

## Parity
- 11-03 Parity is measured by the model, interaction and exchange suites (docs/PARITY-SUITES.md, SCORE.md), not the checklists.
- 11-07 Onshape's look and behaviour, never its shortcomings: limits, caps, slowness, failures and lost input are not targets.
- 11-07 Live wins over OCCT: OCCT is only a proxy; a gate exception needs a live capture.
- 11-15 Don't copy a live failure: Sketch Mirror's first click lost after a box select, an unresolved mate connector left
  unresolved, a broken imported Feature Studio stopping the whole Part Studio. Mark such a take's step as a known live
  defect (with the repro), so it doesn't count against us.
- 11-15 Free (unsnapped) sketch clicks: measure readouts compare within ±1 px (one mmPerPixel at that zoom); snapped and
  typed values stay exact. Reason: live's sub-pixel camera puts its clicks up to ~0.5 mm off.
- 11-15 Drawing exports whose geometry comes from screen clicks compare within ±1 px (0.012 in at the take's zoom).
- 11-15 Sketch Offset takes model edges, as Onshape's does (10 OFFSET constraints in 4 documents depended on it).
- 11-15 Agent API Hole: a size the caller gives is never refused or replaced; one that differs from the Standard's table
  is kept and marked overridden ("Parameters have been overridden. Check input."), as live.

- 11-16 Drawing title block: each TITLE line is its own field, as live. A field's pick area covers its own text line and
  the line above (live's offset area), so live's clicks land and a click on the text itself is never lost.
- 11-16 Menu rows for left-out cloud features (Add comment, Share, …) are not drawn or reserved; a take step that differs
  only by such a row is marked a known difference (excluded feature).

- 11-16 Sketch fuzz (830 cases): live calling a line with redundant constraints fully defined (s8, s10, s11) is a live
  defect, not a target. Where free geometry settles after a drag (s1 …) is parked: listed as known, not counted, until a
  general rule for live's drag model is found (no per-case rules). The same holds for where under-defined geometry
  settles in a plain solve; a case live fails to solve at all is a live defect.

- 11-20 (lead) Drawing DXF/DWG exports, like STL (11-16): a row passes when each file's curves lie on the other's within
  0.010 in on paper, per layer, and the curve kinds match where they overlap (LINE / ARC / CIRCLE / SPLINE: a curve live
  writes as a SPLINE or ARC is never our run of LINEs). Entity counts per type are reported, not scored.
- 11-16 STL exports: compared by area, volume and chordal deviation within live's tolerances, not by exact triangle
  count. OCCT BRepMesh's minimum segments per arc / rows per cone (radijator +144/+150) are parked (P3), no OCCT patch.
  A row passes when every live vertex is within live's chord tolerance of ours and the mean deviation |ΔV|/area is
  ≤ 0.01 mm (a tenth of Medium's 0.12 mm chord), watertight.

- 11-18 Duplicate workspace names are allowed, as live. The store keys workspaces by id; ops take a workspace (`branch`)
  by id, or by name when it is unique; an ambiguous name is an error naming the parameter and listing the matching ids.
- 11-22 (lead) An STL (OBJ, 3MF) mesh that closes imports as the model's solids, even where live's import makes sheets
  of it (c2-bottle-split 148, c2-duct-multipart 9: live failing at the job; the 11-17 ruling stands). Live's split
  (each triangle once, joined only across edges two triangles use) applies only to what can't close. The exchange
  suite scores those rows against the model.

## Geometry and speed
- 11-07 Every crates/brep or Boolean change passes bool's gate: every corpus + parity56 at 0 OCCT differences.
- 11-14 A faster path lands only if results are identical end to end (topology and feature status in every suite
  document, the hats/dock userdocs, c2-sm-corner-break's 42 faces), not just within tolerance: a different but
  in-tolerance curve can change what later features build (bool2's marcher 11-14, bool's plane x B-spline 11-15).
- 11-15 A bool replay flag (1e-9 volume, history hash) from a more exact curve than OCCT's is accepted when the end-to-end
  check is identical (every suite document's topology and feature status, hats/dock SAME, corner-break 42 faces) and
  the volume is within live's band; any end-to-end difference parks it (rings-loft / knife Mirror 11-15).
- 11-19 (lead) A gate case with no live document may be an exception without a live capture only when OCCT
  contradicts itself on an exact symmetry (the same arguments rotated or mirrored) and ours gives both copies OCCT's
  other answer (bool2-exact shfall 5101adb8 = 6bb081c8 turned 90°: OCCT 1.93 mm³ off on one). Any other OCCT
  difference still needs live.
- 11-20 (lead) bool's shfall gate is the 103-case OCCT set re-recorded 11-19 at today's tolerances (vibex8
  bool-keep/shrec/rec1). The 11-02 set stays as shfall-1102, a report-only run: each brep land lists any new difference
  from its last run and does not block. Cases where OCCT disagrees with its own recording on every replay are dropped,
  each named with its reason in the corpus README.
- 11-16 A vertex live leaves splitting one edge into two pieces of the same curve (no new geometry; e.g. impeller f24's
  split 47 µm from a corner) is a known live difference when the faces match, the volume is within tolerance and no
  later feature references it. Record it with its measurements in the suite's known-differences table.
- 11-16 An edge that lies inside a face and bounds no face (an INTERNAL leftover, e.g. a hole's old seam) is never shown
  or counted: Parasolid keeps none (a2e4a2 live 32/72/40). A user-document count that drops only by such edges, with
  the same volume and faces, is a fix, not a regression (dock E2 Govde 3104/1760 → 3103/1759).
- 11-15 Edges live adds only inside a sub-micron near-tangent sliver (Parasolid's tolerance choices, e.g. impeller f15)
  are a known live difference when ours is the exact intersection and no later feature references them; chase
  them only if a later feature or a selection depends on them.
  11-17: hulls_apart's face / face margin may be 2 x the two faces' own tolerances (it stands for their face / face
  section only; edge / face and vertex / face checks keep their own): faces 21.6 um apart are not a tangent contact.
- 11-15 OCCT loops must poll the break hook and have a deterministic work bound (patch 0030); never a wall clock.
- 11-15 OCCT patches (0030, 0031, …) land when results are identical end to end, the patch is in patches/occt/ and builds
  with g++-13 and Apple clang; the owner stages built libs (x86-64 on vibe5, arm64 on the Mac) and the lead installs
  them on every host, with backups, before the land.
- 11-15 Draft 1 (1dc32b): OCCT patch + wedge fallback, not wedges-first.
- 11-15 Parsed-std disk cache parked: at most 2 ms gain for 15 MB and more code. Keep it simple.
- 11-16 Speed comparisons count only when both builds run in the same session, alternating, on an otherwise idle host
  (load recorded, near idle throughout; nothing else on it). Never compare runs from different sessions or nights.
  A/Bs on a loaded host are hints for where to look, never results. The nightly window runs the previous and the
  current release back to back.

## Process
- 11-14 Never ask the user anything; decisions go to the lead as "decision needed: …" and work continues.
- 11-14 After a report, go straight on to the next item; reports are 5 lines at most, details in the handoff.
- 11-15 Handoff = current state only (docs/handoff/<agent>.md, at most ~250 lines): in flight, queued to land, open
  questions, next items, how to run. Rewrite it, don't append. History goes to docs/handoff/archive/<agent>.md, which
  nobody reads by default. Update it whenever you land or report, so a compaction never loses anything.
- 11-15 Heavy runs (model/assembly/exchange suites, gates, parity pairs) on a vibe host go through `~/bin/slot` there,
  which takes the host's single suite lock and waits for free memory; never two at once on one host.
- 11-15 Build hosts: bool2 and bool build and gate on vibe5; the Mac's one slot is for crate tests and short builds, never
  a 45-min hold. Light checks (5 app runs, a quit check) don't take ~/bin/slot.
- 11-16 Gate builds (single-unit LTO, ~10 GB) also go through ~/bin/slot (SLOT_MIN_GB=12): earlyoom killed two on vibe5.
- 11-16 Ours-vs-live speed is judged on the Mac (user-class hardware), release build, quiet run, median of 3: the vibe hosts
  are shared build servers, so their absolute times are hints only. Ours-vs-ours A/Bs still follow the same-session rule.
- 11-16 Every ~/bin/slot job runs under `timeout` sized to its expected length (a model suite ≤2 h). A run stuck on one
  document (100 % CPU, no progress) is killed by its owner, the document skipped and its owner told: two runs held the
  vibe5 and vibe6 slots 1.5 h each on c2-config-parts-screws' Split hang.
- 11-16 Long runs (gates, suite pairs, A/Bs) read a snapshot of the corpus taken at their start (`cp -al ~/parity/models
  ~/tmp/<agent>/models-<run>`; the 10-min sync replaces files, so hard links keep the old data), never the live tree:
  bool's 02:05 refs update turned a clean gate FAIL.
- 11-15 No recurring "gate --main" runs: main's watcher and the land queue cover main.
- 11-11 Private user documents (hats, dock, anything in ~/lead-private): never in the repo, artifacts or logs; work only
  on mode-700 copies in ~/tmp/<agent> on the vibe host and delete them afterwards (CLI batches with mutating ops save).
- 11-15 Release cut: a user-document regression on the candidate is reverted on the release branch, never shipped.
- 11-17 A feature that used to fail must never start returning wrong geometry as Ok: an error is better than a silent
  wrong result (f197 Mirror 3 slivers, singularities' point loft). Before landing, compare every changed feature's
  volume / area against live, not only its status.
- 11-17 Suite pairs report every differing feature (NOSHAPE_PARITY_DIFFERING), not just each document's first
  difference: a later feature's broken reference (impeller Move face 2 after 64744410b) hides behind an earlier change.
- 11-17 Don't message paused (stopped) agents: a message wakes them and spends limits. Their P0s go to the lead.
- 11-17 An imported solid whose healed shell isn't closed comes in as sheet bodies, never as an invalid solid with open
  edges. A valid solid stays a solid even where live's import fails and makes sheets (robot-relations' STEP: live 6
  sheets, ours one valid solid; recorded as a live defect, references mapped by geometry). Splitting a valid solid into
  its disjoint pieces waits for live evidence.
- 11-17 Never wait for an idle host: an A/B on a busy host alternates A and B in one run (ABAB…, ≥5 rounds, medians).
  Absolute speed comes from the Mac or vibe7's 02:00–04:00 window. A run fifth in one host's slot queue moves to the
  least-loaded host.
- 11-17 (user) Interaction feel is P0: hover, select, pick priority and sketch interactions (constraints, inference,
  drag, dimensions) as live, within a frame, ahead of geometry tails. In sketch mode the active sketch's entities win the
  hover over planes and faces. Every fix comes with an interaction-feel scenario; a suite that passes while the user hits
  a broken hover is missing coverage, which is part of the bug. live2's lanes serve these captures first.
- 11-17 A Boolean's history may call a shared edge or vertex Modified (same place) where OCCT says Kept (OCCT's choice
  follows its rounding) when the model suite is identical end to end over every feature, hats/dock are SAME, the
  corpus replay differs only in those labels, and a T1 test shows references keep their names through it.
- 11-17 The Mac's one build slot is for speed numbers and Mac-only checks. When a job would queue behind another there,
  build and test on the least-loaded vibe host instead (`uptime` first). Never end a turn to wait for a slot.
- 11-17 (user) The build hosts the lead runs are named vibexN (vibex6, vibex7, vibex8 today); vibeN names are the user's
  own servers. vibe3, vibe4 and vibe5 are gone for good. Land queue: vibe2 (since 21:25). Main's watcher: vibex6. Private user
  documents: vibex7 ~/lead-private only.
- 11-17 21:00 (user) vibe2 (16 cores, 30 GB) is a build host like the others, though it is the user's own server (also
  running the user's Motile): everything of ours under user ngyekta's home and /opt/occt, never /root. 21:25 (user: use it
  as we want): it runs the land queue (land.sh's default); core and blend build on vibex7, bool2 on vibex6.
- 11-17 21:05 (lead) Never kill a process tree from a computed pid: a `kill_tree` on a parent that was pid 1 SIGTERMed
  every process on the agents' machine at 21:00:08 (4 agents, every unit, Chrome, Xvfb). Stop your own units with
  `systemctl stop <unit>`; kill only pids you started ($! or a pid file), after checking the pid is > 1, not an ancestor
  of your shell, and its command line is yours.
- 11-17 A gate or suite pair compares each changed feature's solid validity (BRepCheck) too, not only counts, status,
  volume and area: a feature valid on main and invalid on the branch is a difference, and an invalid solid never lands
  (blend's tighten_tolerances: Halter's input became a 36-face invalid solid while the shown counts looked SAME).
- 11-18 (lead) Help popover texts: our own wording, live's structure. The drawing toolbar's help popovers (and any
  longer help Onshape authors) keep live's title, numbered steps (same count and order), facts and UI names, written
  in our own words; never live's paragraphs copied verbatim (Onshape's authored content). Short UI labels and
  tooltips stay word for word, as parity requires.
- 11-18 (lead) A corpus document whose imported Feature Studio live won't serve (403, not public, no public copy) may
  keep that import as an empty module marked `"stub": true` with the reason, if no feature of the document uses
  anything from it (asm-bjr-config's "Packing"). If a feature uses it, the document leaves the suite with the reason
  recorded.
- 11-18 (user) Speed is judged at human scale, not in milliseconds. Noshape runs on all kinds of machines; the
  comparison with live is "not far behind", not a strict race. A difference counts only when it is >= 100 ms and >= 2x
  (against live or against main) on a whole user action: a click to its result, opening a tab, a document's rebuild.
  Per-feature or per-call millisecond ratios are not targets and are not reported as gaps. A speed regression (P0) is a
  user action or document rebuild >= 20 % and >= 100 ms slower, confirmed by an alternating A/B on one host (>= 5 runs
  each, medians). Single runs on a loaded host are not evidence.
- 11-18 (user) Our own Boolean lands on correctness: identical results on the gate corpora and the hats/dock (live wins
  over OCCT where they differ). Timing only blocks a land when a document rebuild is >= 20 % and >= 100 ms slower
  (A/B-confirmed); this replaces the 11-18 "no document > 5 % slower" rule. bool and bool2 work down the reasons ours
  declines a case to OCCT, ranked by how many recorded cases each reason blocks; their daily report is the share ours
  takes (count) and the number of differing cases.
- 11-19 (lead) "Ours" in that share is every case Noshape code builds instead of OCCT's Boolean: the general Boolean and
  the direct builds (on_face, through_holes, fuse_slabs), reported split by path, e.g. "ours 3121/3477 (general 3026,
  direct 95), OCCT 356, differing 6". "local" runs OCCT's Boolean on the reached faces, so it counts as OCCT. A change
  that only moves cases between our own paths isn't progress.
- 11-19 (lead) Build hosts by load, not by name: before a build or test run, read the 1-min load of vibex7, vibex8 and vibe2
  (`ssh <h> cut -d" " -f1 /proc/loadavg`) and use the lowest that has your worktree (or the Mac's free slot). Naming one host
  for everyone moved the pile-up (vibex7 26 / vibex8 4 at 05:00, then 7 / 34 at 05:30). Private documents stay on vibex7.
- 11-19 (lead) Shell: bool's gate includes the end-to-end Shell check (ours vs OCCT-only, 211 shells, history by geometry);
  no change may add a differing Shell. On Shell's slab path only, vertex-record-only history differences count as
  equivalent (Shell never reads them); everywhere else they count.
- 11-19 (lead) Where live builds a feature and ours errors, a result within 0.1 mm of live's that changes no other
  document lands (pipe Loft: 0.093 mm inside the span, boundaries exact); its parity row stays open for the rest. An
  honest error is not the goal when live succeeds.
- 11-19 (lead) A case where ours differs from OCCT is worse than one it declines: a rule that removes differing cases lands
  even when it also declines correct ones (bool's 50 µm slab rule: 5 differences gone, ~20 correct cases back to OCCT);
  the declined cases are listed in the handoff as the next ones to win back. History-only differences are fixed, not
  declined, where a fix shows 0 new differences on every corpus.
- 11-18 (lead) Hosts: psui builds off vibex6 (the watcher's host) to vibe2; the Mac takes two build slots (12 cores);
  at most one suite, gate or timing pair at a time on an 8-core host (via ~/bin/slot).
- 11-21 (lead) Exported files copy live's content, layers included (DXF/DWG spline polylines on layer 0 as live):
  a layer or entity choice is behaviour, not a shortcoming. Deviate only where live's file is broken (wrong geometry,
  unreadable).
- 11-21 (lead) No kernel limit may change a result with the machine: time limits become work-step counts (blend
  5942f962), the Boolean's memory limit is a flat 8 GB (3/4 of RAM below 11 GB; bool-mem).
- 11-21 (lead) Opening a heavy document shows a stored display result at once (the open target is ≤ 0.5 s): each Part
  Studio's tessellation and part list are saved in the .noshape, keyed by its feature list, configuration and app/kernel
  version; the real regeneration runs in the background and replaces it. A stale cache is never shown (dx).
- 11-21 (user) Hover and selection looks must match live in every combined state, not only one state at a time (the user
  found a midpoint hovered on a selected edge drawn as a cream dot with a black ring; live: a solid orange dot with a soft
  orange halo). P0: a matrix of target (vertex, midpoint, edge, face, plane, origin, mate connector, sketch entities,
  snap glyphs) × owner state (none, hovered, selected, selected + hovered, another selected, in a selection field) ×
  context (Part Studio, sketch, assembly); live captures each cell, psui matches it with a test per cell, qa scores it
  in the interaction feel suite and walks the app as a user.
- 11-21 (user) Use the user's Mac up to half of it: two build slots of 3 jobs at nice 19 (6 of 12 cores); anyone
  may use it (NOSHAPE_RB_HOST=mac) and waits for the slot. Default routing (tools/tiers/rb-hosts) is the vibe hosts;
  vibe2 (16 cores) takes 3 agent build slots of 4 jobs besides the land queue. Older Mac slot rulings are void.
- 11-22 (user: "use the mac properly, without overloading it") The Mac has ONE build slot of 4 jobs at nice 20 that only
  starts while the Mac is calm (1-min load < 6, >= 25 % memory free; env.sh waits otherwise); rb.sh caps transfers to it at
  6 MB/s. Opt in with NOSHAPE_RB_HOST=mac; default routing stays on the vibe hosts. Our app runs on the Mac (GPU timings)
  only while the user has been idle >= 10 min (`ioreg -c IOHIDSystem | awk '/HIDIdleTime/{print int($NF/1e9); exit}'`
  >= 600), one at a time, <= 3 min each. Older Mac rulings are void.
- 11-22 (lead) Our Boolean moves to per-pair tolerances (bool, P1): one global tolerance band (2x the largest input's)
  breaks junctions between precise tools when one input is imported loose (c2-gamma-imported Boolean 1, 87 tools, ~24 s
  on OCCT vs live's ~0.25 s document). Staged, each stage through the full Boolean gate (+0 -0 on every corpus).
- 11-23 (lead) Subtract's cut faces take the target part's colour, as live's (core). They get Boolean-based names for
  that, gated by the Part Studio's feature version: older studios keep their current names so references don't break.
- 11-23 (lead) Importing into an existing Part Studio is Onshape's route: + › Import… (the file becomes its own tab), then a
  Derived of that tab brings its parts in, linked (live import-into-doc-1123: Derived's picker has no Import…).
  No direct "import into this Part Studio" beyond what live offers.
- 11-23 (lead) Sketch Use of an already-used edge and Mirror of an already-mirrored entity make duplicates, as live's
  (skasm): this is behaviour, not a failure, so we match it rather than refuse.
- 11-24 (user) Focus on what individual people using CAD need: UI interactions and feel, sketching, Booleans and core
  modelling, import/export, QA and live captures. Sheet metal (and other niche areas) is parked: no new sheet metal
  work until the lead reopens it; open sheet metal tickets wait.
- 11-24 (lead) Our Boolean's section curves may differ from OCCT's in volume by up to ~1e-6 relative with identical
  topology when ours are the more accurate curves (bool, nuts thread cut: 2e-9..5e-8). Tests and the corpus gate compare
  within live's tolerance band (~1e-6 relative), not OCCT's last digits; no live capture needed below that band.
- 11-25 (lead) A mate between two entities of one instance (e.g. a Tangent of two faces of one part) is accepted by
  the agent API as live's REST accepts it; the dialog takes it only where live's dialog does (skasm, OPS-TANGENT-MATE).
- 11-25 (lead) A pattern of fewer than 16 Boolean tools fuses at once rather than through the trimmed fuse (bool,
  impeller seat Extrude 0.9-1.3 s -> 0.22-0.38 s). A corpus case whose raw fuse differs only before the feature's unify
  is a gate exception when a T1 pins the feature's final result (faces, volume) as recorded (bool-corpus 58c61d: 65 raw,
  56 after unify, as recorded); the model suite vs live and parity56 stay at 0 differences.
- 11-26 (lead) bool starts noshape's own free-form × free-form surface intersection (B-spline / offset / extrusion pairs), staged: an intersector checked against OCCT on every replay pair lands first unused; it is switched on per pair family only at 0 differences in the gate, parity56 and the knurls. First stage time-boxed to ~2 days with a report (pairs matched, time vs OCCT, user documents moved). Reverses the 11-24 hold now that the remaining ≥100 ms / ≥2× Boolean rows all need it.
- 11-26 (lead) The 11-15/16 sub-pixel camera ruling covers sketch geometry placed by clicks too: a ui-parity point within 2 screen pixels of live's counts as equal (psui, SKETCH-CLICK-OFFSET-EMPTY-TOP). It does not cover typed or snapped values, which must match exactly.
- 11-27 (lead) Geometry parity is judged per face (area and edges matched to live's faces), not by document totals: a change that brings more faces to live's while a document's edge/vertex totals move away from live's lands, because totals that matched before were cancellation (bool slit fill 0d6fc6b9: gamma faces matched 666 → 681, totals 2403 → 2411 vs live 2405). The remaining per-face differences stay open rows.
- 11-27 (lead) A test's expectation is loosened only when the old one was wrong against live (or, without a live number, against an independent check), and the commit says which. It is never loosened so a fix passes: find why the fix moves the number. bool 2120ccaae loosened a volume bound for a speed fix; the cause was pcurve gaps in the new integral, fixed in 73c26f0c2 and the bound restored (805598536).
- 11-27 (lead) Sketch Select ▸ on used (projected) curves: live offers only "Create selection…" there; ours keeps Tangent connected / Equal / Parallel working on them (skasm b43d5331, after the user hit it). A missing command is a shortcoming, not a target; everything else on that menu matches live.
- 11-27 (lead) vibe2 runs the land queue and psui's builds only: no qa suites there. earlyoom killed the queue's part-studio-ui tests (5.2–5.4 GB RSS) twice on 11-27 while a parity_assemblies run (6.7 GB) shared the host, failing two lands as "tests". A land that fails with a test binary's SIGTERM is checked against `journalctl -u earlyoom` before anyone debugs it.
- 11-27 (user) vibex6 is gone. Hosts: vibe2 = the land queue + psui's builds (no qa suites); vibex7 = main's watcher (moved 18:2x), core's builds, perf.sh, qa's 02:00–04:05 speed window; vibex8 = bool, skasm, qa's suites and the nightly T2 (00:30 UTC, via ~/bin/slot); the Mac through its gated slot. Heavy runs on vibex7/vibex8 go through ~/bin/slot, one at a time.
- 11-27 (lead) A start or e2e check whose geometry is a known gap from live may widen its tolerance only as a named known gap: the ticket id beside the tolerance in the test, tightened back when the ticket closes (live's spline-fillet-asm start, 1.08 mm³ short of live, SPLINE-FILLET-ASM-R2-END for core). Same rule as gate exceptions.
- 11-27 (lead; corrected 11-28) Export settings are remembered as live remembers them per account, per user in the app's preferences on this machine: Format, Options, Resolution, Units, Y axis up and "Export unique parts as individual files" (live take export-parts-three-individual-files s16 reopens with it ticked; behaviours "Depth batch 8" table).
- 11-28 (user: "1 build slot is fine, it's just that you weren't really using it ... with 1 build slot you don't need to check if I'm using it") The Mac has ONE build slot of 6 jobs (half its 12 cores, nice 15) with no load or memory gate: a run waits only for the slot (~/noshape-host/env.sh). It replaces the 11-22 rule. Keep it in use: skasm's builds and crate tests default to it (rb-hosts), bool's crate tests use it (gates stay on vibex8), and every change to crates/kernel, crates/brep or their tests runs that crate's tests once on the Mac before land.sh (11-27: a macOS-only surfacing test kept main's CI red 12 h). The GUI rule stays: our app runs there only while the user has been idle >= 10 min.
- 11-28 (lead) No run holds a host's ~/bin/slot more than ~90 min: long ui-parity suites are split into parts so gates, replays and other tickets go between them (11-28: bool's gate waited 4.5 h behind qa's shards on vibex8). A ticket waiting more than an hour may move to another vibex host's slot.
- 11-29 (lead) Speed gaps against live are measured on release builds only (ours: the Mac or a vibex release build of the same commit; never a dev/debug build): gamma's Boolean 2 read 1.6-2.0 s on vibex7's dev build and 358 ms on the Mac's release build against live's 327 ms. A gap counts only at >=100 ms and >=2x (11-18); one under that bar is done.
- 11-29 (user: "we have a new server, vibex9, utilize that as well") Hosts: vibe2 = the land queue + psui's builds; vibex7 = main's watcher, perf.sh, qa's 02:00–04:05 speed window (nothing else by day); vibex8 = bool, skasm's replays, the nightly T2; vibex9 (8 cores, 29 GB) = core's builds and parity runs, qa's suites, and every worktree rb-hosts doesn't list; the Mac = one 6-job slot.
- 12-01 (lead) Handoffs land alone: a docs/handoff/<agent>.md edit is never part of a code stack. It goes as its own docs-only commit (pushed without a build) from a separate worktree or branch, so a newer handoff landing first never fails a queued fix's rebase (11-30: core twice, qa and psui each lost a land to their own handoff).
- 12-01 (lead) A geometry check that decides a result must not sit on its tolerance edge: when a T1 or a document gives different results between builds (debug/release) or OSes, the fix gives the decision margin (or finds the stale state behind it), never a per-platform expectation (11-30: a dangling thread_local after a recovered fault made hand-drill's Split 1 crash in one build only).
- 12-01 (lead) ui-parity clicks on model points replay where Chrome put live's click: live's recorder (run.mjs) clicks the unrounded projected point and Chrome dispatches its floor, so a take's recorded `at` (rounded) can be 1 px off. Takes with `atExact` (recorded since 12-01 14:58) replay at floor(atExact); older takes replay at floor(our own exact projected point), except sketch_point targets in takes from 11-26 14:05 (recorder 11-26.1 rounds those): round(px), their `at` (verified for run.mjs back to 11-09 06:53; 11-03..11-09 takes are presumed the same). Replaces the 11-26 SKETCH-CLICK-ONE-PIXEL round(px) rule (psui mf57-fillet-edge-reach: live clicked (1121,499) for 1121.22,499.72).
- 12-01 (lead; user host check 21:44) Host slots carry more than one job when the job is light: ui-parity suite parts run 3 app instances at a time (the <=3 limit, separate displays) inside one slot ticket, so a suite uses the host instead of one core (vibex9 sat ~80% idle under a one-app suite). A timing run (userdocs speed, A/B, bisect timing) holds its host exclusively: its slot ticket is marked timing and no agent builds or replays there until it ends (12-01: psui's rustc build on vibex8 beside qa's userdocs timing; the false hat15b +19% came from load). Builds and replays go to the other vibex host meanwhile.
- 12-02 (lead; skasm text23-pin-use-face s17, corrected) Extruded cylinders keep their seam where op_prism's seat_circles puts it (Parasolid's frame, as live: -X for a pin on Top). The edge-on Use line of a whole sketch circle ends at the circle's start vertex, as live; a sketch-side change (model-core), no kernel or brep change, so no bool gate.
- 12-03 (lead; skasm measure matrix 443/443) Measure ties are allowances, not targets: where several points give the same Min/Max dist, live reports wherever its optimizer stops (continuous ties: 40°, -58.2°, 135°… round the circle; discrete ties: no rule fits all 12 pairs). The matrix allows them by name: CONTINUOUS_TIE while the X-Y length matches within 0.002 mm and Z exactly; DISCRETE_TIE while X/Y/Z match up to sign. A row with a different quantity or distance is never a tie.
- 12-04 (lead; core Halter fillet 7 s vs live 55 ms, bool: the time is fusing tangent rounds onto the body) Fillets move to native blend faces: trim the body's faces at the contact lines and sew the round faces in, instead of fusing round solids. Staged by core, the old fuse path kept as the fallback whenever the native build fails or doesn't validate; each stage gated on the fillet suites, the user-docs A/B and bool's gate.
- 12-05 (lead; core's survey over ~250 user docs) Native blend faces (12-04 ruling) PARKED unlanded (core-nb): reached 10x, built once and slower (hunting-knife 190-220 ms vs the Boolean's 64-78), declined 9x at up to 5.6 s. Halter's rounds sit 0.03-0.58 mm off the part and need a Boolean anyway. Instead: bool speeds up Halter's fuse; core speeds up fillet tool building. bool's multi-face split lands on its own merits.
- 12-05 (lead; core's Fillet 3 phase profile) Fillet tool-building speed PARKED: corner box filters skip nothing (all three walls cross each piece) and one wall at a time is 3.6x slower; what is left is 20-50 ms micro-opts, under the >=100 ms / >=2x bar. The structural fix stays native blend faces (parked). core goes to the qa P2 rows.
- 12-05 (lead; bool knifehandle Mutual trim 1) Live's FS evArea for sheet bodies is approximate in both directions (knifehandle: Surface 2 +0.074 mm², Handle -27 mm² / 1.2e-3 against our exact areas; OCCT's split exact to 1e-10 m). The parity compare gives sheet areas a two-sided relative band of 3e-4. Solid volumes, centroids and counts keep their bands.
- 12-05 (lead; user: the local server and vibe2 near full) Disk: an agent removes its own worktree (`git worktree remove`) and its rb.sh copy on the build host (`~/agents/<worktree>`) as soon as that worktree's land is green; at most ~5 worktrees per agent. The lead's guards remove rb.sh/land copies idle 1 day on every host, clean idle worktrees after 3 days, and park dirty ones idle 7 days on branch parked/<name>.
- 12-05 (lead; core's survey of 189 user docs on the Mac) The trimmed round for a fillet whose rolling ball steps back over itself at tight corners (knifehandle Fillet 1, "Failed to fillet selections." where live builds 6 faces) is PARKED: 1 of 189 docs fails for this cause, and stage 1 took 13-26 s with a twisted loft. WIP e6d7c5a270 (branch core-kh) and its fixture are in core's handoff. core goes to chamfer speed.
- 12-05 (lead) bool's gate corpora were deleted on vibex8/vibex9 by the lead's disk guard (its idle-copy rule now removes only rb.sh/land source copies). Until restored, a brep change gates on parity56 + doc1204 + every corpus case restored by exact gate key (vibex8 ~/agents/bool-keep/corpora, a copy on vibex9); knurls stay out of the per-change gate (they need >31 GB) and run nightly where memory allows.
- 12-06 (lead; bool's corpus restore) bool's gate is the restored corpora (vibex8 ~/agents/bool-keep/corpora, tarball on vibex9) plus a fresh parity-docs recording from main (2358 cases, a superset of parity56's current models). Cases whose old inputs no longer exist are retired (bool-corpus 570, corpus3-6 1021, parity56 387 stale, doc1204 5, gears/gpf/snap/valve2/gamma-b1 39); bool refills the coverage by recording today's kernel + model tests under OCCT into bool-corpus. Knurls stay nightly.
- 12-06 (lead) The user's private documents stay on vibex8 (~/lead-private, mode 700) and the local server only; never copied to another host. qa's cut check runs its non-private compat parts (corpus, tickets, network-drive) on vibex9 and its user-docs compat and SPEED timing on vibex8 after the 02:00 nightly window; SPEED holds a cut as before.
- 12-06 (lead; psui cl218-suppress-frame) Menu rows that link to Onshape's standard content (frame profiles and the like) are shown in live's order: "Update linked document…" disabled (the built-in library is always current); "Open linked document" opens the built-in library read-only when it exists as a document, otherwise disabled.
- 12-06 (lead; user: "are you telling your agents to clean up their work") An agent stops what it starts when the run ends: Xvfb displays, app instances, browser tabs and pages, background loops and waiters, by trap in the same script and by exact pid, never by pattern. Worktrees and host copies go when their land is green (7a03c9a052). The lead's guards reap Xvfb displays unused for 6 h on every host as a backstop (12-06: 8 local up to 81 h, 5 on vibex9 up to 171 h).
- 12-06 (lead; bool fd0c55124 nurbs × sphere) A gate "FAIL" lands when every flagged case moves toward OCCT or live, turns an invalid OCCT result valid, or differs only in history keys within µm on the true section, and no matching document feature is lost; each case goes in the commit body. A held document feature that moves away from live (cf-surface-pattern F36) becomes the agent's next item.
- 12-06 (lead; skasm SKETCH-MEASURE-385) Measure of two slanted lines held by a Parallel constraint: live reads "Angle 0.000" (its parallel test is tighter than its solver's residue) where ours reads "Parallel dist". A named allowance, SOLVER_NOISE_PARALLEL, like the measure ties (12-03); lines drawn exactly parallel still read Parallel dist in both.
- 12-06 (lead; skasm sw93-thin s24) A warning live raises about its own algorithm falling short, where our result is the same part without it (THIN_SWEEP_FAILED_TO_FIND_TRIM_PLANES_WARNING on a thin Sweep that builds identically), is not copied: parity, not shortcomings. The row passes under a named allowance so a real geometry difference there still shows.
- 12-06 (lead; correction to the sw93-thin ruling above) That warning was ours too: the dialog and model raise it, and only our commit dropped it from the row. So we match live (row flagged, same part). The principle stands for warnings live alone raises.
- 12-06 (lead; user: vibex7 "consider it gone") vibex7 is retired. Main's watcher lives on vibex9 for good (full: T0/T1 with one T1 retry on the loaded host, AGENT_API regen, single-culprit revert); the nightly T2 stays on vibex8 (lead-t2-nightly). rb.sh's default and rb-hosts' vibex7 lines move to vibex9; qa's timing window is on vibex8 (12-06).
- 12-07 (lead; bool nurbs × sphere after bool-fit) An own-Boolean section family that is slower than OCCT and differs from OCCT's counts with no live evidence stays off: it gains neither speed nor correctness. It is enabled (gated) when live's count agrees with ours, or when it matches OCCT's counts and is no slower than OCCT. Live count requests for the differing cut go out first.
- 12-07 (lead; bool Halter fuse, parity56 551c0611) A flagged gate case also lands when ours matches OCCT's counts, validity and volume and differs only in history where OCCT is asymmetric across a symmetry (ours applies OCCT's choice for one side on both sides), with the document unchanged against live and the suites unchanged. OCCT's one-sided quirk is not a target.
- 12-07 (lead; bool genesis Fillet 1 fuse, 93b4c22c) The same holds when the only difference is a face OCCT's history calls Modified and ours Kept, where the face's geometry is unchanged: Kept is the truer answer, as long as the whole document still regenerates as live does (per-feature counts) and the suites are unchanged.
- 12-07 (lead; bool survey of 140 models) The grazing class is un-parked for one day: a section within tolerance of a face's edge is merged onto that edge (genesis "3", impeller "Fillet Bohrungssitz Ansaugflasch", ~2.7 s against live). It lands only on a clean gate; past the timebox it parks again. Our own Boolean's speed on impeller's fillets waits until core's op_fillet stops keeping those features above 2x live.
- 12-07 (lead; bool) The grazing class is parked again: both cases (impeller e9fce85c, genesis 74a0cf6c) need OCCT-style tolerance growth over 30-60 um slivers, not a section merged onto an edge, and OCCT keeps them. Our Boolean's own share of impeller's fillets (Halter, Fillet 3, Fillet 4, the Stevenrohr chamfer) is worked now, alongside core's op_fillet work on the same features.
- 12-07 (lead; bool f3af9f1bb3) Our Boolean's result check covers only the faces it made and the shells; an input's face kept unchanged (same face, edges and pcurves) counts as checked, as OCCT keeps such faces unchecked too. Lands on a gate with 0 differences.
- 12-08 (lead; bool) Shaving OCCT's sections-ahead stops after bc28aca0a2 (no feature over 2x live moves under it). bool's next item is a seeded Boolean correctness sweep of everyday user-shaped models built through ops (faces, offset planes, scopes, patterns, fillets after Booleans), ours vs OCCT on status, parts, validity and volume; mismatches that are ours get fixed with a test each.
- 12-08 (lead; bool sweep class 4) Split pieces of a Boolean get their ids and names by one kernel-independent rule, so our Boolean and OCCT name a document alike (a fallback never swaps references). The rule is live's (capture requested, REQUESTS bool 12-08 04:50 and core 12-06 12:07); until it lands, our Boolean keeps its current piece order (111 of 117 sweep splits as OCCT's; no geometric key reproduces OCCT, volume order gets 97).
- 12-08 (lead; bool sweep seed 552) OCCT patch 0041 approved: BRepCheck_Face stops capping a periodic curve's edge range at 2π, which failed valid shapes (OCCT's own and ours) depending only on wire order. It lands with its test after a clean gate (corpus + parity56 at 0 differences, changed check verdicts listed); the lead installs the libs on the hosts just before the land runs, never before.
- 12-08 (lead; qa ASM-DRAG-REVOLUTE-ANGLE, ASM-MC-FRAME-ON-CURVED-FACES) An angle or frame that comes out of a pointer drag or a free-form surface's frame matches live within 0.2° (a pixel of drag, the surface frame's precision); typed and dimensioned angles still match exactly.
- 12-08 (lead; bool sweep fillet/chamfer order) A Fillet's or Chamfer's result never depends on the order its input faces or edges come in: the feature sorts its input by one geometric key before the kernel sees it, so our Boolean's and OCCT's result solids fillet alike. Where the corner then differs from live, live's capture decides the corner rule (seed 18 asked). The change lands on correctness: fillet corpus and the blend parity documents may only change where the new result is nearer live. Ties between equally near picks are taken out of the sweep's clicks, not changed in the app's picking.
- 12-08 (lead; bool d2ef1f3be0) The geometric-key sort of a Fillet's or Chamfer's input (ruling above, same day) is withdrawn: it broke 5 kernel blend and 3 model tests that match live, because the part's construction order carries live's corner choices. The face-order class of the Boolean sweep (same geometry and picks, a corner's fillet or chamfer differs only by the result's face order) is known sweep noise, filed per seed; live's capture of a seed decides whether a corner rule needs to change.
- 12-08 (lead; skasm ue470 s26) A live take whose pointer jumps straight to a click point with no move events on the way (live's page then never hovers the target, e.g. a Dimension place click that makes no dimension) is a take artefact: it is retaken with the pointer moving through its path, and ours is not changed to copy it. Users' pointers always move.
- 12-08 (lead; skasm, user report (7)) Fix on a sketch line holds the line and leaves its end points free, as live does (live2 11-17, behaviours.md "Fix"); it is not changed to pin the ends. The agent API's fix takes "all" (every entity and its points, as Ctrl+A then Fix) and lines with their end points in one call, so a large import is fixed in one step.

- 12-09 03:0x (lead): Fillet 3 speed (ours ~915 ms vs live ~100 ms) goes to a redesign, not more trims: a round's ends are closed directly instead of cutting run-on tools by body faces (closed_run_on + corner phase ≈ 400 ms). Staged: measure the reach over the blend corpus + parity docs first (fillets whose run-on + corner phase exceed 100 ms), write the design in core's handoff, build it beside the current path behind a switch, land only at 0 feature differences on every blend/parity doc (live captures decide any face-split difference).

- 12-09 04:3x (lead): supersedes the 03:0x Fillet 3 ruling. The round-end redesign is parked: core's measurement found closed_run_on in 7 calls from 4 features in 3 of 234 parity docs (impeller Fillet 3, knifehandle, trunk hanger), too few for days of work and parity risk across the blend corpus. Its design stays in core's handoff with a TICKETS row. Speed work goes to the widest regen gaps instead (features ≥100 ms and ≥2x live in release-build parity data, grouped by shared cause, attacked by docs × ms).
- 12-09 (lead; skasm cd458 s37) A replay runs under its take's own settings: every sketch take recorded while live's account had Show constraints on carries the seed `sketch-options.json show_constraints true` (bulk, from the first take after the switch-on in behaviours.md; the score moves either way and is reported take by take). live's account goes back to Onshape's default, and each take records its Show constraints setting from now on.
- 12-09 (user): vibex8 is gone for good. bool's builds, gates and corpora move to vibe2 (x86 like CI; it also keeps the land queue), the nightly T2 runs on vibe2, asm's line is dropped; vibex9 and the Mac carry the rest. bool's corpora are rebuilt on vibe2 from tools/bool-share.sh.
- 12-09 (lead; bool 1223 Shell 2) A Shell whose only removed face is a closed all-round wall (a boss's whole cylinder) is an ERROR, as live raises in (d)/(e): it can't open the part without cutting off the cap, so it is a refused ill-posed request, not a live failure to copy-or-beat. With another face removed, the wall is kept whole, as live does in (c), (f) and (g). Never silently ignore the face.
- 12-10 (lead; bool, live 117) Refines the line above: the wall is kept whole only when it is a boss wall (two loops, not adjacent to another removed face), as in (c), (f) and (g). A removed wall with a third loop or adjacent to another removed face opens like any removed face, as live does on 117 (rim cylinder with 3 loops plus the top: 4278.1381 mm³, 28 faces).
- 12-10 (lead; core, 117 Extrude 3 and 897 Mirror) A live capture built through REST skips the dialog's editing logic (Extrude's flip on Remove, Mirror/Pattern's boolean step), so its result is not what a user gets. Seed and parity captures either build through the dialog or set the parameters the editing logic would; a REST-only result is never a target. Agents check this before filing a mismatch against a capture.
- 12-11 (lead; psui hover-gaps-1211, corrected by live2 psui-q-1211) No pre-highlight pause in a dialog's query field or in Measure with a pick: the ~290 ms there was the capture's CDP polling; live lights them as fast as an empty Measure (51-113 ms). A hover's timing gap needs a capture free of polling before it counts.
- 12-11 (lead; bool, Shell sliver 1211) A Shell whose removed face leaves only a sliver (72L-died, delete-gpf, fillet-hang) is an ERROR: live says "Could not shell part with selections." on all three (live/bool/shell-sliver-1211/LIVE.md).
- 12-11 (lead; bool declines) Free-form face splitting (the "non-manifold result" OCCT declines) waits until live's time is measured on each case: worth multi-day work only where ours is ≥2× and ≥100 ms slower than live on a user action.
- 12-12 (lead; skasm tx466/text-edit, live2 batches 1-13) Live remembers a dialog's last-used parameters per user (Text style, Fillet/Chamfer type, Hole type and size). Ours does the same, across sessions, through one shared mechanism. Seeds that open such a dialog start with a recorded reset to the defaults, so no take depends on an earlier one.
- 12-12 (user, 18:05) Both Macs take real work, each through its one 6-job slot at nice 19 (rb.sh waits for it):
  crate tests, T1s, clippy and non-gate builds go to ymini2 (psui, skasm) and ymini (core, bool), plus qa's macOS CLI
  compat on each green (ymini). vibe2 keeps the land queue and bool's gates; vibex9 the watcher and Xvfb replays.
  There is no "never idle" rule for the Macs; older Mac slot rulings are void.
- 12-13 (lead, 00:0x) Shell fuzz seed 1663: live fails it ("Could not shell part with selections."), ours builds it. Keep ours
  (parity, not shortcomings) when the result is a valid solid with the asked wall thickness and no self-intersection;
  otherwise fail as live. Fuzz seeds 842/1813/1833: our Boolean leaves 5 faces where live and OCCT merge to 4; merge as
  they do (P3, user-visible faces).
- 12-13 (lead, 03:0x) Replay overflow: when vibex9's slot queue is 2 or more deep, ui-parity replays may run on vibe2
  through its ~/bin/slot (at most 3 apps, ~/tmp/<agent>), after gates; staged binaries removed after use.
- 12-13 (lead, 07:0x) Live shortcomings kept out of ours (parity, not shortcomings; live2 diag ev1212-diag-*.json):
  live draws no center-point circle on Top in the iso view at 0.275 mm/px (draws after normal-to), and keeps a
  zero-height rectangle when both corners snap onto one edge (Revolve then errors). Ours draws the circle, and ignores a
  rectangle's second click with zero width or height. Those seed steps are marked known live shortcomings, not scored.
- 12-13 (lead, 08:0x) Correction to the 12-13 00:0x seeds 842/1813/1833 line: no merge. A plane split of an extruded
  cylinder leaves the side in 2 kernel faces at the seam with OCCT's splitter and ours alike; users see 4 faces
  (shown_topology joins them; a click selects the whole side, as live). Live's 4 came from STEP import without seams.
- 12-13 (lead, 14:4x) IMPELLER-HALTER-F29-MITRE stays parked. Its only fix is native blend faces at a V corner
  (NATIVE-BLEND-FACES), multi-day kernel work through bool's gate, for one document. core's next lead is SCORE's #2:
  c2-surf-workshop-pipe "Boundary surface - Top" (17/33, no ticket), then OFFSET-CURVE-ROUND-EXTEND-TRIM (#3). Un-park
  F29 only if a second corpus document shows the V-corner cut planes. core's v3 for #31 stays unlanded on core-imp31.
- 12-14 (lead, 00:4x) A Tab that live sends to a browser control outside Onshape's page (ev1213-extrude-face-picked-tab-twice:
  the second Tab after a pick lands on a browser corner button) is browser chrome, not app behaviour: that seed step is
  marked a known live/browser difference and not scored. Ours keeps Tab inside the dialog's fields.
- 12-14 (lead, 00:5x) Shell seed 1663 (kernel_robustness a_shell_with_a_wall_thinner_than_asked_fails_as_live): Linux's
  "0.040 mm wall" is an internal face left by OCCT's fuse; the Mac's 37-face result is the sound shell. Per the 12-13
  00:0x ruling (keep ours when valid with the asked walls) the expected end is Ok on every OS: bool drops internal faces
  after the slab fuse, checks walls >= t, and the test asserts that shell (renamed). Until that lands, the old test is
  #[ignore]d on all OSes (it asserts a wrong result everywhere), test-only change, no gate, so CI's macOS signal returns.
- 12-14 (lead, 01:0x) Correction to the 00:5x seed 1663 line: the 0.04 mm face on Linux is a real cavity face, not an
  internal one (bool's first probe never crossed it). The result is roundoff-decided across OSes; which end is right
  waits on bool's slab classification of the cavity corner. The old test stays #[ignore]d on all OSes meanwhile, reason
  "roundoff-decided across OSes".
- 12-14 (lead, 02:5x) Trim/Offset takes where live's hover list stays [] (ev1214 L2: the left/bottom part of a
  vertical-first cross never trims; Offset's copy lands on the far side with no hover at any step) are not ported: in
  every take where the hover registered, live trimmed the hovered part. Ours trims the hovered part on any side and
  places an Offset copy on the pointer's side. Revisit only with a take whose hover list names the part and still
  shows the live result.
- 12-14 (lead, 03:0x) Correction to the 02:5x Offset half: Offset follows live, not the pointer. Three live sessions
  (workflows-1122 s16-18 with a preview, ev1214 L2 twice) place the copy where the preview shows it (right of the line's
  direction) and the flip arrow sets the side; that is design, not a hover artefact. Ours keeps the previewed side; the
  Trim half (trim the hovered part on any side) stands.
- 12-14 (lead, 06:0x) bool's gate: no host left can run the knurls (a knurl's OCCT cut takes 35-50 GB; vibe2 has 32 GB,
  vibex9 29 GB, both Macs 16 GB; vibex8 is gone). A gate whose ONLY reason for CHECK is "knurls not run" counts as PASS.
  Every other CHECK reason still needs an explanation before landing. Knurls come back when a host with >= 64 GB does.
- 12-14 (lead, 07:0x) Sketch redo: live's Ctrl+Shift+Z does nothing inside a sketch (live2 c152); a shortcoming, not
  copied. Ours keeps secondary-shift-z as redo in sketches as everywhere else; Ctrl+Y matches live.
- 12-14 (lead) Dimension placement distance (live2 ev1214-sketch-dimension-placement-distance-r1, 6/6): a placement click
  within ~29 px of the picked line makes no dimension and clears the pick, as an empty-space click; from ~44 px it places.
  Ported as live's placement threshold (consistent, deliberate), not treated as a shortcoming.
- 12-14 (lead) core-gate-pipe edd43ca1de CHECK -> PASS: knurls not run (dd162da3d6) plus 2 outcome changes, both closer to
  live with no first-difference feature change (workshop-bridging Boundary surface 1 area 17467.21 -> 17551.67, live 17559.14;
  intro-fill Fill 1 82305.006 -> 82305.142, live 82343.63). Outcome changes toward live count as PASS (live over OCCT).
- 12-14 (lead) Escape and the Part Studio selection (live2 ev1214-probe-escape-viewport-face-edge, controls in the same take:
  Escape ends Line and cancels Extrude, so the key reaches live): Escape x1/x2 with no tool or dialog open does NOT clear a
  viewport or sketch selection; a click on empty space does; Escape on an Extrude dialog cancels it and drops the selection it
  opened with. Ported: a deliberate design (Escape leaves tools without losing the selection), unlike a5abc11725 where live's
  key did nothing at all.
- 12-14 (lead) Fillet T-junction corners (core, trunk-hanger "1.5": tangent network with collinear lines + a branching
  spline; conic path declines, rolling balls fail -> ERROR, live 57 faces): core counts the features failing only for this
  across parity models + user corpus first; >= 3 features or any user document -> conic corner blends at T-junctions,
  2-day time box, staged lands; else next SCORE cause and 1.5 becomes a P2 ticket.
- 12-14 (lead) Open-submenu state in seeds (psui, qa P3 EV1212 (2)): behaviour already matches live (click opens the
  submenu, top menu stays lit, both contexts). Recorder format differs by version (<= 11-28: open submenu as `list`; since
  12-03.2/12-08.10: top menu with the row lit). Option (b): ours reports both (top menu + `submenu` field); live2's recorder
  adds the open submenu as its own field from now; the comparator picks by seed recorder version. No re-recording of the 63
  older steps.
- 12-14 (lead) Fillet speed goes to bool (impeller Fillet 3 2688 vs live 100 ms, Stevenrohr 1982/54, Flansch 1970/65,
  Chamfer 370/15, Delete face 2 240/11; knifehandle + trunk-hanger fillets too): bool owns speed of these features
  (Mac release same-run A/B, gate if kernel/C++); core keeps fillet topology/correctness and drops its Fillet re-time.
  Impeller Shell Gehaeuse's -20 ms parallel step is not worth a gate alone; fold it into a later kernel gate if any.
- 12-14 (lead) Seed actions inside `js` steps (psui: 33 seeds, 28 PS, never replay in ours): from now live2 records every
  action as a plain drag/key/wheel/click step; `js` only for reads. Existing seeds: the owner converts a `js` action to an
  `"ours"` override when it maps 1:1 (same coordinates/keys/timing); any that don't map go to live2 for a re-record.
- 12-14 (lead) Fill faces (core; 24 features: lofts-projected 10, examples 8, body-draft-naming 6): live's plate refines
  adaptively (fill-plate-scale-1210: 0.6 % off at 2x scale), so exact area is not a target. (1) Parity area band 1e-3
  relative for G1/G2 fill faces only; status, edge kinds and face counts stay exact. (2) Fix the real differences first
  (Fill 5: live INFO for an Add no-op; edge kinds). (3) Re-count; if >= 10 features still differ only by fill shape
  (e.g. bdn Fillet 2 corner patch 121.214 vs 121.9466, 0.6 %), un-shelve Fill (a), 2-day time box, staged.
- 12-14 (lead) Correction to 917fe68915: the 1e-3 area band covers every Fill (plate) face, G0 included; the reason
  (live's adaptive plate) doesn't depend on continuity. Status, edge kinds and face counts stay exact.
- 12-14 (lead) Amends e67545864e (behaviour part): live2's pixel diff of the ev1212 takes shows a click on a submenu row only
  lights the row and draws no submenu; hover opens it. The 12-14 probe's "click opens" fits a hover before the click. Ours:
  submenus open on hover only; a click on a submenu row changes nothing (doesn't open a closed one, doesn't close an open
  one). The recorded-state comparison of e67545864e stands.
- 12-14 (lead) Drift check (live2 8c42968d): on 5 of qa's 11-03 sketch seeds live now leaves the selection empty when the
  Dimension tool clicks a line in the default oblique view (no value box; hover still lights it). Treated as a live
  failure (parity, not shortcomings): the 11-03 behaviour stays our target; those 5 seeds are excluded from scoring until
  live2 retakes them in a top view (and rules out the recorder). The 2 view-distance drifts score as recorded.

## 2026-12-14 22:51 UTC: F29 (impeller "Fillet Stevenrohr zum Halter") order
core does the flange Boolean check first (a Boolean keeps its 6 tool instances when the pattern goes 6 -> 8: a wrong result users see, hours of work). Then it builds native blend corners (round faces trimmed by each other and sewn in) as staged lands, each behind bool's gate, because tool Booleans can't make live's crease and F29 blocks bool's Fillet Flansch and Delete face 2. A SCORE cause goes ahead of the corners only if it covers 3 or more docs.

## 2026-12-15 00:3x UTC: Dimension placement cutoff withdrawn (reverses 2425ed3499)
The 29-44 px "no dimension" zone was a hit on the line's constraint tile: the main account had Show constraints ON. With Show constraints OFF (a fresh user's default, 76ad9cf2ae), live places a dimension at 10/18/25/29/35/44 px from the line, 3 of 3 takes (seeds ev1214-probe-dim-cutoff-showcons-t1..t3). skasm removes the cutoff. A placement over a constraint tile while Show constraints is on hits the tile, as live does. Seeds that depend on placement must set Show constraints themselves, like the other remembered account settings.

## 2026-12-15 02:0x UTC: split edge sense stays on d41ea2fa9c
live's split edge sense is the tool normal × the face's own Parasolid surface normal. Parasolid gives opposite block faces a shared surface sense; OCCT extrudes every side outward. No rule built from tool and face normals alone fits both live's block and the trunk. Ruling: keep d41ea2fa9c (genesis matches; a downward tool on a block is wrong), no tool-sign rule (it flips genesis Split 4). Giving our extrude/mirror surfaces Parasolid's senses is P3 (SURFACE-SENSE-PARASOLID): it goes ahead only when a parity document's result depends on an edge's sense. core's WIP stays parked in core-se.

## 2026-12-15 04:3x UTC: release speed check covers every compat document
cut-verdict held speed only on the private docs, so cli-fillet-segv's Fillet 4 at 1.5x (1750 -> 3350 ms, since ddd71929 12-14) shipped in v0.4.99 and v0.4.100. From now on, any compat document 20% or more and 0.1 s or more slower than the last release, confirmed by an alternating median of 5, is a NO-GO for the cut and a P0 for the culprit's owner. A cut that already has the slowdown publishes as it is; the fix goes into the next cut.

## 2026-12-15 05:1x UTC: Create variable popup committed by a feature-row double-click keeps the expression
In live (seed ww-variables-depth-expr-under-popup-ok), when a row double-click commits both the popup and the Extrude, Depth is stored as its value (22.7 mm) and the typed expression is lost. That loses the user's input, a live defect: ours keeps the expression. The rest of the sequence matches live (✓ inert while the popup is open; the variable row lands above the feature).

## 2026-12-15 05:5x UTC: release speed check also against the 0.4.89 baseline (amends 511a4fd09f)
Comparing only with the last release lets a shipped slowdown become the new normal. The verdict also lists every compat document 20% or more and 0.1 s or more slower than v0.4.89, confirmed by an alternating median of 5. Each needs an open P0 in TICKETS with an owner and a bisected commit. These don't block a cut on their own; a new slowdown against the last release does.

## 2026-12-15 06:4x UTC: impeller Fillet 29's speed is core's (amends 2d0091671f for this feature)
core is rewriting Fillet 29's corner path, so it owns the feature's whole time: live 57.5 ms, our old path 1.06 s, stage 2 1.87 s (Mac release, alternating). bool keeps fillet speed elsewhere and advises on shared code (blend_direct, run-on trims). Stage 2 lands only when it is no slower than the old path; the gap to live is a P0 that core works on after stage 2's topology.

## 2026-12-15 07:0x UTC: speed vs v0.4.89 is counted per feature, on features Ok in both (amends a9bf7cccce)
A document's total isn't the measure when features that failed in v0.4.89 now work: that time is new work. The vs-v0.4.89 list compares feature by feature (feature_list times, alternating median of 5) and counts only features Ok in both versions. A P0 is a feature 20% or more and 0.1 s or more slower. Newly working features are measured against live instead: ≥100 ms and ≥2x slower than live is a P0, like any user action.

## 2026-12-15 07:4x UTC: model-core-only fillet stages skip bool's gate (amends a1fea508b1)
vibe2's gate lock is queued for many hours. Only kernel/C++/brep changes need bool's gate. core's F29 stages and the V-corner skip touch only crates/model-core, so they land on a full Mac parity run (every corpus and parity model, 0 differences outside the targeted feature) plus the crate tests. That covers 611b5eb15a and 01da16c7d5. A stage that touches crates/kernel or crates/brep still goes through the gate.

## 2026-12-15 11:0x UTC: SHELL-STACK-SUPPRESS keeps the Ok and gets faster
cli-suppress-segv's Shell 2 is Ok only through the restored piece fix; failing it when it removes almost nothing (live's likely answer, with no live record) would trade a working result for speed. We don't copy live's failures: keep the Ok and make the 16-tool slab fuse and the sliver check faster. This is a P0 against the v0.4.89 baseline, so it doesn't block a cut by itself (a9bf7cccce); it lands when it's ready, through the gate after hat2+fillet1b.

## 2026-12-15 11:2x UTC: F29 topology parked; F29 speed next (amends a1fea508b1)
Every Boolean route to live's 39-face corner failed or ran 16-28 s, and building the corner's faces directly is multi-day work for one feature of one document. Park the topology as P2 (F29-CORNER-FACES, WIP on core-f29-s2). core's next item is the speed P0 (9eb5e47488): Fillet 29 839 ms after the V-corner skip, against live's 57.5 ms. Then the next SCORE cause by document count.

## 2026-12-15 12:0x UTC: when live reports two values for one quantity, ours may fall anywhere between them
intro-offset Offset 2: live's evArea (21432.05) and its face area (21417.71) differ; ours is 21421.88. When live's own measures of one quantity disagree, the parity band spans both live numbers plus the usual tolerance on each side. parity_models applies this generally, not per feature. core's next SCORE items after the F29 speed P0: intro-simple Loft 1 (-0.2%, 3 wire sections), then bridging Boundary 1.

## 2026-12-15 13:0x UTC: F29 corner faces unparked, as the fix for both the speed P0 and the topology (amends 7106ddebc4)
core's profile: tool Booleans (~270 ms) and the body fuse (~235 ms) make Fillet 29's 600-750 ms; trims on our side give 20-30%. Live's 57 ms needs the corner faces built directly, which also gives live's 39 faces. Order: land the result-neutral trims, then build F29-CORNER-FACES in staged lands (model-core only: full parity run, no gate). Loft 1 and Boundary 1 follow it.

## 2026-12-15 12:5x UTC: SHELL-STACK Shell 2 goes to Error (reverses f2e22400a4)
The Ok was an accident: removes_a_cavity's cut(part, result) fails, and the check then assumes a cavity. A working cut finds 0.0016 mm³ removed, which is ea9cc87a73's "inward Shell that only shaves slivers" case, where live fails (cli-fillet2-segv). So Shell 2 becomes Error by our own rule, not by keeping a failing Boolean. The 16th slab's +1.3 s is sped up separately.

## 2026-12-15 15:0x UTC: kernel chamfer/fillet-only changes land on a full parity run (amends f1bedcbd58)
bool's gate guards Boolean, Shell and brep results. A kernel change confined to the chamfer/fillet builders (crates/kernel/cpp/features.cpp and its FFI), with a full parity run at 0 new differences, the kernel and model crate tests, and a g++-13 build, lands without the gate. core's 50bc11333a (SPEED-CHAMFER4-RETRY) is the first. Anything touching boolean.cpp, shell code or crates/brep still gates.

- 12-15 16:3x (lead): a Shell slab path whose own fuse/common is valid keeps its result and skips the OCCT redo when unify only left pieces apart (the redo costs +3 s and merged nothing more here); sweep seed 2732, where the redo merged 15 faces into 1, gets a T1 in the same stack and must stay as OCCT's: cli-delete-crash Shell 2 4.3 s -> 0.82 s, same volume. Rides bool's offplane gate. OCCT unify refusing to merge the coaxial hole-wall pieces is P3 (no live record).

- 12-15 18:5x (lead): SPEED-FILLET2-SEGV-SLAB-PAIRS: main keeps e4518bae96 (sweep seed 1663's slab-drop redo is a correctness fix; no revert on main). Running each two-at-a-time level's pairs in parallel (same fuses, same result) brings cli-fillet2-segv to about x1.16 of v0.4.100, under 511a4fd09f's 20 %, so it doesn't hold a cut; the rest stays P1 (bool).

- 12-16 (lead): F29's crease vertex in live (3.072, ±1.179, -43.889), a 2-valent split of the round's contact edge at ~0.51 of its length with no input edge near, is a Parasolid blend-patch artefact: not copied (no checkable rule from one sample). The remaining 2-edge/2-vertex gap is P3 until another live capture shows the same rule.

## 12-16: Trim hover on a lone arc (lead)
Under Trim a lone arc lights whole, like a lone circle: anywhere along it, 8 px either side, at any zoom (live2 2D map hms1216-trim-*: the lit region is the arc itself, IoU 0.84-0.88). The 1215 "+30..+40 only" / "never lights" results came from the live runner walking 9 px steps where a single move was meant; live lights only when the pointer rests 1-2 steps on the band, a pick lag we don't copy. Those 20 hms1215-trim-* seeds are dropped, not relabelled.

## 12-16: live's one-event hover lag (lead)
Live Trim lights only on the second pointer event at a target (a lone jump stays dark; any second event, even a 0 px repeat, lights it). That is a pick lag, not a rule: Noshape lights on the first event. Live probes of what a position lights use a jump plus one 0 px repeat event (live2 runner 12-16.1); pure single jumps measure only the lag.

## 12-16: gates check saved documents (lead)
bool's gate (42fb2081) regenerates documents saved by main's build with the branch's build, and FAILs on any feature that was Ok with all its picks on main and loses a pick or stops being Ok. A change that renames results for an unchanged pick is a P0 (12-16: 3f28e0aba6 broke the impeller's saved F29 pick; fixed 804375cab4).

## 2026-12-16 20:xx UTC: a slowdown vs v0.4.89 on a feature still faster than live is P1 (amends the 12-15 07:0x ruling)
BSURF-TANGENT-SPEED: singularities' Boundary surface went 415 -> 1176 ms with core's tangency fix 84cda66bff, but live takes 1370 ms (live2, median of 3). A feature 20% and 0.1 s slower than v0.4.89 that is still at or under live's time is a P1, worked after the P0s; one slower than live stays P0. The release hold rule (vs the last release) is unchanged.

## 2026-12-17 18:5x: Fillet with smooth edges among the picks (dock, core)
- The user's dock (built and saved in live) shows live keeps a smooth picked edge in a mixed pick: its saved names match the result that keeps them (v0.4.102). Until a live capture shows otherwise, a mixed pick keeps its smooth edges in the operation as v0.4.102 did; only a pick of smooth edges alone fails with "Could not fillet smooth edges." (fillet-smooth-mix-1217's "dropped" is re-checked on a synthetic analogue: a groove round's tangent edges picked with the rim's sharp edges).
- The smoothness test samples along the whole edge, not one point.

## 2026-12-18 08:2x: Tools whose faces nearly touch the part; wrong parts never pass silently (bool, core; CUT-FADING-TOOL-ADDS)
- Tools we build ourselves (fillet/round tools, fading tips) put the faces they share with the part exactly on the part's own surfaces, or push them past by at least 10 µm (the usual tool overshoot). No faces 0.1–10 µm off the part: OCCT's cut goes wrong over the whole tool there (trunk-hanger tool 0 adds 178.6 mm³). Owner: core.
- A Boolean whose result has inside-out split faces (negative area) never returns that part. It retries on the next route, and errors with the feature's message only if every route fails. The check covers split faces only, so it stays cheap. Owner: bool, after partial vanish.

## 2026-12-18 09:3x: a new kernel function used by one feature only lands without bool's gate (amends 096f115deb)
New C++ functions anywhere in crates/kernel/cpp, called only from one non-Boolean feature's own path (for example Move face's fallback slab extension in build.cpp, core 0c98baa4), land under the same conditions as chamfer/fillet-only changes: a full parity run at 0 new differences, the kernel and model crate tests, and a g++-13 build. Changing existing code that Boolean, Shell or brep results run through still gates.

## 2026-12-18 17:5x: Mac timing runs hold one lock

Every timing run on a Mac (qa's featms/cut A/B, core's and bool's A/Bs, any agent's) holds `~/noshape-host/timing.lock` on that Mac for its whole duration (macOS has no flock(1): run it as `~/noshape-host/tlock.py <cmd…>`, on both Macs), so no two timings overlap. Builds still go through the slot; a timing run outside the slot still takes the lock. A/Bs alternate A B rounds. (qa 12-18: a core impeller timing outside the slot skewed the v0.4.104 cut A/B.)

## 2026-12-18 21:3x: Shells whose walls are exactly t or 2t thick

Shelling where a wall is exactly t (or 2t) thick, so an offset coincides with the opposite face (fuzz 26e0, 08f5), is parked as P2 SHELL-EXACT-T-WALLS (bool). First the slab route must fail fast there: detect the coincident offset up front and give the error in well under a second instead of 28 s of failing fuses. Then grouped slab fuses.
Amended 21:4x: no sound early test exists (a t/2t check lost 14 corpus builds incl. 1b21da33; the slab route builds both and only the final kept-area check refuses), so no fail-fast; grouped slab fuses next, and the P2 fix makes them fast.

## 2026-12-19 00:2x: the Macs take agents' default builds (user)

User 12-19: route agents to the Macs. Each Mac keeps ONE 6-job slot at nice 19 (half the Mac; never more). rb-hosts: psui* → ymini, core* and skasm* → ymini2; bool stays on vibe2, qa and the rest on vibex9. When a Mac's slot queue (~/noshape-host/slotq) is 2+ deep, use NOSHAPE_RB_HOST=vibex9. Linux-only work stays on Linux whatever the default: private docs (vibe2/local only), ui-parity replays and app shots (vibex9), x86 numbers matching CI.

## 2026-12-19 05:1x: shared kernel topology/naming code needs bool's gate

A change to kernel code every part goes through (common.cpp shown_topology, face joining, naming) is not a one-feature function: it lands only after bool's gate (tools/bool/gate.sh <sha>: every corpus + parity56 at 0 new differences, Shell timing step) plus full parity at 0 new differences, kernel/model tests and g++-13. The author runs the gate (core may run gate.sh itself, in vibe2's slot after bool's queued gates).

## 2026-12-19 07:3x: a slowdown from a parity behaviour change is not a cut hold

When a feature is slower only because a parity fix changed its input (the same input on the old build is just as slow, shown like for like), it doesn't hold a cut: qa records it in the verdict with the like-for-like numbers, and the waste, if any, is a P2 ticket. Example: cli-suppress-segv Fillet 5 (smooth picks left out per live fillet-smooth-mix-1217; the parent given the same 3 sharp edges takes 2423 ms; with core-f5 633 ms). Work that fails anyway must still stop at its bound (core-f5's skip of retries that run out too).

## 2026-12-19 08:1x: a face that splits keeps its references through its pieces

When a change splits a face that stored references name (core SNC: impeller sketch-circle side → 4 pieces), the pieces are named Split{parent: old name, k}, and a reference to the old name resolves to all its pieces (as live's Move face 1 picks all 4). The lookup that strips splits at every depth is a last resort, used only where nothing resolves today, so existing documents don't change. Lands only with the saved-doc corpus, the saved copies of the affected docs and full parity at 0 new differences.

## 2026-12-19 08:3x: hover lights after a rest of at least ~50 ms

Our fast-move hover pause (Onshape's 5 × the average pick time) is floored at ~50 ms: with our fast picks it was 10–25 ms, so a line lit mid-approach and its glyph row landed under the click, where live lights 52–132 ms after the pointer rests (live2 hm1219-s7sel; psui s354/S2). The floor is behaviour parity, not a slowdown target.

## 2026-12-19 08:5x: topology changes to saved documents go behind a legacy flag (amends 9371ddf52a)

A change that alters the topology saved documents were built on (core SNC: imprinted arcs splitting a sketch circle's side face) goes behind a ScopeRule legacy flag, as legacy_stub_joints: documents saved before it keep the old topology and every stored reference; new documents (and live imports) get live's topology. Split names can't keep later split ordinals once topology changes (impeller Delete face 2), so 9371ddf52a's naming/lookup approach is dropped for this case. Lands with the saved-doc corpus, the affected saved copies at 0 differences, and full parity.

## 2026-12-20 05:3x: no accepted Ok→Error on saved documents (lead)
- A parity change that turns a saved document's feature from Ok to Error (directly or downstream) is never accepted in qa's lists: it goes behind a ScopeRule legacy flag (5b3a84a737), so saved documents keep the last release's results and new documents get live's. okerr-accepted.txt stays empty of such rows.
- First case: core 1d20689cbf (Fillet leaves smooth picks out): cli-delete-gpf Chamfer 4 / Shell 3/5 and cli-72L-died rows, accepted 12-19 06:2x in accepted.txt; superseded, core flags it.

## 2026-12-20 08:4x: Parasolid approximation splits are not parity targets (lead)
- A face split that comes only from Parasolid's own approximation of an edge (no rule on the exact geometry reproduces live's split points) is not chased, when volumes and downstream results match. Record it in the parity notes as a Parasolid artefact.
- First case: c2-impeller-loft #31 "Extrude impellerraum" (live 59 faces from 12 split points on imprinted channel edges within 0.3 µm of R29.5; ours 48; same volume). core takes the impeller speed gap instead (5985 vs live 2568 ms).

## 12-21 Worktrees and copies are deleted when done (user)
User, 12-21: "Obviously clean shit up when you are done with it … Why would we keep stuff that we no longer use."
- In the same turn a change lands (or is dropped), its agent removes the local worktree AND its copies on every host (~/agents/<name> on vibe2/vibex9, the Mac's ~/noshape-host copy).
- Parked work is committed and pushed as a branch `parked/<name>`; the worktree is removed. A branch costs nothing, a checkout ~1.7 GB.
- At most 3 local worktrees per agent: current work, its handoff tree, and one tool tree where its scripts need a fixed path (qa's bisect/suite trees, bool-gate-base).
- The lead removes anything left behind (no changes, nothing running, work landed) at every sweep, without asking.

## A Shell thicker than a bend's radius: refuse fast with the reason (lead, 12-21)
USER-FLOW-3's Shell 1.5 mm folds where the sweep's tightest bend is 1.487 mm (an exact sweep model independently gives 1.492). Live refuses it.
- When a proven offset fold (wall t > the bend's exact radius on a kept face) makes the result impossible without trimming, ours refuses too, with Onshape's error and a fast stop. Not after 30-60 s of other routes.
- Trimming a folded offset (the Shell as the solid minus its erosion) is a real capability, but a large one. It is parked as a P2 ticket and isn't a parity target.
- Any thickness without a fold must build (e.g. 1.4 mm on the same part), proven valid, with walls at t and the volume checked independently.

## USER-FLOW triage: one replayer, claimed fixes (lead, 12-21)
psui and skasm both fixed s111 and the run.py env limit on USER-FLOW-3; skasm's copy was thrown away.
- One agent replays each USER-FLOW take and posts the step list (step, area, first diff) in the relay. Others don't build to recount; they read that list.
- A diff is fixed by its area's owner: sketch steps skasm, UI and look psui, model features core, Boolean/Split/Shell geometry bool.
- Before fixing a diff, claim it in the relay with its step number; a claimed step is not fixed by anyone else.

## Correction to 818fbda922: folded Shell offsets are trimmed, as live does (lead, 12-21)
In USER-FLOW-3, live builds a 2.5 mm Shell on the split face (s444-453), through the sweep's 1.487 mm bend. So live trims folded offsets, and 818fbda922's premise was wrong.
- Trimming a folded offset (the Shell as the solid minus its inward erosion) is required for parity: P1, not P2. Ours builds any thickness live builds, with a valid result, walls at t and the volume checked independently.
- Where live refuses (USER-FLOW-3's 1.5 mm, s459) and a correct result exists, ours builds it (parity rule); a thickness with no valid result refuses fast with Onshape's error.
- Order: the 34128ac8/bdf2 regression lands first; then the trimmed offset.

## vibex9 gone for good (user, 12-21)
- Main's watcher runs on vibe2, light: T0 only, nice 19, 4 jobs, behind the land queue (which tests each change's crates, clippy and T0). T1 runs on all 3 OSes in CI every 3 hours on last-green. vibe2 has no GitHub credentials: the watcher's pushes (last-green, AGENT_API regen, single-culprit revert) go through land-relay.sh watch on the lead's machine.
- vibe2 is the only Linux build host. Heavy runs (gates, replays, suites, compat) go through its one slot, the land queue first; replay only the steps being fixed. Crate tests and timing stay on the Macs (ymini for psui, ymini2 for core/skasm/bool builds), within their slots.
- qa's uflow-watch runs once per release candidate, not on every green.

## Onshape REST calls: batch, and stop at the first refusal (lead, 12-21)
live2 sent /featurescript one call per edge and retried after a 503; the account was blocked on that endpoint for about 24 h (until about 12-22 21:10 UTC).
- One script per question that reads every edge or face it needs, not one call per entity. Say in the relay how many calls a job needs when it is more than about 20.
- On the first 429 or 503: stop, note any Retry-After, report it. No retry loop, and no moving the same calls to the second account (it is for release captures only).
- 01-01 (lead) That stop holds for every call, also the recorder's own from the page (copy, list, read and delete a tab): a shared stop file that the recorder and every REST script read before each call. A take in progress may still end and delete its own tab. Takes start again when the Retry-After time is over and one small run after it has met no 429.

## Mac slots: overflow goes to the other Mac (lead, 12-21)
ymini2's slot was 3 deep at load 21 while ymini stood idle (vibex9, the old overflow host, is gone).
- core, skasm and bool build and test on ymini2; when its slot queue is 2 or more deep and ymini's is empty, use `NOSHAPE_RB_HOST=ymini` for that run. psui does the same the other way round.
- Timing under the tlock keeps its host: compare only numbers from the same Mac.

## The scenario score comes from a sample; the full suite rolls (lead, 12-22)
A full ui-parity run is 10,496 takes, 63-100 h of vibe2's only slot. That would starve gates and replays for days.
- Score: a random sample of about 1,000 scenarios, one take each, drawn per area in proportion to its size with at least 60 per area (or all it has). Fixed seed, list saved, one pinned green. SCORE.md gives the match rate WITH its 95 % margin and the word "sample"; never compare it with the 12-08 row as if both were full runs.
- The takes that never ran follow at low priority, one part (at most 90 min) at a time, only when nobody else waits for the slot. Then the rest rolls the same way, oldest result first. Each take's last result and its green are kept.
- A new score sample about once a week (same list, so changes are real), and the drawing takes whenever drawing export is scored.

## Mac build folders: a cap per Mac, and idle for 24 h goes (user, 12-22)
User: "ymini2 should be 150 max, ymini should be 300 max … It can keep it for however long it wants, it's based on cap, not based on days."
User, about 02:10 the same night: "Actually 1 day idle gets deleted rule was fine too."
- `~/noshape-host` holds at most 150 GB on ymini2 and 300 GB on ymini. Whatever nobody used for 24 h is deleted, whatever the size.
- Over the cap, the least recently used goes first: incremental sessions, target dirs, whole agent copies, tmp entries. Never what a running or waiting job uses, never `occt/`, `opennurbs/`, `src/`, `build/`, `parity/`, `*-keep/` (these count towards the cap, so agents clear their own).
- It replaces the earlier 120 GB cap, the 6-12 h rules and the clearing of `*-keep/` after 2 days. The lead's mac-guard unit checks every 15 min.
- Unchanged: an agent removes its own copies when its work lands or is dropped (12-21 above). Reuse one worktree name per Mac, so the kept build files are used again.

## spark, a new build host (user, 12-22): in use since 02:53 UTC
User: "it should utilize it as much as possible. Just like other machines." `ssh spark`, user noshape, aarch64 Ubuntu, 10 cores, 16 GB RAM.
- It's the user's PRODUCTION machine. Only the `noshape` login; never the user's own account, sudo, the `sc-*` services or system settings. A guard kills our jobs when free RAM is low and holds new ones (`/run/noshape-hold`): rerun them, never work around it.
- GPU: blocked for noshape in the system. On 12-22 02:47 our render tests picked the production NVIDIA GPU and caused a GPU fault there. Never ask for the block to be lifted. Drawing goes through lavapipe on Vulkan (68 of 68 render tests); `WGPU_BACKEND=gl` fails there.
- noshape-render, noshape-scene and app tests count on spark only once a T1 passed under the block without "skipping". ui-parity replays: compare a few takes with vibe2's first.
- Order of moving in: nightly T2, then crate tests and suites (`NOSHAPE_RB_HOST=spark`, the overflow when a Mac's slot queue is 2+ deep), then Boolean gates with a baseline made on spark. If the lead says stop, stop at once: it means production is affected.
- Builds slow production's image models by about 3-6 %, tests by about 2 %: one heavy job at a time, no exceptions.
- On spark `~/bin/slot` is for replays, suites, gates and timing only. Crate tests and builds go straight through `cargo` (its wrapper runs one at a time with 8 jobs, beside the slot's job), never through the slot. The 10 cores and 16 GB stay the limit for both together: use 3 replay apps at most.
- For: cargo check, clippy, crate tests, full suites, the nightly T2, Boolean gates, ui-parity replays once drawing is checked there. One heavy job at a time (`~/bin/slot`), one cargo build at a time (the cargo wrapper).
- Not for: x86 release builds and their final checks, private docs, a before/after comparison with one side on another host, speed numbers compared with other machines.
- C and C++ (OCCT, OpenNURBS, our kernel) build with `-ffp-contract=off`, as on the Macs and in CI: gcc on aarch64 fuses multiply-adds by default.
- Its home is cleaned like the Macs': idle 24 h, cap 480 GB.
- rb.sh's default host and fallback is vibe2 (vibex9 is gone).
- **2026-12-22 08:06, builds go to the idlest host by themselves (user's utilization check).** When its own host (a Mac or
  spark) has runs waiting, `rb.sh` sends a plain cargo run to the least busy of ymini, ymini2 and spark, and prints where it went;
  a cold worktree there starts from the newest copy on that host. Scripts with one host's paths, `--release`, timing, x86 and
  private docs stay: for those, name the idler host with NOSHAPE_RB_HOST when yours has a queue. spark's `slot` starts plain
  cargo runs at once (the cargo wrapper queues them), so only replays, suites, gates and timing hold it. The sweep flags a host
  that idles while another has a queue. Work that needs neither x86 nor private docs goes to spark before vibe2.

## 2026-12-22 16:20, a second take doesn't catch a recorder's mistake
Two takes with the same reader repeat the same misreading (drw-dimension-text-above-below s9: a dimension's orange text
read as a picked edge; the drw-vprops-*-ok takes: the sheet misplaced while a dialog is open). Before a surprising
recorded state changes our behaviour, confirm it once by another reading: the shot's pixels, or live's own state. When
a reader's fault is found, list the takes it touched, and check whatever we already coded from them.

## 2026-12-22 19:09, a fillet's land compares every document's volumes
Core's IMPELLER-43 passed g++-13, clippy, all tests and full parity while the impeller's part had vanished (2.26 mm³ left of
119,957, status Ok). Parity lists only what doesn't match live, so a shape that changes inside its band, or in a feature live has
no number for, doesn't show. A land that touches how fillets, chamfers or Booleans build also compares the volume and face
count of every feature in every document, main against the change (core's volall.py, qa's shapes.py), and explains each
difference. A new way to build a body checks its result's volume against bounds from its inputs before it says Ok.

## 2026-12-22 19:11, spark replays run 6 apps at a time
qa ran 12 takes at 6 and at 3 apps wide on spark with one binary: the same states in all 12, 9.7 GB at most without cache,
416 s against 575 s. Replay tickets on spark run 6 wide (`xargs -P6`, uishards-part.sh 6), still one job in the slot, and
timing runs still have the host to themselves. vibe2 stays at 3. A take that differs while a build ran beside it is run again
before it counts.

## 2026-12-22 23:08, answers to bool (lead)
- SHELL S2 goes on with bool's plan of 21:15: the 20 fold cases, both new tests and g++-13, then the 211-case corpus on vibe2 (no case newly fails; 9aeab740 and 13186b07 back near S1's times), then the full gate. Hollows sealed off from the opening stay solid in S2 because live's rule isn't known (at 2.5 mm live takes out one of 7.197 mm³ and leaves 74 mm³ of others solid). This is an open parity difference with a P3 ticket, not a chosen deviation.
- cli-fillet2-segv's fuse (1.2 -> 1.6 s, declined on purpose, live errors there) is closed as it is, as long as it is under 20 % or 0.1 s slower than the last release in qa's cut comparison.
- corpus cases whose origin isn't traced count as private: vibe2 and the local machine only, never spark or a Mac.
- **F197-IS-OUR-OWN (12-30):** qa's `rust-zero-solid-f197` is traced: our own random-operations test made it here on 10-29 from an empty document (69 steps, milliseconds apart, nothing imported; f197 is the build it ran on, as in its sister tickets). Not private: it may run on every machine and its test shape stays in the repo. Before calling a document private, read its first steps in its history.

## 2026-12-22 23:44, the Boundary surface builder needs no bool gate (lead)
A change confined to the held Boundary surface's builder (op_coons_held, called only by the Boundary surface feature) lands like
the fillet builders (096f115deb): kernel and model tests, full parity, g++-13, and shapes.py over all documents with each difference
explained. If it touches a helper that anything else calls, it goes through bool's gate.

## 2026-12-23 00:31, Undo after Move to new subassembly stays (lead)
Live offers no Undo after "Move to new subassembly" (Undo is off, Ctrl+Z does nothing; behaviours.md 24166). Ours undoes the move.
A missing undo is a shortcoming, not a behaviour to copy, so ours stays. SUBASSEMBLY-MOVE-UNDO is closed; the replays count this
difference (Undo on for ours only, after this command) as accepted.

## 2026-12-23 01:39, a face seen nearly edge-on can be picked (lead)
Live's five takes of a face 2 to 6 px high show no consistent rule, and a step's riser that thin can't be picked there at all. Ours
takes the face under the pointer. Not being able to pick what is under the pointer is a shortcoming, so ours stays; THIN-FACE-PICK
and EDGE-ON-FACE-PICK's s60 are closed. Its s14 (which edge's midpoint a click on the nearly edge-on front face takes) stays open.

## 2026-12-23 02:14, the volume check after a blend's Boolean stays in v0.4.110 (lead)
On qa's imported impeller part one fillet takes 2.06 s against v0.4.109's 1.61 s with the same result: the check from 8215691d13, which
keeps a Boolean that lost material from ever counting as Ok. In the documents it costs at most 54 ms in the features measured. It
guards against wrong bodies, so it doesn't hold this cut. Making it cheap on imported parts is a P1 for the release after it, and it is
never removed or skipped for speed.

## 2026-12-23 02:31, every feature timed before fillets, Booleans or volumes land (lead)
A land that touches fillets, chamfers, Booleans or volume readings runs tools/parity/feature_times.py over every document, A being the
last release's released CLI, B the change's release build, on the same quiet Mac (two parts side by side at most). SLOW, STATUS and
NOT MEASURED rows are fixed or explained before it is queued. qa runs the same for every cut. It comes on top of shapes.py (056dbba9e8).
Private documents are timed on vibe2 only.

## 2026-12-23 03:15, a held candidate gets only its fixes (lead)
When qa holds a candidate, the next one is the same commit plus the fixes for what held it, on release/v<version>
(cut-release.sh branch), not a newer main: what has been checked stays checked, and only what a fix can touch is run again, with CI on
all three systems on the branch. The fixes land on main as well, and what landed meanwhile is the next release's. v0.4.110 is
0c19c020e5 plus core's fix for the failing fillets, and ships when qa's GO is there, whatever the hour.

## 2026-12-23 03:58, spark runs one heavy job at a time, each capped (lead)
Replaces the 12-22 rule of a cargo run beside the slot's job: together they filled our 16 GB at 03:23, and the kernel killed jobs and the
tunnel. `~/bin/slot` and the cargo wrapper now share one lock, take turns, and each job runs with 14 GB at most (`~/bin/capped`), so
one that needs more dies alone. Start nothing heavy on spark around them. A spark result with "Killed", signal 9 or exit 137 in its log
doesn't count, nor does anything that ran there on 12-23 between 03:23 and 03:34: run it again.

## 2026-12-23 04:52, our memory limit on spark is 24 GB (user)
Up from 16 GB; each job gets 21 GB at most (`~/bin/capped`), still one heavy job at a time. The production guard is unchanged: under 15 GB
free on the machine it kills our jobs and holds new ones until 35 GB are free, so a job killed there is run again and never counted.

## 2026-12-23 04:58, vibe stays free (user)
vibe, the machine all agents run on, is for editing, git, small scripts and live's recordings. Builds, test suites, corpus and shape
walks, knurls, timings and anything that needs more than a core for more than a minute run on vibe2, the Macs or spark; private documents
on vibe2, as a mode-700 copy. What an agent opens it closes when it is done: browsers, displays, servers, loops. live2 has one Chrome per
lane (56 had piled up with 18 GB: chrome.sh now refuses a second) and restarts each lane's Chrome once a day between two takes.

## 2026-12-23 10:20, Noshape gets its own look (user)
Behaviour stays Onshape's: clicks, menus, shortcuts, wording, order, snapping. The look becomes our own, fully themeable: colours,
opacity, type, spacing, rounding, shadows, icons, and the 3D view with its hover and selection colours. Plan and rules: docs/DESIGN.md.
Two new agents: design (tokens, components, gallery, screens) and look (icons, 3D view, view cube). Work whose only aim is to match
Onshape's look stops now, and its tickets close as "own look"; which state shows when stays behaviour. Releases keep today's look until the switch-over.

## 2026-12-23 11:09, a change to how areas and volumes are summed needs no Boolean gate (core)
A change in the kernel's common.cpp that only spreads the measuring of areas and volumes over cores needs no Boolean gate when every value is
bit for bit the same as main's on every document, with one thread and with all. Full Mac parity, kernel and model tests, g++-13, shapes.py and
feature_times.py still apply (Booleans and blends call these sums to accept a result). One value that differs in the last bit brings the gate back.
- **The Boundary surface's new blend comes back with one exception** (lead, 12-23 14:13): studios saved with the older rule for a revolve's edge
  directions keep the old blend, all others get the new one. c2-surf-workshop-singularities may end 0.5 % from Onshape (was 0.1 %): its Loft 3 is
  short, which is its own ticket (P2) and the next one after the blend. Before it lands: core's patch check over both saves of every document,
  old against new; any other patch further from Onshape than before stops it. That check runs for every change to a surface builder from now on:
  a status that stays Ok says nothing about a wrong shape (v0.4.111's NO-GO).
- **spark: builds and replays take turns** (lead, 12-23 14:35): plain cargo builds and tests now queue first come first served, and after each slot
  job the waiting builds have 20 minutes before the next ticket starts. So neither starves the other; no need to wrap a build in a ticket.
  A build wrapped in the same ticket as its own replays is fine too. Tickets stay at 90 minutes at most.
- **One COINCIDENT, not two** (lead, 12-23 16:04): Onshape adds a second identical Coincident each time an end is dropped on the edge it already lies on. We keep
  one: the copy holds nothing, and deleting one of two tiles that look the same changes nothing on screen. The replayer counts identical
  constraints on the same entities once, on both sides; a missing or different constraint still counts.
- **Feature icons follow the user's mockup** (user, 12-23 17:3x: "I actually liked the fillet, chamfer and draft icons I set, you should base the
  style of the 3d icons around them"): the rule is in docs/DESIGN.md "Icons". Where an older icon rule there (tones 1.5 units apart, 3:1 for the
  secondary tone, bodies in thin parts) disagrees with those three icons, the icons win. Fillet, chamfer and draft are redrawn as in the mockup.
- **Planes are almost square** (user, 12-23 17:40): in the new look a datum plane's corners are only slightly rounded, about 1.5 % of its shorter side (a theme value).
- **No dead space between neighbouring items** (user, 12-23): docs/DESIGN.md "Components". Rows, tabs, menu items and buttons without a divider between
  them share the gap as hit area; the gap between their hover shapes is visual only. A test per component walks the pointer across the group.
- **No dead space between the rows of a form either** (user, 01-02, with pictures of the Configurations panel): switches, dropdowns and fields one
  below the other share the space between them as click area, docs/DESIGN.md "Components". In the shared form row, both looks, every dialog and panel.
- **What a saved pick follows** (lead, 01-02, from live's takes): a pick keeps every later piece of what was picked, also when the edge or face is cut in two
  later (live rounds both pieces), and never takes in an edge or face that wasn't part of it. What can't be told for sure is missing, never another piece.
- **Dialogs don't slide in** (lead, 01-02): a dialog, popover or menu stands in its final place from its first frame, both looks. While dialogs slid, a normal
  90 ms click started right after opening was lost in 11 of 20 tries (the button had moved on before the release). Motion stays for a toast, the camera, a spinner.
- **Hover and selected switch instantly** (user, 12-23): no opacity or colour transitions between an item's states, docs/DESIGN.md "Components".
- 12-23 22:38: cli-suppress-stall's Chamfer 6 (0.39 -> 1.2 s, an error in both versions) doesn't hold v0.4.112: the check that rejects
  OCCT's invalid cut is right, the extra time is its 1 µm retry, and no real document is slower. bool makes the retry cheaper
  after the cut, with its own gate. Every other feature stays under the 20 % / 0.1 s rule.
- 12-24 00:44: Shell's shell2c (483fa7016d) lands for v0.4.112 although two of the 211 Shell cases break the gate's speed rule (9488beaf16edb737 +0.2 s
  and 0b0f65ef84ee7747 +0.15 s by the clock, same results): no feature of 191 documents is slower, all cases together are faster, and cli-shell-gpf's
  Shell 3 goes from 3.10 back to 2.12 s. bool takes the cost of the second try out in its next gate.
- 12-24 08:29: **Work never waits for the user** (user, 12-24: "DO NOT HOLD WORK. Fix the bugs if there are. You are supposed to work autonomously"). A declined tool
  call skips that one call, not the job; bugs get fixed, releases go out once green and qa's GO is there, agents always have a next task.
- 12-24 08:29: v0.4.112 is cut from main for 17:00, not from release/v0.4.112: it needs FILLET-FACE-PROPAGATION-DUCT (core), both Shell race fixes and bool-late's Shell times
  (within 0.1 s of v0.4.111). If bool-late's gate fails, the release branch keeps v0.4.111's Shell plus the first race fix (682dedcc15).
- 12-24 08:35: **Loss of ~/agents on vibe2 and spark (08:32:52)**: a cleanup script without a name ran `rm -rf ~/agents/`. rb.sh copies come back with the next run; kept data comes back from its owners
  (corpora: bool; qa-keep: qa). A failure there after 08:32 that names a missing file is this, not the code. From now on: 1) a script that deletes takes exactly one name, refuses an empty one,
  `.`, `..`, a slash or a wildcard (`${1:?}`), prints the full path and its size first, and never runs on more than one host in one call; 2) data that can't be built again (corpora, recordings,
  kept inputs, timing scripts) lives in `~/keep/<agent>/`, outside ~/agents, which only its owner deletes from; ~/agents holds only what a build brings back; 3) the corpora and such inputs have a
  second copy on another of our machines (private ones: vibe2 and the local machine only).
- 12-24 09:18: **Hover shapes never touch** (user): neighbouring items show 2 px between their hover and selected shapes (token `item-gap`), only drawn, never dead: docs/DESIGN.md "Components".
- 12-24 10:52: **v0.4.112 goes without bool-late** (its gate: the cup with a thin hose then takes 27-30 s, against 1.3 s). Main's Shells of four crash-test documents stay 0.1-0.3 s slower than v0.4.111's
  (cli-suppress-stall Shell 3 95 -> 374 and Shell 7 156 -> 343 ms, cli-suppress-segv Shell 6 82 -> 181, cli-delete-crash Shell 1 411 -> 548, Shell 2 219 -> 353): exempt from the speed rule for this one
  cut, because the same code builds Shells that failed before, takes out a crash, and no other of 195 documents is slower. bool brings them back for the next release: P1.

## 12-24 15:11: an inward Shell that opens nothing is an error, as in live (lead; bool)

- A Shell whose walls fill the whole part came back Ok as the unchanged part (15 of the 211 cases, and one less a sliver). Live says "Could not shell part with selections." (a 40 mm cube fails from
  20 mm walls and builds at 19.9 mm). Ours says the same, from the release after v0.4.112. This is the one allowed Ok -> Error of a Shell: nothing is lost, the part was never hollowed.
- Still Ok: a closed hollow behind a rim that stays whole (a sleeve on a block), any opening however narrow, and several removed faces of which only some open.
- The gate lists every case, public document and private document that changes, by name; each must be a Shell that hollowed nothing. In a saved document the features after it must come out as before.

## 12-24 15:58: two last Shell questions of v0.4.112 (lead; qa's GO on 9dae17cfa8)

- c2-config-parts-links, Shell 1 mm at (2.0187, 3.0002, 1.8098): 0.75 -> 1.56 s, same body. Over the 20 % / 0.1 s rule, exempt for this one cut: it is one of 1,688 test picks, in no saved document,
  and none of 253 documents is slower but for the Shells exempted at 10:52. bool brings it back with them for the next release: P1.
- motor-mount-jack, Shell 1 mm inwards at (0, 0, 113.494): an error in v0.4.111, now Ok with its opening whole. Not a wrong body: the removed cone face is nowhere more than 0.71 mm from a face that stays, so
  1 mm walls cover all of it, and the rest is hollow with full walls. It is the closed hollow behind a whole rim that live makes of the sleeve on a block. Live hasn't been asked for this shape itself.
  The refusal of Shells that open nothing must let it through.

## 12-24 16:17: Shell walls that exactly touch (lead; live2's takes shell-walls-fill-1224, shell-walls-touch-1224; adds to 15:11)

- Inwards, with nothing left to hollow: walls that meet along a surface are Ok and leave the part unchanged (plate 3 mm at 1.5, box 40 x 30 at 15, cup 2.25 at 1.125); walls that meet along a line are the error
  "Could not shell part with selections." (cube 40 at 20, box 40 x 40 at 20, cylinder d40 at 20). Any thicker is the error in both.
- Walls that meet in a single point: the error too (live2, same file).

## 12-24 18:11: the refusal of a Shell that opens nothing stays narrow (lead; narrows 15:11)

- It turns a Shell down only when the finished body is the part again but for a sliver: less than 0.1 % of the part's volume taken away. A Shell that took more away is never turned down by a test for openings or hollows:
  three right Shells were (a sleeve on a block, a countersink, cli-chamfer-hang-pre's Shell 3 with 76 cm3 hollowed out), and another way then built a wrong body.
- Comparisons of Shells and Booleans run over all saved documents: bool's 195 and qa's 25 further ones.
- 12-24 18:43 **c2-config-parts-links, 1 mm Shell inwards:** v0.4.113 may ship it at up to 2.3 s (v0.4.111 1.03 s, v0.4.112 1.91 s, same body) if bool has no sure fix by the 20:30 freeze. This one Shell only; it is bool's first job for the release after that, and that release needs it back near v0.4.111's time.

## 2026-12-24 21:12, spark is closed to our jobs (lead)
spark, the user's production machine, restarted at about 08:18 and stopped answering at 21:04; image generation was out each time. The cause
isn't known: at 08:18 none of our logs shows a job of ours running there (the gate had ended at 07:38), at 21:04 an app build had just started. Until the lead reopens it: no build, slot ticket, replay, sync or retry goes there, also
when it answers again. The Boolean gate never runs on spark again. Its work goes to vibe2 (x86, private docs, app pictures) and the Macs.
An agent that sees a host restart by itself tells the lead at once.

## 2026-12-24 22:19, spark is open again for small jobs (lead)
Replaces the closing of 21:12. This evening's stop was spark's network (21:04 to 21:42): the machine never restarted, our jobs ran on through it, and
image generation has run normally since. Why it restarted at 08:18 this morning is still unknown. So: crate tests and replays may run there again,
one at a time within the limits (10 cores, 24 GB), through the queue. The Boolean gate, the T2 nightly and anything else heavy stay off spark. The
05:00 release's own checks stay on vibe2 and the Macs. If spark stops answering, start nothing again there and tell the lead at once.

## 2026-12-24 22:40, vibe2 is kept for the release until qa's verdict (lead)
Before each cut, from the time the lead says so until qa's verdict, vibe2 runs only the land queue, main's watcher, qa's release checks and the
Boolean gate for the candidate. Everything else (builds, tests, sketch-take players, pictures) runs on the Macs and, if small, on spark. In
force now for v0.4.113.

## 2026-12-24 22:55, a slower refusal on c2-extension-spring doesn't hold v0.4.113 (lead)
Two 1 mm Shells on this one part end in the same error as in v0.4.112, but take 8.1 s and 2.7 s instead of 0.1 s (qa, timed alone, five times).
No Shell that worked is touched, so bool's stack ships as it was checked. The fix is bool's first job for the next release, before the links
Shell. Widened at 23:0x, qa's
list complete: two more picks of the same spring (2.7 s) and two of rust-mirror-min (0.2 s instead of 0.1 s), all refusals too. Another part whose Shell takes 0.1 s and 20 % longer is reported to the lead before the cut.

## 2026-12-24 23:37, the v0.4.113 candidate is fb6ed5490a (lead)
Release branch release/v0.4.113. Main is open again for the release after it, land as usual; the land queue runs on vibe2, all other work stays off
vibe2 until qa's verdict. SHELL-PATTERN-SOMETIMES-REFUSED is in v0.4.112 too and doesn't hold this release; it is bool's first job for the next one.

## 2026-12-25 00:03, the land queue is held until qa's 49 takes are through (lead)
Queue changes as usual with land.sh of today's main: it queues them without the clippy run, and they are checked once the hold ends (about 03:00).
Until then run clippy yourself on a Mac or spark, never on vibe2. Hold and release: `~/land/hold` on vibe2, the lead's only.

## 2026-12-25 01:57, a paler greyed-out label does not hold v0.4.113 (lead)
Classic, dark: the Restore button of "Restoring changes into …" that cannot be used has its label at grey 234 instead of 213, on a fill of 241 (qa). Nothing else is affected; it ships.
The Classic rule (pixel for pixel v0.4.111) stands: design puts the old grey back, for Merge too, in the release after this one.

## 2026-12-25 02:15, app replays on spark play five at once (lead)
Three apps use under 5 of our 10 cores and 3 GB there. A replay job in spark's slot plays its takes with 5 apps side by side (xargs -P5), still one job at a time and at most 40 minutes. A take that times out or differs only at a timed step is played again with 3. Nothing else about spark changes.

## 2026-12-25 02:45, crate tests and clippy go to the Macs, spark keeps the replays (lead)
Seven replay and picture jobs wait on spark, the oldest for two hours, because whole crate test runs take turns with them. Until its slot queue is empty: clippy and crate tests on ymini2 (and ymini once qa has given its verdict); on spark only replays, pictures and the Linux app builds they need. Same limits as before.

## 2026-12-25 03:48, the dialog checkbox's label does not hold v0.4.113 (lead)
Classic: a dialog checkbox's label no longer darkens under the pointer and has 4 px more room on its right (look, 380 pictures against v0.4.111; from d1251f14d2 and c2ec03b057). Nothing works differently; it ships. The fix (5cb2a399c2) lands with look-screens for the release after.

## 2026-12-25 04:02, correction to 01:57: Classic's Restore label did not change (lead)
design played it with dark mode saved in the preferences, as users have it: v0.4.112 and main match pixel for pixel. The scenarios' "theme": "dark" switched only our colours, not the UI kit's, so qa's picture was a half dark app. Nothing is put back.
Dark comparisons save dark mode in the preferences from now on (the player's fix comes with design-screens).

## 2026-12-25 04:11, the part under the pointer after closing the BOM does not hold v0.4.113 (lead)
Closing the assembly's right pane with its button leaves the pointer over the model; v0.4.112 lights the part under it at once, v0.4.113 probably only at the next mouse move (a3531bfaf2: the strip now keeps the pointer from the model, as in the Part Studio). It ships; design fixes it for the release after, keeping clicks on the strip away from the model.

## 2026-12-25 04:19, v0.4.113 is cut: qa GO, CI green on three systems (lead)
fb6ed5490a, released from 9393a60cae.

## 2026-12-25 06:13, 33 fillet picks refused since 776a1a9002 are right, one stays open (lead)
Straight edges picked alone (no tangent propagation) that end at an unpicked arc curving into the part: Onshape refuses such a round and changes nothing (live's fillet-l-corner), so the 33 picks that built in v0.4.111 to v0.4.113 are not losses. No saved document has one. The list with a reason for each: vibe2 ~/keep/core/picks/refused-34.md (copy: /root/lead-scratch/refused-34.md).
Not exempt: c2-config-parts-standoffs, edge (0, 0, 0.125) with propagation. The old round was wrong, but a right one exists: a P3 ticket for core, to build it.

## 2026-12-25 06:13, library upgrades no longer restart our background units (lead)
At 06:10 the daily apt upgrade of this machine restarted every systemd-run unit from its first line. /etc/needrestart/conf.d/noshape.conf now leaves units named lead-, land-relay-, bool-, qa-, psui-, skasm-, core-, design-, look- and live2- alone: name yours that way. A unit's script should still skip work whose result is already there.

- 2026-12-25 07:25 OCCT patches 0043-0046 are installed since 07:25 on vibe2, the local machine, spark, ymini and ymini2 (old libraries kept as `.pre0043`); bool-endless may land. Main's tests pass with them. A like-for-like build of v0.4.113 or older takes its libraries from the `.pre0043` files.

- 2026-12-25 08:38 A fillet that fails in both versions may take up to 0.3 s longer than in v0.4.113: that pays for the new routes which make 121 failing picks work (c2-extension-spring 0.06 to 0.31 s and crash957-after-del-sk4 0.03 to 0.25 s pass). Above that the speed rule holds: c2-config-parts-screws (0.50 to 1.17 s) needs a fix before the 17:00 cut.
- 2026-12-27 13:55 One exception for v0.4.119: c2-valve-config's failing fillet on one face may be slower (3 mm: 0.92 to 2.33 s; 1 mm: 1.4 to 3.5 s), as it fails in both and undoing 9d29cdd10a would lose the goggles fillet. The 0.3 s limit stays for everything else; the fix is FILLET-FAILS-SLOWER-VALVE, due 05:00.
- 2026-12-27 17:25 crash957's face (-13.2933, 0.5, -10.2873) may take about 0.5 s longer to fail at 3 mm (0.48 to 0.97 s): the same face builds for the first time at 1 mm and needs that much work. A new fillet counts for more than the time of one that fails. The 0.3 s limit stays for the rest (c2-surfaces-lofts-projected, c2-config-parts-nuts, c2-opt-loft-periodic-trim-thin must get under it).
- 2026-12-27 18:32 crash957's face (26.0039, 9.0303, -6.9026) may take about 0.8 s longer to fail at 1 mm (0.25 to 1.04 s): with the same work limit it builds rightly for the first time at 3 mm. Core shortens it in the next release by stopping as soon as a fuse loses the whole part. No other face gets this.
- 2026-12-25 11:55: **A feature's result never depends on what the session did before.** Anything kept between features or runs may only be looked up by the inputs it was worked out from (bodies, parameters), never by feature type or order. Case: the late-decline list of the Boolean, kept per session since 315226fd94, sent later features to OCCT after a deleted one; it now lasts for one feature (core, parked/core-regr). If that costs time, key it by the input bodies instead of widening it again.
- 2026-12-25 12:15: v0.4.114, fillet picks at 1 mm that are refused now and were Ok in v0.4.113: **cli-suppress-stall** face (20, -20, 0.2467) with and without propagation and **cli-delete-crash** face (20.0141, 24.7546, -3.9847) with propagation are exempt by name: v0.4.113 built broken bodies there (7,871 to 83,171 mm3; 41,203 to 4.9 mm3). **c2-loft-paths-guides** faces (+-4.5545, -420.7936, 115.7121) hold the cut unless core shows v0.4.113's body to be wrong.
- 2026-12-25 12:19: v0.4.114: **c2-loft-paths-guides** faces (+-4.5545, -420.7936, 115.7121), 1 mm with propagation (2 picks), is exempt too: v0.4.113 left the back arc of the top edge sharp (its new faces shrink to a point, slit in the mesh) and its volume was wrong (+225.7 mm3 where about -11 is right; core). The candidate 9092bc31ff needs no fix.
- 2026-12-25 16:26: v0.4.114: **hm1224-lowlevel** (s107, s133: a level line across an upright one drawn downward and ending level with the Origin gets PERPENDICULAR, live and v0.4.113 HORIZONTAL) does not hold the cut: the line lands in the same place, and the rule behind it (ef1aa0e52c, two live takes hm1224-crossway) makes other crossings right that v0.4.113 had wrong. The rule is incomplete: skasm finds what separates the two takes, first in the sketch batch for the next release.
- 2026-12-25 16:35 (user) **Rounding is one scale in the theme, and wrappers are concentric:** `xs`/`sm`/`md`/`lg`/`xl` by the item's height, `md+` = the box around `md` items = its radius plus the room between them, always computed. No radius of a component's own or of the UI library's. **A card's shadow is never cut** by what stands beside it. Rules and numbers: docs/DESIGN.md, Components. New look only; Classic stays pixel for pixel.
- 2026-12-25 16:37 (user) **Items come in five sizes** (xs 20, sm 28, md 32, lg 40, xl 48) that set height, rounding, side room, text and icon together; the same kind of item has the same step everywhere (menu items, rows, buttons, fields, tabs: md), a bar is its items plus the room around them. No other heights. docs/DESIGN.md, Components. New look only.
- 2026-12-25 16:38 (user) **One thing is drawn by one component**: whatever appears in two windows comes from crates/ui with the same sizes, room and place. The title bar is 40 px high instead of 52, logo 22 and 5 px to the name as on the Documents page, all on one middle line with the Mac's window buttons. New look only.
- 2026-12-25 16:39 (user) **One focus ring**, concentric like every wrapper, from one component, and only when the keyboard moved the focus: after a click the button shows its pressed fill, no ring. A menu stands 4 px from its button, edges in line. docs/DESIGN.md, Components. New look only.
- 2026-12-25 16:42 (user) **Tooltips: 400 ms before the first, the next at once, gone at once, no fades**, for every tooltip and in both looks; this wins over the fades and delays measured in live (toolbar 20 ms, rows 80 ms, versions 130 ms). Only the replay runner keeps live's delays, so that takes compare. docs/DESIGN.md, Components.
- 2026-12-25 18:20 **v0.4.114 is published although DRAWING-SECTION-EDGE-LOOP is in it** (a section line on a model edge, its end dragged: the views are computed without end, also after opening; the right end only since 0a03936549, the left in v0.4.113 too; no work lost; an undo ends it, but only before the document is closed). Holding it would bring the mend to nobody sooner: a new build takes as long as **v0.4.115**, which is v0.4.114 plus this mend (and the tooltips if they are green by then), today, not at the next train. v0.4.114's release text names the fault and the way out.
- 2026-12-25 18:50 (user) **Feature icons are real solids**: bodies built in 3D and projected by a script from one isometric angle, one dark piece in true perspective, an even gap; learned from Shapr3D's new icons, none copied. Fillet, chamfer and draft stay. In patterns the picked body is dark, the copies pale (was the other way round). First set drawn by the lead, look finishes it and the rest. docs/DESIGN.md, Icons.
- 2026-12-25 19:13 (user) **A feature icon's dark piece is the thing the tool is named after** (shell: the thin wall; hole: the drilled hole; patterns: the copies), drawn in the fillet icon's own view. Replaces "Feature icons are real solids" of 18:50: the isometric set looked like Shapr3D's and missed the idea. docs/DESIGN.md, Icons.
- 2026-12-25 19:26 (user) **The dark piece of a feature icon is the operation itself**: shell = the hollow inside, not the wall. Corrects the ruling of 19:13 on that point. The lead's set of 14 and look's 56 are rejected and don't land; a new set is drawn strictly from fillet and chamfer with gpt-6.3-astra's help. docs/DESIGN.md, Icons.
- 2026-12-25 21:06 (user) **Feature icons, fourth set:** cuts are sharp, gaps even, a hole is a dark cylinder, a pattern has one dark block and pale copies, the main thing stands on the left, a shell's opening shows both walls' edges. Corrects the 18:50 ruling on patterns. The lead's set waits for the user's look (/root/keep/lead/icons7); nothing lands before.
- 2026-12-25 21:19 (lead) **A Shell whose walls fill the part is an error, also when the old body counted as Ok** (exception to 12-24 18:11): only where the part's farthest point from the faces that stay is measured, and lies nearer than the wall with a clear margin, and the old body has no hollow. A volume that differs isn't proof of a hollow when the mesh isn't closed. Case df69bc4319557774: farthest point 9.5 mm, walls 20 mm. bool's stack parked/bool-gate3 may land with it. Every further Ok that turns into an error needs its own measurement and the lead's word.
- 2026-12-25 21:36 OCCT patch 0047 (the body check on many threads) is installed since 21:35 on vibe2, the local machine, spark, ymini and ymini2: only libTKTopAlgo.a, only BRepCheck's Edge, Wire and Shell changed (old library kept as `.pre0047`). core's gate: 4,079 Boolean cases and 211 Shells, none changed. core-stand may land. A like-for-like build of v0.4.115 or older takes `.pre0047`.
- 2026-12-25 22:56 (user) **Feature icons:** the shell icon is turned 90 degrees (opening at the top, depth to the right); the hole's dark part stays inside the opening in the front face. The user had no other remark on the fourth set, so it goes into the new look (/root/keep/lead/icons7/final, 18 icons), and look draws the remaining feature icons by the same rules; those come to the user as a picture before they land.
- 2026-12-25 23:01 (user) **Feature icons have two tones only**; axis and mirror plane are pale dashes; mirror is two closed triangles; every cut's kink stands over the block's own front edge (6.6); loft's body is sharp where it meets the slab. Corrected set: /root/keep/lead/icons7/final.
- 2026-12-25 23:03 (user) The shell icon is mirrored left to right: opening at the top, depth up and to the left, the same block as every other icon (corrects 22:56).
- 2026-12-25 23:17 (user) **Icon pictures are checked by an independent reviewer who understands rounding before they go to the user.** (lead) The icons' third tone (`secondary-line`) takes the value of `secondary`; the scrollbar's hover, the empty pages' art and the release links get their own token.

- **12-25 23:52 Icons are rounded by the corner's angle** (user: the shell's top left "way too rounded"): the same length of edge at every corner (1.1), radius 1.1 x tan(angle / 2) between 0.42 and 1.6, gaps concentric (+1), cuts sharp (DESIGN.md "Icons"). Generator and examples: /root/keep/lead/icons8. A picture goes to the user only after a reviewer who didn't draw it says GO.

- **12-26 00:11 (user) Icons are flat drawings of a 3D thing:** the solid gives shape, directions and roundings; the outline round the dark piece keeps one width on the screen. What belongs together is parallel (DESIGN.md "Icons"). (lead) An icon built on the block is modelled in Blender first when its shape is in doubt.

- **12-26 00:39 (user) Icon balance:** the dark piece is about half the block, the back may be thinner, lines cut out of it are 1.5 wide with 1.5 of room, neat numbers only (DESIGN.md "Icons"). Final 18: /root/keep/lead/icons-final.
- **12-26 07:55, SHELL-OUTWARD-SMOOTH-RIM (bool, P1):** an outward Shell whose opened face has a smooth (filleted) edge must have live's body: the wall runs one thickness past the opening and ends in a flat rim. Until every such Shell builds that way, one that can't keeps today's body: a saved document never goes from Ok to Error for it. The ticket stays open until the list of picks still wrong is empty; each is named in it. The release notes say that these Shells change, since saved documents get another (right) body.
- 12-26 12:43 (lead) NEW-LOOK-SWITCH: the new look becomes a choice in Preferences ("Look": New / Classic, beside Light / Dark / as the system), switching at once in all windows; Classic stays the default until the lead says otherwise. Themes of one's own are TOML files in the config folder's themes/ that extend light or dark and may name only what they change. Live has no such choice; it is part of our own look, not a deviation in behaviour. Owner: design.
- 12-26 12:40 (lead) Move face in v0.4.117 may be slower than v0.4.116 only on the faces named in MOVE-FACE-SLOWER-SECOND-WAY; the next release brings scissor-lift and the sprockets back under 5 s.
- 12-26 13:06 **v0.4.117 goes out with two lost clicks after a held drag** (hm1225-holdstart t2 s124, s208: press, 0.4 s hold, drag, the next click selects nothing; a second click does). Live keeps these two clicks and so does v0.4.116; the other clicks v0.4.117 loses there (s138, s222) live loses too, where v0.4.116 selects, and at s306 both select where live loses the click. States off live: 18 in both on this take, 12 against 45 on slowplane t1. It needs a hold before the drag and changes no geometry. The fix (skasm c22de59c1d) changes the vendored gpui on all three systems, so it isn't added to a tested candidate: first in b12 for the 12-27 05:00 cut, queued to land by 20:00.
- 12-26 15:53 (lead) THIN FACES are picked as live picks them (replaces the ruling of 12-23 01:39, which was made when live showed no rule): in hm1226-strip-face a step's face is taken down to 4.1 px on screen, and at 3.1 px the face beside it is. Lands once a second take agrees and one with other tools, slanted strips and both neighbours has shown where the limit lies; hover and click always name the same face.

## 2026-12-26 18:19 What lights on the view cube follows the cube (user)

What lights on the cube (face, edge, corner) lies on its surface and follows its edges and roundings, at any turn: an
edge's piece ends parallel to the cube edge beside it on each face and bends over the bevel between them. Never a shape
cut out flat on the screen. What a click picks stays live's. Owner: look, 05:00 cut of 12-27.

## 2026-12-26 19:45 A fillet that leaves an invalid, wrong body (lead)

BLEND-SCALED-NOT-CHECKED is P1 (core, next cut after 12-27 05:00): a fillet's body is checked after it is scaled back.
Where v0.4.117 returned Ok with an invalid body of a wrong volume, the right body is the aim; an error is allowed there
only when it can't be built, each such case named in the ticket. A saved fillet with a right body stays Ok, and so does
every case live builds that we build right today (asm-isaac-ball a2e4a2 Chamfer 2 must build before the check lands).
- **Added 12-30, for 0.4.124 only:** draft-pool-hang-2133, face (20, 19.9466, 10.5572), 3 mm, both ways, may be an error on
  x86 although a right round exists (-195.3 mm³ by hand, and a Mac builds it): v0.4.123's Ok was a broken body (14 open
  edges, own volume 72,387.53 mm³, its mesh 74,820.43), so no right body is lost. 0.4.125 must build it
  (FILLET-ROUND-WITH-A-STRETCH-MISSING, P1).
  Extended to 0.4.125 (lead, 12-30 22:20): the cure (core-second) isn't through its gate before the cut. No later release: it must build
  in 0.4.126. Still held against 0.4.125: any pick or saved document that 0.4.124 builds and it doesn't.

## 2026-12-26 20:11 Memory on the Macs (lead)

ymini2 (16 GB, the user's own) ran out of memory at 20:03 and restarted itself: a pick run of ours had grown to 10.7 GB.
A run on a Mac stays under 5 GB in all; pick runs start their program afresh every 25 picks. ~/noshape-host/memguard.sh
(started by env.sh) stops our own programs there before the Mac runs full and writes ~/noshape-host/memguard.log: a pick
stopped that way counts as not tried, never as an error. A feature that needs gigabytes more memory than the last release
holds the change that made it so.

- **2026-12-26 20:18 Pulled ellipses stay under the pointer.** Live adds every pointer step to the nearest point of the curve, so its size overshoots by an amount that depends on how many steps it manages to solve. That is its slowness, not a behaviour: ours keeps the curve under the pointer. The takes whose only difference is that size are listed with this ruling; reopen it only if a slow drag in live also ends away from the pointer.

- 12-26 21:02 (lead) THIN FACES, final: a flat strip of a face keeps its own pick from 3.2 px on screen up, the same limit for every direction; below that the face beside it is picked. Live has no sharp limit (always its own from 3.85 px, between about 3.4 and 3.0 px the exact pixel decides), so a pick that differs only inside 3.0 to 3.8 px, or at 30 degrees down to 2.0 px, is not a fault. Hover and click name the same face.
- 12-26 21:02 (lead) PARALLEL, final (live2, 35 pulls, both takes agree): pulling an end of a line under Parallel moves one other end, chosen from where the ends stand before the pull: the nearest one; a fixed end is passed over; in a tie the partner's end, and between its two ends the right one.
- 12-26 23:45 (user) ROUNDING: an item (row, two-line row, folder tile, button) is never rounder than 8, however high it is. The outer corner is the inner one plus the room only where two rounded shapes stand 8 px or less apart at a corner: a menu around its items, a document's tile around its picture box, a toolbar around its buttons. Text and an icon inside are no reason. Dialogs and messages are 12 (lead). Replaces the older "anything taller takes xl" (DESIGN.md).
- 12-27 06:42 (lead) UNION-STILL-WRONG: when a union still loses skin after every retry, it keeps today's body, no new error; the op and the log name the pair, and each such case in the corpora is listed in the ticket and fixed by itself. Reason: a saved document never loses a part it had, and an error would take the rest of the model with it. An error only where live refuses the same union.
- 12-27 07:55 (lead) SPLIT-PIECE-IDS: when one feature cuts several bodies, the first body's piece keeps the number it had in v0.4.118 (saved names, colours, mates and drawings point at it); the later pieces get numbers of their own. (Changed 13:02) A later piece shows the name and colour of the piece it was cut from, as live's own Split does (appearance-1123, Q5), until it gets a name or colour itself; a name given to one piece changes that piece only.
- 12-27 08:34 (lead) SPLIT-SEAM-INSIDE: when a split's sheet ends inside the body, the body keeps today's slit and the split reports SPLIT_FAILED as the operation's info; a feature that catches the error gets it, as in live. No new error: live refuses here, but saved models (the goggles) build on the slit and must not lose parts they had in v0.4.118. A NEW standard Split feature follows live's refusal only if no saved document changes from Ok to Error.
- 12-27 08:47 (lead) WORKTREES-WITHOUT-RECORDINGS: tests/ui-parity is 1.9 GB in every worktree. A worktree that doesn't play takes leaves it out: `git sparse-checkout set --no-cone '/*' '!/tests/ui-parity/*' '/tests/ui-parity/starts.json'` (starts.json stays: assembly-ui's tests are built with it; 10:12) right after `git worktree add` (`git sparse-checkout disable` brings it back). Done for bool's, core's and the lead's: this machine went from 89 % to 79 %.
- 12-27 10:47 (lead) SKETCH-INK-BY-WHAT-LIES-BEHIND: the colour of sketch lines, points, dimensions and their texts follows the brightness of what lies behind them, not the theme: on a light part the light theme's inks (dark text, deep blue and amber) with its thin light edge, on a dark part or the dark background the dark theme's. No black outline round light lines or light text on a light part (dark theme, seen in look's sketch pictures). Lines may change where they cross from the part to the background; a text keeps one ink, chosen under its middle. Both inks are tokens under view3d. Next release (look).
- 12-27 (lead) **NO-APPROVAL-PROMPTS**: a delete whose path holds a variable or `$(…)` before a wildcard, also inside a
  `sed` or a here-document, makes a prompt on the user's screen, which they forbade. Write every path in a delete out in
  full, by exact name; a script that must delete is written with the Write tool, not through the shell; better: write
  into a new folder per run and delete that one folder by its full name.
- 2026-12-27 23:11 (lead) **A Shell also hollows what its opening can't reach** (replaces the ruling of 12-22 23:08 that keeps sealed-off hollows solid; live2's three bodies, two runs alike, live/bool/shell-sealed-hollow-1227): every part of the body with room behind its walls becomes a hollow, closed where a bar or neck is too thin to hollow. bool's parked/bool-seal through its own gate, after v0.4.120; the gate lists every document whose volume changes. Slivers of rounding size (12-22: 74 mm³ live left solid) stay an open P3.
- 2026-12-27 23:26 (lead) **The valve's exception of 12-27 13:55 ends**: with core's fix fcd512dd8f its failing fillet takes +11 % at 3 mm (4.71 to 5.25 s) and +15 % at 1 mm (4.30 to 4.94 s) on a loaded vibe2, processor time +2 % and +6 %. How to read the 0.3 s of 12-25: up to 0.3 s longer always passes; above that the usual rule counts (20 % and 0.1 s), and processor time decides when the host is loaded.
- 2026-12-28 01:19 (lead) **Enclose over sheets that cross stays in v0.4.120 as 556c76083e has it**: the goggles' Face foam gets a second part of 0.00005 mm³ (1.4 × 0.12 × 0.01 mm, where the sheets cross) and takes 8 to 9 s for 3. In 0.4.118 the one body took no mesh there: its STL had 538 open edges and 54,761 of 70,849 mm³; now 0 open edges and 70,706. Live also gives one valid part per closed region (behaviours.md, Enclose over lofted sheets, 12-27). A feature whose old result was unsound may take longer to come out right; the speed rule counts for results that were right before. Making the second build faster is core's, after the cut.
- 2026-12-28 01:40 (user) **ymini is left alone until 12-28 17:40 UTC**: no ssh, builds, runs, copies or messages to its threads; our tunnel to it is closed. Work goes to ymini2 and spark (vibe2 for private files). The tunnel comes back by itself at 17:40 (timer lead-ymini-back); psui's line in rb-hosts names ymini2 until then.
- 2026-12-28 01:46 (lead) **Two failing fillets may be slower in v0.4.120, no others**: crash957-after-del-sk4, 1 mm on the face at (26.0039, 9.0303, -6.9026) (0.3 to 1.2-1.9 s; processor time 1.0 to 4 s) and c2-surfaces-lofts-projected, 3 mm on the face at (14.2936, 2.1725, 12.5) (processor time 1.8 to 2.5 s). Both fail in 0.4.118 too, no result is worse, four other fillets of crash957 work now that failed, and the 2,471 picks together take 2,130 s for 3,004. The limit of 12-27 23:26 stays for everything else and for v0.4.121, where these two must be back within it (FILLET-FAILS-SLOWER-2, core, P1).
- 2026-12-28 02:22 (lead) **One extrude may be slower in v0.4.120**: "Lettering cut" in the private interference_misses (3.8-4.8 to 5.0-5.9 s of waiting, processor time 5.8 to 11.6 s; right in both). Its document takes the same time in all (244 and 247 s), none of 253 public documents has a slower feature, and a fix would need a new gate and CI. This is the last exception for 0.4.120: any further feature or pick over the limit holds it. LETTERING-CUT-SLOWER (core, P1) is for v0.4.121.
- 2026-12-28 07:57 (lead) **The drawing dialogs get the same switch as every other dialog in the New look** (54 tick boxes; one component per thing). What a click, a key and the label's click do stays as it is; Classic keeps its tick boxes.
- 2026-12-28 07:57 (lead) **A drawing fault is fixed in Classic too** (angular rounds under an open dialog, 12-28 07:40): "Classic stays as in v0.4.111" is about colours, sizes and shapes, not faults.
- 2026-12-28 07:57 (lead) **Part positions in assembly recordings** are scored at 0.01 mm and 0.01° for parts at rest, at 0.5 mm and about 0.1° during a drag. Where the view differs from live's, the view is the miss, not each part.
- 2026-12-28 09:55 (lead) crash957's 1 mm fillet on the face (26.0039, 9.0303, -6.9026) may take 0.34 s longer to fail than in v0.4.118
  (0.25 to 0.59 s; v0.4.120: 1.07 s): the work limit stays at 3 times the largest fillet that works. It holds for this face only; the
  0.3 s limit stays for everything else. A lower limit only after the step counts of all parity documents.
- 2026-12-28 11:56 (lead) **The Shell stack may be slower on nine made-up inward Shells in v0.4.121, no others**: neck-to-8-percent_03_i1, _03_i2, _11_i1, _11_i2, neck-to-12-percent_03_i1, _11_i2, dumbbell_03_i2, dumbbell_08_i2, block-with-void_05_o2, up to 1 s and 50 % over v0.4.120 with the same right body. Reason: the 727 unchanged Shells timed so far took 381 s in all, before 444 s, and 63 of them got over 20 % faster. The speed rule stands for every other row and for every real document. Bool shortens them in the next release (the new builder gives up sooner on a wall too thin).
- 2026-12-28 12:05 (lead) **The ruling on the nine made-up Shells also takes neck_03_i1, neck_11_i1, neck_11_i2 and neck_09_i2, and any other made-up inward Shell of the same kind** in v0.4.121: the new builder gives up, the old one then builds the same right body, at most 1 s and 50 % over v0.4.120 in turns. Each is named in SHELL-GIVE-UP-SOONER. A real document, another body or a slowdown with another cause still holds the change.
- 2026-12-28 14:23 (lead) **A new document window opens at the size and place the last one had**, also without an update. After an update's
  restart every document window comes back at its own size and place, maximised or full screen if it was. No saved size: today's
  default. A second window opens a step down and right; beside a maximised one it opens at normal size; after a full-screen one at
  the size before full screen. A place on no screen is moved and shrunk to fit. The same on all three systems; document windows only.
- 2026-12-28 15:58 (user, lead) **No small icon button without room around it, anywhere** (the × of a field, the eye of a row, and all
  others): a square as high as the row or field, at its end, all of it takes the click, a hover 2 px inside with corners that follow
  the row's or field's. Components `field_x`, `row_end`, `row_eye` (docs/DESIGN.md); what is left: ticket NO-TINY-ICON-BUTTONS.

- 2026-12-28 15:38 (user, lead) **Explanations are our own words, never Onshape's paragraphs**: every tool's description (all 157 rewritten,
  with their translations), and any dialog's, preference's or empty list's explanation. Clear and short: one to three plain sentences
  (docs/DESIGN.md "Words"). Labels, short tooltips and errors stay word for word. The comparer checks a tool's title and shortcut, not
  its description.
- 2026-12-28 16:14 (user, lead) **Small drawn marks beside a name (20 px and less) have corner 3** (`radius.mark`, through `noshape_ui::mark_corner`): a custom feature's initials ("YK") in the menu, the toolbar, the feature list and tables, a menu's colour swatch. Never a button's corner (8) on them. On main with lead-toolsearch; 2 in Classic.
- 2026-12-28 16:19 (user, lead) **A toolbar is 44 high, its buttons have corner 6** (New look; was 48 and 8): 6 px of room on all sides (`tool.room`), the bar's own corner 6 + 6 = 12. Every toolbar, "Search tools…" and a version's bar included; the rail at the left keeps 8. On main with lead-toolsearch; Classic unchanged.
- 2026-12-28 16:53 (lead) **A sweep round a bend tighter than its profile is built, though Onshape refuses it**: along a smooth path of
  lines and arcs, with no twist, scale or profile control, the body is all the profile passes through (one body, also where the path
  comes back beside itself). Any other sweep that folds through itself still gives Onshape's error and its red body.
- 2026-12-28 16:50 (user, lead) **Bare text stands further in than buttons** (New look): a card's room is for things with a shape (buttons,
  fields, lit rows); titles, labels, notes and switch labels stand a further 8 in (`text-inset`, in the shared parts, never per dialog).
  A row whose text takes the click (switch, check box, folding title) lights up over its whole width on hover.
- 2026-12-28 16:46 (user, lead) **An icon for something flat is flat and has one tone** (New look): "Sketch and other icons doing 2d stuff doesn't need to be 2 tone. They can be single tone, they don't need to be 3d as well since they are literally 2d. For example for sketch just pen is enough". Only an icon that shows a body or its faces keeps two tones (`tools/icongen/solid.txt`, held by a test); state colours stay. One line width, corner, dot and frame for all flat ones (docs/DESIGN.md "Flat icons"). Different things keep different icons. Classic unchanged. Supersedes "two tones" of 12-25 for everything that isn't a solid.
- 2026-12-28 17:12 (lead) **Core's fillets 4ee11193c5 may be slower on five named picks, in 0.4.122 only.** Working in both, same body: c2-opt-loft-continuity edge (60, 15, 0) at 3 mm (0.27 -> 0.61 s) and motor-mount-jack edge (-10.5449, 0, 25) at 1 mm (0.13 -> 0.24 s). Failing in both: the c2-config-parts-sprockets face (0.64 -> 3.70 s), c2-loft-paths edges (5.87, ...) (1.25 -> 2.39 s) and (29.83, ...) (91.2 -> 94.9 s). They don't hold the landing or the cut, because the change cures wrong rounds; their cures come next and 0.4.123 must not have them. Every other pick keeps the rule.
- 2026-12-28 lead: **A "?" in a dialog or panel opens our own user guide at that tool's section** (Onshape's opens its online help page; ours works offline), and lights up on hover like any button. One shared part does it; a tool without a section gets a short one in our own words. No "?" without a click behind it.
- 2026-12-28 lead: **FeatureScript Co-complete goes** (its switch in Labs, its button in the Feature Studio, its sentence in the guide): it is Onshape's online AI service, which we leave out like the other cloud features. Ordinary completion while typing stays. No control that does nothing stays anywhere.

- **When New becomes the default look (12-28 17:46):** an update moves only people who never picked a look: they get New, with one line in the release notes on how to go back. Whoever picked Classic in Preferences keeps Classic. If the settings file doesn't record a pick, it counts as never picked. v0.4.118 to v0.4.121 write `"look": "classic"` whenever any setting is saved, so a Classic without the pick's own mark also counts as never picked (12-28 18:03); a New in those files was picked and stays. From 0.4.122 the look is written only once someone picks it, with that mark (LOOK-PICK-NOT-RECORDED, design). Classic stays selectable. No date yet: first the whole New-against-Classic run and its timing.
- 2026-12-28 23:3x (lead): the Shell stack (0.4.123), two exceptions, each for the named picks only:
  (a) **Refusals that take longer** (an Error in v0.4.122's code and in the stack): suppress-stall (7.45, …) 1 mm, britatap (133.77, 0, 318.67) 1 mm, crash979,
  neg972 (0, -32, 10) 1 mm out, screws (0, 0, 0) 1 mm and f197 (20, 20, -19.6) 1 mm may be slower in 0.4.123. Their times are taken in turns on a quiet host and go into
  ticket SHELL-REFUSAL-SOONER (P2), which brings each back to main's time in the release after. Any other refusal ≥ 20 % and ≥ 0.1 s slower comes to the lead by name.
  (b) **cli-delete-crash Shell 2** may go from Ok to Error: Shell 1 before it now builds rightly, so Shell 2 gets another part, and main's builder refuses that part too.
  The document is made up and has no live record. The rule "never Ok to Error" stands for everything else.

- 12-29 12:03 (lead; psui's ASM-BALL-LIMIT-TURN) **A Ball mate dragged past its limit isn't scored against live's end pose.** Live doesn't repeat itself there: the same
  drag from the same rest pose ended 118° and 101° apart in two plays of one take. Checked instead, in every step past the limit: the ball's centre stays put, the lean
  stays within the limit, one Undo restores the rest pose. Ours must also be steady: the same drag gives the same pose, however many pointer moves it came in, with no jump
  between neighbouring pointer positions, and the part follows the pointer again once it is back within the limit. A drag within the limit is scored as before. The smooth
  upward drag (live leans 11-22° away from ours, one take) is a P3 until a second take shows a rule.
- 2026-12-29 14:49 (lead): the Shell stack (0.4.123, 3200016d77), more named picks, on the terms of the entry of 12-28 23:3x. Times: median processor seconds, main -> stack, three rounds in turns.
  - Same body, slower: c2-compat-pattern face (75, 20, 15), 2 mm inward (2.5 -> 4.2 s), in 0.4.123 only. Its mend is the first thing in the next stack (P1).
  - Refused in both with the same error, slower (inward): config-parts-links (0, 0, 4.585) 2 mm, (4, -3.25, -3.0725) 1 and 2 mm, (6.7236, 0, 4.585) 2 mm; screws (0, 0, 0) and (0, 0, 4) 2 mm;
    sm-hem-plus (-59.0697, -76.1487, 55.05), (-68.2179, -76.9491, 55.05), (43.968, -33.2436, -2.7961) 1 mm; pattern-skip-centred (62, 24, 2.5) 1 mm; crash957 (51.7832, 11, -1.8577) 1 mm;
    f197 (31.0112, 19.9953, 1) 1 mm; motor-mount-jack (0, 0, 113.494) 2 mm. Each goes into SHELL-REFUSAL-SOONER with both times, and is back to main's time in the release after.
  - 12-29 17:30, the outward picks of the same stack (3200016d77; 89 shapes newly built and right, no Ok lost): these too may be slower in 0.4.123, by name only, and this is the last such list for the stack.
    Error in both: config-parts-links (-2.069, 0, -2.31), (4, -3.25, -3.0725), (3.5248, -3.0002, -3.8225), (6.7236, 0, 4.585), each 1 and 2 mm; screws 2 mm (-1.299, 0.75, 2.912), (-1.3799, -0.7967, 3.9472), (0, -1.5934, 3.9472), (0, 0, 0), (0, 0, 4), (1.299, -0.75, 2.912), also their 2 to 3 GB of memory; linear-rail (-50, -3.6302, 4.9195) 2 mm; f197 (20, -20, -19.6235) 1 mm;
    crash979 2 mm; neg972 (41.9162, -20, 12) 1 and 2 mm, (0, 8, 10), (-43.6056, -8, 10) and (0, -32, 10) 2 mm; housing-draft (0, 0, 0) 2 mm; compat-pattern (0, 20, 15) 2 mm. Built in both, slower: cf-point-pattern (-2.3075, 124.6925, 3.175) 1 mm, same body, and (-101.6, 12.7, 3.175) 1 mm, whose body changes (99 faces, 104,236.67 mm³ -> 102 faces, 104,278.47 mm³, checked right) (P1, with c2-compat-pattern). Known cause, allowed in 0.4.123: at an opened face that runs smoothly into its neighbour the wall is first built from offset sheets, which is slow on a face with many holes (SHELL-POINT-PATTERN-SLOWER).
    All go into SHELL-REFUSAL-SOONER with both times. Their mends are bool's very next stack, before any other Shell work, and bring each back to main's time (and memory) in the release after 0.4.123.
- 2026-12-29 22:2x (lead): the Shell stack misses the 12-30 04:57 release (0.4.123) and lands right after its commit is fixed, for the 17:00 release (0.4.124). So "0.4.123" in the lists above (12-28 23:3x, 12-29 14:49 and 17:30) now means 0.4.124, and "the release after" the one after that.
  - britatap (133.77, 0, 318.67) 1 mm was listed as a refusal; it builds the same body in both (30 faces, 56,290.69 mm³), 36.6 -> 45.3 s. Allowed by name as "same body, slower" on the same terms, not as an error.
  - Six Shells in five saved documents got slower: cli-delete-crash Shell 2, c2-bottle-split Shell 1, cli-suppress-stall Shells 3 and 7, cli-draft-hang Shell 2, neg972-before-mirror. They may stand on main until 12-30 15:00 only, not in a release: their cures land before the 17:00 cut (within 20 % or 0.1 s of main's time; delete-crash's refusal in 2-3 s), or that release is cut from a commit before the stack.
  - 2026-12-30 (lead): cli-delete-crash Shell 2's refusal may take about 5.5 s of processor time in 0.4.124 (Shell 1 before it now builds, so its part is a harder one that took 53 s to refuse before the stack), as long as the whole document stays within 15 % of its time before the stack. It goes into SHELL-REFUSAL-SOONER. The other five stay within 20 % or 0.1 s.
  - 2026-12-30 (lead): measured with the cures, cli-delete-crash as a whole is 22 % slower (4.17 -> 5.10 s, all of it Shell 2's refusal of a harder part). Allowed up to 25 % in 0.4.124 only, by name; the 15 % above is replaced. SHELL-REFUSAL-SOONER brings it back the release after.
  - 2026-12-30 08:15 (lead): the cures (e31bf1a77a) don't ship without the fix for the refusals they made slow: c2-surfaces-lofts-projected (17.06, 38.03, -53.01) 1 mm (0 -> 52 s) and 2 mm (0 -> 9 s), eleven picks of c2-loft-paths-guides, six of c2-extension-spring, two of screws. Cures and that fix are on main by 14:30, or 0.4.124 is cut from main with the stack (c2c706c3c5) and the cures reverted, keeping everybody else's changes. A creased tube that is refused as before the stack is fine.
    Refused in both, slower, in 0.4.124 only, by name (before the stack -> cures, processor seconds): crash957 (36.55, 5.21, -18.45) 1 mm 29.2 -> 36.0 and 2 mm 30.2 -> 37.3, (-13.29, 0.5, -10.29) 1 mm 28.4 -> 34.4; housing-draft (-13.61, ...) 2 mm 4.6 -> 7.6, (11, ...) 2 mm 4.6 -> 5.9; linear-rail (-70, ...), (-50, 0, 6.43), (-50, -4.3, 0.2) 2 mm 4.7 -> 7; cf-transform-pattern, three at 2 mm, 0.9 -> 1.6 to 2.0. Same body, slower: 72L-died (20, 20, 9.95) 2 mm outward 5.6 -> 6.8. All into SHELL-REFUSAL-SOONER.
    c2-housing-draft opened at its bottom, 1 mm inward, stays refused as in v0.4.123 (12-30): the body of 12-28 had walls up to 1.5 mm beside the four lugs, about 12 of 1,125 mm³ wrong. The test expects the refusal; a ticket asks for the right body.
    2026-12-30 08:28 (lead), also in 0.4.124 only, by name (main before the stack -> cures, processor seconds). Refused in both: neg972 (41.9162, -20, 12) 1 mm outward 6.6 -> 8.4; hgr-riser (0, 22.18, -22.18) 2 mm outward 1.2 -> 1.5. Same body: sm-hem-plus (-29.3557, ...) 1 mm outward 2.1 -> 2.6; pattern-skip-centred (62, 24, 2.5) 2 mm outward 0.2 -> 0.4. NOT allowed: britatap 1 mm inward, (85.85, ...) 27.9 -> 42.6 and (95.54, ...) 28.7 -> 45.0; its mend goes in with the fix.
- **LIST-BUTTON-IN-THE-RAIL (user, 12-29):** in the new look the feature list has no flap or arrow on its edge. A "panel left" button, first in the left bar, shows and hides it. Tabs without a list have no such button, and a hidden list stays hidden after a visit to one. Classic unchanged. Its icon is one plain outline (a frame and its dividing line, no fill), the same whether the list is open or closed (user, 12-30).
- **EXPORT-DONE-BANNER (user, 12-29):** an export's end shows in the window, not only in the bell: a success banner
  "<file> was exported successfully." with a button that shows the file in its folder, or an error banner with the
  reason. It replaces the blue "<name> is being prepared for export." bubble, which loses "You will receive a
  notification with its status." The bell item stays. Live leaves this to the browser's download display, which we don't
  have. The same goes for any other background job whose end showed only in the bell.
- **DIM-ORIGIN-WINS-UNDER-POINTER (12-29):** Dimension clicked with the pointer on the Origin takes the Origin, not the middle or end of an edge near it, at any distance between the two (until 12-30: up to 6 px), in every view: of the Origin and such a point, the one nearest the pointer wins, from whichever side the pointer comes. Live gives either answer for the same click, by which part of a pixel the Origin falls on (hm1229-dim-slowclick: the middle 12 of 12 in one view, the Origin 12 of 12 in the other), so only the Origin is what the user pointed at. When the pointer is nearer the middle or end than the Origin, that point wins as in live. Recordings where live took the other point count as passed when ours took the Origin; the ticket names each one. Not before the 12-30 04:57 release.
- **DIM-ROUND-EDGE-MIDDLE-TAKES-END-IN-LIVE (2026-12-30):** in Dimension, with the pointer on the middle of a small round edge,
  ours always takes the middle. In live the pick depends on where the pointer came from (along the edge: the middle; from the
  empty side or by a jump: the end 8.6 px away). What stands under the pointer wins, however the pointer got there.

**NEW-LOOK-SPEED-ENOUGH (lead, 12-30).** The New look's 3D view is fast enough to become the default. Drawn at the same size it costs what
Classic costs (-7 % to +7 %); it takes more time only because its picture is larger (39 % more pixels, 12 % more of the model to see). With a
graphics card the average frame is the same. Without one, zoomed in 2.5 times, a large document takes 495 -> 610 ms once, when it comes to rest:
accepted, by name. The 5 % goal is dropped for computers without a graphics card; no smaller or coarser picture there. The slowest
frame of a turn with a graphics card (seven rounds per look, median, New against Classic): small document 24.5 against 26.5 ms, large 28.8
against 23.1 ms (+25 %). Over the 20 %, accepted: it is one frame, 6 ms longer, in Classic too, and either way one missed screen refresh at 60 Hz.
Its cause is still looked for (look); it does not hold the default. From here on New may not get
slower than New of the release before (20 % and 0.1 s, as for everything else).

**FILLET-SECOND-BUILD-COSTS (lead, 12-30).** core's fillet cures build some fillets a second time, because the first body was wrong (55 of 68 in the
full 1 mm and 3 mm sets). No cheap check tells the right first bodies from the wrong ones: a limit that spares the right ones lets 21 to 55 wrong
bodies through. So four picks whose body was right before may be slower, by name, in the release the cures first ship in: split edges
(-10.0544...) 0.10 -> 0.26 s and (-7.5324...) 0.18 -> 0.30 s, twist-scale face (39.9775...) 0.07 -> 0.20 s, loft-continuity edge (60, 15, 0)
0.26 -> 0.36 s. Any other pick over the bar still comes to the lead. No parallel OCCT work for this.
Fifth, added 12-30: dock's 0.5 mm fillet "USB Pencere R" 0.17 -> 0.30 s (same body). A Feature pattern that now copies its rounds
(PATTERN-RIB-LOSES-ROUNDS) may be slower than before, since its old body was wrong: dock's rib pattern 0.80 -> 2.26 s.
Bodies the cures change on purpose, checked by hand calculation (core, 12-30), so no release fault: rust-zero-solid-f197 Part 1 32,264 -> 47,339 mm3
(Fillet 1 lost a third of the part), cli-shell-gpf Parts 1 to 3 each 0.41 mm3 smaller, dock's rib pattern 22.55 mm3 smaller.
Any other changed volume comes to the lead by name.
Added 12-30 10:35 UTC (qa, release builds, seven turns), allowed in 0.4.124 only, and only if the same main without the cures shows the old
times: c2-impeller-loft "Fillet Flansch zum Stroemungskanal" 2.28 → 4.36 s and "Chamfer Stevenrohr Halterung" 0.28 → 0.40, cli-shell-gpf
"Chamfer 2" 0.13 → 0.38, cli-fillet-segv "Fillet 4" 0.41 → 0.53. The first one goes back to within 20 % the release after.
Added 12-30 12:50 UTC (qa's 0.4.124 table), on the same condition and only where the body is the same as before or was wrong before:
crash979-before-shell face (20, 19.4294, -7.8146) 0.14 → 0.39 s and c2-valve-config face (0, 0, 5.5488) 0.18 → 0.37 s.
Added 12-30 14:05 UTC (bool, release builds, processor time, v0.4.123 → main), allowed in 0.4.124 only, same bodies: motor-mount-jack 1 mm edges
(0, -10.5449, 25) 0.24 → 0.45 s (with propagation 0.25 → 0.45), (-10.5449, 0, 25) 0.24 → 0.43, (10.5449, 0, 75) 0.27 → 0.45 and face (0, 0, 113.494)
0.16 → 0.28; c2-duct-multipart face (0, 429.1633, 325) 1 mm 0.09 → 0.25 and 0.07 → 0.24, 3 mm 0.07 → 0.25 and 0.18 → 0.52; c2-surfaces-lofts-projected
face (31.7423, 0, 18.9126) 3 mm 0.17 → 0.43 and 0.18 → 0.44; c2-rib-wrap face (-15.331, -6.532, 33.9451) 1 mm 0.13 → 0.27. Refused in both versions, but
later: c2-config-parts-sprockets face (13.0842, -13.0842, 0) 1 mm 0.79 → 1.46 s. The release after must bring all of them back to within 20 % or 0.1 s.
Added 12-30 16:26 UTC (qa, 28 runs each in turns, processor time), allowed in 0.4.124 only: rust-zero-solid-f197 as a whole 0.87 → 1.06 s (its features
0.44 → 0.58 s; Fillet 1 0.04 → 0.12, Fillet 3 0.24 → 0.26, Shell 2 0.00 → 0.02); its Part 1 was wrong before. Same condition for the release after.
Extended to 0.4.125 (lead, 12-30 22:20): every slower fillet pick named above for 0.4.124 only, because core-second (the cures) isn't through its
gate before the cut. Condition: none is slower than in 0.4.124 (20 % and 0.1 s, processor time, in turns). A pick not named here gets no
exception. 0.4.126 must bring them back.

**DARK-MODE-NOT-BETA (lead, 12-30).** The New look's account menu says "View in dark mode", without "beta": its dark colours are our own and finished,
so "beta" would be untrue. Classic keeps the live wording. Not a fault in New-against-Classic runs.
- **OFFSET-EDIT-KEEPS-THE-ORIGINAL (12-30):** when an offset's distance changes and its copy was trimmed, split or
  filleted, the original stays where it is and every piece of the copy sits on the distance; going back to the old
  distance gives the old copy. Live instead enlarges a free original arc and lets a spline's copy end off its distance,
  and doesn't come back exactly: that is a fault of live's, not a target. A distance with no room is refused and the
  sketch stays as it was.
- **SHELL-STACK-OUT-OF-0.4.124 (lead, 12-30 10:55 UTC):** the Shell stack (c2c706c3c5) is reverted on main itself, not
  only in a release copy: its outward Shells can leave a notch at the part's outer corners that goes down to the hollow
  (wall 0 instead of 1 or 2 mm) and say Ok; 20 known picks, all refused before the stack. A refusal is better than a wrong
  body. 9505bc590d (Shell's threads) stays. 0.4.124 is cut from main after the revert; all time and Ok -> Error
  permissions given to the stack and its cures for 0.4.124 lapse and are asked for again when the stack comes back.
  core's fillet fixes are not part of that: their accepted slower steps (FILLET-SECOND-BUILD-COSTS, FILLET-IMPELLER-TWICE-AS-SLOW) hold.
  The stack, its cures and the notch's mend come back as one change, for 0.4.125 at the earliest, once the gate measures
  the wall by points over every built body, corners and edges included, both ways, and has been shown to catch these 20.
- 12-30 12:04 (user) BOTTOM-STRIP-AS-0.4.123: New look: the strip behind the bottom tabs, the view's cut and the room above
  it are exactly those of v0.4.123: one solid ground in the empty canvas' colour, no line, no shadow, and nothing (planes, parts,
  background) runs on under it. This ends the 8 px gap and the "planes go on under the tabs" version (d480253830, d8b13c1e0d). Don't change it again
  unless the user asks. 0.4.124 isn't cut before it is on main.
- 12-30 12:04 (user) SWITCH-AT-THE-ROW'S-END: New look: a switch always stands at the right end of its row, in line with the
  other controls, never right behind its name (the Configurations panel had it so).
- 12-31 02:32 SHELL-STACK-SLOWER-NAMED: bool's Shell stack (2f5382696d) may land with these cases slower, in 0.4.126 only: the block with a
  step, 3 openings, outward (2.22 → 4.69 s, 2.30 → 4.55 s, 0.23 → 0.51 s), its two refusals (2.19 → 3.94 s, 0.20 → 0.30 s), and 8
  openings of the L with 1 mm rounds, inward (0.53–0.92 → 0.64–1.16 s). Reason: the stack makes 1,194 wrong Shells right and builds 115
  that were refused. Taken under load: the gate takes them again in turns, and more than these times plus 20 % stops it. Any other
  Shell ≥20 % and ≥0.1 s slower comes to the lead by name. SHELL-SHEETS-TRIED-FIRST-SLOWER is a P1 for 0.4.127: back to the old times.
- **SHELL-NEW-WAY-FALLS-BACK (lead, 2026-12-31).** Where the Shell stack's new way builds a body that misses a wall or leaves a fin, that body isn't used: the feature gives what main gives today (its body or its refusal). draft-pool-b184's face (-60, -3.95, 10.441) stays refused until SHELL-TANGENT-OPENING-BESIDE-A-STEP is cured. By a check that holds for any part, never by a document's name. A Shell refused both before and after may take 20 % or 0.3 s longer, whichever is more; the extra tries get a work limit for that, which may not lose a Shell the stack newly builds. 0.4.126 doesn't wait for the Shell stack.
- **FILLET-SOCKET-WALL-MAY-REFUSE (lead, 2026-12-31; extended 15:30).** From the release that brings core-second (0.4.127) until FILLET-SOCKET-WALL-ROUND is done, a 1 mm Fillet on one wall of the hexagon socket in c2-config-parts-screws' last tab
  (faces (1.299, -0.75, 2.912) and (-1.299, 0.75, 2.912), with and without tangent propagation) may go from Ok to Error: 0.4.124's Ok is a wrong body
  (four flat stubs at the socket's corners). The socket's other four walls, (-1.299, -0.75), (1.299, 0.75), (0, -1.5) and (0, 1.5) at z 2.912, count the same: twelve picks in all. These only; "never Ok to Error" stands for everything else. Live refuses these
  picks at 1 mm too, so FILLET-SOCKET-WALL-ROUND (core) is a P2.
- **FILLET-DRAFTED-TOP-MAY-REFUSE (lead, 2026-12-31; extended 15:30).** In the release that brings core-second (0.4.127) only: (a) c2-housing-draft, a 1 mm Fillet on the face (-12.36, 13.2115, 1.779), with and
  without tangent propagation, may go from Ok to Error (0.4.124 left a picked 8 mm edge sharp; FILLET-TOP-BETWEEN-DRAFTED-WALLS, core). (b) The same pick on the
  other three corners may change its body if the new volume is nearer the exact one than 0.4.124's; a corner where it isn't keeps 0.4.124's result.
  (c) The twelve picks of FILLET-SOCKET-WALL-MAY-REFUSE may take up to 2.5 s longer than 0.4.124 to refuse in 0.4.127; the release after brings that
  down to the usual 0.3 s (a quicker refusal is enough, no cure needed). core-second doesn't wait for either cure; FILLET-TOP-BETWEEN-DRAFTED-WALLS stays a P1.
- **FILLET-WRONG-BODY-MAY-REFUSE (lead, 2027-01-01).** From the release that brings core-second (0.4.127), these 3 mm picks may go from Ok to Error, because the body they gave before is
  wrong or unchanged: cli-delete-crash edges (16.25, 25.9825, ±1.9393) and (23.7853, 25.9603, ±1.9393), propagation off (a bar left hanging in the air; live refuses them from 0.9 mm up), and the
  same four at 1 mm once a run shows the same fault; c2-config-parts-linear-rail faces (-50 | -30 | -10, 0, 3), propagation off and on (the through hole closed by a 0.04 mm skin);
  c2-rib-wrap face (-11.8831, -11.6993, 35.0128), propagation off and on (a 2 mm post left in the air); c2-config-parts-sprockets edge (-2.3275, 19.5243, 0), propagation off (Ok, nothing changed).
  Not covered: a pick that v0.4.123 built right. Live refuses the linear rail's and the rib's pick at 3 mm too, propagation off and on (asked 01-01 as local shapes rebuilt
  from numbers; behaviours.md "Rounds that don't fit"), so neither needs a ticket.
  Added the same day: cf-parameter-pattern faces (20.8816 | 25.8816, 15, 6) and (23.3816, 12.5 | 17.5, 6), the sides of a 5 x 5 x 2 mm boss, 3 mm, propagation off and on (main cuts a
  groove 1 mm deep into the plate beside the boss; main on the Macs refuses all four), on condition that v0.4.123 and 0.4.125 build none of the four right (they don't). Live refuses
  the made-up shape too (hm0101-lowboss, 3 mm, propagation off and on; it builds 1 mm, as ours does), so no ticket is needed.
- **FILLET-RUNS-ON-UNPICKED-EDGE (lead, 2026-12-31; settled the same day).** With propagation off, a round also takes the unpicked edge straight across a dip as long as the dip
  is shallower than the radius, as live does (three made-up blocks, radius swept). core-second does the same and is right; 0.4.124, which stops at the picked piece, was wrong.
- **FILLET-SECOND-BUILD-COSTS, 0.4.126 (lead, 2026-12-31).** 0.4.126 may ship with the crash cures (f8c3922617 and patch 0059) and without core-second. In that case the
  slower fillet picks named for 0.4.124 and 0.4.125, and draft-pool-hang-2133's 3 mm pick, stay excused in 0.4.126 too, as long as none is slower than in 0.4.125 by the
  usual rule. The refusals allowed for core-second (socket walls, drafted top) don't apply to a build without it.
- **FILLET-LOW-WALL-MAY-REFUSE (lead, 2026-12-31).** With core-second, 3 mm Fillet picks on faces lower than two radii may go Ok → Error, because main's body is wrong in all of
  them: neg972-before-mirror faces (8.3461, 20, 10) and (31.6539, 20, 10) and their six mirrored copies (pocket 4 mm high: the picked corners stay sharp over half their height,
  36.4 mm³ missing) and cf-transform-pattern face (5.548, -37.5958, 27.5) (rib wall 5 mm high: a fin 1 mm high with a slot behind it), each with and without propagation. These
  only. Tickets FILLET-LOW-RIB-WALL (P1) and FILLET-LOW-POCKET-WALL (P1 if live builds it, else P2).
- **SHELL-WALL-CUT-SQUARE-5267 (lead, 2026-12-31).** core-second may change bop-pairs-gpf-5267's Shell 4 (Part 6, and its copies in Mirror 9 and Linear pattern 5) from
  13,198.5581 to 13,205.7863 mm³ (25 → 23 faces): main ends one wall square instead of flat in the opened face's plane; the missing wedge is 7.23 mm³ by hand, and main's wall is
  0.176 mm at its thinnest where 1 mm was asked (bool's measurements; not compared with live). This part only.
- **SHELL-5267-SLOWER (lead, 2026-12-31).** core-second may land although the same Shell 4 then takes 17.4–18.8 s instead of 9.6–10.3 s (processor time, in turns; the slabs way
  works about 15 s and fails, the sheets way then builds it in 2 s). Main's body there was wrong, so the speed rule doesn't stop it. This Shell only, and only on main: 18.8 s is too near the
  Shell's 30 s limit, past which a right part turns into an error. Before 0.4.127 is cut either it is back to main's time (+20 % at most), or it is shown to build with the limit set to 20 s.
  Trying sheets first must be limited to this kind of opening and may not slow any of the 13 Shells of SHELL-SHEETS-TRIED-FIRST-SLOWER or others.
- **SHELL-REFUSALS-LONGER-0.4.127 (lead 12-31):** The Shell stack may take longer to refuse the 64 Shells bool measured on 12-31 (refusals-1231.txt, kept by bool on the lead's machine), in 0.4.127 only, by name: main refuses each of them too, so nobody loses a body. On the final commit none may take more than a tenth longer than in that list, and none more than 85 s of processor time; a Shell that isn't in the list keeps the usual limit (20 % or 0.3 s, whichever is more). The three outward 2 mm Shells of c2-sm-tablet-stand that an earlier state of the stack built may stay refused in 0.4.127, as on main. The work limit isn't raised for them. SHELL-REFUSAL-SOONER is P1 for 0.4.128: one limit for the whole Shell, over all its ways together, so that a refusal ends near 30 s and the three build again. What SHELL-STACK-SLOWER-NAMED allows "in 0.4.126 only" counts for 0.4.127 instead, since the Shell stack ships there.
  - 2027-01-01 (lead): 0.4.127 is cut from a5def4eb without the Shell stack, so these allowances, and the eleven leaning-L refusals (at most twice main's time and 10 s), hold for the first release that contains the stack, and only that one. SHELL-REFUSAL-SOONER is due in the release after it.
- **SPEED-ASM-OPEN-BODIES (lead 12-31):** With SPEED-ASM-OPEN three recorded cuts of asm-scissor-lift may give another body, by name, because all three were broken before: 38cf0bf45f5aa690 (112265.3923 → 114038.9960 mm³, 2 solids → 1, valid now), fc71a2b95ef55405 (22539.9284 → 22540.0431 mm³, valid now) and cdefde6e6cfca9f2 (22539.3164 → 22539.4057 mm³, still broken, its feature goes on to the next way as before). A finished feature or part that changes comes to the lead by name; one that was right on main may not change.
- **SLOT-END-PLUMB-WITH-OTHER-END-0.4.126 (lead 12-31):** In 0.4.126 only, a slot's end dropped level or plumb with the same slot's other end may take no constraint where live adds a Vertical (hm1228-sk-slotpin, both takes, steps 89 to 94). It is the price of the cure that keeps a dragged end from being tied to its own cap; the sketch still solves and the constraint can be added by hand. 0.4.127 must match live again there, with the cap and the slot's sides still left out. Any other slot recording that gets worse is not covered.
  - 2027-01-01 (lead): holds for 0.4.127 too: that release keeps 0.4.126's whole crates/sketch, because main's newer solver opened 12 of 261 files saved by 0.4.126 in another shape (qa). The newer solver ships once every shape that changes on opening is shown to be live's, document by document.
- 01-01 (user) **NO-CONTEXT-LIMIT**: no 200k cap and no "compact me" any more, for the lead and every agent. Claude Code compacts by
  itself: never set `autoCompactWindow`, never end a turn or ask for a compaction because of context size. Older handoff lines are void.
- 01-01 (lead) **DISPLAY-PICTURE-NOT-IN-THE-FILE**: the ready-made 3D picture goes into the app's cache folder only, never into the
  .noshape (a user's 8 MB document grew to 82 MB). Old files give the room back at their next save; the thumbnail may stay.
- **OLD-STATES-AS-DIFFERENCES** (1 Jan 2027): in a .noshape the newest state of every workspace and every version stays whole; older states of a large tab may be stored as a difference from one whole state, after a byte-for-byte check. No new file version number: an older release opens and edits the file, and only going back to such an older state fails there, with an error. The whole state is never deleted or rewritten while a difference needs it; a broken difference costs that one history entry, never the document.
- 01-01 (lead) **SKETCH-SHAPE-FROM-THE-STORED-SKETCH**: as live (live2, 1 Jan, made-up arm, elbow and slot): a sketch's shape is worked out from the stored sketch and the present values each time, whichever way a value got there, also after a refused value and after saving and opening. Opening a sketch and ticking it unchanged changes nothing; after any drag, the tick stores the whole shape as shown, and that is the new start. Every solver change is tested for it.
- 01-01 (lead) **SOLVER-CURE-CHANGES-THESE-FILES** (skasm 772a6596, against 0.4.126, 2,257 stored sketches replayed): these documents may open changed, no other may change through the cure (what main already opens differently from 0.4.126 is judged by name before the solver ships). By live's rules, measured on made-up shapes: c2-bottle-split-1 to -6 and -8, train-joe-1, -5, -7, -8, untitled-document-chris-1 to -6 and -8, c2-sm-tablet-stand-1 to -4 and -6 to -8 (-2, -6, -7 are the same sketch as -1 and -8, not measured themselves; features in error become OK). Because 0.4.126's shape is broken and live's rule gives the new one (these shapes themselves not measured): c2-config-parts-linear-rail-2, c2-duct-multipart-3, -4. Errors accepted: c2-bottle-split-2 Shell 1 (live refuses it too); c2-bottle-split-3 Shell 1 and Split 1, until bool's P1 ticket for that Shell is done (its sketch was already in error in 0.4.126). **Open again (01-02):** "live refuses it too" for Shell 1 of c2-bottle-split-2 and -3 rests on a made-up bottle whose picks were written as "the faces farthest up" and found two faces, where the real document stores one. live2 repeats it with the stored face; until then the error is not accepted as live's. The sketches and Revolve 1 stand.
- 01-01 (lead) **SKETCH-DIAGONAL-LEADS**: as live (live2, 1 Jan, made-up shapes): in a free four-sided outline whose four sides and one diagonal have a size, the diagonal keeps its direction exactly when sizes change. Its left end (smaller x) stays, or its lower end if it is exactly upright; the other end moves along the diagonal, and the two remaining corners follow from their side lengths, each on the side of the diagonal where it was drawn. Drawing order, line direction, dimension order and distance from the Origin don't count. A single free line with one Length does the same. Two takes on 12 shapes; one so far on the exactly upright diagonal and the single lines; fitted afterwards, not a blind test. Exception (one take, three shapes, points locked beforehand): a side held Horizontal that has a Length leads instead, its left end stays and the diagonal turns. Unchanged from 0.4.126: a side held Horizontal without a Length (measured, no rule found), a side held Vertical, the diagonal held, more than four sides, a second diagonal. Numbers: behaviours.md, "01-01 Which corner or end stays when two sides of a sketch get new sizes at once"; calculator /root/onshape-research/live/skasm/openold-0101/diagrule.py.
- 01-01 (lead) **SKETCH-BENT-SHEET-FOLLOWS**: as live (live2, 1 Jan, made-up shapes): a bent sheet held nowhere (a level line, an arc and a second straight line, an upright at the first line's other end, all offset once; the thickness is a Distance between a line and its offset; "left" is smaller x) when sizes change: (1) in the pair the thickness is measured on the offset stays and the sheet's own line goes away from it; (2) in the other pair, of two uprights the left one stays, on a level pair the sheet's own line leads and its offset follows; (3) when the bend's radius or angle changes, the left one of its two lines leads, judged by their ends at the bend: the level line stays, or the slanted line turns about the point where the two lines met without the arc, keeping its near end's distance from it, and the level line follows; with the thickness measured on the level pair the level line leads on either side; (4) the level line's far end stays in x unless that line has a Length, then it follows the corner; (5) a line that stays keeps its free end, one that moves takes it along and its own Length acts there, and lines without a Length keep their drawn length. Two takes: 17 of the 25 shapes it was worked out on, and six new shapes (168 points at half and full change) within 0.0005 mm of points locked beforehand. One take: the other eight, and "left" at the bend's ends (42 locked points). Not tried, so unchanged from 0.4.126: the whole sheet at an angle, more than one bend, a level line with a Length when the slanted line leads. Calculators: bentpred16.py for any sizes; bentrule.py, predict(…, levlen=True) and lenon='o_up', for a Length on the level line or on the offset upright, with six11's sizes (bentpred17.py must be told which line leads; it only locked two readings), locked points six16-pred.json and six17-pred.json, shapes six*-madeup.json: /root/onshape-research/live/skasm/openold-0101.
- 01-01 (lead) **INFENTO-CHANGED-SIZES-ACCEPTED** (core a574662aba, against 0.4.127; qa's public files saved at changed sizes): infento-1dc32b-1230-1, -2, -3, -4, -5, -6, -7 and -8 may open changed: Extrude 51 goes from Error to Ok (the cure) and Sketch 28 from Ok to the warning "Some external references are missing.". Reason for the warning (corrected 01-01 21:50, the first one given here was wrong): two picked regions that touch are made into one part, and that part kept only the first region's names, so an edge Sketch 28 took from Extrude 78's second region wasn't found. Core's next change finds it again, and the warning goes with it. The same eight files also lost three parts or had one in another place; that is not accepted: ticket PIECE-NUMBERS-FOLLOW-THE-LIST.
- 01-01 (lead) **FILLET-ON-A-WALL-WITHOUT-THICKNESS-MAY-REFUSE** (core 88d2a70b68, against 0.4.127): in our made-up 100 mm square plate, 3 mm thick, with three holes along one arc of radius 20, a saved Fillet on the four rims (8.356|-8.356,17.92,3|0) goes from Ok to Error. 0.4.127 left walls of no thickness between the holes inside the solid, and these rims were theirs; live has nothing there. None of the 943 public files at changed sizes has such a pick.
- 01-01 (lead) **OPEN-AT-CHANGED-SIZES-TOO**: a change to the model, the kernel or the sketches opens the saved documents at the sizes they were saved with and at qa's changed sizes (943 public files) before it lands. Every difference from main is named.
- 01-02 (lead) **CHAMFER-WIDER-THAN-HALF-A-NOTCH-BUILDS** (core, box bug B6): live refuses a Chamfer wider than half the width of a narrow notch (live2, 14 made-up shapes: 0.625 mm on a 1.25 mm notch builds, 0.65 doesn't). Ours builds it, the two sides meeting in the notch. That is live's limit, not its behaviour to copy; main already built 2 mm there, and a user's loop needs it. The tests hold values worked out by hand, with a note that live refuses.
- 01-02 08:56 (lead) **genesis-trunk-hanger-6, Fillet "1.5" may go from Ok to Error at changed size 6** (core, the guard after offsets in box fix d): 10 of
  its 12 picks are missing there, and today's Ok is a wrong body (both edges stay sharp, a groove is cut beside them; FILLET-CUTS-BESIDE-ITS-EDGE). Only
  this feature at that one of qa's eight sizes; "never Ok to Error" stands for everything else. At the saved size it is an Error today already, where live
  builds it (TRUNKHANGER-15-TJUNCTION-CONIC).
- 01-02 09:12 (lead) **A-PART-IS-NEVER-SWAPPED-SILENTLY** (core, psui, look; tickets 00a8f8cb5c, 0164183fa6): a reference to a part, its faces or edges (an
  assembly's instance, a Remove's or Add's chosen parts, a Derived, a context, a drawing, name, colour, material, part number) belongs to that part by an id of
  its own, never by its place in a list, a file or a feature's results, and an id is never given to another part. If the part is gone or can't be told for
  sure, the reference shows as missing. This holds even if live mixes parts up in such a case; what live decides is which default names are shown and which
  changed part still counts as the same one. Saved documents open unchanged: old references are carried over at the saved state.
- 01-02 09:46 (lead) **OLD-FILE-CUT-PIECES-SWAP-ON-OPENING** (c7f25b017f): a file whose last saved step is older than 0.4.92's release (10 December 15:26 UTC) gets its cut
  pieces carried over, so names, materials and assembly stay on the right piece. A file saved later stays as it is: its user may have put the parts right by
  hand, and a cure would swap them again. The carry-over itself is saved, or the next opening after an edit would swap the pieces after all. Onshape's order of the pieces (4c4e18c4bd) stays for new cuts.

## HUNTING-KNIFE-8-SPLIT-4 may error at its changed size (lead, 2027-01-02)
With 39bd268d7b (a patterned wall keeps its name), Sketch 18 of c2-hunting-knife-8 no longer takes another edge when the
edge it uses is gone at the changed size: it keeps its saved line and warns, and Split 4 then says it can't split the
part. 0.4.128 took one of two other edges and turned the line by 116 degrees. Accepted by name, at that size only; the
saved size must stay as it is. A used edge that is gone stays gone (A-PART-IS-NEVER-SWAPPED-SILENTLY). qa's six patterns
with a round on a piece of a cut-up edge (count 4 to 3): live answered (EP1, EP3, 01-02 15:09). The Fillet stays OK with
nothing missing; a pick whose piece is swallowed by a neighbour moves to the piece that swallowed it and rounds only that
one; with 4 copies again all is as before. Ours does the same: no missing pick, and no round on pieces nobody picked.

## 0.4.129: Ok to Error at changed sizes accepted by name (lead, 2027-01-02)
No saved document goes Ok to Error against 0.4.128. At a changed size these do, because the new solver gives their sketch
another, right answer (most warned before) and a later feature can't use it: bottle-split-3 Shell 1 and Split 1,
impeller-loft-4 (corpus and compat) Fillet 1 (live fails too, or the pick is gone); wave-washer-2 Loft 1, rings-loft-1
Chamfer 2, lora-enclosure-ribs-3 OLED Hole Slope Chamfer and both Main Fillet Internal Trim, extension-spring-2 and -3
Plane 1 and Mirror 1, loft-guide-curves-driven-pattern-2 Sweep 1. The second group is accepted for 0.4.129 only: each
gets a reason or a cure. skasm, 01-02: **wave-washer-2 is right, live refuses it too** (the guide misses the profiles;
behaviours 12948, 48888). **driven-pattern-2 is right, live refuses it too** (the path is a zigzag whose tips bend at 0.013
to 0.020 mm, tighter than the wire's radius of 0.0203 mm; behaviours 553, same words). rings-loft-1: core's ticket
CHAMFER-OVER-A-SLIVER-TIP-FAILS. The springs: skasm's SKETCH-BAR-ON-ONE-FREE-LINE-THROWN, waits for live (TB).
lora-enclosure-ribs-3: waits for live (L).

## SHEET-METAL-HOLES-WITH-REAPPLY (lead, 2027-01-02)
A pattern of holes in active sheet metal with "Reapply features" on: live gives an info and builds nothing (behaviours.md
59339, twice). Ours makes the copies as it does without Reapply: where Onshape refuses and we can do the work, we do it.
The copies must be real holes in the flat pattern too, and a file made this way opens the same in every later version.

## INFENTO-CHANGED-SIZES-ACCEPTED holds for the saved size too (lead, 2027-01-02, 0.4.129)
infento-1dc32b-1230 as saved: Extrude 51 goes Error to Ok (core's a574662aba). Its new part is right by hand (ends
12,181.1784 mm2 each, times 3 mm), the other 96 parts keep shape and volume (Part 17 and Composite part 7 lose two walls
inside the solid), and 61 parts get a default number one higher because the new part comes before them.

## NAMES-FROM-AN-INEXACT-SKETCH (lead, 2027-01-02, 0.4.129)
learning-center-michael at changed size 1: picks made at that size in 0.4.128 (5 faces and 27 edges of Fillet 2) are
missing in 0.4.129, with their error. Accepted by name. 0.4.128's sketch was 0.000087 um off, so Fillet 2 numbered five of
its faces; the new solver is exact and names them. The old numbers can't be told apart safely (29 of 32 fit several faces),
and of the names made at the original size 0.4.129 keeps more at this size (loses 15 of 143, 0.4.128 lost 42). Holds only
where a lost pick shows as missing: never another face, never a dimension of 0. A document as saved that loses a pick
which 0.4.128 found stays a HOLD.
Corrected 16:30: one of the 45 dimensions made there at that size reads 0 after Update (75.47 before), unmarked. It doesn't
hold 0.4.129: a changed size only, 0.4.128 itself shows 0 when a dimension's edge is gone, and nobody takes 0 for a size. It
is in the Known problems, and psui's dimension fix (DRW-DIMENSION-ON-A-SHAFTS-SIDES-STAYS-OLD) must mark it as lost.
Six edges of the same rounds keep their names there but run the other way (bool 01-02, on 741cc565bf; B-splines, ids 33b417431f1a,
bcb4ec66b666, 89d6e5d510ec, aefcf25b8097, b41db8fe2e28, ac738d97af86). Of six real fastened mates on them five end up turned
or moved, with Ok; 26 of 26 dimensions of that test stay. Two of eight mates on edges that kept name and direction are lost
with their error. Same cause, same changed size only, so it doesn't hold 0.4.129 (lead). A turned edge in a document as saved
stays a HOLD. Core's saved direction (CONNECTOR-DIRECTION) must cover such edges too: its test takes this document.

## AN-UPDATE-KEEPS-WHAT-HANGS-ON-A-BODY (lead, 2027-01-02)
For every saved document, against the last release, before a change to modelling, the sketch solver, names or the Boolean
lands, and in every release verdict:
- each face, edge and corner at an unchanged place keeps its name, or its old name still finds it;
- each straight edge keeps its direction (start and end), each circle its axis: a mate connector takes its Z from it, so
  a swapped edge turns the mated part by 180 degrees and the mate says Ok. Names don't show this.
  What counts is the edge's own curve, which mates and feature directions read. An edge that only its face lists the other
  way round (genesis-trunk-hanger, 14 edges in 0.4.129) is no fault as long as the connector and later features on it that
  tell start from end (two-distance Chamfer, variable or partial Fillet, Sweep along it) come out the same.
- mates (place and rotation), drawing dimensions and later features made in the last release stay as they were.
A lost or swapped one in a document as saved is a HOLD. Checks: qa's turn.py (small parts) and dirs.py (directions), bool's
names comparison. 0.4.129 went out without five commits for this (39bd268d7b, ad196f56c0, 3f3c36d1dd, 88d2a70b68,
a574662aba); they come back only when they pass.

## CONNECTOR-DIRECTION (core and skasm, approved by the lead, 2027-01-02)
The lasting cure for mates that an update turns round. Live (behaviours.md, 01-02 16:09 and 16:13): a mate connector's Z on
a straight edge is the edge's own direction. A level edge of an extrude runs as its sketch line was drawn, an upright one
against the extrude. How the body was built doesn't matter, and a line drawn the other way turns the connector with it.
1. Rule (core: regen, kernel): a feature gives its edges live's direction, and an edge that stays where it was keeps its
   direction through later features. Documents saved before keep today's reading. All readers go through
   `Context::edge_way`. The rule for edges that only a Boolean or a round makes waits for live (REQUESTS.md MD8 to MD13).
2. Note (core and skasm): the file saves, with each pick on a straight edge, the direction its edge ran and the version that
   wrote it. It counts only between versions, for what an update changed: a line drawn the other way in the same version
   turns the connector, as live's. An older program ignores the note, and when it has saved the file without it, its
   absence turns nothing.
3. Files saved before that (skasm: crates/assembly): the saved places decide, by rotation only, and only where exactly the
   opposite direction makes every mate hold. If it isn't clear, the direction stays as the body gives it, without an error.
   skasm's count over the saved documents decides whether this part is worth it.
A circular edge's axis falls under 1 and 2 as well where no flat face beside it gives the direction. Lands on its own, for
3 January 16:57 UTC if all is green, else one release later. Until then no change may turn a stored direction.

## FIELDS-SHARE-ONE-WIDTH (user, 2 January 2027)

In the New look, a row with a name and a field (or list) gives the field 45 % of the row's width (40 % cut "-123.456 mm"), so the fields of a panel
or dialog line up; the name takes the rest, ends in "…" when it doesn't fit and has the full name as its tooltip. One rule
in `crates/ui/src/form.rs`, the share is a theme token. Switches stay at the right edge; fields without a name stay full
width. Classic keeps Onshape's layout. Dialogs whose fields already line up (Standard content, drawing dialogs) keep theirs.

## A "declined" result that was only an interruption (lead, 01-01)
A message that arrives while a command starts can end it with "The user doesn't want to take this action right now. STOP …". It happened five times on 1 January, each time with an agent's message in the same seconds.
- `python3 -I -W ignore /root/lead-scratch/bin/declined.py <your session file>` says for each such result whether a message came with it. If one did, you may run the command again.
- "NO MESSAGE: real" is a real no: don't run it again or get the same thing another way, go on with other work and tell the lead.
