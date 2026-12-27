# design: current state (2026-12-27 13:57 UTC)

Rewritten 12-27; the history is in git (this file at `8d0499ae99`). Briefs: `/root/lead-scratch/design/prompt-common.txt`, `prompt-design.txt`; the plan is docs/DESIGN.md.
I own `crates/theme`, `crates/ui`, `crates/gallery`, the guard, app-core's widgets, the screens' migration. look owns icons, view cube, the 3D view's look, empty pages, `preferences-ui` (I have it for the typed-in values), `ui/src/page.rs`, analysis panels, section, Isolate, title bar.

## Since 13:52 (read first)

- **Text room, every field**: `56a51bebf5` in `design-typed`, on top of the Insert commits. The kit's one-line field is
  always a row (vendor/gpui-component input.rs), so no look helper can leave its text 0 px. ui's
  `a_field_has_room_for_its_text_in_every_look` checks nine helpers, three heights, four themes. The feature `text-room`
  of gpui-base, turned on by ui-test-support, fails any UI test that draws a field with under 4 px for its text.
  Not proven yet: unit `design-ty9` on ymini2 (log `ty9.log`): WITHOUT-FIX-FAILS, UI-OK, CLIPPY-OK, then every UI crate's
  own tests. Lands as a commit of its own after the Insert commits.
- **Insert commits**: 612f0a23db wasn't on main at the last fetch; a waiter watches.
- **next-13 pictures**: the 13:39 set `nx13/` isn't usable whole: t-linestyle light shows two windows, the datum, sheet
  and drawing properties panels are missing in one theme or both, r-hole/01 has no dialog. All 18 scenes play again on
  displays :590/:591 (unit `design-nx6`, log `nx6.log`, folder `nx13b/cut-{light,dark}/<scene>/NN.png`).
  Looked right so far: q-chooser/06, r-asm/01.
- **Found in them, fixed in design-next `0e34bc8538`** (not in the played app `ringnx`, not built): Select other had 1 px
  over and under its rows and 4 beside; its empty list was cut off; the empty Targets box's text stood at 7, now 12.
  So Select other needs a new app (spark builds not before 15:00) before its picture goes to the lead.
- **To look at**: picks have two designs: Extrude's chip fills the box (text at 10), Adjust linestyle's is a 20 px chip
  inside it (text at 13). One component, text at 12.

## In flight

- **The cut for 17:00**: worktree `design-typed` (detached), tip **`948c13cc89`** = my 31 commits on psui's three (`df1683957e`) on `f253370f68`. In vibe2's check since 12:53, with psui's, skasm's and core's. All my own checks are green. Don't add to it unless the check fails; then the fix comes before all else, back in the queue by 14:00 (tag of the stack before the rebases: `design-cut-before-main3`).
- **psui's screens are looked at** (New and Classic, light and dark; pictures in `/root/design-scratch/pn/cut1/`). Classic
  differs from v0.4.118 only where psui meant it (values tooltip; nothing lit behind a right-click menu, `d4944241cb`);
  the rest also differs between two runs of the same app. Three faults of the new look, reported 13:20, fixed in
  **`0b2f5f463d`** (on `948c13cc`, worktree design-typed, not queued; the same in design-next as `d80ed3eab0`): Insert's
  search field showed no text (the kit's `Input::h` keeps the height to itself, so `input_box` makes a column: use
  `os_ui::input_h`), touching dropdowns in Change configuration, "Size" against its dropdown in Insert.
  - **Insert fix**: on the release branch (`9a3f2d5a75`). For main: `948c13cc` is inside the lead's stack `612f0a23db` (in check,
    ~14:20). Once `git merge-base --is-ancestor 612f0a23db origin/main` holds: rebase design-typed (HEAD **`067772e109`**) and
    queue only the three Insert commits after `948c13cc` (`0b2f5f463d`, `e3852209e2`, `067772e109`; one squashed commit is
    cleaner) with land.sh. In design-next: `d80ed3eab0`, `7684e67469`.
  - Proof: `/root/lead-scratch/design/insert-typed-{light,dark}.png`; the test fails without the fix (text 0 px wide).
    Not yet seen in a picture: the gap between Change configuration's dropdowns (scene pn-linked, app `ringnx`).
  - nx2's pictures may show a wrong app (display :490 shared 13:40-13:42): check, replay. Own scenes: `pn-do5.sh` (:590).
  - `pn/chain.py <tree>` lists every kit input passed through a look helper: no other field has the fault.
  - Values tooltip in the new look looked at: right; for the next cut: name 4 px in, rows 11, value lines end 5 px from the edge.
  - Picture of typed text with the fix (app `ringnx`): `pn/pn-typed1/cut-{light,dark}/pn-insert-typed/08.png`.
  - Asked the lead: may the "couldn't be computed" row wrap onto a second line (a commit of its own, after the release)?
  - Interference's red and yellow notes: no scene can reach them (needs a part whose shape is lost); needs a scratch build.
    By code: "... and ...: couldn't be computed" is one cut-off line in the dialog, its tooltip only the reason.
  - After the fix is in: one picture of Insert with text typed into it, light and dark, to the lead.
- **The next cut**: branch `agent/design-typed`, worktree `design-next`, tip `4955cc8f3f` (~111 commits). Clippy on spark is clean over 16 crates; tests not run (`design-ty5` waits on ymini: `ty5.log`). Guard count 207, nearly all in look's and reserved files. All of `review-1227.md`'s 13 points are written except 11 (look's).
- **design-next's app is built** (`ringnx`, 13:31, tip `d80ed3eab0`) and `nx13/` is played and fetched (13:39): look through it at
  200 % for `next-13/`. `nx2/` follows. ty5 (design-next's clippy and tests) waits on ymini again.

## Next, in this order

0. After the compaction: the `next-13` pictures (`nx13/` is played and fetched, app `ringnx`; look at 200 %, copy whole windows to
   `/root/lead-scratch/design/next-13/`, one line per picture to the lead); the Insert commits for main (above); Interference's
   notes in a picture (a scratch build that sets a failed pair; spark builds only when the lead allows); the 0 px fault in
   other fields: `pn/chain.py` found none by code, still to see in pictures: tab search, Search tools, Documents, Select other,
   Insert in drawings.

1. The cut's result; when landed: tag, remove landed copies on the hosts, tell look that `pane_switch` and `take_out` are on main.
2. psui's screens (above).
3. `next-13` for the lead: whole windows as `/root/lead-scratch/design/next-13/<screen>-{light,dark}.png`, one line per picture. Seen and right at `bfb7f36402`: r-hole/01, r-asm-pattern/01, r-export/02, feature list count, view-cube-iso/02, r-cons/10, q-section/02, r-vars/02. Still to see: drw-datum-target-panel/03, drw-drawing-properties-panel/02, drw-sheet-properties/04, t-linestyle/04, q-chooser/06, f-select-other/03, r-asm/01, t-bar, the rollback bar in f-explode-bar. Then the nx2 set.
4. Rebase design-next on main: only my own commits (base `82821bdc30`). In `modal_foot`, `one_line`, `page_second`, `modal_frame`/`modal_beside`, `part_head` take look's side (its `ee388f11`).
5. look's `agent/look-fields` sets one `TextBoxLook` for every field and meets design-next in seven files (config_visibility, main.rs, config_ids, input_propagation, release_dialog, pane.rs, variable_config): whoever lands second rebases. Then every typed text starts 12 px from its field's outer edge (`select.left` 11 + 1); exceptions: editors in a table cell, canvas value boxes (7 + 1). Waiting for it: Adjust linestyle's Dashes, Sheet scale.
6. `tymeas.sh` on spark: the list of lines that touch a card, to the lead.
7. The retakes and first looks below, best 4 to 5 as `show-<screen>-{light,dark}.png` to the lead; groups 1 to 3 in one message once clean, then Create Drawing, group 4's dialogs in dark, group 5.
8. Later: step 5 of DESIGN.md (the switch-over), the byte-typed colours in `asm_scene.rs`/`builder.rs` with look, gallery live reload and picture test.

## Still to see in pictures (values changed in the new look, not only named)

- Insert-variables dialog and file flyout's place, dialog backdrop (32 %), text selection, squiggles, line numbers, JSON preview in dark, Properties' Close, date field, history filter, mixer's marks, About, import ticks, toolbar editor, custom colour squares (20), revision's anchor dots, config rule header, customize toolbar's head and foot, default tolerances (tabs, Types button), initials badges.
- Feature Studio, Compare, history graph/chips/badges, merge dialog, Documents page, feature list with a selected row, instance list with an exploded view, Details with labels, all Preferences pages, Add libraries, Edit shortcut, release settings, numbering's drawing, revision template while a column is dragged, version dots.
- Tab manager, Print setup, datum captions, drawing properties' head row, assembly dialogs' column, export, code compare, mate tooltip, drawing dialogs' gaps and pick fields at rest, Zoom to selection beside a dialog, Sheets panel, Reflection and Flatten dropdowns, blue notes, Create selection, Appearance's faces, hovers of filled and bare buttons, caret buttons of the cell and note bars, Mirror strategy.
- Retakes after the scale: ds-hole, d-appearance, asm-circular-pattern-open-escape, asm-explode-add-view, a-show-assembly, ds-fillet, n-asm-menu-update-linked-document, config-variable-input-dialog-fields, drw-insert-view-orientation-left, drw-chooser-sort, d-vs, n-config-panel-more-menu, d-perf, d-notes, d-where, d-tabs, d-mirror-strategy.
- To check in the app: Esc in an added feature's right-click menu closes both lists; the tools menu near the window's right edge; Tab manager's tooltip place; the tolerance card doesn't follow a dragged value box; Properties inside a page.

## Rules that are easy to forget

- Classic stays pixel for pixel; one code path: `noshape_ui::floating()` is the new look, helpers return the element unchanged in Classic. Size helpers come after the element's own `.h(..)`.
- Five item sizes 20/28/32/40/48, corners 4/6/8, never above 8 on an item; popup 12, panel 16; hovers 2 px apart; no line next to a card's edge (it ends 12 px short); a menu stands 4 px from its button.
- A kit Button `.small()`/`.xsmall()` gets no height of its own (`label_size` instead); gpui panics on two `.hover` on one element (`twoh.py`).
- New theme key: `///` doc, `python3 -I addk.py <spec>` from the tree's root, `tt.sh <tree>` (theme's tests, updates classic.txt and docs/THEMES.md). A role needs its row in `crates/theme/src/classic.txt`.
- Leave alone (reserved): release_dialog, version_properties, config_visibility, input_propagation, config_ids, `part_studio/config_panel.rs`, variable_config. hole_callout.rs is psui's.
- Deletes: every path in full, by exact name, scripts that delete written with the Write tool (NO-APPROVAL-PROMPTS). A new folder per run.

## Scripts (/root/design-scratch)

- Before every build: `chk.sh <tree>` (syntax, exports, guard), `roleck.py`, `dups.py`. `cm.sh "<msg>"` lowers the guard's counts and commits design-next; `syncn.sh <old sha> <host>…` brings waiting copies up to date; `hland.sh "<msg>"` lands `h.md` as this file; `probs.py <log>` lists a build's problems.
- `ty5.sh` (design-next's clippy and tests on ymini), `ty6.sh` (design-typed's); `cxp.sh`/`cxt.sh` (apps on spark), `chkland.sh` (land.sh, then a workspace check on vibe2).
- Pictures on spark `~/tmp/design`: `pics2.sh <app> <out> <scene>…` two apps, no slot; `pn-do.sh <cut|old> <new folder>`; `two.py <out> <scale> <light> <dark> x0,y0,x1,y1` crops, light beside dark; `runs.py` measures. v0.4.118's look: `~/keep/qa/apps/main1729fc2c` (differs from the release only in new-look values).
- No other build of mine on spark before 15:00 (lead).
## Classic's contrast shortfalls (listed in crates/theme/src/tests.rs, not to be fixed)

Light: faint text on the four surfaces, control outline, hovered button text, success text on its soft fill, warning fill. Dark:
faint text on the four surfaces, button text in three states, danger text on its soft fill, unshaded 3D edges.

## The token format, as decided

- TOML, tables nested as the types are; keys are the field names with dashes. `extends = "<theme>"` gives only what differs, and
  references see the values the extending theme changed. A theme that extends nothing must have every token.
- A colour is `"#rgb"`, `"#rrggbb"`, `"#rrggbbaa"`, a palette colour (`"gray.200"`, from `[palette]`) or another token
  (`"text.primary"`), with an optional opacity: `"… / 40%"`, `"… / 0.4"`, `"… / opacity.muted"`. A number may name another number.
- A shadow is a list of layers `{ x, y, blur, spread, color }`; a font is a list of families, first match wins.
- All problems of a file are reported at once, unknown keys with the nearest real one.
- To add a token: a field in `tokens.rs` and its value in the themes that extend nothing. look adds `[view3d]` values this way.
- `[icon]` has primary, secondary, accent, success, warning, danger, axis-x, axis-y, axis-z.
- `[bridge]` holds today's 58 `theme::p()` roles and `[bridge-hex]` the typed-in colours by their Classic light value. Both go at
  the switch-over.
- Classic light and dark are exempt from the contrast rule only for the pairs listed in the test.
- `NOSHAPE_THEME=light|dark` (on agent/design-ui) shows the new look; without it the app is Classic.
- `[button]`, `[tool]`, `[row]`, `[keys]`, `[tooltip]` (on agent/design-ui) hold what Classic and the new look draw differently.
