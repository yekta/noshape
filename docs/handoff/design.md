# design: current state (2026-12-28 11:00 UTC)

Older sections: `git log -p -- docs/handoff/design.md`. Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt,
docs/DESIGN.md, docs/DECISIONS.md. Scripts and logs: /root/design-scratch.

## Next, in this order
1. **Part 1 of the Classic comparison** (`cr3b.log`, `CRB-DONE`; spark ticket 2508587): read every line with
   `timeout 100 ssh spark python3 -I - 1 < earlyk.py`, look at crops with `cmpk.py`. A real change: fix it in design-next, `restack.sh 16`.
2. **Land the four pieces together** at once when each difference is explained: `bash landprep.sh`, then unit design-land0 (chkland.sh in
   worktree design-next, `NOSHAPE_LAND_QUEUE_HOST=vibe2`). Tell look the final sha. No need to ask the lead.
3. Land agent/design-switch, then agent/design-even: each rebased, compiled, tested, Classic unchanged, alone.
4. Pictures into /root/lead-scratch/design/next-15/ (whole windows, light and dark, each checked at 200 %), at most 8 to the lead with full paths.
5. All app crates' tests with New as the starting look (`evnew2.sh`, as a slot ticket); timing New against Classic (`aud.log`, `AUD-END`).

## Branches (base main `eb18df7234`; merge with main clean at 09:50)
- **agent/design-p1**, worktree design-next, tip `9a5cb73ab2`: the four pieces (shared parts; drawings; Part Studio, assembly, Variable
  Studio; the rest). Its dark-colour fix (Isolate's slider ring, the name on a dragged instance) isn't compiled yet: the land check does it.
- **agent/design-switch**, worktree design-switch, tip `4d8c02a034`: one commit.
- **agent/design-even**, worktree design-even: 16 commits on the switch (step 5's points 1, 3-5, 7, 8a-8d, the drawing dialogs' switches, the
  pickers' search fields). Not compiled since its rebase; spark builds its app in the picture ticket.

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

## NEW-LOOK-REPAIR-MENU-LIT (P3, qa): coded on design-even, not compiled
- Not only repair mode: in New, Part Studio's right-click menus in the 3D view open with their first row lit (seen in a new document and on the
  origin; the flat view and sheet metal menus go the same way). They opened exactly at the pointer, and New's first row reacts up to the menu's edge.
- Now 2 px below the pointer in New (`os_menu::at_pointer`, used by `os_menu::open` and `render_context_menu`); Classic stays. The assembly's own
  graphics menu had the 2 px already.
- To do: a test in the New look (list_feel_tests.rs `graphics_menu`: no row highlighted), then play it again:
  `cd /root/design-scratch/clk; bash one.sh 184 light wo` (also `wa`, and `wb` = repair mode; `--app` in one.sh must be the new app); tick the ticket.
- The app for the pictures (ringev) was copied from design-even at 10:11, before this commit: copy the tree again before ticket 1866887 starts.

## Running or waiting (background, logs in /root/design-scratch)
- `design-red25` (ymini2, parked by the lead): clippy of pieces 3, 2, 1, then design-even's tests.
- `design-evv` (vibe2, evv.log, `EVVU-DONE`): the pickers' size test. Known open: a 62 x 30 box rounded 6 in Rotation angle (the message now says
  line or fill), the web address field.
- `design-back` (spark ticket 1866887): builds design-even's app (`~/tmp/design/ringev`), then scenes nx40-01..04; `design-nx6`, `design-nx9`
  after it (nx31-01..05, nx32-01..04) with the same app. `design-gal2`: gallery. `design-evgo`: timing, ticket 3360832.
- No build or copy into design-next on spark until part 1 is through.

## For others
- Insert shows a configuration's number but can't take a typed one, and a text input not at all (assembly_behaviors.rs `render_insert_config`);
  Change configuration can. Behaviour, not design's.
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3). look: the magenta line at analysis_tools.rs:1720, Preferences' Tab focus.
