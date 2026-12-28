# design: current state (2026-12-28 10:52 UTC)

## FIRST (12:10 UTC 28 Dec): the four pieces, on main by about 15:00 for 0.4.121
- da51f729ae was turned back at 12:05: it conflicts with psui's 20e51e6b in crates/part-studio-ui/src/part_studio/mod.rs.
- Worktree design-next stands IN THE MIDDLE of `git rebase --onto 20e51e6b`: pieces 1 and 2 applied, piece 3 (03c9c654d0) stopped with one
  conflict in mod.rs near line 7804 (the feature row); piece 4 (da51f729ae) follows. Old tip = tag design-pieces-da51.
- Solve it: keep psui's `let plane_feature = f.type_id == "cPlane";` (is_tag is gone) and our moved `fold` block; the comment "the icon's ink
  starts at x 46" stands once, under the row. Before that see whether psui changed the old fold block further down (git show 20e51e6b:… against
  43edde6b38:…), and put any change into ours. Keep psui's behaviour, our look.
- Then `git add`, `git rebase --continue`, range-diff against design-pieces-da51, chk.sh, a compile and part-studio-ui's tests, and land.sh
  (LAND_BIG_DELETE=1, through chkland.sh) as soon as 20e51e6b is on main. Afterwards put design-even (20 commits on da51f729ae) onto the new tip.
- Run 28 (ymini2) was started from design-next at da51f729ae.
- The picker faults named as open below are closed.

## 12:00 UTC 28 Dec: state after run 27 and the first pictures
- Pieces da51f729ae QUEUED 11:44 (#3 at 11:48); unit design-land0 still does its cargo check on vibe2 (waits for the build slot).
- Run 27: theme, app sizes, assembly, ui/app-core/gallery, clippy green. Red: 3 size tests (drawing, Part Studio menu dialogs, Part Studio panels).
- Fixed in 23d4840acd (agent/design-even): Appearance (32 px fields with the name inside, colour sample, + button), Named views, tool search,
  graphics preferences (input_box without own height is now 32/r8), Visibility conditions' alert 48, Regeneration times' lines, Mass properties scrolls,
  datum's Area size switch 1 px; test: Draft opened with toggle_analysis_tool, Hole table left out (needs a part with a hole: still to be covered).
- design-even REBASED onto da51f729ae: 20 commits, first (97aed14c87) = the design-switch commit; tag design-even-before-rebase = old one.
  design-switch's own worktree is still on the old 4d8c02a034: reset it to 97aed14c87 before landing.
- Run 28 = unit design-red28 (ymini2, red28.log, RED28-DONE), waiter bdhinn9wv; patch even28.tmp.patch, script red28-host.tmp.sh in design-next; deletes its own old target first (7.7 GB).
  THEMES.md from run 27 is committed.
- Pictures: spark ringev built (APP-OK 11:48); nx40-01 done and fetched to /root/design-scratch/nx40; 02-04 running. Fetch: rsync line as in nx6.sh with nx40-*/ .
  Tools: pair2.py <folder> scene/NN out.png [x0,y0,x1,y1]. Nothing in next-15 yet.
### Faults seen in nx40-01 (all in drawings, new look), NOT fixed
1. Measure button's card and its shade (corner_shade, drawing_view.rs:3042; render_measure_button, drawing_keys.rs:348) sit behind an open right panel
   (Drawing properties, Inspection table, Styles, MBD): shadow shows at the panel's lower right corner. Move both left as render_panel_strip does (PANEL_W).
2. Detail view: View scale's and Profile style's dropdowns end about 3 px further right than Profile created and View label; View label's text stands too high;
   the two switches' names begin about 2 px left of the other names and the switches end about 2 px further right.
3. Aligned section view: the flip button beside Viewing plane location has square corners; its field is 1 px narrower than the two others.
4. Hole table: Location precision's value is cut off ("0.123 (Dra"), its text begins closer to the edge than the others.
5. Datum: hardly any room between the Area size line and Targets. 6. Sheet properties dark: the selected scale's text is dark on blue; compare with other fields.
Good: Drawing properties (but for 1), BOM table properties, Table, Export. Explode: the outline's open corners stay until look's closed outline is on main; retake then.
Why the size tests missed 2-4: the drawing's test opens tools with nothing picked; add these dialogs filled in.

Older sections: `git log -p -- docs/handoff/design.md`. Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt,
docs/DESIGN.md, docs/DECISIONS.md. Scripts and logs: /root/design-scratch.

## Next, in this order
1. **Part 1 of the Classic comparison** (`cr3b.log`, `CRB-DONE`; spark ticket 2508587): read every line with
   `timeout 100 ssh spark python3 -I - 1 < earlyk.py`, look at crops with `cmpk.py`. A real change: fix it in design-next, `restack.sh 17`.
2. **Land the four pieces together** at once when each difference is explained: `bash landprep.sh`, then unit design-land0 (chkland.sh in
   worktree design-next, `NOSHAPE_LAND_QUEUE_HOST=vibe2`). Tell look the final sha. No need to ask the lead.
3. Land agent/design-switch, then agent/design-even: each rebased, compiled, tested, Classic unchanged, alone.
4. Pictures into /root/lead-scratch/design/next-15/ (whole windows, light and dark, each checked at 200 %), at most 8 to the lead with full paths.
5. All app crates' tests with New as the starting look (`evnew2.sh`, as a slot ticket); timing New against Classic (`aud.log`, `AUD-END`).

## Branches (base main `eb18df7234`; merge with main clean at 09:50)
- **agent/design-p1**, worktree design-next, tip `9a5cb73ab2`: the four pieces (shared parts; drawings; Part Studio, assembly, Variable
  Studio; the rest). Its dark-colour fix (Isolate's slider ring, the name on a dragged instance) isn't compiled yet: the land check does it.
- **agent/design-switch**, worktree design-switch, tip `4d8c02a034`: one commit.
- **agent/design-even**, worktree design-even: 17 commits on the switch, tip `94741c9739` (step 5's points 1, 3-5, 7, 8a-8d, the drawing dialogs' switches, the
  pickers' search fields). Being compiled and tested by design-red27.

## Classic comparison (nothing may differ)
- **Parts 2 to 6 read completely, every difference explained.** Expected: the clock's minute, blinking carets, branch name on the cream chip
  (CLASSIC-BRANCH-NAME-CREAM), Release name's border (RELEASE-NAME-BORDER-CLASSIC), Tab leaves Description, random IDs in a configuration's
  settings. In dark, Isolate's slider ring and the dragged instance's name still show (fixed after that app was built).
- **The 3D scenes are timing, proven** (three plays in each app, `crecmp.py`, 10:27): ver-merge-compare-base differs from itself in the old app by up to
  81,000 pixels; ver-linked-selective-update is the same in both apps in two of three plays, and the new app's own first dark play differs from
  its others; r-context has no difference; docs-create-document, compare-no-differences and other-workspace-compare switch between the same
  few pictures in both apps.

## Clicks that seemed lost in New (qa, 10:33): the player, not the app
- asm-standard-content-edit-instance s4: the player clicks live's fixed pixel (1560, 960), which is on the tab bar in New.
- fc478-front-cut-g s40: both corners snap to the axis (live's first was 8 px off it and didn't); the rectangle has no width. qa has been told.

## NEW-LOOK-REPAIR-MENU-LIT (P3, qa): fixed on design-even with a test
- In New, Part Studio's right-click menus in the 3D view opened exactly at the pointer with their first row lit, not only in repair mode. Now 2 px
  below it (`os_menu::at_pointer`); Classic stays. Test: `in_the_new_look_the_graphics_menu_opens_with_no_row_lit` (in red27).
- To do when `ringev` exists: play it again, `cd /root/design-scratch/clk; bash one.sh 184 light wo` (also `wa`, `wb`; `--app` in one.sh = the new
  app); then tick the ticket. The tree on spark has the fix (copied 10:50, before the picture ticket's build).

## Run 25 (ymini2, done 10:36)
- Clippy of pieces 3, 2 and 1 and of design-even: green. design-even's tests had five faults, all fixed in `94741c9739` (not proven until red27):
  a renamed feature's text 5 px in (now 12), Mass properties cut off at 900 x 560 (now scrolls, assembly_mass.rs), Measure's switch 1 px too far
  out in a drawing (drawing_keys.rs), a one-line note 44 px high in Move to document (`note_box`, now 40), docs/THEMES.md old (below).

## Running or waiting (background, logs in /root/design-scratch)
- `design-red27` (ymini2, red27.log, `RED27-DONE`): writes docs/THEMES.md on the host (copy it back from ~/noshape-host/agents/design-next/src/docs
  into design-even and commit), the five faults' tests, clippy of design-even.
- `design-evv` (vibe2, evv.log, `EVVU-DONE`): the pickers' size test. Known open: a 62 x 30 box rounded 6 in Rotation angle (the message now says
  line or fill), the web address field.
- `design-back` (spark ticket 1866887): builds design-even's app (`~/tmp/design/ringev`), then scenes nx40-01..04; `design-nx6`, `design-nx9`
  after it (nx31-01..05, nx32-01..04) with the same app. `design-gal2`: gallery. `design-evgo`: timing, ticket 3360832.
- No build or copy into design-next on spark until part 1 is through.

## For others
- Insert shows a configuration's number but can't take a typed one, and a text input not at all (assembly_behaviors.rs `render_insert_config`);
  Change configuration can. Behaviour, not design's.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3). look: the magenta line at analysis_tools.rs:1720, Preferences' Tab focus.
