# design: current state (2026-12-29 22:05 UTC)

Orders and rules: /root/lead-scratch/design/prompt-common.txt, prompt-design.txt, step5-list.md; docs/DESIGN.md, docs/DECISIONS.md.
Scripts, logs and notes: /root/design-scratch. Older states: `git log -p -- docs/handoff/design.md`.

## 1. Landed 29 Dec: the 44 px toolbar set, look pick, text inset, Measure over the small buttons (3f02304313), the scratch-file guard (b4eec71682)
- Panels: `cover`, `unless_covered` in crates/ui/src/cover.rs; `hung` in hung.rs. LOOK-PICK-NOT-RECORDED is checked and ticked by qa.
- Guard: git ignores *.tmp.*; land.sh refuses a change with a commit that adds a *.tmp.* file or a new file at the repo's root unless named in LAND_NEW_FILES.
- Never `flex_none` + a negative margin along the main axis in an auto-sized box: taffy makes it empty.

## 2. NO-TINY-ICON-BUTTONS and even sizes: LANDED 07:00 as 41888bdf3b; goes out in 0.4.123 (0.4.122 was cut before it)

## 3. The 0.4.123 stack: LANDED as 7e1e1bc5 and e6a67c8e, tickets ticked, look and qa told

## 4. The second change: LANDED 15:59 as 78719eb8, its six tickets ticked, qa told
- Classic compared pixel by pixel with main: 1,777 pictures, 119 differ, 78 of them only against ours; all 78 looked at, all timing (text cursors, clock,
  unsmoothed 3D lines). No Classic fault, no ticket. Kept on spark until the third change has landed: ~/tmp/one/cls33-keep (only33.txt is the list).
- Three takes hit the script's own 90 s limit, on main too (tc114-helix-help, rel-obsolete, sketch-used-box-select-crossing): last3.sh plays them whole on
  the third change's app, 300 s each; last3q.sh queues it after the pictures; ~/tmp/one/last3.out ("LAST3 exit"). Then look at their last steps.

## 4b. FIRST IN LINE: agent/design-banner (worktree design-noclassic): two landings
- First landing, two commits (eec2dee25c, b4ed3ce762): the export banner (ruling EXPORT-DONE-BANNER, brief
  /root/lead-scratch/relay/export-banner-1229/BRIEF.md) and the loading disc with 6 px room. Spark ticket 3655484 (ban40.sh, ~/tmp/design/ban40.out:
  clippy, app nib/noshape-ban, tests, THEMES.md again). Then pictures pics41.sh (mk41.py) to nib/shots41, looked at in 200 %.
- Second landing, commit 6ac5f7dd20: the list button is the rail's first button in New (brief /root/lead-scratch/relay/list-button-rail-1229/BRIEF.md;
  its icons are approved). Spark ticket 3896031 (lst42.sh, ~/tmp/design/lst42.out, from src-lst); when its app is built queue pics42.sh (mk42.py, nib/shots42) and send
  the lead the pid. May land with the first if both are green. After a rebase onto look's tab strip one type check is enough.
- The floating card it replaces is only on the branch design-listcard-1229.
- Green and pictures good: land at once without asking; then the sha, pictures, one release-note sentence, and /root/design-scratch/one/tiny-list.md
  (click targets under 20 px) to the lead; tell qa that a fast export's replay shows the green banner. Wanted on main by 02:30 UTC.
- look changes crates/ui/src/shell.rs too (the 3D view ends at the tab bar): whoever lands second rebases and checks that dialogs end 12 px above the strip.
- Spark's order by the lead (21:09): look's tab strip, 3655484, 3896031, their pictures, qa's runs, 3690884 (section 5) later, 3082261.

## 5. The third change: agent/design-third (worktree design-even), last commit c6739d9bf8
- Holds HATCH-PREVIEW-DARK, HATCH-COLOR-SQUEEZED, HATCH-UNDER-TAB-BAR, BOM-TABLE-NAME-CUT (Classic too), DXF-LIST-NO-ROOM, TABS-LIST-LOW-WINDOW,
  HISTORY-FILTER-ARROW-TAKES-FOCUS, INSERT-STANDARD-BUTTON-OUT-OF-SIGHT, HISTORY-ROW-MIDDLE-IS-LINK, ASM-IMAGE-SEARCH-TALL (`stiff_field`; look at it in New
  first) and DRW-FILE-PICKER-UNDER-TABS: tick all eleven in docs/TICKETS.md when it has landed. The lead's eight points are in it too.
- Test 3081643: clippy, ops and the app's tests green, four size tests red; fixed (low windows: dialogs' fields scroll) and queued again as 3690884
  (size41.sh, ~/tmp/design/size41.out: CLIPPY-41, SIZE-41). Then pictures 3082261 (pics35.out) and the three takes 2902736 (~/tmp/one/last35.out).
- Re-test green: rebase and land at once. Red: fix, run only that part again.
- Pictures: ~/tmp/design/nib/shots34/{light,dark,de-light}; `python3 meas34.py shots34 -v` in ~/tmp/design/nib; every one looked at in 200 %, Mass,
  Measure and the eight points too; then the folder and one line on anything unsure to the lead, who has them reviewed before the user sees any.
- With the landing's sha the lead wants release-note sentences: draft /root/design-scratch/one/notes-third.txt.
- Queued on spark by the lead's order, after qa's release recordings, each at most 40 minutes (in ~/tmp/design/nib, sources in
  /root/design-scratch/one): 3173471 base39.sh, the app's tests with New as the base (step 5, 13; base39.out, base39.log): two lists for the lead, real
  faults in New and tests that only expect Classic's sizes or colours, change nothing yet. 3173489 pics38.sh, compare, hole callout, print, PDF
  (shots38), then the optimised app. 3173515 aud38.sh, New against Classic by turns, five rounds or more, processor time (step 5, 14; aud38.out).

## 6. The next branch: agent/design-lit (worktree design-next), last commit a4a3922500, lands after the third change as its own change
- What takes a click lights up as a whole in New (`answering`, `answering_with`, `check_button`, `swatch_button`, `pane_toggle`, `underlined_words` in
  crates/ui); the size tests' ruler refuses a clickable row or word that doesn't (`note_unlit`; `standing` = what is chosen already). Classic unchanged.
- When it lands tell look (79032dce): look then lights its own rows and links with `fold_title`, `word_button`, `link_words`.
- IMPORT-DIALOG-CHECKBOXES-HIGH: check boxes centred on their first line (`check_lines`), every dialog with such rows; tick when landed.
- From reading compare, hole callout, print and PDF: compare's names, fields and lit rows on the list's lines (`compare_side`, `lined_row`), the PDF
  list's page frame rounded (`viewer_page`). Look at them once in New on this branch's app (pics38 shows the state before).
- Click targets under 20 px (lead's ruling 21:09, points 1-6): done in a4a3922500, New only: a reference's whole row ticks it (Reference manager, rows
  48 high), split arrows 20 wide (split tools 2 px wider), thin scroll bar in Sheet metal and Standard content, the red error sign 20 px; `quiet_arrow`,
  `quiet_sign`, `picture_row` in crates/ui. The size test refuses a drawn click target under 20 px, exceptions by name (`MAY_BE_TINY` in ruler.rs).
- Pictures: 2945982 also builds nib/noshape-lit now; then queue pics37.sh (mk37.py, nib/shots37: lit-*, tiny-*, std-x, std-low).
- Not compiled yet: Mac clippy m2lit.sh (/tmp/design-m2lit.log), spark 2945982 (lit36.sh, ~/tmp/design/lit36.out). Every row the tests name gets fixed, no exceptions.

- agent/design-noclassic 08bd40622f: never before New is the default.

- On spark `~/bin/slot` has no options: `--help` or `--status` takes a place in the queue as a job.

## To tell the lead with the next report
- Some translations differ between tables as they do in Onshape itself (zh-TW Boolean, de Revolute, ja Pierce); left alone.

## To prove, then tick in docs/TICKETS.md
- IMPORT-CARD-TEXT-AT-EDGE: fixed on design-even.

## Later
- When Classic goes: one script swaps about 1,500 uses of the old colours for roles of equal value, and the Classic branches go, per crate,
  with New compared pixel for pixel.
- Explode's outline: picture again when look's closed outline is on main. Default tolerances' picker, History icon's pixels.

## For others
- psui: INSERT-RESULTS-AS-LIST-DEAD (P2), APPEARANCE-CUSTOM-COLOR-DEAD (P3), PLAYER-EMPTY-PIXEL-NEW-LOOK. look: the magenta line at
  analysis_tools.rs:1720, Preferences' Tab focus, icon `instances-newer-version` missing in icons/dark, the folder tab's icon outlined.
