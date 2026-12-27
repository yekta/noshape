# psui (Part Studio UI): current state
Updated 2026-12-25 21:15 UTC. History up to then: docs/handoff/archive/psui.md (not read by default). Standing rulings:
docs/DECISIONS.md (read first; it wins over anything here).

## Setup

- Worktrees under /root/projects/noshape-wt: psui-undo (branch psui-tips), psui-uf3 (branch psui-loopm), psui-handoff (docs on psui-ho; psui-rapp = what rapp is built from). Commit as yekta (AGENTS.md), subject "psui: …".
- Hosts (DECISIONS 02:46 12-25): **ymini / ymini2** crate tests and clippy, at most ONE ticket of mine on each (`NOSHAPE_RB_HOST=ymini NOSHAPE_RB_ONLY=1`, one ticket with all steps, as fl9.sh); **spark**
  replays, pictures and the app builds they need (production machine: DECISIONS "spark" first), through ~/bin/slot, 5 apps, at most 40 min a ticket, scripts detached in ~/tmp/psui; **vibe2** only the land queue.
- Runs longer than a turn: `systemd-run --unit psui-<name>`, never a plain background task. land.sh of code as a unit too (precheck 90 to 750 s).
- The GPUI dialog matrix is `dialogs::the_dialogs_matrix_matches_live` (DIALOG_ROW=…).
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
  Run: `NOSHAPE_RB_HOST=spark tools/tiers/rb.sh bash -c "$(cat /root/psui-scratch/uip-some.sh)" uip-some <out> <names…>`
  (`~` in remote paths expands locally: pass /home/noshape/… paths on spark, /home/ngyekta/… on vibe2). Output buffered: the log fills at the end.
- `psui-shards.sh <out> <names file>`: the same in 3 shards, then one `--compare-only` score. The names file must be on
  the host (scp it first). psui-names.txt: the 1021 psui-area scenarios with live takes.
- Compare without rerunning: `python3 tools/ui-parity/run.py --compare-only --out <dir> <names…>` (through rb.sh).
- Runner env: NOSHAPE_UIP_LOGS=1 (app stderr), NOSHAPE_UI_SHOTS=<dir> (a screenshot per step), NOSHAPE_PERF=1,
  NOSHAPE_CACHE_DIR (fresh: cold runs).

## NOW (12-27 09:16)

**09:16 12-27, newest first (wins over what stands below):**
- **Orders (lead, after the 09:1x compaction):** interference messages and their tests, then the P3 replay readout (768970ab6d, is in
  psui-face3), then the next P1s of mine. What isn't queued by 14:00 UTC goes into the next release. ≤40 lines at 160 characters per
  command, end at 180k.
- **Queued:** psui-face3 as cd079693 (worktree psui-bom, keep it clean).
- **Runs, none has started (their logs are in /root/psui-scratch):** ymini **psui-f7** (f7.log; view key, interference; the lead moved
  its ticket into slotq.aside, it comes back by itself). ymini2 **psui-r1** (r1.log, r1run.sh; the tree of psui-rows fcaf2c8ddf, so
  psui-rigid too: compile, clippy, the new tests with and without the change, AGENT_API_r1.md, ops/assembly/assembly-ui in full; a
  compile error ends it at once). spark **psui-opchk6** (opchk6.log; I put the psui-rows tree there while it waited, so it checks
  fcaf2c8ddf although its log says 19151ad021). spark **rp** (rpwait.log) and **sf** (~/tmp/psui/sf.out, "SF-DONE": the tolerance dialog
  with qa's main1729fc2c; one crop of the last ~/tmp/psui/sf/f*.png, then tick GDT-SYMBOL-FONT).
- **psui-rigid:** live2 answered the last open point (09:07, edit5/edit6): surfaces and sketches are drawn at once when their filter goes
  on, gone at once when it goes off, there after the check; ours does that by the code, add it to the dialog's test. Asked of live2
  (09:15 in the relay): Restore after ✕, "Edit…" in the graphics menu, Esc with several picked, a configured subassembly's menu.
- **New, next to code: CONFIGURED-MATERIAL-MASS** (docs/TICKETS.md, with the plan); its own branch on psui-rows, no code written yet.
- Closed: ISOLATE-SHOW-INTERNAL-GEOMETRY (its test is on main).

**08:58 12-27, before that:**
- **psui-face3 is QUEUED as cd079693** (27 commits, both checks and the precheck green; g1 rc 0: ops 616, assembly-ui 342, app 77). Not landed yet. Keep psui-bom clean until it is; don't queue from psui-bom before that. Once on main: one release-note line to the lead, tick its tickets, then psui-insconf, psui-interf, psui-viewkey each on its own (after f7 is read).
- **f7 on ymini** (interference with its three corrected tests, insconf's clippy, view key): running since 08:45, nothing read yet.
- **psui-rigid = 19151ad021:** the dialog "Edit Part Studio instance" is written (Change configuration's dialog with the three filter buttons, preview, one step, Restore), "Edit…" first in the row's menu, no freedom icon when nothing comes in, UI test `a_whole_part_studio_is_edited_in_its_dialog`; style_guard green. NOT compiled: unit psui-opchk6 checks this tree on spark (opchk6.log). Guess, not in live's takes: Restore puts the change back as one step (as Insert's does), and the message shows only when something was changed. Ask live2. Missing: tests run, AGENT_API.md, a P2 ticket; the graphics menu has no "Edit…" (not recorded).
- **psui-rows = fcaf2c8ddf** (on psui-rigid, checked out in psui-bom2): ASM-INSERT-ROWS-AGAIN. Parts picked since the last click follow together, the last picked's box centre at the pointer; copies are counted per dialog; after a click only the dialog's first part stands off. Test `parts_picked_row_by_row_are_dropped_together`. NOT compiled. Guesses: Esc drops everything on the pointer; standard content is placed by itself. The op `assembly_insert` still counts all copies in the assembly.
- **spark rp** (339 takes for the cylinder drag and the edge reach): its build waits in cargo's queue.

**08:47 12-27, before that (wins over what stands below):**
- **psui-face3 = 0ed260e76b (worktree psui-bom, clean, 27 commits on main of 08:38) isn't queued yet.** The full run of the old tree
  (f3y, ymini) is read: all green but three small faults of ours, corrected and folded in: the assembly's sketch point test aimed
  outside the window; one colour and one size too many typed in (style_guard compiled and run here by rustc: green now); the fourth
  red, AGENT_API.md, is in the branch's top commit. **Waiting for two results of the corrected tree:** unit psui-g1 on ymini2 (g1.log:
  compile check of the workspace, then ops, assembly-ui and the app in full) and the compile check on spark (opchk6.log; its first
  line names the old sha, but the corrected tree was synced before it started). Both "END rc 0": queue at once from psui-bom,
  land.sh as a unit, one release-note line to the lead. If ymini2's compile check is green, spark's adds nothing. At 13:00 take
  out what is still red, all queued by 14:00.
- The held drawing view (TAKE-DRW-HELD-VIEW-READ, the lead's "P3 replay readout") is in psui-face3; its takes are in rp.lst below.
- **Replays on spark: a2 and cy were LOST** on the evening of 12-26 (their processes gone, no DONE line; cy never played one take, its
  base app was deleted since). New in their place: **rp** (spark ~/tmp/psui/rp: rp.sh, rp.lst 339 takes, results ok/<take>, app built
  from branch psui-replay = eb207c2581 = psui-face3 + the cylinder drag + the edge reach, source ~/agents/psui-uf3/src: don't sync
  there until RP-DONE). Local unit psui-rpwait writes "END …" to rpwait.log, also when the script is gone. A take that differs is
  played with qa's newest main app (main1729fc2c) before it counts. Clean = psui-land2 and psui-reach land (rebased picks
  are on psui-replay: 69fbd1f537 drag, 3e82dd0087 test, 0c6cea409b reach, eb207c2581 docs). "CY-DONE" and "ONE-DONE" below mean RP-DONE now;
  ~/agents/psui-undo on spark isn't needed any more.
- qa: 0 of the 207 clicks differ on green 465b4e0f36: FACE-FIELD-HOVER-ACROSS-EDGE is closed.
- **Interference (f5 on ymini2 ended rc 1), three faults of ours, all corrected and folded in, NOT run again yet:** the plate test
  asked OCCT for a box thinner than it makes (now 0.001 mm); the assembly dialog's test had no front layer, where the bubble is drawn
  (now open_assembly_with_front); clippy field_reassign_with_default in assembly/analysis.rs. Green there: assembly, ops,
  part-studio-ui's dialog, the coverage test; model-core in full but for the plate. Red without the change as wanted: model-core,
  assembly, ops. The assembly dialog's red run doesn't count (it failed for the layer), part-studio-ui's wasn't made.
- **Known difference (P3, write it in when INTERFERENCE-ERROR-SAYS-NONE is ticked):** a plate 0.0001 mm thick through a block: live lists
  it, main's CLI finds nothing (0.0001, 0.00011 and 0.0002 mm none, 0.001 mm found). Script: /root/psui-scratch/plate/p.py.
- **The stack in psui-bom2, rebased on psui-face3 0ed260e76b, each its own land after it:** psui-insconf 44764bda8c (f4 on ymini2 read, rc 1:
  its own 9 tests green, 1 red without the change as wanted; assembly and drawing in full green; the reds in ops (2) and assembly-ui (3) are
  tests corrected since; its CLIPPY never got past assembly/analysis.rs, so ops' and assembly-ui's clippy is unproven until f7), psui-interf 86aaf75afc, psui-viewkey d9ef828d1c. **f7 on ymini** (f7.log; waits, order there: skasm,
  core, qa, then we) has this rebased tree and now also: AGENT_API7.md, model-core, assembly and ops in full, the two interference
  dialogs' tests with and without the change. The view key and the three corrections are compiled there for the first time.
- **psui-rigid 7da10e2447 (checked out in psui-bom2; WIP on psui-viewkey, not compiled): "Edit…" for a rigid Part Studio.** Done:
  `StudioContents` (parts on, sketches and surfaces off) as `Instance::contents`; the evaluator brings in solids, surfaces and the
  SHOWN sketches by it, other documents' studios too; the BOM leaves wires out; the op `assembly_edit_part_studio` (ops/assembly/
  structure.rs, `edit_part_studio_instance` and `is_whole_part_studio` in ops/src/assembly.rs for the dialog too), `contents` in assembly_list, an example, the
  e2e test a_whole_part_studio_brings_in_what_its_edit_says. Missing: the coverage.rs row with the dialog, the dialog "Edit Part Studio instance" (relay live2 file line 5815; row menu order at
  line 5758: "Edit…" first, no "Replace instances…"), the DoF icon gone when nothing comes in, the ticket (P2). Surfaces came in
  before and don't by default now, as live. When live draws a surface or a sketch: hm1227-asm-rigid-edit5; ours draws a
  sketch only if it isn't hidden (a guess).
- **ASM-INSERT-ROWS-AGAIN:** hm1227-asm-insert-rows-again3 t1 is read (live2-scratch/l24/rt/read), t2 not yet; no code before t2.
- Both Macs until 15:00 UTC, one ticket each.

**07:55 12-27, newest first (wins over what stands below):**
- **When f6, f2y and f3y are green:** AGENT_API.md from ymini agents/psui-bom/out into the branch, then queue psui-face3 with land.sh as a unit,
  without asking (by 14:00 for the 17:00 release), one release-note line to the lead, tick the tickets.
- Spark: psui-interf's stack compiled there clean (06:53; without the app crate); ~/tmp/psui/opchk4.out checks the app crate with
  the runner fix ("END4 rc").
- **psui-face3's top commit:** TOOLTIP-AGAIN-AFTER-CLICK: the app was right, the replay runner came to
  the tool anew from 40 px above; it stays put now (ui_script.rs, both runners). Tick when hm1225-corner-cha t1/t2 match.
- **psui-interf = f7d0098a56:** plus a test from live's hm1227-asm-interference-odd-parts (a 0.0001 mm plate through a block is
  listed; live listed all pairs without a message, so neither bubble was seen on screen). Synced to ymini2 psui-bom2.
- **psui-interf (a9dba30e5b): live's words are in.** Both dialogs show live's bubble while they're open: red "An error
  occurred while checking for interferences." when no pair could be computed, else yellow "Some interferences may be missing. Try again
  with a subset of instances."; the failed pairs stay listed in red with the reason; the two ops answer `not_computed` and `message`
  (`noshape_ops::assembly::interference_message(pairs, not_computed)`, `Checked.pairs`). One difference from live, on purpose: with a failed
  pair and none found the list doesn't say "No interferences". Synced at 06:23 to ymini2 agents/psui-bom2/src and to spark
  ~/agents/psui-handoff/src, both before their runs began. Not compiled yet. Main finds the overlaps of the private file: nothing for bool.
- **psui-face3's 095cb0dc27:** new on top, TAKE-DRW-HELD-VIEW-READ: a held view reads selected while its frame (17.7 mm high at
  least) still meets its old place; f2 runs drawing-ui in full with it (f1b took the state before it, fine: drawing only). psui-insconf and
  psui-interf stand on the old e350311e37: rebase them after the land.
- f1b still waits on ymini2 (pid 23871 has the slot since 06:14 UTC, 4 tickets of others and mine behind).

**06:18 12-27:**
- **Order now:** (1) INTERFERENCE-ERROR-SAYS-NONE (P1) and the results of the ymini2 runs; (2) the rest.
- **psui-face3 = e350311e37 (worktree psui-bom), 24 commits.** f1 (ticket 81382) ended red at 06:11: 1483 passed, 4 failed in part-studio-ui
  in full, 1 in assembly-ui's picked tests; the thin-face tests are green with the rule and red without it. All five are changed, none has
  run again yet:
  - Section view seen end-on: two real faults in `section_handle_at` (section_manip.rs): the rings' dead centre still took the base when
    the rings are gone, and a ring's axis line won over the base circle. The base is first now. The test's arrow point went from 90 to 60 px
    up (90 px lies in the rings' dead centre at 10.87 degrees).
  - Tests only: the graphics menu is opened by the ContextMenu event (these tests have no pick renderer), a feature row's hover waits its
    100 ms, "Roll to here" is clicked instead of chosen by arrow keys (arrows close the menu, as live), the wrapped-row test reads
    ui.ctx_menu's labels and measures "Select other…".
- **Runs: unit psui-fchainc** (fchainc.sh/.log; psui-fchain, -fchain4 and -fchainb are done or stopped): f1b (those tests with and without
  their fixes, f1b.log), f2, f3, stopping at the first red of these three; then f5 (interference), then f4 (configurations), red or green.
  f1b was SYNCED and waited for the slot at 06:17 (pid 28136 held it). part-studio-ui in full has to run once more after f1b: not in the chain.
  A background wait reports f1b's end. When f1b to f3 and that full run are green: copy AGENT_API.md, queue without asking.
- **psui-interf = e49c906bf4 (worktree psui-bom2), on psui-insconf 078609c2e1, on psui-face3. Neither compiled nor tested.**
  - Interference: `interferences`, `instance_interferences`, `interference` return `Checked { overlaps, not_computed }`; both dialogs list
    such a pair in red ("A and B: couldn't be computed", the reason as tooltip), "No interferences" only when every pair was computed;
    assembly_interference and analysis_interference answer `not_computed`. The wording is mine until live2's take on live comes.
  - Tests in model-core, assembly, ops (more.rs), assembly-ui, part-studio-ui; f5 runs them with the change and, but for part-studio-ui's,
    without it (red wanted), and writes AGENT_API.md to ymini2 agents/psui-bom2/out.
  - Cause in the private file (vibe2 ~/tmp/psui/ggi, a Boolean Intersect in a copy, main's green build): the 88,812 mm³ part with the 8,276
    mm³ one fails with "a face of the result came out inside out", so the new list should name it; not yet run with my build. With the 70,849
    and 46,596 mm³ parts: "do not intersect", no error, not checked another way (for bool). In the ticket (db5daf63ef).
    After landing: run assembly_interference on that copy, then delete vibe2 ~/tmp/psui/ggi and /root/psui-scratch/ggi by exact name.
  - psui-insconf is one commit now; an instance's tooltip lists EVERY input, defaults too (live hm1227-asm-config-tip, two takes).
  - **f4 and f5 no longer sync by themselves:** they test what is in ymini2 agents/psui-bom2/src. That sync ran in the background at 06:17,
    not finished; it must print "SYNCED2 e49c906bf4". Don't edit psui-bom2 before that. After a later change there, sync again by hand.
- Spark's compile check (pid 624522, opchk3.out) still waits; its folder has psui-interf's crates. Its wait hit the 2 h limit and was restarted.
- **New, from qa through the lead (P3, test side only, qa files the ticket):** my 768970ab6d leaves a held drawing view out of the replay
  state too often: hm1224-drw-viewdrag s2 to s4, s10 to s12, s42 to s44, s59 to s61; live reports Front as selected there.
- Asked live2 at 06:14: hm1227-asm-rigid-edit ("Edit…" of a rigid Part Studio instance: parts, sketches, surfaces, configuration; the help
  has it, ours doesn't). No ticket yet; no code before its take.

**05:53 12-27:**
- **SECTION-HATCH-GOGGLES: cause found, look has the case (message 05:42).** It is the mesher: part b0's display mesh has 12 to 60 open
  sides at every quality (134 of 207 faces ours, 73 go to BRepMesh; B-spline faces 0 and 2 are 5 to 11 % off in area); part s48 has
  triangles of one torus face turned the wrong way (GAPS 3/3/44/25). look's new mesher (05:27) doesn't fix b0, and on s48 it brings
  new faults (torus face 3: 11606 gaps, 461 ms for 13). Inferred, not shown by a ray count: that these very faces make the red pixels.
  Outputs /root/psui-scratch/gg/prm (main) and pr (new). **When look sends a sha:** render the section again; then delete vibe2
  ~/tmp/psui/gg and /root/psui-scratch/gg by exact name (look copies from there, so not before). Put the cause in the ticket (no names).

**05:28 12-27:**
- **psui-face2 is now psui-face3** (5f89878a9d, 24 commits, rebased on main e900033f25, the landed copies dropped), checked out in
  worktree psui-bom; keep it there with whole commits only while psui-fchain runs. New on top: Insert > Other documents shows a
  configured Part Studio's inputs and inserts the configuration picked (test
  `another_documents_part_studio_comes_in_the_configuration_picked`, in f1). NOT compiled, not tested. Released rows and another
  document's Assemblies still come in the default configuration.
- Mac: f1 waits behind slot pid 51022 (skasm), its source re-synced to psui-face3 at 05:26. Spark's compile check (pid 624522,
  opchk3.out) still waited in cargo's queue at 05:26; the same stack was being synced to agents/psui-handoff/src (check that rsync
  ended with 0 before trusting its result).
- live2 05:18: for our own document's V1, the Part Studio's row shows "Size: Default" and "Set to last viewed configuration";
  placing with Large follows (which configuration the instance gets, "Change configuration...").
- AFTER f1-f3 are green: AGENT_API.md from ymini2, land psui-face3 without asking (lead 05:20).

**In force (lead, 04:4x):** the hatch pictures' result, Move face's arrow, BOM sums with thin faces and sorting (f1 on ymini2), OP-FS-COMMIT-NOTICES (written). Straight on from this handoff, no waiting. End the turn at 180k.

**A. Landed:** psui-app1 (2322460b78 appearance without a colour, ee5057a8d3 callout's edge), both tickets ticked (3f800dbc82). Release note: "Set a part's transparency or smoothness on its own; its colour stays."

**C. psui-face2 (worktree psui-bom, clean): NOTHING compiled yet.** On psui-stack = main 691c027e + the old psui-app1 + hover fix + Move face's arrow (b38d8e96db); rebase it onto main once B is on it. Holds: BOM Item cell and header sort, thin faces, Select other's test, menus wrap, exploded views red and their starting positions, import message, break line grips, BOM Mass, insert `rigid: false`, mass of faces, nested edit in context, arrows end-on, menu keys, the layer behind menus. New since 04:49:
- f960817539: the layer lies under the camera menu too, the test also turns the wheel and drags with the middle button (live2 04:41 and 04:43, one take each: the wheel does nothing, a middle press only closes the menu); the section arrow's limit is 10.4 degrees (live: hidden at 10.0, drawn from 10.87).
- c5558f8ac7: featurestudio_commit returns `notices`, each with its `tab` (OP-FS-COMMIT-NOTICES; e2e).
- 9780b7ef88: seven rows "feel-1227" in docs/parity/interaction-feel.md.
- c7f80e7c7c: assembly_insert / _replace take `configuration` with `document`, _set_configuration knows the names of another document's inputs (ASM-AUDIT-P2; e2e another_documents_part_comes_in_the_asked_configuration). The dialog's side asked of live2 04:55 (hm1227-asm-insert-otherdoc-config).
- **Runs:** unit psui-fchain: f1 (waits for ymini2's slot; its source is c7f80e7c7c), then f2 (clippy, AGENT_API.md, units, assembly, drawing, drawing-ui, ops), f3 (render, model-data, assembly-ui, app-core, scene, cli, app); stops at the first red (fchain.log). f2 and f3 copy psui-bom when they start: whole commits only. Compile check on spark (remote ~/tmp/psui/opchk3.out, same source) waits behind qa's must takes.
- **When landing:** AGENT_API.md from ymini2 agents/psui-bom/out/ into the branch; tick BOM-ITEM-CLICK-SORT, PICK-THIN-FACE, ASM-SELECT-OTHER-POPUP, ASM-MENU-WRAP-REVERSED, TAKE-BREAK-LINE-INDEX, OP-MASS-FACE-SECTION, OP-FS-COMMIT-NOTICES, and in ASM-AUDIT-P2: mass of a subassembly's and the top row, insert default, tangent cone/torus, Reset starting position, red explode steps, nested edit in context, standard content's properties, other documents' configuration (the op).

**D. SECTION-HATCH-GOGGLES:** see 05:44 above.

**spark:** at 01:51 its load was 80 from the user's own builds (ssh took up to 10 s); I started nothing there. psui-opchk and -opchk2 stopped and their four waiting commands ended (the Mac compiled the same code).

**Next without a machine:** OP-MASS-FACE-SECTION's Part Studio side (query_mass_properties has no `faces`; the sums are in assembly/analysis.rs face_section_properties and part-studio-ui menus.rs face_area_moments), low: CLI only.
**Landed:** the small ones 0fecf9446d (21:40), the BOM c4a82547 (22:14, drawing and scene suites green too). Notes sent to the lead, qa told what of the BOM isn't settled with live. No BOM ticket is left but BOM-ITEM-CLICK-SORT (next cut).
**Cylinder drag: psui-land2 = c05272e4d7**, rebased on main 6c936c4ddd without conflicts, for the next cut once CY-DONE is clean. **psui-cut2 = cff17a6f00** (worktree psui-bom) = psui-thin3 + the cylinder drag, synced to spark's psui-undo/src: the cy ticket builds that one app and plays cy.lst, now 121 takes: 26 thin-face, region and BOM takes first, then the 95 (two tickets if one is too short). The lead set spark's tickets aside at 22:48 (~/.slot-aside-first): leave them, they keep their place.

**A plain click on a thin face (hm1226-strip-faceoff t1, one take, read):** with no dialog the face is taken at 20.5 px, from 10.3 px down an edge: the front one down to 4.08 px, the upper one at 3.05 px; the hover always names the same. Ticket PICK-THIN-FACE has both limits; the new test a_plain_click_on_a_thin_step_takes_its_edge (in commit 5) puts the pointer as far from the step's middle as live's.

**Asked of live2 (relay file's end, 16:5x):** hm1226-explode-reset (where an exploded view starts after its parts were moved; Reset starting position does nothing in ours) and hm1226-lock-deleted. Still open there: asm-bomrows, strip-face2, menukeys, menukeys-cam, menubehind.

**mustB's misses and live2's takes of today are all read;** what is left of them is skasm's. ASM-AUDIT-P2: custom property columns left alone on purpose (a company setting, hardly met by single users). Looked up again 19:22 for the lead's "mustB's own takes": nothing of mine is open there; the next thing is the thin faces' four red tests.

**Branches:** psui-land2 (above). psui-reach: the edge reach (9cde6d784d, 06ffb9d45d, 4b2ddb3644 only), rebase after ONE-DONE. The 15 old ones were deleted 12-26 20:49, each commit checked on main or in a branch above.

**Second look, read:** menu colours are all theme tokens, contrast 4.2 or more on rows in both themes (/root/psui-scratch/menucon.py). Place, flip, submenus (a crossed row closes one, submenu-diag-1119) and Escape (menu and submenu together) are as recorded. Undo in a sketch keeps or drops the hover as live. Selected and hovered together: hover_matrix_tests has it for edges, faces, corners, connectors, sketch lines. Waiting for live2 (12:35 in the relay): menu keys, rows under an open menu; ours has no Home / End.

**Running:** the units above; unit **psui-sparkwait** writes "CY-DONE" and "ONE-DONE" with the time into /root/psui-scratch/sparkwait.log, no waiter needs restarting. spark: cy (95 takes, results ~/tmp/psui/cy/ok/v-<take>; don't sync ~/agents/psui-undo/src there before), a2 (193 takes, one/ok, one/diff; no sync of ~/agents/psui-uf3/src before), sf (the symbol font's picture). Probably after midnight.

**The replays of psui-land1's takes** (hm1224-thinmass t2, hm1218-thinreach-rb t1/t2, hm1218-thinreach t1/t2, hm1226-strip-region, b33-reg-*, session-1118, hm1226-mfoff t1, hm1225-holecall-topface t1, both asm433 animate takes, asm-mcdrag, drw-notesel3) are still to be played, with qa's next main app.

**Next:**
1. The BOM and the small fixes as above. Then the next cut's check: read next2.log, mend what is red.
2. CY-DONE: a take that differs is played with qa's main app too; clean = psui-land2 rebased on main, land for 05:00, tell skasm in the relay which takes of ASM-MATE-DRAG-433 match; tick drag16-asm-cylindrical and np135 in ASM-TAKES-1223.
3. From the same list: FEEL-DRW-DIM-FRAME-LINE when the other four drw431 frame takes match (drw431-dim-edge-frame did on 12-24). DRW-ESC-ENDS-TOOL, DRW-RADIAL-INSIDE-TEXT-X and DRW-INSERT-VIEW-PLACED-VIEW-SELECTED are ticked from qa's run of 12-22 (/root/qa-scratch/suites/parity-1222/drwout).
4. sf's picture isn't made yet (its spark job has waited since the morning): look once (one crop), then tick GDT-SYMBOL-FONT (on main since 9bfb63e89f).
5. ONE-DONE: psui-reach (edge reach, FLANGE-EDIT-HISTORY-ERROR) lands if nothing that matches now stops matching; rebase first.
6. PICKS-1223 (userflow6), DIALOG-FIELDS-1223, TAKES-1225-SELECT (pointpick): the takes my 1200 s limit stopped are played again alone: pointpick t1/t2, userflow6 t1/t2, boxhold3 t2. ASM-SELECT-OTHER-POPUP (TICKETS ~3121, asm is parked): check on main.

**Read to a cause, don't trace again:**
- qa's "x Close" (hm1225-levelpull s81): the runner's, not the app's: it cut the close button's text only off the last of two notices. Mended in 47fde21a (on main), with a rule for live's lost clicks on a plane (its s83, hm1226-tieend s93). The take's next difference is s367, LEVEL-TIED-END-SLIDES (skasm).
- hm1226-mcclick t1: how near a click picks a mate connector agrees with ours at all eight points (by calculation from our tested reach, 22 px across and 15 down).
- ASM-SELECT-OTHER-POPUP: test written (9c45127a22), not run yet; tick when it is green and landed; its take is in cy.lst.
- hm1224-drw-viewdrag s34: one view is dragged in both; live's reader goes by the orange lines in a view's old box.
- hm1219-boxhist (n0, p7, n2 t2, pp*): live loses the click after a box of 2436 ms or more and takes it up to 2415 ms: our long press rule at its limit, the replay draws the box in 1.3 s.
- hm1219-patseed-d3 t2 s53: one take of three, ours agrees with t1 and t3.
- asm-insert-ok-pending (11-14): an old recording; hm1225-asm-insert-ok-pending t1/t2 take its place, played in qa's mustA.
- Edge rule (psui-edge): hm1225-edgemid-face shows live taking the midpoint after a jump, against hm1224-reach2-over s108; the branch may be deleted.
- dxf485, asm42-pattern-mated-seed: reasons in their rows.

**Waits for live2:** notesel3 t2 (and the two odd tolerance drags), rp517-chip-x's two short takes (which number a Replicate copy keeps; names are given in `Assembly::apply_generated`), mcdrag t2, second takes of datumdrag, orddrag3, raddrag2, projnext.

**Worktrees:** psui-bom (psui-next9, keep it clean), psui-bom2, psui-handoff.

**Release notes for psui-land1 (on main):** a balloon's leader end stays where it is dropped, on an edge or inside a face. An ordinate value pulled outwards takes its chain along and lines up by its middle. A selected cutting line keeps its colours under and off the pointer. A small box selection in a Part Studio leaves edges just beyond it. A box begun as a long press loses the next click only when the press was on a part's face or a shown plane. A triad's arrow pressed before it lights is dragged, not the part under it.

**For the next release:** a pulled ordinate value snaps level with its neighbour within 8 px. A note or balloon dragged by its text isn't left selected. A mate connector's row in the assembly list shows its note on hover. With psui-land1: a plain note or tolerance dragged isn't left selected; a part can be dragged with the Mate connector dialog open; no tooltip shows over an open menu, and the mate connector keeps its snap point when the model updates under a resting pointer. The mate menu lists Apply limit position above Reset.

**For tonight's release notes** (one line per change; all of these are on main):
- Tooltips: the first shows after 0.4 s of rest, the next at once, they go at once, and never two at a time.
- Drawings: a section line tied to a model edge no longer keeps the drawing computing without end, and its dragged end stays where it is let go.
- Sketch: with Dimension, Coincident or Midpoint an edge's middle is easier to take.
- A click right after a quick move of the pointer takes what lies under it, never what was lit before.
- Cancelling a sketch shows its message with Restore while the next one asks for a plane.
- Drawings: dragging a view leaves its detail view where it is; a detail circle is selected on its own; a section line's arrows select it; a section line that ends inside the part cuts only the strip it covers, and its end can be pulled past the other one.

**On main:** the loop, tooltips (48f234bf), psui-drw (f2ccdcfb, the drawing tickets; its vibe2 copy is deleted), psui-triad (15b994688e), psui-jump (2cb02885; its vibe2 copy is deleted, its ymini2 copy is in use, see 1). For the next report to the lead: the tooltips' frame time (0.27 ms median, p95 0.32 ms, 200 features, release).


**1. Ring's angle: settled, no change.** The replay presses live's own pixel, 105.4 px from the centre our triad has; a live centre 1 to 4 px off the clicked pixel (2 px measured in triad5's shots) gives all of live's ring values (20, 25, 100, 55, 17.699, 15, 30) by our own rule. ringfit3.py. The wip test is dropped, TAKE-ASM-TRIAD-FIELD ticked.

**0. FIRST (12-26 00:47): the triad press, a fault on main from my jump fix 7c6a4d8094** (not in v0.4.115). A triad arrow pressed just as it lights, while its frame is picked again, lost the press and the part was dragged. It turns batches with assembly-ui's tests red by chance (`the_triads_x_arrow_drags_as_live`).
- Mend: QUEUED 01:20 as 4c6c9b74 (branch psui-press; worktree psui-undo now stands on psui-prelit, one commit on top: for a red, `git checkout psui-press` first); all four crates and 80 repeat rounds of the triad tests green on ymini2 (/root/psui-scratch/triads.sh runs them inside a held slot).
- When it is on main: send qa the sha (press a triad arrow the moment it lights: the arrow drags; the same glide as in qa's press.py, no worse than 2 or 3 of 8). Then stop unit psui-planb if it still waits, delete worktree and branch psui-planb and ymini ~/noshape-host/agents/psui-planb by exact name.
- If it goes red by its own fault: plan B is the revert (worktree psui-planb, 9c6a221f41; unit psui-planb waits on ymini, planb.log; land with /root/psui-scratch/land-planb.sh as a unit).
- Asked of live2 (relay 01:2x): what a press before the arrow lights does in live (0, 50, 150 ms, 10 times each; TRIAD-PRESS-BEFORE-LIT). Then match it; not for the 05:00 cut. Also asked: does the click lost after a held box in a Part Studio (6f395b9b2a) hang on the press being over a plane (hm1225-slowplane).
- **Built ahead of live's answer, don't land before it:** 1a1233e29d on branch psui-prelit (worktree psui-undo). Cause: with no pick back at the press, the assembly takes the part by a ray that knows no triad. Now the viewport picks at the press (`pick_press`, answered by `PressPick`) and the drag waits for it (`press_unsure`), only while a triad is open. Test `a_triad_arrow_pressed_before_it_lights_drags`; unit psui-prelit on ymini2, /root/psui-scratch/prelit.log ("... rc N", "END rc"): never compiled yet.
- qa tested the mend 4c6c9b74 in the app on spark (5f8c9be3): pressed 0 to 49 ms after the arrow lights 40 of 40 right, after the pointer arrives 36 of 40 (v0.4.115: 21 of 40). The 4 misses all glide in from OVER THE PART (3, 13, 23, 43 ms). psui-prelit's test comes from far off the part: add the same press after a move from over it.

**0b. A radius's or diameter's value dragged in a drawing** (live2 hm1225-drw-raddrag2 t1; t2 queued): ours put the leader's knee under the pointer, so the value jumped about 12 mm beside it; now it moves 1:1 (2185cd92e7 on psui-balloon in worktree psui-uf3: `radial_drop` in crates/scene/src/drawing_tools/jog.rs, test `a_radial_dimensions_value_moves_with_the_pointer`). Not compiled yet: it is in the copy that unit psui-balloon2 tests on ymini (balloon2.log). Lands with the balloon after t2 agrees. Left open until t2: a value inside the hole pressed (live took the hole's edge once), a radius pulled out of the hole. Release note: "A radius or diameter value follows the pointer when dragged."

**2. Balloon's tip and the ordinate chain: coded**, branch psui-balloon in worktree psui-uf3 (three commits on psui-drw: ba9dd28742, d0f76df1bb, the matrix rows):
- the balloon's leader end stays on an edge or inside a face (hm1225-drw-balloondrag; test `a_balloons_leader_end_stays_where_it_is_dropped`);
- an ordinate value pulled outwards takes its whole chain along, as live (hm1225-drw-orddrag t1; before, nothing moved; test `an_ordinate_value_pulled_out_takes_its_chain_along`).
Full tests of drawing-ui, scene, ops and clippy wait on ymini (unit psui-balloon, balloon.log, lines "... rc N"); both changes are in that copy (the second rsynced in while the ticket waited); neither test has run yet. Green, and orddrag's t2 agrees: land.sh as a unit from psui-uf3. Release notes: "A callout's arrow can be dropped anywhere on a view: on an edge or inside a face." and "Pulling one ordinate value moves the whole chain."
- Projected view doesn't go on from the view just placed (27facc534d, hm1225-drw-projnext t1; its files are in ymini's copy too).
- All of psui-balloon lands together when balloon2.log is green and the second takes (projnext, orddrag2, raddrag2) agree; without them only ba9dd28742 may go. For the release after tonight's: "A callout's arrow can be dropped anywhere on a view: on an edge or inside a face.", "Pulling one ordinate value moves the whole chain.", "A radius or diameter value follows the pointer when dragged.", "Projected view waits for you to click the view to go on from."

**3. Edge reach, which is the mend of FLANGE-EDIT-HISTORY-ERROR** (branch psui-reach in worktree psui-undo, b06ec54c28): the flange take goes from an error at s126 (135 of 158) with the old rule to a full match. 37 takes played by both rules: none worse, 5 better; of the 12 other takes with a differing pick 10 match in full with the new rule; left are hm1224-edgecoin--t1 and -edgemidp--t1 (old and new now near the front of r1.lst) and the 297 takes the pick comparison hasn't played (pd-sp.sh, waits in spark's slot; names in ~/tmp/psui/left.txt). Full tests of render (green), app-core, part-studio-ui, assembly-ui and clippy run on ymini2 (unit psui-reach, reach.log). Land when both are green. Release after tonight's.

**4. spark, Midpoint replay:** r1.sh waits in the slot queue. r1.lst (129 lines) now plays `japp` = main 6220c584 (hard link to qa's app) instead of rapp: rapp lacks the jump fix 7c6a4d8094, and Midpoint's s425 (hm1223-edgemid t1 and t2: a click right after a jump picked a point of the part's edge, live nothing) looks like just that fault; not confirmed until japp has played it. The old list is r1.lst.rapp. Results: `getr.sh <take>` (looks for rapp: use japp's folder s-q5/japp), local wait `waitq.sh r1.out R1-DONE`.
**From qa's plays of 9092bc31 and 7d4b8303** (copies /root/psui-scratch/qo, compare with `stepsf.py <take> <n> <file>`): match in full: edgemid2 t2, edgemid-move t1 and t2, asm-box3 t1, pointpick-model, -glyph, boxhist-p7 t1, -n2 t2, -pp2 t2. The other boxhist and pointpick takes still miss s171 / s842 there; both builds are older than the slow box rule (41c4cfd0d3, 6f395b9b2a), so they wait for japp.

**Read from r1, settled:**
- Midpoint: edgemidp t2 (192), edgemid2 t2 (68), edgemid-move t1 and t2 (168) match. edgemidp t1, edgemid2 t1 and edgemid t1 differ only in the tooltip's longer text, a timed step: play again with 3 apps. edgemid t2 and boxhold2 t1 hit the limit: play again.
- edgemid-face: no fault. Live's state says EDGE for the midpoint too; live2 read the pixels (relay 02:12 and 02:48): the click takes the midpoint, as ours.
- Triad menus: 7 of 11 match, the others haven't played. triad4 t1 matches (114).

**After that:** hm1225-drw-sectcut against ours; hm1225-drw-sectend (live2); whether live's detail circle still has its resize grip; then the oldest open P1/P2 of mine in docs/TICKETS.md.

**5. spark:** r1.lst has 176 takes: the flange session, capp/mapp pairs (old and new reach), Midpoint, the balloon drags (hm1225-drw-balloondrag, new), 11 triad menus, triad drags, boxes, the rest. It waits (ticket 17:27) behind qa's v0.4.115 plays and older tickets.

**Read and settled:** hm1223-edgemid2 s108 and edgemidp s73 have tests on main (ce4c324391), their plays are in r1; the thin strip (live's Part 2) matches (hm1218-thinreach-rb t1 in s-pd/ok); TAKE-ASM-TRIAD-FIELD's values and signs were mended on 12-24 and 12-25 (f16f930f11, 8cc1f951c8, ccb18bec37), only its replay is left; TAKE-DRW-HELD-POSITION is ticked.

**Then the list** (as of 16:59; HELD-POSITION is on main as c4dd356bb7, and edge reach mends FLANGE-EDIT-HISTORY-ERROR, so both of those need only their takes looked at):

Order from the lead (15:48): a failed land first; then the flange ticket, edge reach, the Midpoint replay with the triad menus, HELD-POSITION. spark is with the release until about 17:45. At most 40 lines a command, one ticket on each Mac, end the turn at 180k, report only a land or a failure.
- **On main:** the no-turn drag, the hole callout (a085c7cb8a, 9bb9e09d91), the cutting line's body (fbfd15c8d9).
- **On main too:** 4d57456a as c4dd356bb7, the click after a slow box in a Part Studio (closes TAKE-DRW-HELD-POSITION).
- **Edge reach** (branch psui-reach, checked out nowhere now, on f2f28d0694 or later; four commits, one is a `fixup!`: autosquash before landing). It mends FLANGE-EDIT-HISTORY-ERROR (ticked there): after the 70 live's hole is r 11.88, so the take's click is 6.8 px inside it along the diagonal; live's square
  reaches the rim, ours took an edge from the background in a 5 px circle. The test makes the same click. **Tested, green** (er1: part-studio-ui, app-core, render, assembly-ui, clippy); on main's code without the change the flange test fails at "the rim lights" (er0).
  It lands only after r1's and pd3's takes are judged: none that matches now may stop matching.
- **On main:** e9c56afe, an instance's row clicked with a mate dialog open selects nothing, and two Midpoint tests.
- **On spark, waiting by themselves:** r1.sh (r1.out: "RB-DONE", "R1-DONE"): builds rapp from main + slow box + edge reach (~/agents/psui-handoff/src: don't sync psui-handoff there before R1-DONE), then r1.lst, 163 takes in tickets of 40 min: the flange session; the 12 takes from s-pd/diff that aren't in diff18.txt, on
  capp (old reach) and mapp (new); edgemidp, edgemid, edgemid2; asm-triad2 to 5, triaddrag; boxhold, boxout, sectmid, holecall-*; the open tickets' takes (leaderdrag2, asm-box3, bs146-*, ASM-TAKES-1223); what q9 and q10 had. Results ~/tmp/psui/s-q5/<app>/<take>.txt. q9 and q10 were emptied for it. pd3 (625 left, 30 differing) goes on.
- **To judge from r1:** Midpoint (edgemidp s73, edgemid2 s108; perhaps mended by skasm's d9d680b61d and 30145f538d); where ours opens the triad's menu (live's opens upwards, its last row under the pointer and lit; os_menu.rs lights such a row); edgemid-face t1 s109 (EDGE in live, POINT in qa's candidate); triad3 t2 s54.
- **Asked of live2 (relay, 15:18):** is a note dragged by its text still orange after the release (TAKE-DRW-LEADER-SELECT s68)? Ours keeps it selected.
- **Then:** the oldest open P1/P2 of mine; spark clean-up: ~/agents/psui-spark by that name, uf lists (`rm ~/tmp/psui/sq.stop`, sq90.sh with uf5 uf10 uf6 uf9 uf8), tileblue; qa's v0.4.112 takes (vibe2 ~/agents/qa-parity/takes-rel112); UNITS-PRESSURE-SEED (live2); hole table (775e6e8874). When done, delete my apps (sapp,
  tixapp, tix4app, papp, capp, dapp, eapp, tapp, tappx, mapp, napp, bapp, rapp) and s-* on spark by name. qa's list of the candidate's misses: `cd /root/qa-scratch; python3 bin/first114.py`.
- **Settled, no change:** triad4 t2 s94 (live's one odd take); drw-box s15; assembly box then click; mate limits; hovers with a mate dialog open (dialoghover: as in the matrix); np135 s1 (pointer rounding); en60-edit-keep-tools s29 (read a moment before the dialog opens).
