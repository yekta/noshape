# design: current state (2026-12-28 16:40 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch (newest notes-*.md). Older sections: `git log -p -- docs/handoff/design.md`.

## Newest state, 28 Dec 16:40 (read this first)
- **LONG-HELP-OUR-OWN-WORDS: in the code** (7e139f50de on `agent/design-icons`, worktree design-even): 56 texts in ours' words, nine languages, NOT compiled.
  Made by `python3 /root/design-scratch/lk/longhelp.py <tree>` (words.tsv, words2.tsv): it refuses when an old text isn't where it was. It writes the code, own-<code>.tsv,
  takes old rows out of the main tables, and writes `tools/ui-parity/own_words.tsv` (live's text, ours), which run.py swaps in the recordings, cut texts too.
  New `crate::ui::empty_words` (app-core/src/ui.rs): the words and the link of five empty panels (three Configurations, Custom tables, Inspection, Variable
  tables), which were cut into fixed lines and never translated; the Custom tables panel showed its link's words twice.
  The comparison's own test passes (run in /root/design-scratch/lk/cmp, which links to the recordings; this worktree has none).
  Left: compile, i18n tests, the five empty panels at 200 % in English and German, ops `coverage::`. Labs terms wait for the lead's answer.
- **Rebase once lead-toolsearch is on main**: `git rebase --onto origin/main 9a9d8d8a29 f4e3dfef5e` on a new branch, `git cherry-pick 4dfeb29df6 c197f320b6 d056ef0756`,
  then run longhelp.py on that clean tree and commit it afresh (don't pick 7e139f50de, nor the TEMP commits: 253f21dd04 and "TEMP: the lead's own words tables").
  The lead changes the Variable table's cell lines and title line (variable-studio-ui, pane.rs `table_title`) in lead-toolsearch: leave those to them.
- **spark**: design-even (1af9bff902) built there: ~/tmp/design/ringev, 16:21. Its clippy ticket is in the queue, then the size tests (evd-size2.log, EVD2-DONE).
  Picture tickets nxq5.list and nxq9.list use ringev and wait in line. Don't sync design-icons there before EVD2-DONE.
- **ymini2**: agents/design-even holds 7e139f50de (checked, 16:36); ticket 1798465397.8211 still parked by the lead at 16:36, can be let go any time.
  Send the tree with plain rsync (4 s, the line in rb.sh 74 with its excludes): `rb.sh true` hangs there waiting for the slot, that was the slow "copy".
- Guard rule for `.gap(spaced(`: dropped, only 7 are left and most have a branch for the new look.

## State at 16:25
- **`agent/design-icons` (worktree design-even) is at d056ef0756.** Syntax and guard green, still NOT compiled: no host free for me (spark's and ymini2's tickets of
  mine are parked by the lead, vibe2 at load 64). main at 16:16 holds neither the pieces nor lead-toolsearch.
- **NO-TINY-ICON-BUTTONS: the code is complete.** New since 16:10 (c197f320b6, d056ef0756):
  - fold arrows are buttons: `title_fold` (a table's title), `entry_fold` (a field's entry), `row_fold` (a tree's row: 20 x 20 lit, as high as the row to click),
    `name_fold` (a field's name line) in crates/ui/src/form.rs. Used by the three configuration tables, feature dialog entries, groups and tolerances, the
    assembly tree, sketches' folds, Insert, Select item, patterns, Explode, mate values, visibility, version properties, Folders on the start page;
  - guard rule "tiny-button" in style_guard.rs: a bare sign that alone takes a click, without a shared helper or a branch for the new look; at zero;
  - box tests in crates/ui/src/step_tests.rs: `a_button_at_a_lines_end_fills_it`, `a_rows_arrow_is_as_high_as_the_row`;
  - two of my helpers had names taken already: `field_button(cell, own, sign)` is now `field_tool`; pane.rs's `table_top` is `table_begins` (the BOM got the
    older one without a warning, so its first line over the table was missing).
  Left: compile, clippy, box tests, Classic comparison, pictures at 200 % (look at the configurations' titles: the name starts about 6 px further in).
- **Rebase once lead-toolsearch is on main**: `git rebase --onto origin/main 9a9d8d8a29 f4e3dfef5e` on a new branch, then
  `git cherry-pick 4dfeb29df6 c197f320b6 d056ef0756` (leaves the TEMP commit 253f21dd04 out). New token there: `radius.mark` through
  `noshape_ui::mark_corner` for drawn marks of 20 px and less beside a name; don't redo it.
- **ymini2**: my parked ticket 1798465397.8211 builds the tree in agents/design-even: the copy of d056ef0756 to it started at 16:19 in the background (with the new tests in
  mac-size.tmp.sh); see that it ended before the ticket is let go. spark's copy is still design-even 1af9bff902.
- **LONG-HELP**: which new text replaces which old one is in /root/design-scratch/lk/pairs.txt; every old text is still at its place in the code.

## State at 16:10
- **Worktree design-even now stands on the new branch `agent/design-icons`, tip 4dfeb29df6.** Syntax and guard green, NOT compiled, not synced.
  It is: design-even's 41 commits rebased onto lead-toolsearch's HEAD 9a9d8d8a29 (which holds my four pieces), then 253f21dd04 "TEMP" (the lead's
  uncommitted field_x / row_end as of 16:00), then the icon buttons. `agent/design-even` itself is unchanged at 1af9bff902; spark's copy is that one,
  its ticket 1602329 still parked at 16:08. Don't sync design-icons to spark before that run is through (EVD2-DONE).
- **Once lead-toolsearch is on main**: `git rebase --onto origin/main 9a9d8d8a29` on agent/design-icons and drop 253f21dd04 (interactive isn't possible:
  first `git rebase --onto origin/main 9a9d8d8a29 f4e3dfef5e` on a new branch, then cherry-pick 4dfeb29df6). Conflicts are the search fields: take the
  lead's `os_ui::cleared(…)` with my `.pl(noshape_ui::typed_side(n))`; `python3 /root/design-scratch/lk/res.py` in the worktree does that for conflicts
  where "theirs" is the lead's side only (in this rebase the sides are swapped: look first). rerere holds the earlier ones.
- **NO-TINY-ICON-BUTTONS, coded (4dfeb29df6)**, New look only by the code. crates/ui/src/form.rs: `end_button` (any height), `pick_x(cell, room, sign)`, `cell_icon`,
  `line_icon`, `take_out(cell, room)`, `head_button`, `field_button` beside the lead's `row_end` / `field_x`; `row_icon` is gone; os_ui: `chip_x`, `query_x`.
  Done: chips of all pickers and feature dialogs, measured picks, hidden parts, drawing picks, mate swap, the lock, "fx", newer-version mark, measure's (x),
  custom table's …, configurations' three (also Variable Studio's two), the calendar, import's pencil, release template's ×, Show code's ×.
  In the ticket's list `row_icon` in in_context.rs and assembly_props.rs only matched `context_arrow_icon`, which takes no click.
- **LONG-HELP-OUR-OWN-WORDS, texts written, not in the code**: /root/design-scratch/lk/words.tsv, 53 rows, English and the eight languages (option names as in
  the app's tables). Each English row replaces the text at the place in the list below and in /root/keep/lead/long-texts-1228.tsv; facts checked in the
  code. To do: put them in (texts that stand twice: both), append the rows to own-<code>.tsv, take the old rows out of the main tables, and keep the
  comparison with live honest: tools/ui-parity/run.py needs live's paragraph swapped for ours beside ("Onshape Labs", "Noshape Labs") ~line 1064, as live's
  recordings hold them (Configurations' note about 800 times). Errors stay, also trash's question and the protected workspace's bar.
  The Labs terms wait for the lead's answer: "decision needed" sent at 15:55.

## State at 15:53
- **design-even tip 1af9bff902**, synced to spark while ticket 1602329 was parked (its run takes it). Syntax and guard green, still NOT compiled.
  New: Add items to release: a part starts further in than its Part Studio, whose row answers the pointer; Tabs panel: a folder's arrow stands inside its
  row's fill, compact rows start behind it. New look only by the code.
- **The old "still to check in the code" list is done**: Instance properties' line, the weld symbol's fields and Drawing properties' title are right in design-even
  already; Configuration's "field beside a 28 px one" was a tooltip; the Tabs panel's rows have their room. Dark pictures of lk/a1 looked at too: they
  show main's app, so nothing more is to be had from them. The next look needs the new app.
- **Found, for NO-TINY-ICON-BUTTONS**: Configurations' two "…" (filter row `cfg-panel-more`, an input's header `cfg-more-…`) stand 6 px out of line with
  each other; put both at the row's end with `row_end`. The header's "Configure features" is 28 in a row whose line is 2 px under it.
- **Off-scale margins**: `spaced(own)` in margins and paddings is 1915 places, about 900 off the scale (not 130). Don't change them one by one: measure in the new
  app's shapes where edges in one card differ by 1 to 3 px, and fix those.
- **LONG-HELP-OUR-OWN-WORDS, prepared, no text written yet**: the ticket's list is /root/keep/lead/long-texts-1228.tsv (41 rows; errors and one-line tooltips
  stay). It misses these, same rule: config_panel.rs 1264 (no variables), 1432 (no configurations), 3220 (no custom tables), 3973 (filter help);
  assembly_standard.rs 504 and 749-760 (auto-size and insert tips); drawing_panels.rs 150, 151, 457 (empty inspection and MBD tables); release_prefs.rs 300
  (approvers); prefs_general.rs 403-413 (the Labs terms: ask the lead, they may count as legal text); material_library_view.rs 162-165 and 259;
  theming.rs 354. Several texts stand twice, the second time in what the UI script reads: change both. Translations go into own-<code>.tsv, eight languages.
  Rules as in lead-toolsearch's DESIGN.md "Words": one to three short plain sentences, facts checked against the feature.
- main at 15:47: neither the pieces (687a467cd7) nor lead-toolsearch. vibe2 was at load 50, ymini2's and spark's tickets of mine parked: no compile possible.

## State at 15:43
- **New user rule (12-28, from the lead)**: no small icon button without room around it anywhere in the New look. Show/hide eye, ×, pin, arrow and so on:
  a square target as high as its row or field, at the very end, with a hover shape 2 px inside it whose corners follow the row's. The lead does the × and
  the row eyes now (`noshape_ui::field_x`, `noshape_ui::row_end` in crates/ui/src/form.rs, worktree lead-toolsearch): don't build another. **I take the
  rest after they land** (ticket NO-TINY-ICON-BUTTONS comes).
- **New ticket for me, P2 LONG-HELP-OUR-OWN-WORDS** (docs/TICKETS.md): about 40 explanations are still Onshape's paragraphs word for word; rewrite them
  short and clear by DESIGN.md "Words", which comes with lead-toolsearch: start once that is on main.
- **design-even tip 20c3b3048e** (syntax and guard green, NOT compiled, NOT yet synced to spark: spark's tree is 8cdd6decf8. Sync only while my ticket is
  still parked in ~/.build-q-aside, then its run takes the tip). New in it, all New only by the code, Classic's numbers as before:
  right-click menus grow to 360 px (`menu_widest`) so no row breaks in two (a_long_row_of_an_instance_menu_wraps… asks for two lines in Classic only,
  because DESIGN.md gives a menu item one height); the BOM's bar has no line and 8 px to its table (`table_bar`, `table_top`), its label under the pane's
  title, its dropdown and Add column 32; `choice_value` buttons (drawing dialogs' dropdowns) are 32 unless they set a height, which was Sheet properties'
  28 beside 32; in-context bar's buttons 32; the feature list's header buttons and the left rail's 2 px apart.
  Rows with such dropdowns may have grown: look at weld, callout, datum, GD&T, revision and styles in the next pictures and sizes.
- **Whole-look check so far**: lk/a1 is done (main's app, 16 scenes). Looked at, light or dark: Standard content, Animate, mate and part menus, BOM table properties,
  Drawing properties, Release candidate, Revision history, Trash, Send to trash, Preferences, Model definitions, Configurations, Import, Instance
  properties, BOM panel, Variable Studio. Standard content's touching fields, Drawing properties' small fields and old arrows, Revision history's Close
  and Variable Studio's Name cell are already right in design-even's code. Make sheets with `lk/sh2.py out.png cols width l:scene/NN@x0,y0,x1,y1 d:…`.
- **Still to check in the code**: Instance properties' line under the part's name seemed to reach the card's edges (properties_dialog.rs:~1813,
  `line_below`); weld symbol's fields touch above each other; Configuration's "…" menu 562 px field beside a 28 px one (config-input-more-menu/02);
  Custom tables' "…" (changed in 8cdd6decf8); Tab manager's picked row 1 px under the search field; release add source's rows 1 px apart. Insert into all
  and its "?" at 0 px are one split button: fine. Not looked at: measure-two-faces-angle, and most dark pictures. Then about 130 off-scale margins and
  paddings and a guard rule for gaps.
- **main at 15:39**: the pieces (687a467cd7) and lead-toolsearch weren't on it. The Mac waiter ended by its time limit; its ticket is parked, not restarted.

## State at 15:28
- **Lead's order (15:1x)**: while spark's build waits, the whole-look check of every screen in New, light and dark, against DESIGN.md (sizes, rounding,
  gaps, dividers, hover shapes); fix in the shared component. The × that empties a text field is the lead's (`field_x`, `os_ui::cleared`, branch
  lead-toolsearch): don't edit those lines or the kit's input.rs suffix.
- **How**: every picture has a `.shapes` file (boxes, shadows, items with the file:line that makes them). `/root/design-scratch/lk/nb.py <folders>` finds
  neighbours that touch, differ in size or stand off the line; `lk/hv.py` finds dead space and hover shapes nearer than 2 px (its "dead 2.0" and "4.0" are
  mostly drawn gaps whose hit areas meet through `joined()`: check in the code first). Shapes of all spark's sets: lk/sh (nx40 is the newest app).
- **Done on design-even, tip 8cdd6decf8** (syntax and guard green, NOT compiled; synced to spark while the ticket was parked):
  04e575f070 the ruler's `measure_neighbours` (logic tried with stubs in nbt/); 8cdd6decf8 `noshape_ui::between(own)`: 526 `.gap(spaced(n))` in 117 files
  now take the scale's step in New (251 of them stood off it: 3, 5, 7, 10, 13 …; 6 stays the icon's room), Classic unchanged; Custom tables' "…" is 8
  from its list. **If the rebase conflicts there: drop that commit and run `lk/apart.py` again** (it writes the function and changes the places).
  Look for rows that got too wide or narrow in the next pictures. Not done: about 130 margins and paddings with `spaced(off-scale)`, and a guard rule.
- **Still to look at, from nb.py/hv.py (nx40's app, check the code of design-even first)**: in-context bar: "Insert and go to assembly" is 28 high beside
  the 32 px exit button (in_context.rs small_button); drawing's Sheet properties: dropdowns 28 beside 32 px buttons (sp-format-dd, sp-ref-dd; os_ui.rs
  dropdown); weld symbol's fields touch above each other (weld-contour/finish/…-dd, 0 px); Configuration's "…" menu: 562 px wide field 0-3 px beside a 28 px one
  (config-input-more-menu/02); pause-regen and regen-times buttons 0 px apart (mod.rs header_btn: is the fill inset?); Tab manager's picked row 1 px under
  the search field; release add source's rows 1 px apart (add-ps/add-part); left rail 4 px between buttons, right rail 2.
- **Pictures of main's app on this machine**: unit design-lk1 → /root/design-scratch/lk/a1 (light|dark/<scene>/NN.png + .shapes, log a1.log, ends with
  LK-DONE; it has neither the pieces nor design-even). Run nb.py and hv.py on lk/a1, then look at one picture per screen. Four scenes aren't in sv200:
  feature-menu-add-appearance, camera-menu-graphics-preferences, analysis-thickness-edit, in-context-context-none (on spark in tests/ui-parity).
- **spark**: the lead parked my app ticket 1602329 (~/.build-q-aside); evdet.sh goes on by itself when it is let go. ymini2's ticket is parked too and has
  an older tree. The pieces (687a467cd7) weren't on main at 15:20.

## State at 15:09
- **The five tickets the lead named (15:0x)**: RELEASE-NAME-BORDER-CLASSIC and CLASSIC-BRANCH-NAME-CREAM are fixed in the pieces (687a467cd7, the lead
  lands them); IMPORT-CARD-TEXT-AT-EDGE is 6d81a8de71 and NEW-LOOK-REPAIR-MENU-LIT is fixed with a test, both on design-even (the second is ticked after a
  replay with the new app); DEFAULT-TOLERANCES-SEARCH-DEAD is look's: its search is coded (8d8d61fd1e), the two other tabs wait for live2's capture
  (REQUESTS.md, look 13:54). When rebasing: look's search touches `tolerances_card` in default_tolerances.rs too.
- **design-even tip 5d58b5f97d**: the size tests open five more of the assembly's dialogs (Replace instance, shortcut toolbar, Derived mirror and its
  strategy, a section's value). Syntax and guard green, not compiled. No dialog is known any more that no size test opens.
- **spark**: evdet.sh's app ticket (1602329) had not begun at 15:09 (the note "compiling since 14:55" below was wrong); it has the tip's tree.
- **ymini2**: my run (unit design-macsize, ticket 1798465397.8211) was put aside by the lead (slotq.aside): left there, but it now has the tip's tree.
- The waiter for the pieces on main ended by its time limit: look with `git log origin/main` at the start of a turn.

## State at 15:00
- **design-even** (tip: `git log -1` on agent/design-even; syntax and guard green, first compile running on spark): the last four size reds are changed.
  (1) Appearance panel: colours are xs bars in the row's middle (`swatch_bar`, `swatch_paint_corner`); (2) Graphics preferences' wells: `field_corner`;
  (3) Input propagation: its table picks cells, so `table_tick` keeps checkboxes in New, as rows without a name do; (4) drawing "tool at 538": taken to be
  Broken-out section's Offset, now in `line_check`. That is a guess from the code: if the next run is still red there, it is another panel.
- **Lead's two faults (tool search's foot, 14:5x)**: the lead fixes `finder_key`/`finder_help`, `key_chip` (worktree lead-toolsearch: don't touch). Looked
  for the same elsewhere with /root/design-scratch/tgl.py plus a read of the switches held in a variable: found and fixed the assembly's Mass properties
  (Override took the whole line: `toggle_inline`); `key_fill` and `key_cap` are flex_none in New. Pictures not looked at for it yet (nx43-01 has Mass).
- **spark**: evdet.sh: the app (evd-app.log, compiling since 14:55, this tree), clippy (evd-clippy.log, EVD-DONE), then the sizes again (evd-size2.log,
  EVD2-DONE). Don't sync before EVD2-DONE. Deleted there: design-next/target and 17 old app copies (about 35 GB). Kept: ringev, ring3B, ringmain-d02d,
  aud-noshape. `~/tmp/design/l2tree` (1.9 GB, a checkout with an app.pid) isn't surely mine: left alone.
- **Scenes (order 3)**: nxq9.list (ticket 1348523, nxq8.sh) got nx43-01: Compare's two, default tolerances, shortcuts, several parts' Properties, the
  assembly's Mass, publish. nxq6.list also runs under nxq8.sh, so its -s/-q/-o folders work. doc-file-pdf-viewer has no scene in sv200.
  "Publications": the only publish scenes are Feature Studio's (own3-publish-fs, ver-create-version-publish-fs).
- **Ruler changed, with its proof** (tell the lead with the size result): a wrapped note has a free height (DESIGN.md:135); `note_box` names itself.
- **design-noclassic** 08bd40622f: branch only until New is the default; by-hand list /root/lead-scratch/design/noclassic-left.md.
- Pieces (687a467cd7's four commits): the lead lands them; not on main at 14:56. Then `git rebase --onto origin/main bde4f3a674`, look's outline retake.
- Next: EVD2-DONE -> fix what is red -> full tests of the app's crates + `coverage::` -> rebase -> land design-switch's commit, then design-even.

## Earlier, 28 Dec 14:50 (its size reds a-f are all changed now)
- **Lead, 14:3x**: the lead lands design-next's four commits with a fixed coverage test: don't requeue. After renaming any menu row helper run
  `cargo test -p noshape-ops --test all coverage::` before landing. Worktree design-switch and the merge tree are removed (branch agent/design-switch and
  tag design-merge-typed-old keep them); design-even, -next, -noclassic are sparse (no recordings).
- **Size tests on spark are through (log: /root/design-scratch/evd-size.log), 7 tests red in 4 crates.** Fixed on design-even in the commit "the size
  tests' first reds" (syntax and guard green, not compiled; new fns `ruled_row`, `form_width`): Mirror strategy, Named position, mate bar, Edit standard
  content, Interference and Curve/surface analysis, lines of Model definitions and the Variable table.
  **Still to fix, in the dialogs, not the tests:** (a) `every_box_of_the_drawings_filled_dialogs…`: "a sheet with views" isn't there after `real_sheet`
  (drawing_ui_tests.rs:4405; see `geometry_in`); (b) drawing "tool at 538": a switch in root-layers at y 353 ends 1 px further than its card's fields;
  (c) sketch: Insert DXF cut off at the bottom of 900 x 560 (sk-dxf-origin), Text's preview h 47 r 8, Insert image's source tabs h 50 r 6 in a track of 54;
  (d) Thickness hovered: h 20 r 6 at 522,70 (w 76) and 825,70 (w 148), perhaps its legend, thickness.rs:594; Appearance: a field h 22 r 8 inside 24 at
  900,152 (w 276; its search?); (e) menus: Input propagation's scrollbar (x -15 beside the card's fields), Select other cut off at 900 x 560
  (680,411 to 900,595), Graphics preferences h 32 r 6 w 95 at 467,536 and 467,578; (f) Variable Studio: h 58 r 8, w 280 in Insert Variable Studio and
  w 556 in the Configuration panel (a note or box of text: `note_box`?). Then one new size run. Don't sync to spark while evdet.sh's app build runs.
- **spark's detached job evdet.sh** goes on: app build queued since 14:37 (evd-app.log, app `ringev`), then clippy (evd-clippy.log, ends EVD-DONE).
- **Point 12, second half: script written**, `/root/lead-scratch/design/noclassic2.py <tree> <tree before noclassic.py> [--go] [--list f]` (tsvenv python,
  1-3 min; the tree before is /root/design-scratch/nc2-before). A dry run: about 236 parameters, 58 lets, 27 functions, 48 imports out, 4 places left.
  The real run on agent/design-noclassic is going (`ncgo.sh`; when through: nc2-final.md = the list, ncchk.log ends NCGO-END). It prints per round; no
  output is not a hang: I once stopped a healthy run. Then: look at `git diff --stat`, commit on the branch, join nc.md and nc2-final.md into
  `/root/lead-scratch/design/noclassic-left.md`, add by hand what still takes Classic's number (text_step, item_height, pane_text, pane_row).
- **Scenes (order 3)**: nxq6.list holds hole callout, the stacked panel, Compare, print, PDF (nx31-03), 1280 x 720 (nx31-02-s), 125 and 100 % (-q, -o).
  To add in one list: ver-compare-assembly, ver-compare-no-differences, doc-file-pdf-viewer, own6-default-tolerances, retakes of doc-shortcuts-sheet and
  parts-multi-properties, the 12 light ones of nxq5. A folder's end -s/-q/-o is only read by `nxq8.sh`, not `nxq.sh`: check which one ticket 2508263 runs.
  Publications: the grep for them in the app's code found nothing (it had 20 s; look once more before saying there is no such screen).

## State at 14:26
- **Lead's order (14:09)**: work without a build slot: (1) 10a's script, (2) point 12's script, both on a branch only, not landed, each with the list of what it leaves; (3) scenes for hole callout, the drawing's stacked panels, Compare's result, publications, print and PDF previews, 1280 x 720, in ONE spark job with the 12 light ones. Good pictures (200 %) to next-15, then tell the lead.
- **(1) done**: `/root/lead-scratch/design/oldcolours.py <tree> [--go] [--without-classic] [--list f]`. 2,031 of 2,168 places swapped, 137 left (list with reasons: `oldcolours-left.md` beside it). Commit `2622ed3c2f` on `agent/design-noclassic` (worktree noshape-wt/design-noclassic, from design-even). Syntax and guard green; new theme test `the_old_palettes_roles_have_its_colours` compares every pair in all seven themes. Not compiled, not run. 33 blocks may hold one expression only (rustc may warn).
- **(2) first half done**: `noclassic.py <tree> [--go] [--crate x] [--list f]`, run with `/root/design-scratch/tsvenv/bin/python` (tree-sitter). 1,439 steps, 172 files, about 1,830 lines fewer, no question about the look left; commit `7ae5043a91` on the same branch. Not compiled. Left list so far `/root/design-scratch/nc.md` (434 lines that still say Classic, mostly comments); copy it to lead-scratch/design as `noclassic-left.md` when finished.
  **Second half to write** (per helper, over all crates): `unusedp.py <tree>` finds 191 functions whose parameter only Classic used (161 in crates/ui, one method): drop the parameter and its argument at every call; leave and list functions handed on as values and names that can't be told apart; repeat until nothing changes; then private functions nobody calls, and names no longer read. Also list the 48 plain `true`/`false` handed on, and what still takes Classic's number to choose a step: text_step 1,495, item_height 320, pane_text 29, pane_row 14 (spaced, text_width, text_line are scales, not Classic). Then chk.sh, commit, later one compile on spark.
- **(3) not begun**: scenes live in `spark:tmp/design/sv200`, lists `nxq*.list`; add own6-default-tolerances and retakes of doc-shortcuts-sheet and parts-multi-properties; needs the new app `~/tmp/design/ringev`.
- **design-even** tip `f733603821` (only an unused name in a test fixed; clippy found nothing else in what it reached, it ended by its time limit before app and gallery). One job on spark runs by itself since 14:19 (`~/tmp/design/evdet.sh`, no ssh to die with): `evd-size.log` (size tests), `evd-app.log` (new app), `evd-clippy.log` (ends with EVD-DONE). Units design-evt, -evsize, -evapp are gone. Local waiters: `evw.sh evd-size.log`, `evw.sh evd-app.log`.
- Tickets on spark still waiting: pictures 2508263 (nxq6.list), 214724 (nxq5.list), 1348523 (nxq9.list), timing 3360832 (its local log is dead: read the result on spark, see audlook.sh). The Mac's size run (`mac-size.log`) still had printed nothing. Pieces `687a467cd7` weren't on main at 14:24; then `git rebase --onto origin/main bde4f3a674` for design-even.

## Newest state, 13:27

**13:46 UTC:** design-even's tip is `fa423b4936` (size tests also open the assembly's side panels, Zebra and Customize toolbar, the
drawing's Edit section, a Variable Studio's internal IDs), never compiled. Running or waiting, each with a log in /root/design-scratch:
- ymini2 (restarted 13:36, usable again, one ticket): `design-macsize`, `mac-size.tmp.sh` -> mac-size.log (compile check + size tests).
- spark: `design-evt` clippy (evt-clippy.log; its loop `evt.sh`, pid 3724774, is stopped on purpose so it doesn't sync again: once
  clippy has its EXIT line, `systemctl stop design-evt`); `design-evsize`, `even-size.tmp.sh` -> evt-size.log (same size tests: stop
  it if the Mac's are through first); `design-evapp` -> evt-app.log (new app `ringev` for the pictures).


- agent/design-even tip `7105813a0c` (31 commits; the last 6, from `ea8f3f9ca1`, never compiled or run). New: size tests also open the
  sketch's Text / Insert image / Insert DXF (`every_box_of_the_sketchs_dialogs…`), the flat view's Select other, Hide/show context
  instances, assembly's Select other, Mirror strategy, Edit standard content, the mate bar, an instance's configuration, and the
  drawing's Broken-out section (before and after its profile). The mate bar's items are all 32 px (28 and 32 stood side by side).
- Not opened by a size test yet: the drawing's and the assembly's Section edit, Variable Studio's IDs.
- spark at 13:27: look-sketch's part-studio tests run (13:09 on, working normally); then a slot ticket; then my clippy, the first
  waiting build (cargo pid 446121). Its `timeout` (446119) is paused (SIGSTOP) so that it doesn't end while waiting;
  `spark:tmp/design/evcont.sh` lets it go on when cargo has ended (it may then print EXIT 124 though clippy finished: read
  `evt-clippy.log` itself, and start `evt.sh` again with the crates if it stopped there). The newest files were copied to spark's
  source by hand, so this clippy covers the tip.
- New picture scene `own6-default-tolerances` in spark's `sv200` (needs an app built from this tip): add it to a list with the
  retakes of shortcuts and parts-multi-properties.
- The four pieces (`687a467cd7`) still wait in the landing queue; main has nothing of them at 13:27.

## State at 13:25 UTC 28 Dec (wins over what is below)
- The four pieces are queued to land as 687a467cd7 (rebased by hand onto psui's landed commits); not on main at 13:19.
- agent/design-even, tip 07af7256b6, 27 commits. Once the pieces are on main: `git rebase --onto origin/main bde4f3a674`.
  Its last two commits (Select default tolerances as a card, seven more dialogs in the size tests) are neither compiled nor run.
- On spark: unit design-evt (clippy, then each crate's tests; evt.log), picture ticket nxq6.list (nx41-*, nx31-*), then nxq5 and nxq9,
  the New against Classic timing (aud.log). None had started at 13:17. Both Macs are unreachable since 13:08.
- No size test opens yet: the sketch's Insert image/DXF and Text, Hide/show in context, the flat view's Select other, the mate bar, Standard
  content's edit panel, Mirror strategy, the assembly's Configurations panel and Select other, Broken-out, Section edit, Variable Studio's IDs.
- Tickets filed: ASM-INSERT-CONFIG-NUMBER-FIXED (psui), DEFAULT-TOLERANCES-SEARCH-DEAD (design); both need a live take first.

## Next, in this order
1. **The four pieces** (worktree design-next, branch agent/design-p1, `44322f14d7`, on psui's 20e51e6b; workspace check green 12:29): unit
   `design-landwait` queues them by itself when psui's commit is on main (`landwait.log`: LAND-DONE = queued, LAND-RED). On main by about 15:00
   for 0.4.121. Then tell look the final sha.
2. **agent/design-even** (worktree design-even, on 44322f14d7): every point of step5-list that is design's is written. Compile: `v2check.log`
   (cargo check on vibe2, `V2C-DONE`), app on spark (`evapp.log`, `EVAPP-DONE`; writes ~/tmp/design/ringev). If the pieces are rebased while
   landing: `git rebase --onto <new tip> 44322f14d7`. Its first commit `ac4095e71f` is the design-switch commit (branch agent/design-switch is
   still the old 4d8c02a034: reset it before landing). Lands after its tests, clippy and an unchanged Classic.
3. **Pictures**, spark ticket 2508263 (nxq6.list): nx41-01..04 (retakes: 12 light scenes, shortcuts' lock, Tabs panel, drawing dialogs, Properties
   of several parts isn't in a list yet), nx31-02-s (1280 x 720), -03, -04-q (125 %), -05-o (100 %), -01; then nxq5.list (nx28-*), nxq9.list
   (nx32-*). They need the new ringev (newer than 28 Dec 07:50 spark time). Good ones as whole windows into /root/lead-scratch/design/next-15/,
   light and dark, looked at at 200 %; one line per screen to the lead, at most 8.
4. Run 28 (unit design-red28, ymini2, red28.log): crate tests of an older tip; fix what is red.
5. All app crates' tests with New as the starting look (`evnew2.sh`, a slot ticket after the pieces are on main).
6. New against Classic timing (`aud.log`, `AUD-END`, ticket 3360832): a clear slowdown is fixed before New becomes the default.

## To prove, then tick in docs/TICKETS.md
- NEW-LOOK-REPAIR-MENU-LIT: fixed with a test on design-even; play it with the new app: `cd /root/design-scratch/clk; bash one.sh 184 light wo`
  (also `wa`, `wb`; `--app` in one.sh).
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Classic comparison
Complete on the old tip (parts 1 to 6), every difference explained: clock, carets, branch name on the cream chip, Release name's border, Tab
leaves Description, random ids in a configuration's settings, 3D scenes that differ from themselves (proven by three plays each).

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- Insert shows a configuration's number but can't take a typed one (assembly_behaviors.rs `render_insert_config`); Change configuration can.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.

