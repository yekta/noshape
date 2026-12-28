# design: current state (2026-12-28 10:52 UTC)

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
