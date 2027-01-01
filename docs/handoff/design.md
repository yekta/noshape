# design: current state (1 Jan 2027, 06:09 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 0. Now (before anything below), 1 Jan 06:09
The lead, 31 Dec: the switch stays off until the full run on spark is green (both parts), every line of 0b is closed or crossed out with a reason, and qa's run
shows no fault that only New has. Not in 0.4.126; wanted in 0.4.127 if the list is empty. Rebase agent/design-switch-new on main regularly.
- **On main** (31 Dec): the dialogs' switches (e89a8b68), translated texts (3c28375b), default tolerances (cf6a2863), eight small New look fixes (f096b94c70), Feature Studio search tests (805e3e197c), 150 error messages (aedb2fd7), the charts' language test, the look constant NEW_BY_DEFAULT = false with the start screen's tests (0c5c5615f7: f914ad093b, 117bac9101 and two more), and the switch tests with Compare's, the previews' and the code sheet's fixes (dce96f44c1: 030bfecace, 9800aa7b4f, 4ece0dc1d2, 9f699cc304, 08eed7d9cd). Lines for users are in
  /root/lead-scratch/notes/v0.4.127.draft.md.
- **In flight** (each green: `touch -c`, land, tick, line for users; don't edit a worktree while its run waits):

| Branch | Worktree | Head | Run | Log | Machine |
|---|---|---|---|---|---|
| **agent/design-longlists** **landed** 06:06 as d0058694f3; its three tickets ticked (0fdb3f2d8f, 74b407d417, 13c4af9508), lines for users added, look told | - | - | - | - | done. lookfaults, lookfaults2, rest-next and selected-next are replayed on it (d5265a4539) by one/replay.py: local design-lookfaults-next fa98087f96, design-lookfaults2-next 95dd284e62 (pushed as agent/…), 85af38fb92, d0319e2b67 |
| agent/design-rest-next = longlists + lit dialog buttons (look at them in the selpics pictures first) + app list button, scene colours, long tool list + the assembly's matrix and feel tests | local, pushed as agent/design-asmlooks-next | 85af38fb92 | asc, asb of the chain; the chain's own asa (scene tests and faults) must run again after it | one/newtoo-chain.log | after longlists; replaces agent/design-states and agent/design-asmlooks |
| agent/design-lookfaults = longlists + stilldark + look's faults: Section view's plane list is a menu and its popup has a grip, a see-through part keeps its visible edges in Dark, an arrow with nothing to unfold is pale, Export's help button stands in the title row, Connect to coding agents' note in line, Create selection's list is a box. look's fifth (a thin line across a moved part) is no fault: Classic has it too | design-states | 84f2db6e37 (same content as 0ff3244114, on the queued longlists) | ymini, lf.tmp.sh in still2's place: clippy, tests, five faults | one/still2-mac.log ("STILL-DONE") | tickets written; land with stilldark, one/lines_lf.py, then dsgn-secpop, dsgn-quiet, chk21-transparent, drw-export-dialog, create selection, dsw-setup-agents at 200 % (before: one/uns/n0433d, n0434d), tell look |
| agent/design-lookfaults2 = lookfaults + notes that started further left than the text round them, dead links and a dead "?" opened, S over the Tab manager's head, one line between groups, System check's rows, the fields of Note, Table and Create Drawing, values that were grey like a placeholder, Surface finish's ground, Exploded views' first button, the merge dialog's lines, the help window's link, advanced search's empty choice, read-only values in a table's properties, the visibility conditions' heading, the "?" under the ✕ in three dialogs, and the test of a selected variable's light (the test's fault: in New the open dialog covers the middle of the view) | design-states | b04bb92787 | lf2.tmp.sh: clippy of ten crates, the tests, a fault that must be red; starts itself after still3 | one/lf2-mac.log | ymini After prefswitch is on main use agent/design-lookfaults2-ps (5129c6e651): the same commits over the switches, their one conflict solved, and below them the cure of NEW-LOOK-REVISION-TEMPLATE-SWITCH-ROW (the row as wide as the field, test included; not compiled) |
| agent/design-stilldark: a greyed button stays dark under the pointer in New (tools, Undo, Accept, Update, split halves; the section's plane popup) | design-callout | d18d7ca440, on main of 03:45 | ymini, still2.tmp.sh: first run's ui tests and the faults tool/half green; two calls in drawing-ui lacked the new argument, mended; now clippy and sketch Undo | one/still2-mac.log | land, pictures of the plane popup at 200 %, tell look (section panel) |
| agent/design-newtoo: the older base, only for the running chain | design-rnext | c22b69c1d6 | unit design-chain, ymini2 | one/newtoo-chain.log | don't edit there while it runs; remove the branch and the worktree once design-states has landed |
| agent/design-selected-next = design-rest-next + one commit: stronger selected rows, tabs, tiles and cells | none (pushed) | d0319e2b67 | the last part of asc ("SEL-DONE"); it writes docs/THEMES.md: copy it back before asb resyncs, amend | one/asc-mac.log | once it type-checks: selpics on spark, then the sheets to the lead; land only after the answer |
| 8ce327b7 (Part Studio's tests in both looks, five New cures) **landed** 03:29 as 673c1110b1; the five cures are right at 200 % in light and dark (green build 8b2883d46e) | - | - | - | - | done. For picture scenes: a submenu's lower rows need a hover on its first row first; the pointer walking across the parent's rows closes it, as in live |
| agent/design-prefswitch: the settings pages' tick boxes are switches in New; Classic's pages are the same as the old app's, Custom properties' form too | design-prefland (remove after landing) | 8835eecd7e | QUEUED 1 Jan 06:04 (waiter bz5h9t0uz) | one/land-ps.log | after landing: one/lines_ps.py, tick PREFERENCES-PAGE-SWITCHES, file NEW-LOOK-REVISION-TEMPLATE-SWITCH-ROW (P3), tell look |
| agent/design-switch-new, New on by default | none (one/swnew.py makes it) | 873c747f9c | - | - | never before the lead's word |
| f4b8da13df = main of the night + the switch, never to land | ~/agents/design-rows/src-45 | - | Part Studio: 1,673 passed, 1 failed (the light test: the test's fault, cured on design-lookfaults2); drawing 3334510, assembly 3334537 at the end of the list; full45.sh's Classic rerun patches default_theme, since NOSHAPE_THEME alone doesn't change a test's look | ~/tmp/design/full45/*.out | spark. Two counts and the real faults to the lead in one message |

- design-oth ended 02:24. agent/design-longlists: scene 791 + 13, ui 85 and the six feel tests pass in both looks, each of the six faults turns its own test red; theme 28 with the page regenerated. Clippy found four errors in test code, mended and folded in. Still to run before it lands: clippy and tests of assembly and start (asb). agent/design-selected missed an import: mended, its check is now the last part of asc's ticket.
- design-rnext's uncommitted files (the assembly tests, `crates/ui-test-support/src/lib.rs`) are on main or in agent/design-asmlooks: drop them after the chain.
- **Real faults only New had, cured and waiting for their run**: an instance's outline when its face, edge or corner is selected (1.9:1 on the light page) and a hovered
  mate connector's part (1.5:1); a hidden failing mate's name (1.6:1 light, 2.1:1 dark); the open sheet's row in a drawing's Sheets panel had a hovered row's grey.

- **States that look alike** (lead, 1 Jan): crates/theme/src/apart.rs compares 44 places in Light, Dark, Sand and Midnight. Limits (docs/DESIGN.md, "States look different"),
  on agent/design-selected, from what an eye can see (2 on this scale, CSS Color 4): any two states 3, selected and hovered 4, two texts 6.
  Selected ~ hovered is now 6.3 in light, at least 6.5 in dark; selected + hovered ~ selected 3.6 and 3.2. By a script all four themes have no fault; the Rust test hasn't run yet.
  **Pairs close to their limit** (limit 3 unless said):
  - light, 3.0: hovered ~ open (a dialog's side, a strip of icons, the documents page's places); hovered ~ running and running ~ running + hovered (both toolbars).
  - light, 3.1: hovered ~ related (panel and dialog rows), hovered ~ open sheet. 3.3: a panel's button switched on ~ hovered and ~ at rest; a detail's greyed shapes, chosen ~ others.
  - dark, 3.1: a tab at rest ~ hovered; a panel's button hovered ~ switched on. 3.2: hovered ~ related (panel and dialog rows), hovered ~ open sheet.
  - names, limit 6: light failing ~ hidden and failing 7.3; dark hidden ~ hidden and failing 7.5.
  - 3D view: outline of a hovered part ~ of a part with something selected 4.4 (light); hovered ~ a lit connector's part 3.5 (dark); hidden edges at least 5.9 (limit 4).
  - Not covered by a limit: a plane's fill at rest is only 2.1 from the light page; its outline shows it (look's).
- **look's new 3D colours in the same check**: commit 176bfd3608 (agent/design-apart-look, on look's af715dc06e): joints among each other and on the eight part colours, sketch lines behind a part in both inks.
  One fault: the G3 joint #3a7bca is only 3.5 from the third part's blue (limit 4); the commit makes it #1c80be (6.2). look takes it by cherry-pick once my branch is on main and theirs is rebased (told 1 Jan).
  Measured by script, the Rust test not compiled yet.
  look, 1 Jan: it needs agent/design-selected-next's apart.rs, not the one of longlists; they take it once the stronger selected rows are on main.
- **Scene tests** (run design-longl): 787 passed, 1 failed in light, the test's fault: the sketch's 1 px frame has the same blue as a related line, so it counted the frame. It now counts only
  lines wider than 1 px; its rerun is in design-oth. Clippy failed there only on a stale build product in design-next/target (a field no source of ours has); every run now touches the lib.rs files first.
- **The hover run's three faults nobody noticed**: for sketch_lineend_hovered and mid_selected the fault missed the code that draws the mark (the fault was widened, the tests
  are as they were); a_dragged_triad passed in Classic without its ghost, since the crossed planes have the ghost's colour: it now looks where the part stood.
- **The 269 failures (the lead's rule)**: only a test that checks Classic's own colours or sizes stays in Classic; what a click takes or what lights up runs in New too.
  Done on design-pins: 15 colour tests, 26 size tests, the chrome, dialogs, fields, list, measure and sketch tools matrices; the hover matrix reads its colours from
  the theme (`the_matrix_in_the_other_look`). One real fault found and mended there: a feature's rename field stood 5 px out of its row in New.
  The 16 behaviour tests (open.tmp.names in design-switch) run in both looks at Classic's view size. The proof the lead asked for is in the same run: break.tmp.py puts a
  switchable fault behind each changed test (breaks.tmp.list), and the test must then fail in both looks.
- **The switch**: agent/design-switch-new (873c747f9c), one line with its tests, on today's main; `python3 one/swnew.py <base commit>` makes it again on any base
  that holds the look constant. Never landed before the lead's word. Its line for users: /root/lead-scratch/notes/new-default.draft.md.
- **Colour table** landed (ec85344eb4). Branches with old names: `git fetch -q origin && git show origin/main:tools/theme-names.py | python3 -` instead of a rebase, once the lead
  says so. Later: reshoot four Classic scenes (drw-hole-callout-palette, rel-revision-history, analysis-curve-surface, analysis-reflection).
- **Own colour's limit**: exactly one of the eight automatic colours picked in a configured cell shows as the theme's in New.
- **Translations** landed: qa's gochk/words.sh and words.py once on spark with an app that holds 3c28375b (the green one is older), with the workflow charts in German and Japanese.
- **five.sh done** (spark, 10:47), every picture read at 200 % in light and dark, no fault: hole table in English, German, French, View properties, Where used, Publish
  custom features, Tabs, Import, Print setup, Edit default tolerances, Add custom tables, Variable Studio's configurations, a drawing dimension's field.
  The Appearance panel, shot here from a Part Studio with the green app 52a77f9601 (one/uns/apshots): no fault either.
- **psui's check on size tests** (parked/psui-ruler): read against main and my five branches (one/askless.py): no test of mine uses the ruler without asking for a look. Three
  use `run_alone` with sizes and no ruler, so they stay green: a_notes_custom_colours_are_the_users, nothing_covers_an_open_documents_view_after_a_switch,
  an_open_menu_turns_with_the_look (the last two switch the look themselves). To change when both are on main: `run_in_both_looks` and `in_classic` say
  `Some(OnlyTheVariable("classic"))`.
- **Dialogs' switches** (landed e89a8b68): Import, Workspace protection, Export, Export drawing, the DXF export, Create selection and Properties drew a tick box before its
  name in New; now the shared switch at the row's end, a dash when the parts differ. Classic keeps its boxes. Every picture read at 200 % in light and dark; four small
  faults mended on design-pins: the Properties item touched the line above, the edited corner touched a switch's name, Create selection's line was short, the Export
  notes stood 8 px left of the names. Look at those four again with the next green app that holds them.
- **Landing order**: design-states with design-asmlooks; design-stilldark; design-prefswitch and design-selected after the lead's answers.
  After a rebase with conflicts: one/takebase.py, then one/br/swap.py.
- **Lists that build only the rows in view** (lead, 31 Dec): only the feature list kept the last frame's height without drawing again. Versions and history, the variable
  table, the start screen's documents and its selection panel measure as they are painted and draw again; assembly instances and Compare's code are GPUI's own lists, which measure
  in the same frame; the BOM and the parts list build every row. A smaller window builds too many rows for a frame, which shows nothing wrong. What makes the
  feature list taller sets it off: the window, the parts list below it closed or dragged down. All are cured by the one change.
- **Step list's other lines**: 12 (Classic's own numbers) waits until after the switch (lead, 31 Dec): Classic stays until the user or the lead says otherwise.

## 0b. What still blocks New as the default (against main, 1 Jan 05:46)
**Left: 6, 11, and the switch itself.** Nine of twelve are closed. Every line has a ticket in docs/TICKETS.md (section "design 12-31").

| # | What | State | What closes it |
|---|---|---|---|
| 1 | ~~The BOM's top row is cut at the panel's narrowest~~ | closed (psui): on two lines where it doesn't fit, as live | |
| 2 | ~~Edit appearance: changing only the transparency stores the theme's part colour~~ | closed: 4a95698ff7 on main | |
| 3 | ~~qa's two lines: Mass properties' Face tab, a hidden part's tooltip~~ | closed: cf6a2863 on main | |
| 4 | ~~The old colour table~~ (NEW-DEFAULT-OLD-COLOURS) | closed: ec85344eb4 on main | |
| 5 | ~~Looks typed into the code~~ (NEW-DEFAULT-STYLE-GUARD-EMPTY) | closed: ec85344eb4, the style guard's list is empty | |
| 6 | **Every UI test with New as the default** (NEW-DEFAULT-UI-TESTS) | the crates before Part Studio: 1228 pass, its 3 failures mended on main. Part Studio: 1381 pass, 269 fail: all sorted and mended, on main since 03:29 (673c1110b1) | **Part Studio with New on (1 Jan, spark): 1,673 passed, 1 failed; drawing and assembly still to run. The run: all UI tests with New on, both parts, on spark, no failure without a reason. By design.** The run is base43 on spark (main + design-states + design-asmlooks), waiting for its turn; before the switch design-states with design-asmlooks has to land (after design-chain) |
| 7 | ~~New no slower than Classic~~ | closed: measured (NEW-DEFAULT-SPEED) | |
| 8 | ~~Whole windows at 100 %, 125 % and 1280 x 720~~ | closed: pictures read | |
| 9 | ~~Compare's result, print and the file previews~~ | closed: dce96f44c1; five changed scenes read in light and dark with green c1c0d2260b | |
| 10 | ~~The hole callout and a drawing's two panels side by side~~ | closed (psui) | |
| 11 | **qa's whole-app check in New, parts A to I** (NEW-DEFAULT-WHOLE-APP-CHECK) | A: 674 of 2,293 recordings played, no open New fault of design's; F is queued after 0.4.126; the others wait for the player's fix, because without it a take can miss a line in New only | **the commit: agent/skasm-rest, by skasm** (the take player, SKETCH-FIRST-LINE-WAKES-EDGE-NEW-LOOK). **Then the run: parts A to I, by qa**; a fault only New has goes to design, psui (picks, panels) or skasm (sketch) the same hour |
| 12 | **The switch** (NEW-DEFAULT-SWITCH) | ready: one constant, never compiled on today's main; the release note is drafted (lead-scratch/notes/new-default.draft.md) | 6 and 11 closed, then the lead's word. **The commit: agent/design-switch-new, made on the newest main by one/swnew.py, by design** (type check and the Theming tests before it lands) |

**Line 6, which tests stay in Classic only** (counted by one/lookcount.py on design-longlists with the assembly files; "follows" = runs in the look that is the default, so in Classic today and in New
after the switch; the last full run with New on had those green for every crate before Part Studio, 1228):

| Crate | follows | both looks | New only | Classic only, for its own sizes or colours |
|---|---|---|---|---|
| assembly-ui | 340 | 34 | 17 | 3: assembly_rows_fill_24_of_their_26_px, hidden_mate_rows_are_grey and instance_rows_fixed_plain_hidden_and_suppressed_faded (these two only for their last lines, the rule itself runs in both) |
| drawing-ui | 306 | 6 | 18 | 3: export_drawing_rows_as_live, custom_table_dialog_rows_as_live, the_sheets_panels_rows_fill_as_lives |
| start-ui | 34 | 4 | 7 | 2: rows_light_and_select_in_lives_blues, a_dragged_row_fades_to_lives_light_blue |
| variable-studio-ui | 17 | 6 | 5 | 0 |
| feature-studio-ui | 33 | 1 | 7 | 0 |
| history-ui | 20 | 3 | 7 | 0 |
| release-ui | 17 | 0 | 5 | 0 |
| preferences-ui | 20 | 0 | 3 | 0 |
| app, app-core | 268 | 0 | 21 | 1: in_classic_the_button_on_the_views_edge... (New has no such button; it would have checked nothing after the switch, mended in f4394a2775) |
| scene | 804 | 5 | 0 | 6: live's line colours and widths, the vivid disc, the preview blue, classic_is_as_it_was, the edge and face highlights' widths and shades, the curved outline |
| ui | 73 | 0 | 0 | 12: classic_tests.rs, Classic's own controls |
| part-studio-ui | every other test (design-pins) | see 0c | see 0c | 4: the_properties_modal_has_lives_size, and classic_menu_tests.rs' three comparisons with the library's drawing. That a long list scrolls to its last row, which a click takes, had no test in New: c22b69c1d6 on agent/design-newtoo, in both looks (runs at the end of design-oth) |

What those tests check beside sizes and colours has a test of its own in New (0c, "New beside"). "New too" commits: assembly (waits for asb), drawing 8cbd3559e8, variable 98d36e5f39, Part Studio b428a95b15, start 0e920edc9f, app f4394a2775, scene 30b27afd90 (sketch line states, the drawn shape, the point disc, what a highlight lights, a picked region: each in both looks, each with a fault in asb; not run yet);
none needed in Feature Studio, history, release and preferences. Lines 11 and 12 need nothing more from me: 11 is qa's run, 12 is made by one/swnew.py.

Doesn't block: the panels' widths by hand (VARIABLE-STUDIO-PANEL-RESIZE and its neighbours, psui) are in both looks.
The step list (/root/lead-scratch/design/step5-list.md) was read line by line against main on 31 Dec: 1 to 9, 8a to 8d and 15 are done, with commits.

## 0d. New-look screens read against the rulings of 12-28 to 12-30 (1 Jan; done once, every screen on main)
Read for: text inset 8, label to control 12 or more, switches at the row's end, nothing rounder than 8, no divider touching a card, whole-row hover where the text takes the click,
icon buttons with room, a drawn 2 px gap without a dead one, no typed-in colours or sizes. Each file was read by scans judged by hand; those marked * also in pictures at 200 %, light and dark.
One finding across all: **a greyed control still lit up under the pointer** (cure: agent/design-stilldark). "greyed" below marks the screens that had it; everything else is "checked".
- **app**: checked: about, agent_setup, doc_dialogs, doc_panels, files, help_menu, import_dialog*, material_library_view, ref_manager, shortcuts_page, system_check, tab_manager*, tab_thumbs, updates, workspace, workspace_protection.
- **app-core**: checked: color_mixer, config_box, config_visibility, custom_tables*, date_time_field, file_tab_view, graphics_prefs_dialog, history_filter_panel, input_dialog, isolate_ui, named_views_dialog, notifications,
  os_menu, os_select, os_ui, print_setup*, properties_dialog, quit, reference_panel, repair_mode, shortcut_sheet, toolbar_customize, var_complete, version_bar, version_picker, view_cube.
  ui: greyed (toolbar Undo, Redo). section_dialog: greyed, and its plane popup's box and signs were Classic's.
- **start-ui**: start_search checked; start_window: greyed (Properties' Undo, Redo).
- **preferences-ui**: checked: drawing_prefs, material_libraries, material_prefs, mouse_prefs, preferences_window, prefs_export_rules, prefs_general, theming, units_prefs. Their tick boxes become switches with agent/design-prefswitch.
- **history-ui**: checked: compare_mode*, history_panel, merge_dialog, version_properties. **variable-studio-ui**: checked: variable_config*, variable_import, variable_insert, variable_studio.
- **release-ui**: checked: company_settings, custom_props*, numbering_prefs, release_add_source, release_prefs, release_workflow, revision_template, revision_tools; release_dialog: greyed (Generate buttons).
- **feature-studio-ui**: checked: fs_import, fs_notices, fs_search; feature_studio: greyed (Undo in a narrow bar).
- **assembly-ui**: checked: behaviors, bom, flyout, interference, mass, mate_dialog, measure_panel, panels, positions, props, reflection, search, standard, view; config: greyed (Configure assembly features).
- **drawing-ui**: checked: every drawing_*.rs, among them View properties*, Where used*, the dimension's field*, cell panel, note popups; greyed: toolbar (single tools, groups, Update), callout's properties, hole table's* and broken-out section's Accept, a note's B and I with a SHX font.
- **part-studio-ui**: checked: feature_dialog, analysis_tools, appearance*, behaviors, config_panel, create_selection, custom_tables*, default_tolerances*, draft_tool, export, flat_export, flatten_tool, in_context, input_propagation,
  material_panel, menus, reflection, sheet_metal_panel, thickness, tolerance_editor, view_tools, where_used; greyed: sketch (Undo, Redo), mod (new folder, pause), select_item (Accept).
- **Looked at in light and dark on 1 Jan**: Display states, Insert > Standard content, explode steps, Measure, the sheet metal dialogs, Cut list, About, System check, the shortcut sheet, Customize toolbar, the note editor, datum target, weld,
  surface finish, the revision table's properties, Create drawing's filters, a table's cell sizes, the colour mixer, merge dialog, release workflow charts, Change to version, Named views, advanced search and its help,
  Drawing and Sheet properties, BOM panel, an instance's configuration menu, Named positions, cut list properties, a note's inserted property, visibility conditions, Import, notifications, the history filter's dates, the Reference manager (its "?" and icon line stood out of line). Every fault found is cured on agent/design-lookfaults2.
  Update card and What's new looked at in both themes: three faults cured on lookfaults2 (b04bb92787: Close stood outside the dialog, raw "##" in the notes, no ground on the second button in dark), not yet run. The standard content tab, its part number and its dialog: no fault. Nothing is left without a picture.
- Whole windows also at 100 and 125 %, 1280x720. psui's ten unlanded branches: read, four findings in Custom standard content, told psui 1 Jan 02:47.

## 0c. Tests whose expectation changed in New (Classic's is as before unless it says so)
Not proven until its run is green and its faults are red; "fault" names the BRK switch that must redden it.

| Test | Old expectation | In New | Why | Fault |
|---|---|---|---|---|
| Part Studio matrix: edge_line_rest, edge_spline_rest | dark line px | a px within 1.5 at least 40 below the shading on both sides | New's edges aren't black | edge |
| silhouette_rest | 24 darker than the target colour | 12 darker than both neighbours | the same | edge |
| silhouette_hovered | not without #ffc685 | the same colour shows (both looks) | stricter | hover |
| edge, silhouette and midpoint, selected and selected + hovered | no px near the hover's orange | none within 3 of it | New's soft side passes near that orange | select, hoverwins |
| a part in a field, list matrix, connector infers: the part's band | #ffc04c | the theme's selection | New's own | band |
| dimension line, hovered and selected | soft gold, none full | at least 8 px of full gold | New's line is solid | dimlit |
| field_hovered, edge_arc and spline | 97 % alike with a hover outside the dialog | alike but for the field's own ring | New rings the field | fieldhover |
| a_hovered_triad_arrow | each outline px | 70 % of them | New's outline is smoothed | triad, rim |
| the_line_end_dot "point" | solid | the hover disc over the preview's colour | New's disc is see-through | nodot, dotover |
| sk_a_construction_circle_is_dashed | 3 x 3 px bare in a gap | without the corners | round dash ends | dash |
| ps-ctop | white e0 | d8 | New's light is softer | marks |
| variables_made... | click at .6 | at .85, both looks | New's card covered the place | - |
| delete_parts_preview "1" | 40 from the top's colour | front face about a quarter opaque (both looks; live dp59) | the old one held by luck | ghost |
| Assembly matrix: rings, discs, bands | Classic's colours, 16 or 30 apart | the theme's colours, 8 or 12 apart | New's are its own | ring, ringhover, hollow |
| mc_hovered, mate_connector_hovered, a_mate_previews | #ffc20e, #f0f090, tan | the theme's hover | the same | hover, owner |
| edge_band_over_triad | #ffa033 near | each line px within 24 of the selected edge | the same | under |
| silhouette | fewer than 60 blue px | no line there; no Z axis | New's lines aren't blue | triad |
| face_picked_in_a_mate_field | #bf9f2f at the centre | 1,500 px of the picked fill beside it | the connector's disc covers the centre | picks |
| a_part_inside_a_subassembly... | outline #ffc20e | the theme's hover | the same | outline |
| an_explode_drag... | hollow arrow (117,152,200) | the hovered handle's middle, more than the dragged one's | New's rims hold that blue | hollow |
| a_selected_instances_hovered_face... | #ffc368, #f3b648 | the theme's hover; the fill moved to the selected colour | the same | hover, select |
| a_max_or_min_tolerance... | 7 and 35 px | the word between button and units | sizes are Classic's | word |
| the_focused_cells_column_header... | the state only | also the one header drawn in the theme's colour (both looks) | stricter | head |

New beside tests that stay Classic's (their sizes and blues): `a_rows_states_can_be_told_apart` (theme), `a_rows_fill_says_hovered_selected_or_dragged` (start),
`assembly_rows_fill_when_hovered_and_when_selected`, `a_sheets_row_says_open_hovered_or_selected` (drawing). Run in both looks without a change: a_notes_custom_colours...,
custom_colors_are_kept...
The Part Studio rules for edges and the triad compare with what is beside them, not with a theme colour: a shaded edge has none of its own.

## 1. Landed 29 and 30 Dec
3f02304313, b4eec71682 (scratch-file guard), 41888bdf3b, 7e1e1bc5, e6a67c8e, 78719eb8, 542eb0bd16; the third change too.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.
- Three Classic takes hit the script's own time limit on main too: tc114-helix-help, rel-obsolete, sketch-used-box-select-crossing.

## 6. The next branch: agent/design-lit-2 (worktree design-next), HEAD of the branch, on design-third-2, lands after the third change as its own change
- What takes a click lights up as a whole in New (`answering`, `answering_with`, `check_button`, `swatch_button`, `pane_toggle`, `underlined_words` in
  crates/ui); the size tests' ruler refuses a clickable row or word that doesn't (`note_unlit`; `standing` = what is chosen already). Classic unchanged.
- When it lands tell look (79032dce): look then lights its own rows and links with `fold_title`, `word_button`, `link_words`.
- IMPORT-DIALOG-CHECKBOXES-HIGH: check boxes centred on their first line (`check_lines`), every dialog with such rows; tick when landed.
- From reading compare, hole callout, print and PDF: compare's names, fields and lit rows on the list's lines (`compare_side`, `lined_row`), the PDF
  list's page frame rounded (`viewer_page`). Look at them once in New on this branch's app (pics38 shows the state before).
- Click targets under 20 px (lead's ruling 21:09, points 1-6): done in dd403ecdc3, New only: a reference's whole row ticks it (Reference manager, rows
  48 high), split arrows 20 wide (split tools 2 px wider), thin scroll bar in Sheet metal and Standard content, the red error sign 20 px; `quiet_arrow`,
  `quiet_sign`, `picture_row` in crates/ui. The size test refuses a drawn click target under 20 px, exceptions by name (`MAY_BE_TINY` in ruler.rs).
- Pictures: 2945982 also builds nib/noshape-lit now; then queue pics37.sh (mk37.py, nib/shots37: lit-*, tiny-*, std-x, std-low).
- Mac clippy of its 12 crates is clean. Tests on ymini2, one ticket at a time: m2t.sh (nine small crates, then part-studio-ui, drawing-ui + assembly-ui, the app). Spark 2945982 (lit36.sh, ~/tmp/design/lit36.out). Every row the tests name gets fixed, no exceptions.
- Also in it (lead 23:19): a failed export says why in our words (export_store.rs `reason` and `cause`, nine languages, test in export_feel_tests.rs). Release notes: /root/design-scratch/one/notes-lit.txt.
- Pictures from now on fill the 3840 screen: wide.py (called by pic2.sh and pics46.sh) sets the window to 1920.

- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot --status` shows the queue; any other option (`--help`) takes a place in it as a job.

## To tell the lead with the next report
- Some translations differ between tables as they do in Onshape itself (zh-TW Boolean, de Revolute, ja Pierce); left alone.

## To prove, then tick in docs/TICKETS.md
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Later
- Classic stays for whoever picked it, until the user or the lead says otherwise. Only then: the Classic branches go by script, per crate, with New compared pixel for pixel; `[bridge-hex]` goes with them.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.

## 30 Dec 03:12, section 6 now
- The size test has a rule for icon buttons with square corners (`measure_square`), not compiled yet. src-a on spark is 3ce99dca1c (a compile error in drawing_export.rs fixed 03:42);
  the Mac checks every crate, then runs the small ones' tests (lit-check.log, lit-crates.log).
- Also in it: the sample revision list's banner, an export rule's message in red, export errors' texts with tests in every language (export_store.rs),
  printing and the themes folder (Preferences > Theming; look told) say why in our words, the Theming page's texts in every language,
  the test nothing_beside_an_open_dialog_answers_the_pointer (fails: ticket, check v0.4.122, tell the lead at once if a click gets through too).
- ymini2: 15 crates type-checked, ui 79 and ui-test-support 19 tests green (02:51, before the last three commits). Now seven small crates
  (../lit-crates.log), then part-studio-ui new_look_tests, drawing-ui + assembly-ui, the app, dialogs_feel_tests ap-own-*, the mixer.
- Its "WIP design:" commits need proper messages before landing; drop the commits it shares with the third change when rebasing.
- Theme export: there is none anywhere in the app. DRAWING-DIALOGS-ENGLISH (P2) filed: about 800 drawing texts have no translation.
- /root/design-scratch cleaned (list: one/clean-1230.sh); kept one/ico, scripts and notes; 31 Dec: 19 more picture sets gone, 363 MB left.
