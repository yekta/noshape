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

## Newest (12-28 06:58 UTC)
- **Landed:** psui-masstests (b0f20cd5f9), psui-play1 (ab96fcbced). Every other run still waits for its slot (pl, tk on spark; c1 on ymini2; v0 on vibe2 since 06:45). No P2 ticket is left without code except DRW-CONFIG-OTHER-SOURCES (waits for live's answer, relay 23:01).
- **psui-nested = fc0bc6e42a** (parked): vibe2's compile fix is in now. Lead: land it as soon as vibe2's check is clean and its tests (n1) are green.
- **psui-tk1:** lead: if its replays don't confirm the angles, take psui-turndrag out and land the rest.
- **NEW psui-p3 = 6f04be549a** (from main 75b7e7498b, parked, NOT compiled, no test run), P3 tickets, three commits: FLIST-CTRL-CLICK-CLOSES-MENU (os_menu.rs: a Ctrl-click on a list's row only closes an open menu; live's 6 row takes agree; test row in list_feel_tests), ROW-MENU-PLANE-AND-TAG (mod.rs: a Plane feature's row has the default planes' items; Hide, Expand, Collapse only on a FORM Tag: tg216-delete is Form, tg110-suppress is Frame; tests `a_plane_features_row_menu_has_the_planes_items`, two Tag rows), CONFIG-PART-PROPERTIES-HINT (the box was there, replays couldn't read it: `mark_note`), MATE-FIELD-FOCUS (`limit_enter_accepts` takes the typed text; Mate connector's `picked` on any click in the view; tests `enter_on_the_same_limit_typed_again_keeps_the_dialog`, `a_click_that_picks_nothing_takes_the_keyboard_from_a_mate_connector`).
- To do for psui-p3: a spark ticket as tk's (part-studio-ui, assembly-ui, app-core; each test red without its fix), replays hm1220-flist-multisel, -multictrl, feature-row-mod-click-toggle, hm1227-rowmenu-plane, tg110-suppress, tg216-delete, hm1227-cfg-mass4, hm1227-asm-slidersign-sameway, hm1227-asm-mc-spline-far. Notes: "A Plane feature's right-click menu in the feature list has New sketch…, Offset plane…, Hide other planes and the rest of a plane's items."; "Ctrl-click on a feature with a menu open closes the menu."; "Typing the same limit again in a mate no longer closes its dialog."
- Next: landings as runs report, psui-p3's ticket, ASM-INSERT-FIRST-ZOOM once qa has written it (not in TICKETS at 06:52), then SPLIT-TOOL-SURFACE-NAME, FACE-BLEND-SIDE-OWNER, SPLIT-PART-RELATED-ROWS.
## Before that (12-28 06:50 UTC)
- **psui-tk1 = 071d2ba7a4** (from main, parked), the ticket batch, five commits: callout, Insert's rows, Fillet's take, and NEW **ASM-TURN-DRAG-ENDS-ELSEWHERE** (also alone as parked/psui-turndrag). WAITS in spark's slot behind psui-pl: user unit psui-tk (~/tmp/psui/tk: tk.sh, lst of 41 takes, no/ = files without the fixes; lines to tk.log by unit psui-tkw; "TK-DONE"; resumes up to 3 times). Wanted: evl0, asm0 (TWO reds: escape_drops_…, a_mated_part_…), drw0 red; evl, asm, drw ok; `probes` as many matches as `probes0` (main); then the replays. Compare them with rp/ok, which lacks most of the 12-27 takes. Green: land all in one, tick the tickets.
- **The rule of live's drag of a mated part:** held where the pointer's ray is at the depth of the PART'S CENTRE (box centre here), not at the pressed surface. By calculation from live's recordings (nothing of ours run yet): Pin slot 43.3 / 7.0 / 18.7 deg, live 43.5 / 6.9 / 18.7; Ball 44.9 / 40.2, live 44.8 / 39.9 (arcball through that point; the old "half the depth" was the same thing in the old probes). Was in for Revolute only. A flexible subassembly's part is still held where pressed (no live take). Asked live2: box centre or mass centre, and the nested part. Release note: "A part held by a Pin slot, Ball or Cylindrical mate turns as far as in Onshape when you drag it." Overlaps psui-asm6 (eval.rs, assembly_view.rs) on its rebase.
- **SPLIT-SKETCH-PICKS:** the start names the sketch "Cut lines" and the label looks the name up; no fault found by reading, sp490 a/c are in the batch's replays. **DRW-SYMBOL-DRAG:** both parts are on main (66c8db3d8e, e001a72eb3), four symdrag takes in the batch: match, then tick. **FILLET-BOX:** the take, corrected; the app untouched.
- **vibe2's compile check of the five (v0) found one error,** in psui-nested (assembly_panels.rs check_external_updates: `own` moved in the loop). Fixed on psui-merge5 (f78d3ca446, parked/psui-merge5); cherry-pick it into psui-nested. v0 was started again ("END check rc").
- Next: landings as runs report (play1 0cdaad22 was in its last check; play2n, drwro after "PLAY-DONE"; then tell qa); qa's ASM-INSERT-FIRST-ZOOM once it's in TICKETS; then the open P3s at TICKETS ~240-248.
## Before that (12-28 06:34 UTC)
- **Lead ~06:30: tickets while runs wait, fix and test each, all in ONE ticket; finished branches land first when a run reports; a missing live take is asked in REQUESTS.md:** ASM-INSERT-ROWS-SELECTED, DRW-CALLOUT-BARE-DRAG-TEXT, FILLET-BOX-TAKES-TWO, SPLIT-SKETCH-PICKS-WRONG-SKETCH, DRW-SYMBOL-DRAG's two open parts.
- **psui-tk1 = 2465f04cec** (from main, parked, NOT compiled): callout fix c7bbfab53f taken out of explode (drop it there on the rebase) + ASM-INSERT-ROWS-SELECTED (`start_placing` selects only `ids`; asserted in `escape_drops_only_the_last_row_picked`, to be seen red without the line; `parts_picked_row_by_row_are_dropped_together` must stay green).
- **FILLET-BOX-TAKES-TWO**, read so far: probably the take. Live's script put the box 12 px round model points (15,0,10) and (25,0,10); ours replays live's window pixels (1173,522)-(1118,489) in another layout. Change its s5 `ours` to from {"world":[25,0,10],"dpx":[12,12]}, to {"world":[15,0,10],"dpx":[-12,-12]} and replay it (the runner's drag must honour dpx on both); one edge = tick, else look in the app. ev1214-ps-no-tool-box-select-right-to-left has fixed pixels too.
- **SPLIT-SKETCH-PICKS-WRONG-SKETCH**: start "block-cutline" in tests/ui-parity/starts.json: look first whether its sketch is NAMED "Cut lines" there (ui_parity::build_start); live's chip "Edges of Cut lines"; ours' label is feature_dialog.rs ~2462 / mod.rs ~2406 (fname).
## Before that (12-28 06:19 UTC)
- **Player fault (a)** = psui-play1 (0cdaad220f, TAKE-CFG29-TAB): QUEUED to land. **(b)** = psui-play2n (c08d02e05c, on top of play1, checked out in psui-next3, parked): the cause was the drag's START above the canvas (live pressed at y 4), not its end. Test, app and five replays on spark: user unit psui-pl (~/tmp/psui/pl, lines come to /root/psui-scratch/pl.log, unit psui-plw, "PLAY-DONE"). Green: `landst.sh psui-next3 psui-play2n`; then tell qa both are on main.
- **DRW-VERSION-EDITS-SHOWN** = psui-drwro (from main, checked out in psui-handoff, parked): `commit` keeps the sheet when the document refuses the edit. In the same spark ticket: `drw0` red wanted, `drw` ok wanted. Green: land alone, tick the ticket; note "A drawing opened in a version no longer shows edits it doesn't keep." cfg2b's `commit_as` needs the same on its rebase.
- **psui-cfg2b** took old cfg2's place in ymini2's queue (c1.log; c2run.sh; "STARTED part 1/2"; no1-no4 must be red; docs to out/AGENT_API-cfg2b.md). Lands only after live2's answer. n1/x1/r1 follow it.
- Next: ASM-INSERT-ROWS-SELECTED after psui-rel; cfgedit, then explode onto cfg2b once that compiles.

## Before that (12-28 06:03 UTC)
- **Lead 05:57:** v0.4.120 is out, vibe2's hold gone, spark's pause over. Fix all three review faults without asking; landing order as before; psui-rearm alone if psui-rel isn't green by about 08:00; compile of the five on vibe2 once bool's build is through and 14 GB are free (psui-v0 checks both now, v0ok.sh), or on spark if quicker.
- **psui-cfg2b = 9077972c28** (parked, checked out in psui-next3; NOT compiled, tests not run): psui-cfg2 rebased onto psui-rel d37b4259c1 plus the fix of DRW-REF-ROW-OTHER-VERSION (view_edit.rs `Reference {tab, part, version}`: Replace…, a BOM's Replace, Pin reference, Change configuration… and their ops) and DRW-CONFIG-TWICE-JUMP (`HeldViews::since`; each ✓ its own undo step; an Undo drops `held`). Tests: ops e2e `a_reference_at_one_version_changes_without_the_other`, UI `a_second_configuration_change_keeps_the_first_ones_place`; both must be seen red without the fix. It replaces psui-cfg2; then rebase cfgedit onto it (replace_views and boms_of take a view, not its kind; change_configuration takes `&Reference`), then explode. n1, x1 and r1 still read the old branches.
- **Next, in this order:** (1) TWO PLAYER FAULTS from qa's 0.4.120 run, before the next release: (a) land ee1dba6ee4 (psui-mixapp, `start_tab`, hm1227-asm-chgcfg-large) on its own from main; (b) hm1227-asm-slidersign-facing: the drag ends outside our window and the player refuses it; let the player go outside while the button is held, as live's player does; if the app itself then differs from live, that's a ticket. Tell qa when both are on main. (2) compile and test psui-cfg2b (spark or vibe2, one ticket). (3) DRW-VERSION-EDITS-SHOWN as its own small change on main (a drawing opened in a version shows edits that aren't stored; drawing-ui has no read-only check). live2 05:50: viewing V1 no tab shows a toolbar, the bar reads "Versions are view only. Viewing V1", [Hide inspection items], [Return to Main]; right-click, drag, Delete and double-click not recorded, takes come late, don't wait. (4) After psui-rel: **ASM-INSERT-ROWS-SELECTED** (P2, for v0.4.121, qa writes the ticket; since cae0c489fd): Part 1 then Part 2 clicked in the Insert list shows both selected, live and v0.4.118 only the last; cause `follow_pointer` selects every part on the pointer; take hm1227-asm-insert-esc1 step 7; the parts must still drop together.
- **Open replays:** hm1224-asm-ctrlbox2 t1/t2, hm1224-reach2-over t1/t2, hm1225-asm-bomclose t1/t2 ran (or would run) out of time: spark user unit psui-rn6 plays them by themselves, up to 37 min each, once rn5's new app is built. Results ~/tmp/psui/rn6/ok, "RN6-DONE" in rn4-run.log. In rn5/ok they stand as "open".
- **Review of psui-rel, cfg2, cfgedit (lead 05:2x: undo, a version, a file of v0.4.118). By reading only, nothing run:**
  - psui-rel, checked. Undo: Replace… is one drawing edit, and Undo loads the old views' sources again. Files: it stores no new field (the configuration goes into ViewKind::Base.config, which was there). The version and the configuration picked are always set and reset together; Replace… left without a pick is forgotten. Released configuration: assembly insert, thumbnails and op all pass it. drawing_insert_view with `document` has no `configuration` field: its default always.
  - cfg2 + cfgedit, all app, ops and drawing code read (not the tests). Files: one new stored field, TableKind::Bom.config (serde default, left out when empty); an older drawing's BOM keeps the configuration it showed, stored in the edit that changes its view. Undo: a change and the views' new places are one step, also when the geometry comes later (it stays pending; Undo and quitting commit it first); Undo before the geometry is in moves nothing. Detail circles and cutting lines are in model coordinates, so a view's shift doesn't move them. A tool clicked over Edit hatch or Edit section makes one undo step, only if something changed.
  - psui-rel's assembly drag, released items, pick reach: read, no fault. ui_script.rs (the replay driver) not read again.
  - instprops agrees with live2's 05:35 (Large: Material and Mass grey, no Override box, own tooltip; Save writes the part's own).
- **psui-rel's 94 replays: nothing worse in the app** (88 played; 36 match, most others go further than the 12-27 app's, spark rp/ok). Two cylinder drags turned 0.3 and 1.7 degrees where live doesn't: the replay driver's fault (press half a pixel in, moves at whole pixels). Fixed: **psui-rel = d37b4259c1** (parked; also picked into psui-merge5 = 91513cd1a5, which v0 checks). The next rn4 ticket on spark builds the app again and plays the 81 drag takes plus the 6 missing (old results rn5/ok1 there); expect asm433-cyl-drag-axial, cylholdup, asm40-pin, np135, replicate-drag and triad2/3/5 closer or matching. reach2-hole s256: one diagonal pixel over the hole's own face, not psui-rel's.
- **live2 answered:** (1) Update all on the open document and on others: two takes agree each, so **psui-nested may land** (last, once compiled and green). (2) Add appearance on 2 selections (05:06, one take): chips in the order picked, the row under the pointer LAST ("Face of Extrude 2", "Extrude 1"); ONE Face appearance listed under each part with "7 selections" on both; one undo. Check psui-mixapp against it. (3) Replicate: a hole keeps the number it got at its pick, also after its chip is taken out and picked again (one take, repeat queued). Open: what Save writes in an instance's Properties…, title block Mass, context panel's list button, custom colours.
- **spark now:** the mass tests are over, all 8 stages as wanted (opsall's two reds were fixture files missing in the copy, tests/ui-parity/files; both pass with them). Waiting in the slot: ma2 (mixapp, 5 stages; if maq2 stops at 4, run its last one, uimix1, again), ma3 (instprops + hslist), rn4 (rn5 again).

- **CONFIGURED-MATERIAL-MASS ticked**; its rest is P1 **ASM-MASS-FIELD-AND-PROPERTIES**: title block (psui-cfgmass 260d47411b, parked until live2's two takes) and an instance's Properties… (assembly_props.rs:42, :105; waits for live2, relay 04:19).
- **psui-masstests** is queued as c21a83e7 (05:20, checked once the hold lifts); branch checked out in psui-next3 (then back to psui-rel). psui-cfgmass sits on it.
- **psui-mixapp = 97e64d36c8** (from main, ROW-MENU-APPEARANCE-MIXED): "Add appearance to 2 selections…" makes one appearance; chips and count as live (05:06); new: it is listed under EACH part it colours in the Appearances panel (live2's one take: land after its repeat). Needs AGENT_API.md from spark ~/tmp/psui/ma2/AGENT_API.md. Notes: "Add appearance on a feature's row also colours the faces selected in the model." and "A face appearance across parts is listed under each of them."
- **Their runs on spark**, one ticket of at most 20 min at a time, behind the replays: user units psui-ma (~/tmp/psui/ma/ma.sh, 8 stages) then psui-ma2 (ma2.sh, 4 stages); log ma/run.log, here ma.log (unit psui-ma, "END mix tests"). A stage says "done" when it is ok or red as wanted, "error" otherwise.
- **psui-nested = edc41abe99**: Update all now covers the open document's own version too (live2 04:16, one take, t2 pending: land only after it). The inner documents get their versions first, its own references move in the open session (`Moves::of_own`, `version_of`). Merged into psui-merge5 (psui-bom) for v0; n1 takes it by itself, four reds wanted (n1no/nested_updates.rs renewed). The older note "makes no version of the document it runs in" is void.
- **psui-instprops = b6c6956992** (parked, from main; ASM-MASS-FIELD-AND-PROPERTIES part 2): an instance's Properties… shows its configuration's values, Save leaves configured fields to their table; op assembly_linked_part_properties too; e2e and UI test `an_instances_properties_are_its_configurations`. AGENT_API.md from spark ~/tmp/psui/ma3/AGENT_API.md. live2 05:14: Save writes to the PART itself, both instances show it, as ours does (tested); its Large take is next. May land once green. **psui-hslist = e758cae3bc** (parked, from main; INSERT-RESULTS-AS-LIST-DEAD): the panel's list button works as the Instances list's (assembly/750-753); land after live2's take (relay 04:49). Both run on spark as psui-ma3 (ma3/ma3.sh, 10 stages, after "END mix"); log ma3.log here (unit psui-ma3, "END instprops tests").
- **TAKE-CFG29-TAB**: cause found, the replay driver: live's runner finds the start's assembly also as "Assembly 1", ours had it only as "start config-blocks asm". Fixed on psui-mixapp (ee1dba6ee4, ui_script.rs `start_tab`); replay cfg29-asm-change-configuration and hm1227-asm-chgcfg-large t1/t2 once it's built.
- **ASM-TAKES-1223**: replay hm1226-asm42-seed58 t1 (takes the place of asm42-pattern-mated-seed); Replicate's copy numbers asked again at live2. **APPEARANCE-CUSTOM-COLOR-DEAD**: no code before live2's answer (relay 04:49, part 2).

## 04:19
- **psui-v0 (vibe2, v0.log)** is the compile check of all five (psui-bom = psui-merge5, re-merged 04:12): waits for the lead's ~/land/hold to go, qa's apps to end and 14 GB; gives up after 6 h.
- **psui-cfg2 = 78dd700e09** (compile fix in, on the newest psui-rel; Replace… opens at the current document, replace-other2 t1/t2), **psui-cfgedit = 8f81490c9d** on it, **psui-nested = a4474dd4a7** (Update all makes no version of the document it runs in, e2e extended; live asked, relay 04:04). n1src/c1src: n1.sh archives nested when it starts; c1's source on ymini2 has the same crates code but psui-rel's last commit.
- **DRW-REPLACE-STAYS-ARMED (P1, on main d1f645dc1e):** if psui-rel isn't green by about 08:00, land **psui-rearm = 08cd3680c9** (parked, on main d1f645dc1e: the drawing part and its test alone; then drop it from psui-rel's rebase).
- cfgedit is read through (no fault). Its ticket says which drawings change (lead wants it): done in DRW-CONFIG-OTHER-SOURCES. psui-explode is read too. All five are read; **nested lands only after live2's answer** (own document, lead 04:07). spark went off again at 04:05: plan nothing on it.
- **Land order** (lead): psui-rel, cfg2, cfgedit (without the part that waits for t2), explode, nested; one landing each; vibe2 after qa's verdict (~05:35): the compile of all five, then psui-rearm if psui-rel isn't green; compile all first, no new feature or branch until two have landed.
- Found by reading: **psui-rel = b682761c84**: Replace… closed without a pick (✕, Escape on the sheet, another tool) stayed armed and the next Insert view replaced the views (also on main); test `a_replace_left_without_a_pick_replaces_nothing_later`, third control in r1run.sh. Note: "Closing Replace… in a drawing without a choice no longer makes the next inserted view replace the old ones."
- **psui-cfgedit = 64999a6b69**: a compile error (`forget_bom_config` got a `NewSource`), Replace… touched the BOMs of views it didn't replace, a BOM from an older drawing followed its view's new configuration; two unit tests in view_edit.rs. c1's waiting source and run.sh have it. **psui-cfg2 = 974d8aa363 still has the compile error:** before it lands alone, `forget_bom_config(s, new)` → `new.tab` twice, then rebase cfgedit.
- **psui-explode = 3826f318f3** (parked, now ON psui-cfg2, not compiled; the dialog's arrow follows the picked edge): also DRW-CALLOUT-BARE-DRAG-TEXT: a callout's text stays as it was while its arrow is held (`SheetInfo.held_callout`), both ways (calloutbare, two takes); test `a_callouts_number_changes_when_its_arrow_is_let_go`; x1run.sh has its control. Note: "A callout keeps its number while its arrow is dragged." Tick the ticket on landing.
- **psui-cfgedit** (e6c3ac3b41): a drawing view's own menu has Change configuration... (it was missing), for its base and what hangs from it only (cfgasm4, one take: hold for t2); op `drawing_change_configuration` got `family`. Note: "A drawing view's right-click menu has Change configuration…, for that view and the ones projected with it." No ticket: add one, ticked.
- Asked live2 (relay 03:50): references listed after a Back-only change; first view of another document's part scaled; a held callout over another part. To check on replace-other2 t2: Replace… again opens the chooser at the current document (`open_replace_chooser` leaves `chooser.other` as it was).
- psui-rel (9efc6cec96): a drawing's Replace… takes the new part in the configuration of its chooser row, else the default, also op `drawing_replace` (`configuration`). Live: replace-cfg two takes, replace-cfg3 one take (repeat awaited). Unit psui-r1 (r1.log, after x1's END; control wants two reds; then copy ymini2 psui-next4/out/AGENT_API-rel.md to docs/AGENT_API.md).
- **NEW on psui-nested = 999b0f52c4 (parked/psui-nested, checked out in psui-next3, not compiled):** the Reference manager's rows have live's icon and tooltip in all three managers (`ReferenceMark` in app-core/reference_panel.rs: own or other document, newer or not, "Instances in assembly have newer versions"; none for this document's Main). New icon instances-newer-version (classic and flat). n0, n1 (now 3 parts, control without the icons = two reds wanted) check it with nested. No ticket exists: add one, ticked, on landing. Note: "The Reference manager shows which references are out of date, also inside a linked assembly."
- **NEW, psui-explode (parked/psui-explode, not compiled):** an exploded view's step along a picked edge goes with the edge: at once when its part's feature turns it, from Reset starting position on when its part is turned (relay 02:14, two takes; 02:01 one take, repeat queued). Read in `explode_matrices` (assembly/eval.rs); `ExplodeStep::distance` keeps a typed minus. e2e `an_explode_step_follows_its_picked_edge`, UI `an_explode_step_against_its_picked_direction_opens_with_its_sign`. Unit **psui-x1** (x1.sh, x1run.sh, x1.log) after n1's END: three parts, control = main's eval.rs (one red wanted). No ticket exists: add one, ticked, when it lands. Note: "A step of an exploded view along an edge follows that edge when the part changes."
- **NEW in psui-cfg2 = 68a1eb4c02 (parked/psui-cfgsrc; checked out in psui-bom):** a configured assembly goes in at the configuration set in its Insert view row (buttons, inputs), scaled by its size there (`front_extent` took any loaded configuration); op drawing_insert_view `configuration`; a BOM table keeps the configuration it was made at (`TableKind::Bom::config`, `keep_bom_config`). From relay 02:31 and 02:36, one take each, repeats queued. Tests: e2e `a_configured_assembly_goes_into_a_drawing_as_configured`, UI `insert_view_takes_an_assembly_at_the_configuration_set_in_its_row`. Below it: Change configuration for other sources, the model held still (`HeldViews`).
- **psui-c1 (c1.log) waits for its ymini2 ticket (76202, after skasm, design, look) and tests ef8183613f:** source and run.sh there were swapped at 03:07 while it waited (local copy c1run.new.sh). Part 1 related, four controls with two reds wanted each (old files; views not moved; panels not left; configuration not carried), clippy; part 2 docs, drawing-ui, ops, model-data, drawing, scene. Then copy ymini2 agents/psui-next4/out/AGENT_API-cfg.md to docs/AGENT_API.md on psui-cfg2. An undefined `document_of_version` at link: noshape-ops' incremental data was stale at 02:50 and cleared; again = look for a real cause.
- **live2 since 02:58:** Change configuration from a projected view changes its whole family, a lone view only itself (ours does). 03:01: Replace… gives the new part its DEFAULT configuration, in the same studio too; second take recording, then `replace_reference` (scene/view_edit.rs, changed in psui-rel too) resets `config`.
- **Still to land after live2's repeats:** psui-cfg2, Edit panels, psui-nested (n0 compiles it on spark from 03:50, then n1).
- psui-handoff worktree now has crates too (sparse: docs, tools/tiers, crates); for a handoff check out psui-ho.
- **psui-nested rebased on main (774d3a0c6c), checked against relay 01:45 to 02:16: nothing to change** (B's workspace as it stands; Selective update lists A's own references, button off; the toast counts B V1's instances: 3 in live's take). Still not compiled.
- **Disk (lead 01:46):** the old source copies in /root/psui-scratch are deleted (all were in git). Still there and needed: f3src (n1.sh, c2.sh and l5.sh copy its ui-parity), l1src, c1src, n1src: delete each by exact name after psui-n1's END.
- **ymini: OFF LIMITS until 17:40 UTC 12-28** (user, through the lead): no ssh, builds, runs or copies. Its tunnel is closed (timer lead-ymini-back). Use `NOSHAPE_RB_HOST=ymini2`, or spark with `NOSHAPE_RB_ONLY=1` (without it an old worktree falls back to vibe2, full with the release). minit/go.sh points at ymini: don't run it. ymini's agents/psui-mini is deleted after 17:40.
- **psui-nested** (parked, on main 01:43, checked out in psui-next3): operation, Reference manager (rows "V1 ⇨ new version", inner documents, made in the background, "Versions of N instances updated."), e2e `update_references_goes_through_a_linked_assembly`, UI `update_all_makes_a_new_version_of_an_assembly_out_of_date_inside`. First compile: unit psui-n0 (spark, cargo check, n0.log); tests: psui-n1 (n1.sh, n1run.sh, ymini2 after c1's END, n1.log, control nested_updates.rs with MAX_DEPTH 0, two reds wanted); n1.sh archives the branch when c1 ends, so fix and commit before that. Then copy docs/AGENT_API.md from ymini2 psui-next4/out. Hold the landing for live2's two takes (relay 01:36: B's unversioned change; only C ticked in Selective update: ours does nothing then).

## NOW (12-28 01:22, newest; where it differs from below, this wins)
- **Lead 01:03:** solver may land; ASM-DRAG-MANY-LINKS-SLOW (P1) right after DRW-PANELS-STACK. **Cause proven, fix coded: psui-links = 546fdf68b6** (on psui-solver, parked/psui-links, checked out nowhere). The drag's own steps take 0.05 to 0.19 s (already block-sparse); 98 % was `least_change` in the solve AFTER the drag: a dense 552x552 symmetric eigendecomposition (0.1 to 0.2 s) x 12 rounds x 4 substeps; the mates hold after round 3, the other nine chase finite-difference noise (stop limit 1e-8 of the change, noise 1e-5). Fix: over 8 free bodies the same step through `BlockCholesky` of JtJ + mu (`least_change_step`), stop when the pull no longer halves. 92 links, one pointer move of 4 substeps, 1 m off: 5.3 s -> 0.06 to 0.12 s; within reach about 20 ms; 1 km up to 0.23 s; ends equal to 1e-4 mm. The older 10.3 s was the test's own: `zigzag_linkage` had opposed axes, so everything was solved twice (now flip_primary).
- live2 01:04 (one take): Line / Corner rectangle over a picked Hatch region make the hatch too; 00:54, 01:08: Change configuration from any view (Right too) changes all views of that reference that hang together, one Undo; a view inserted on its own still open.


## Order after it (stack, 12-27 23:01)
- Notes: "A Mate connector placed on a curved side points along the edge, as its preview shows."; "The first point picked for a Plane stays orange while you
  pick the rest."; "Finish and weld symbols stay on their edge when dragged."
- psui-solver's note: "Dragging a part on a screw, rack or gear relation takes it all the way to the pointer."
- UI-GLYPHS-IN-NO-FONT is look's (ticked). psui-turns is on main (9149c59fcf): update ASM-MATE-DRAG-433 for its s28.

## 12-27 22:33
- **ASM-TRIAD-RING-ANGLE solved (replay tool, not the app):** canvas 1673 x 886 centred at (1082.5, 519), pointer at whole pixels + half a pixel right and
  up: triad5 s59 72.696 on paper, live 72.699 (as aimed 72.473); triaddrag s72 18.25 and triad2 s44 18.31, both snapped to 20 as live. In psui-dragpx
  **8c9c84eace** (parked; `live_held_px` for instance and triad drags). Add hm1224-asm-triaddrag t1, triad2 t1, triad5 t1 to rp.lst; tick once replayed.
- **Cylindrical past its limit, closed (live2 22:24: the turn is chance, the height isn't): psui-turns cec2d2e5d9 queued 22:31** (parked): new scenario field
  `free_turns` (README): ours is turned to live's angle, height, tilt and axis compared. The three takes match fully on the stored replays (50, 37, 42 states).
- Insert drop: live2's insdrop-thrice / -late takes aren't on main yet (22:32), so `live_defects` can't be added there; live2 has the text (relay 6839).

## 12-27 22:21
- **Order from the lead:** land each as it turns green, for the release AFTER 05:00: spline, cfgsel + blame, next4, then the solver. New runs go to ymini2 (ymini has five waiting); ymini2 is at its 150 GB limit: no new folders there.
- **psui-stack** (parked, main + 15 commits, WITHOUT asm6) = **psui-land4** (next4 + cfgsel + blame, 8 commits) + **psui-land-spl** (spline, 7 commits); all rebased cleanly. Its checks run on ymini in s1's place (s1.log, "STARTED part 3 of the stack"): clippy green, then app-core, scene, assembly, model-core, model-data, ops, assembly-ui, drawing-ui; part 4 model, part-studio-ui. s1's END is rc 1 whatever happens (part 1's old clippy error): read "done part 3 / 4, r 0".
- Both parts green: land psui-land-spl and psui-land4 from psui-next3 (land.sh as a unit), then tick PS-CONNECTOR-CURVED-SIDE-TURNS, PLANE-PICKED-VERTEX-RED (matrix cells to "="), DRW-SYMBOL-DRAG and MENU-ROW-MATE-MARK once rn4's replays are read.
- n4 (next4) is green: its only red was ops' agent_api_reference_is_current, my source copy without docs/AGENT_API.md; all controls red as wanted, "left" green as wanted. The stack's copy has the file.
- **psui-solver = 5cccc96030** (parked, on main): the solver's first step was never wrong. The TEST was: its mates lacked flip_primary, so the solver turned the part over before the first drag. Paper check da/ck.py: a part turned over about X gives all four traced misses (4.13, 49.03, 23.08, 18.38 px) exactly. Test fixed; dx1 and dx2 stopped. Its run is unit psui-v1 on ymini2 (v3.sh, v3run.sh, v1.log), in the folder psui-next4 there: solver tests, without point / turns (both must be red), assembly, clippy, assembly-ui, ops. Green: land from psui-bom.
- psui-d1 is stopped: psui-dragpx is rebased without its solver commits once psui-solver is on main, then tested on ymini2.
- Release notes of nx3b/key went to the lead with the 21:57 report.

## Before (12-27 21:52)
- **On main (40d5ce3b): psui-nx3b and psui-key**, so in the 05:00 release. Tickets ticked. vibe2's ~/agents/psui-bom deleted. The local worktree
  psui-bom now has **psui-solver** checked out (next4 is only a branch, parked).
- **psui-dragpx = 45003a8b99** (parked; in psui-next3; on asm6): the replay's press at live's pixel, the four lost commits of psui-replay, held hovers, and the
  solver commits (drop them once psui-solver is on main). psui-d1 (d1.log) tests it on ymini after s1; then an app on spark, takes of rp.lst.
  Close ASM-DRAG-ANGLE with it. Still open: drags past a slide limit (asm41-cylindrical, asm433-cyl-limits-*): live2 asked for second takes.
- **Decided by the lead:** a box on a just-inserted part's first press after a mate's tick is live's fault; ours moves the part. live2 is asked (relay) to add
  "live_defects" (from_step 30 / 31) to hm1227-asm-insdrop-thrice / -late; check it is there.
- FILLET-RUNS-ON-AT-A-CORNER is core's. TAKE-BREAK-LINE-INDEX: replay hm1225-drw-breakdrag. skasm (relay 20:3x): if live places drw431-dim-frame-edge's
  dimension only at Escape, that is ours to fix; live2 takes it again.

## Before (12-27 20:08)
- **psui-key = 95e8a6ede9** (reworked, parked): its test showed a second bug: from the view straight onto a part's or default
  plane's row, the row stayed dark (the view's own "left" came after the row's enter). `hover_from_row` + `ui.row_hover`
  (behaviors.rs). Unit psui-k2 (ymini2, k2.log) tests it, psui-landkey2 (landkey2.log) lands it from psui-bom by itself. Slot not
  free by 21:15: send the lead the ticket's pid. k1 (ymini) still runs the old one's full suite: its one red is the known test.
- **Stack rebased on it, all parked:** asm6 864e2d0bb7, spline 66bf81bb14, next4 98bf9b35b0, cfgsel 8a3b1dce0f, blame 231c915bba.
  n4src and m6src hold the change. psui-n4 now starts after k2 (no longer after spark); psui-m6 after k1.
- **rn4 (spark):** its folder had no step files, now 119 takes with steps and starts (incl. ring-plate, and the takes that waited
  for psui-nx: cfg29, balloondrag, bomrows4, cfg-mass4, explode-missing, insert-esc, corner-cha …); 3 tickets, waits for ab5's app.
- **Interference:** done for psui (16890cadab); green misses both overlaps; the lead checks 0.4.118 against the candidate.
- **cfgsel:** live2's first repeat is void (empty assembly), the next runs; the old take: selected 1 until right after the tick, then 0.
- **psui-key's real run (k2, ymini2) started 20:11**; the old key's suite ended: 1504 passed, 1 failed, the known new test.
- **Lead 20:09:** leave vibe2 alone until bool's gate is through (about 21:00).
- **Matrix:** PS-REGION-FIELD-PICKED-TINT is fixed since 12-03: set the region cell "field picked" to "=" with blame's two.
- Assembly rows don't have psui-key's second bug (they light after a delay). Feature and instance rows and keys: asked, relay 19:33.

## Before that (12-27 15:52)
- **`psui-key`** (25c3d8ba76, on it): unit psui-k1 is next on ymini (k1.log); unit psui-landkey lands it by itself if green (landkey.log). Must be queued by 22:00; not in 0.4.119.
- **`psui-asm6`** = 5ec1da0d12, **`psui-next4`** = 398ff891e5 on it (both parked). next4's three red spots are fixed in the code, NOT compiled or run yet: jog.rs import; b3_connector_hovered_shows_its_owners_hidden_edges (types); an_open_row_menu_keeps_what_its_row_lights presses the second row 40 px left of the first press, where the first menu can't cover it, and asserts that. That the menu covered the row before is likely, not proven: part 1's "without cover" (both presses at 60 px) must be red with "under the open menu". If it isn't, the origin's row is wrong in the app: look at live's takes first.
- **Unit psui-ab5** (spark, writes ab4.log): test targets of scene, part-studio-ui, assembly-ui, drawing-ui, line "TESTS rc", then the app, "END rc". **psui-n4** (n4w.sh, n4.log) takes ymini2's tickets only after "TESTS rc 0" ("END rc not compiled" otherwise). **psui-rn4w** (rn4.log, rn4ok/) plays 81 takes with the new app. The old tickets (old, red commit) are out.
- **`psui-cfgsel`** = 54ef0d8b23 on next4 (parked, checked out in psui-next3): "Clear selection" in a selected instance's row menu; a changed configuration clears the selection; the dialog's list boxes are named for the runner. Not compiled; run assembly-ui's tests (the_instance_and_top_row_menus_are_lives and the test around assembly_ui_tests.rs:5485) and play cfg29-asm-change-configuration. n4src holds next4 without it.
- **ASM-BALL-LIMITS-FLIP:** with nx2's app (vb2) hm1225-asm-ball-limits t1 matches live through s26 (Opposite direction, limits, ok); from s27 only the free twist of the drag differs, live's t1 and t2 differ there too (parked ruling). Tick when nx3b lands. asm41-ball likewise from s17.

### 16:33 UTC 12-27
- **Next: ASM-FASTENED-SPLINE-FACE-BOX is a real fault**, not a box: s15 clicks [52,15,10] on Part 1 (spline-fillet-asm); live's connector is at (40,30,0) with z (-0.768,0.64,0), 37 px from the pointer, and turns the Blend block there; ours takes one at (40,0,9) with z up, about 227 px from the pointer. Find which face and which inference point ours chose (inference.rs `choose`); ours' run is /root/psui-scratch/ad/spl.json. Compare asm-spline-fastened-block-to-spline-fillet-face-ok.
- Still to do there: replay the 13 takes with a triad ring (hm1224-asm-triaddrag, triad2-5, asm-triad-rotate-*) with an asm4 build.
- spark: mt3.sh stopped (ymini runs its tests).

### 15:33 UTC 12-27, newest (replaces the 15:22 and 15:02 blocks)
- r4 on ymini2 (b00d18b865): part-studio-ui 1493 passed, assembly 193 passed; assembly-ui's three test imports fixed since.
- **P1 found and fixed: a distance typed into a mate's value box went the opposite way** (5 mm in X gave -5 mm; proven with
  the released CLI on a Planar mate; angles were right). Commit 3875c50544 on **psui-nx2 (now six commits, tip 3875c50544**,
  parked/psui-nx2): `noshape_ops::assembly::solve_mate_value`, shared by the app's box and `assembly_mate_value`; tests
  `a_typed_mate_value_is_the_one_shown` (ops lib), `a_distance_typed_into_a_planar_mate_moves_the_part_that_way` (ops e2e).
- Unit **psui-b1** on ymini (b1.sh, b1run.sh, b1.log; waits for the slot, its source is now 3875c50544): assembly-ui, assembly,
  ops in full, clippy, then the new tests without their fixes: 4 + 2 must FAIL (b1-nofix, -nofix2, -nofix3). b1.log's first
  line still names ae3741cece.
- **Worktree psui-bom is on psui-asm3 = 973abd7a5c** (parked/psui-asm3): psui-nx2 + the runner's second move (940a2cc0fd) +
  **ASM-DRAG-LIMITS coded** (973abd7a5c): solver.rs `in_second` (mate_values, Pin slot's residual, fasten_at),
  ops `solver_values_for`. NOTHING of the last two is compiled or tested. Still to do on it:
  - unit tests from the takes: Planar / Parallel / Pin slot with the first part turned, X/Y stay in 0..10 along the second's
    axes; `fasten_at(mate_values)` keeps the pose; a typed angle leaves X and Y;
  - **saved named positions** (`NamedPosition.mate_values`, model-data assembly/mod.rs:590) were stored along the first's axes:
    convert old files on load (new xy = Rz(v0) * old xy; per entry, no mate type needed), with a new field name or a flag;
  - replays: planar-limits, parallel-limits2, pinslot-limits2/3, asm41-pin-slot, all mate drags;
  - the label (X/Y/Z) reads along the second connector as picked, the limits along the lined-up one: opposite signs in Y and Z
    for facing connectors. Not changed; asked live2.
- Asked live2 (relay file's end, 15:28 and 15:33): slot part first / nothing fixed / typed 5 mm in X; Slider label at its limits.
- Then ASM-DRAG-UNDO-ON, ASM-TRIAD-RING-ANGLE, ASM-SUPPRESSED-INSTANCE-LIST, ASM-DRAG-ANGLE, ASM-FASTENED-SPLINE-FACE-BOX
  (steps in docs/TICKETS.md; qa's runs of these takes in /root/psui-scratch/ad, pr.py prints transforms).
- ASM-REVOLUTE-OFFSET-FLIP = 940a2cc0fd (runner): replay asm-revolute-flip-offset-ok and the eleven takes that click the hole's
  wall at z 18. ASM-BALL-LIMITS-FLIP = ae3741cece (in psui-nx2); askew faces asked of live2.

### Older, still open (12:52 and before)

**rp on spark (from 08:47):** ~/tmp/psui/rp: rp.sh, rp.lst 339 takes, results ok/<take>, app from branch psui-replay = eb207c2581, source
~/agents/psui-uf3/src (don't sync there until RP-DONE). Local unit psui-rpwait writes "END …" to rpwait.log. A take that differs is played with
qa's newest main app (main1729fc2c) before it counts. Clean = the cylinder drag and the edge reach land (69fbd1f537, 3e82dd0087, 0c6cea409b,
eb207c2581). "CY-DONE" and "ONE-DONE" below mean RP-DONE; spark's ~/agents/psui-undo isn't needed any more.

**05:53 12-27:**
- **SECTION-HATCH-GOGGLES: cause found, look has the case (message 05:42).** It is the mesher: part b0's display mesh has 12 to 60 open
  sides at every quality (134 of 207 faces ours, 73 go to BRepMesh; B-spline faces 0 and 2 are 5 to 11 % off in area); part s48 has
  triangles of one torus face turned the wrong way (GAPS 3/3/44/25). look's new mesher (05:27) doesn't fix b0, and on s48 it brings
  new faults (torus face 3: 11606 gaps, 461 ms for 13). Inferred, not shown by a ray count: that these very faces make the red pixels.
  Outputs /root/psui-scratch/gg/prm (main) and pr (new). **When look sends a sha:** render the section again; then delete vibe2
  ~/tmp/psui/gg and /root/psui-scratch/gg by exact name (look copies from there, so not before). Put the cause in the ticket (no names).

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
- hm1226-mcclick t1: how near a click picks a mate connector agrees with ours at all eight points (by calculation from our tested reach, 22 px across and 15 down).
- ASM-SELECT-OTHER-POPUP: test written (9c45127a22), not run yet; tick when it is green and landed; its take is in cy.lst.
- hm1219-boxhist (n0, p7, n2 t2, pp*): live loses the click after a box of 2436 ms or more and takes it up to 2415 ms: our long press rule at its limit, the replay draws the box in 1.3 s.

**Waits for live2:** notesel3 t2 (and the two odd tolerance drags), rp517-chip-x's two short takes (which number a Replicate copy keeps; names are given in `Assembly::apply_generated`), mcdrag t2, second takes of datumdrag, orddrag3, raddrag2, projnext.
