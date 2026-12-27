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

## NOW (12-27 02:53)

**In force (lead, 02:47):** 1. Read the hover run. 2. Move face's arrow is answered (relay 02:31, 02:37). 3. Then queue the hover fix alone, after it OP-APPEARANCE-NEEDS-COLOR with the callout edge. 4. Meanwhile compile and test the BOM sums with thin faces and sorting, then SECTION-HATCH-GOGGLES. End the turn at 180k.

**8fd34852 (second copy + unknown command, branch psui-copy):** still in vibe2's check at 02:58 (batch 1227-022208-83431, since 02:22). When landed: tick ASM-INSERT-SECOND-COPY-APART (rows picked one by one stay open until hm1227-asm-insert-rows-again) and CLI-UNKNOWN-COMMAND-OPENS-APP; a release-note line each to the lead. Don't land anything else from psui-bom2 before that.

**1. Hover fix: h3 (done 02:48) was right but too slow, being mended.** Edge and preview tests: 3 of 3 green with the fix, the preview one red without. Speed, 262,812 triangles, Shell open, slowest move: old 9.2 to 11.7 ms, fix 13.9 to 20.7 ms (three of four over 16 ms). Cause: each ray went through every triangle of the part. **Branch psui-hov1 (worktree psui-bom2, on main ccd7fc4995): 9dd802ca5c = the hover fix, 1442a58af1 = its fixup:** `MeshBuffers::face_boxes()` (a box per face, made once), `face_hits` skips the faces whose box the ray misses; the bench now zooms in so that the holes are large (in h3 the old hover lit only one face in the sweep: not explained; the new bench prints the sweep's length in px and how many faces it lit, look at "old").
- **Running: psui-h4 (h4.sh, h4run.sh, h4.log), ymini2 ticket 1798339914.23056, third in line at 02:57:** sweep old/new 4 times each, edge tests, then part-studio-ui, model-core and assembly in full. Green and the slowest new move under 16 ms: `rebase --autosquash` onto main, write old/new slowest move in the message, land.sh as a unit from psui-bom2 after 8fd34852 has landed; sha to qa (it checks the Shell, Extrude and Move face takes); one release-note line to the lead; tick FACE-FIELD-HOVER-ACROSS-EDGE.

**2. Appearance and callout read-out = branch psui-app1 (62f32b8ed6, 35964dc621, on main ccd7fc4995):** h3's full ops and drawing-ui were green, so unit **psui-landapp** (landapp.log) is queuing it from worktree psui-bom, then checks psui-face2 out there again and starts psui-fchain. Don't touch psui-bom until landapp.log says "END rc". If psui-bom isn't on psui-face2 after that, check it out by hand and start psui-fchain. When landed: tick OP-APPEARANCE-NEEDS-COLOR and DRW-CALLOUT-EDGE-NOT-LIT.

**3. Move face's arrow, confirmed (hm1227-moveface-arrow-behind, two takes):** end-on (Top) live doesn't draw the arrow and it takes nothing: the face lights and is picked. Seen from the side it is drawn through the part and wins hover and click over the face in front. Still recording (moveface-arrow-behind2): the shaft under the TOP face, and Top turned by 5 and 15 degrees (= where "end-on" begins). To write, own commit: an arrow along the view isn't drawn and `manipulator_index_at` (app-core viewport.rs) and `on_handle` (part_studio/mod.rs) pass over it; the six places of the preview test are its test.

**psui-face2, tip 644cd8359a (worktree psui-bom), new this turn, nothing of it compiled yet:**
- c5ac9fa5ce BOM Mass: a subassembly's row and the top row show the sum of their parts, "No value" where one part has none, in the document's mass unit (was blank, always kg; hm1227-bom-mass, two takes); external parts too; `BomLine.mass`, `UnitPrefs::mass()`; test bom_mass_sums_what_a_subassembly_holds.
- 8cac0de362 assembly_insert takes `rigid: false` (every part its own instance, as the dialog's default); from ASM-AUDIT-P2.
- 644cd8359a query_mass_properties takes `faces` (OP-MASS-FACE-SECTION's Part Studio side); `analysis::planar_section`.
- ASM-AUDIT-P2 can lose: mass of a subassembly's and the top row, the insert default, tangent with cone and torus (test tangent_cones_tori_and_propagation), Reset starting position, red explode steps, once landed.
**Its checks:** psui-opchk3 on spark (cargo check --tests of part-studio-ui, assembly-ui, drawing-ui; still queued there; its tree is the tip). **psui-fchain (fchain.sh, fchain.log)**, started by psui-landapp, waits for h4's "END rc", then runs f1, f2, f3 on ymini2, one ticket each, and stops at the first red one. Each syncs the worktree psui-bom when it starts: keep psui-face2 checked out there and commit whole changes only. f2 = clippy, AGENT_API.md (copy it from ymini2 agents/psui-bom/out/ into the branch), the break line without its grips (red wanted), units, assembly, drawing, drawing-ui, ops; f3 = model-data, assembly-ui, app-core, scene, cli, app. If h4 must run again, stop psui-fchain first. After the lands above, rebase psui-face2 on main (its base commits drop out).

**SECTION-HATCH-GOGGLES: reproduced, cause open** (vibe2 ~/tmp/psui/gg, private, mode 700; working copy of the STL and two pictures in /root/psui-scratch/gg, mode 700, delete both by exact name at the end). In the section at x = 0.001 mm a strip about 4.5 mm wide is drawn interference red (since 10-27 a Part Studio's overlaps are red; my earlier "third hatch" was wrong): 115 mm2 of red, while the parts really overlap in 1 mm2. The strip covers the frame AND the foam beside it, each cut there alone. 937 to 5274 px red at x = 20 mm, a trace at z = -26, none at z = 10 and y = -5. The exported STL meshes are sound (wind.py: every part counts exactly once along the view), so the display mesh or the mask is wrong. How the cap mask works: `fs_section_mask` adds every kept face of a part, front + and back -, 16 per part; a face missing or doubled in one part's display mesh adds one over everything behind it: suspect a ring face of the frame, the foam or a part further back.
- **Running on vibe2 since 02:55:** iso.jsonl, the same section with only some parts shown (iso_frame, _foam, _both, _lower, _upper, _plate .png; iso.end when done, limit 30 min). Count the red (r > 150, g and b < 60) and look at where a lone part's cap is missing or too large: the one that is wrong alone is the culprit. Then see whether its display mesh is open (tessellation quality, `proxy`), mend there, test with a small part of the same kind. The private model never goes into the repo or a ticket, nor its part names.

**Branch psui-hovfix = e9412b3fc1 (worktree psui-bom2, on main 46ad6f3e87), five commits; no conflicts with main at 01:52:**
1. **69bacfef1d the hover fix, lands alone first.** h2 (ended 01:54): the three tests with the fix: two green; the preview test red only for Move face at the body's middle, all six places. Cause: the bottom face's arrow stands there seen end-on and takes the click; the scene hides the face's highlight there (`on_handle` in mod.rs), so on screen nothing is wrong. The test now looks at x 40 mm instead of 25; the 30 other places of that run agreed. Without the fix the hover test and the preview test are red.
   The sweep: h2's numbers are a debug build's (hover naming slowest 49 to 54 ms, a whole move 93 to 106 ms) and say nothing about 16 ms; the version without the fix failed its own check before printing (only one face lit: the bench didn't wait for the hover's pick). The bench now waits (`hover_back`) and prints before it checks.
2. 3d4f7350a8 the replay state names the Callout tool's edge and a held leader end's. h2: its test red, the view was named twice (the note's own orange leader names it too); live names it once; mended (drawing_ui_state.rs, after the box readings), not run since. With it DRW-CALLOUT-EDGE-NOT-LIT can be ticked.
3. 1d0903a75c ASM-INSERT-SECOND-COPY-APART (P1): green with the fix, red without; ops test green; assembly-ui in full 336 green.
4. ebc4a9abdf OP-APPEARANCE-NEEDS-COLOR, docs/AGENT_API.md regenerated and in it. h2: its e2e test red (0.4 read back as 0.40000000596, rounded in 32 bits); mended in color_json, not run since; the other 610 ops tests green.
5. e9412b3fc1 CLI-UNKNOWN-COMMAND-OPENS-APP: cli and launcher green.
Clippy of the six crates clean (h2), before the two small mends.

**psui-h3 (h3.sh, h3run.sh, h3.log; synced 01:55 with e9412b3fc1, waits on ymini2 behind core's 90210 and look's 93394):** across_an_edge with the fix, the preview test without it (red wanted), then an optimised build (`--profile ui-bench`, a first full build of it in agents/psui-undo/target/ui-bench: delete that folder by name when the fix has landed) and the sweep four times in turns nofix/fix, then ops and drawing-ui in full. "END rc" ends it; a background wait stands on it (waith3.sh).
**Then:** preview test green and the slowest move under 16 ms → a branch with 69bacfef1d alone on main, land.sh as a unit (psui-bom2), slowest move before and after in the message; sha to qa (it checks the Shell, Extrude and Move face takes on it); one line to the lead; tick FACE-FIELD-HOVER-ACROSS-EDGE. If a whole move is over 16 ms without the fix too, that is not the fix's: compare "what the hover names". Then commits 2 to 5 in one land; tick their tickets.

**Branch psui-face2 (worktree psui-bom), on top of psui-hovfix, nine commits, nothing of it compiled on this base:** Item cell and BOM sorting, thin faces (they share `hover_face_exact`'s pick; the plain-click test asks for no neighbour from 3 to 3.7 px), Select other's test, menus wrap, exploded views red, import message, replay targets in an assembly, and two new ones:
- fcfe79627f an exploded view starts from where the parts stood when it was made; Reset starting position (did nothing) takes their present places, one undo step (hm1226-explode-reset, two takes). `ExplodedView.start` in model-data, `apply_placements_progress` in assembly/eval.rs, `reset_explode_start` in assembly_view.rs, op assembly_exploded_view action `reset`; tests in assembly, assembly-ui (feel) and ops e2e. Views saved before have no start and act as until now. Not measured in live: a copy (Duplicate keeps the start), moved parts inside a flexible subassembly (ours: as they are now). The undo label is ours, live's wasn't read.
- the lock icon of a subassembly whose position was deleted says "Named position not found." (hm1226-lock-deleted, two takes; where its parts stand matched already).
**Runs for it, one at a time after h3:** psui-f1 (f1.sh: its tests with and without the fixes, part-studio-ui in full), then psui-f2 (f2.sh: clippy, ops with AGENT_API.md regenerated to ymini2 agents/psui-bom/out/AGENT_API.md: copy it into fcfe79627f, model-data, assembly-ui, app-core, assembly, scene, app). Start: `systemd-run -q --unit psui-f1 -E HOME=/root -E PATH="$PATH" bash /root/psui-scratch/f1.sh`.

**SECTION-HATCH-GOGGLES (P3):** likely cause found, not proven to be what the user saw. The foam's and the face plate's meshes are closed (all 75 parts' STLs are), but the two parts overlap: in 15 sections in x, y and z everywhere, strips 0.1 to 9 mm wide (widest at z -26 mm, 7 mm²). Where two parts share material a Part Studio's section draws a third hatch from both colours, as live does (shaders.wgsl fs_section_cap; an assembly shows red). To settle: which section the user looked at. The 3D view's own mesh wasn't checked. Private copy still in vibe2 ~/tmp/psui/gg (mode 700; delete by exact name when closed); script ~/tmp/psui/ovl.py.

**spark:** at 01:51 its load was 80 from the user's own builds (ssh took up to 10 s); I started nothing there. psui-opchk and -opchk2 stopped and their four waiting commands ended (the Mac compiled the same code).

**What psui-face2 holds, commit by commit (old shas):** psui-thin3 (Item cell and BOM sorting, thin faces, Select other's test) plus:
- 5af227aa1b a long row of an assembly's menu goes on in a second line, one with a name in it ends in "…" (live's rule, behaviours.md "All four menus share one widget"); the menu counts the second line when it is placed above the pointer. Tick ASM-MENU-WRAP-REVERSED.
- c7b51e7536 an exploded view with a step whose instance is suppressed or gone is red, the step too (Onshape's help). What A does in such a step is asked of live2.
- 56b20e116a an imported picture, PDF or DXF gets the green message, gone after 5 s (live import-toast-1122; was blue for 35 s).
None of the three has been compiled yet: the Mac run does it. If the thin faces take longer, land the rest without 327ed74bcc (ask nobody, but run part-studio-ui again on that tree). After landing tick BOM-ITEM-CLICK-SORT, PICK-THIN-FACE, ASM-SELECT-OTHER-POPUP; one line to the lead for the notes.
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
