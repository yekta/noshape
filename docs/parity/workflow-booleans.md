# Workflow: multi-part booleans in a Part Studio (Boolean union/subtract/intersect, Keep tools, names, Split, Transform copy, Delete part, merge scope)

qa5, 2026-10-22 pass 11 (Split onward finished 10-22 00:30–00:40 by the new qa5 thread), app /tmp/qa5/noshape-0014 (target-shared 00:14, main 5bd50b2).
Doc /tmp/qa5/d25/bool.noshape (setup /root/qa5-scratch/pass11/mkbool.py; clean copy bool-base.noshape): "qa5 bool" = Part 1 block (0,0)–(40,20)×10,
Part 2 cylinder Ø10 centred (40,10) ×20 (New, overlaps Part 1's x=40 face), Part 3 block (60,0)–(80,20)×10. Current doc state: no booleans, Part 2 renamed "Pin", Plane 1 = Right offset 20 mm.
Volumes via /root/qa5-scratch/pass11/q.sh DOC (Ctrl+S in the app, CLI query_parts on a copy). Shots /tmp/qa5/shots/b*.png.
Live: behaviours.md dialog field lists (~329), Transform (~226), Copy here… (~289), Remove/merge scope (~309); request "qa5 (10-22 pass 11, workflow 25 "multi-part booleans" …)" filed (results/names/colours not captured yet).
Status: ✅ matches live, ✗ differs, ? live pending.

| # | Step | Live | Ours | Status | Verified |
|---|---|---|---|---|---|
| 1 | Boolean dialog (Alt+C "boolean") | [Union \| Subtract \| Intersect] · Tools · ☐ Keep tools | same (b01) | ✅ | 0.4.10+ / 2a6d0167 10-27 |
| 2 | Union Part 1 + Part 2 | one part "Part 1" (bbox 0..50 × 0..30 × 0..15) in Part 1's colour (157,207,237), Part 2's grey (165,165,165) gone (live2 12-11 wq-b2-union) | one part "Part 1" in Part 1's colour, 9178.097245 mm³ (analytic 9178.097), Parts (2) (b02, b03) | ✅ volume; name/colour ? → now ✅ (live: one "Part 1" in Part 1's colour; NAME1/NAME2 fixed, qa5 pass 7) | 0.4.10+ / 2a6d0167 10-27 |
| 3 | Subtract: tools Part 2, targets Part 1 | ? (field labels asked) | fields Tools, Targets, ☐ Offset, ☐ Keep tools; Part 1 = 7607.300919 (analytic 7607.301); ☑ Keep tools keeps Part 2 (b04–b07) | ✅ volumes; labels ? → now ✅ (live's Tools / Targets / Offset / Keep tools, rows 3 of the live table) | 0.4.10+ / 2a6d0167 10-27 |
| 4 | Intersect Part 1 + Part 2 | ? (is Keep tools offered?) | 392.699082 ✓; **☑ Keep tools is ignored** (tools not kept); switching an existing Subtract to Intersect drops the Targets (b08–b13) | ? BOOL2 → now ✅ BOOL2: Intersect ☑ Keep tools → Parts (4) with Part 4 = 392.699082 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| 5 | New Boolean after one with ☑ Keep tools | Keep tools is remembered both ways: after a ☑ Boolean the next opens ☑, after a ☐ one the next opens ☐ (live2 12-11 wq-b5-keep-sticky) | opens with ☑ Keep tools remembered (b12) | ? → now ✅ live: Keep tools is sticky, = ours |  |
| 6 | **Union Part 1 + Part 3 (disjoint; Part 1 overlaps Part 2)**, Keep tools ☑ or ☐ | live (mesh case, 943): disjoint union reports OK and leaves both parts | preview and commit: **Part 2 (not picked) disappears and a new "Part 4" (4000 mm³, a duplicate of Part 3 in place) appears**: parts Part 1 8000 / Part 4 4000 / Part 3 4000 (b14–b17). Union Part 2 + Part 3 (disjoint) is fine (b18) | ✗ **BOOL1** (kern/psb, severe) → now ✅ BOOL1: Info "Boolean resulted in no geometry change…", parts unchanged (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| 7 | Rename Part 2 → "Pin", Union picking Pin first, then Part 1 | the result is "Pin" (first-picked: name, part id and grey colour survive), Parts (1) (live2 12-11 wq-b7-pin-first) | result named "Part 1" (b19, b20) | ? → now ✅ NAME2: the first-picked "Pin" survives (skasm 10-31 CLI bool2.py) |  |
| 8 | Split dialog | [Part \| Face] · Parts, surfaces, or curves to split · Entity to split with (+MC) · ☐ Keep tools · ☐ Trim to face boundaries · ☑ Keep both sides | same (b22) | ✅ | 0.4.10+ / 2a6d0167 10-27 |

| 9 | Split Part 1 by Plane 1 (x=20), ☑ Keep both sides | ? (names/colours/order asked) | preview: Parts (4); commit: **Part 1** = x>20 half (Pin side), new **Part 4** = origin side, both 4000 mm³, both keep Part 1's colour; list order Part 1, Part 4, Pin, Part 3 (b31–b35) | ✅ volumes; names/order ? → now ✅ (SPLIT1 fixed: halves at the end as new parts in the source's colour, row "SPLIT1" below) |
| 10 | Split, ☐ Keep both sides | unticked: a flip icon button right of the checkbox; keeps the +X side (Right's normal: x 0..20 with the boss), the flip keeps x -20..0; Parts (1), no error (live2 12-11 wq-b10-split-one/-flip, boss-block) | a flip arrow appears next to the checkbox; keeps the +X side (plane normal), flip keeps the other side, Parts (3) (b36, b37) | ✅ (side: ours keeps the plane-normal side by default, keepFront true = live, live 11-20 parity-open-1120) |
| 11 | Parts list › right-click Part 3 | Rename · Properties… · Assign material… · Edit appearance… \| Copy here… · Copy Part 3 \| Create Drawing… · Export… · Release… \| Hide · Isolate… · Make transparent… \| Add comment \| Zoom to selection \| Delete… (behaviours ~221) | same, without Add comment (cloud, excluded) (b39) | ✅ |
| 12 | Copy here… → Transform dialog | Transform 1 · Entities "Part 1" · Translate by XYZ · X/Y/Z · ☑ Copy part (part-studio/102) | identical layout (cmp-b41: ours left, live right) | ✅ |
| 13 | X = 30, ✓ | ? (copy name/colour asked) | row "Transform 1"; copy **"Part 4"** 4000 mm³; colour = the rotation's Part 4 grey `#eaeaea`, **not** Part 3's blue (b41, b42) | ? COPY1 (colour) → now ✅ COPY1: the copy keeps #3b61b4 (skasm 10-31 CLI bool2.py) |
| 14 | Parts list › Delete… on Part 3 | ? (asked: dialog or direct) | commits **"Delete part 1"** at once, no dialog; Parts (3) Part 1, Pin, Part 4 (b44) | ? → now ✅ DEL2: Parts list › Delete… opens "Delete part 1" (▾ Delete composite parts, Entities to delete Part 3) (skasm 10-31 GUI :103 (qa5 bool setup)) |
| 15 | Edit Delete part 1 | ▾ Delete composite parts · Entities to delete chip **"Part 1"** = the deleted part's name (part-studio/577) | same fields, but the chip reads **"Part"** (no number) (b45) | ✗ **DEL1** (ui) → now ✅ DEL1: chip "Part 3" (skasm 10-31 GUI :103 (qa5 bool setup)) |
| 16 | Extrude Add, Sketch 4 rect (30,5)–(70,15) on Top (overlaps Part 1, Pin and Part 3), 10 mm | Merge scope is pre-filled with the touched part(s), ☐ Merge with all (part-studio/234: Remove over Part 1 → "Part 1") | **Merge scope empty** (b52) | ✗ **BOOL4** (psb) → now ✅ BOOL4: after Add the Merge scope is empty and active, title and preview red, no bubble (skasm 10-31 GUI :103 (qa5 bool setup)) |
| 17 | …commit with the empty scope | ? (exact default asked) | the whole tool is unioned into **every** part separately: Part 1 11000, Part 2 (Pin) 4785.398163, Part 3 7000 → three overlapping parts, z-fighting stripes where they overlap (b53, b54) | ✗ **BOOL3** (kern/psb, severe) → now ✅ BOOL3: empty scope Error "No merge scope selected."; Merge with all ONE part 14785.398163; scope 1+3 → 14000 + 1570.796327 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |
| 18 | ☑ Merge with all | Merge scope hidden; tool + every touched part → **one** part, 14785.398163 mm³ (analytic) | Merge scope hidden ✓; result the same 3 overlapping parts 11000 / 4785.398163 / 7000 (b55, b56) | ✗ BOOL3 → now ✅ BOOL3: empty scope Error "No merge scope selected."; Merge with all ONE part 14785.398163; scope 1+3 → 14000 + 1570.796327 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |
| 19 | ☐ Merge with all, scope Part 1 + Part 3 | Part 1 ∪ tool ∪ Part 3 → one part (Parts (2)) | tool unioned into each: Part 1 11000, Part 3 7000, Pin untouched 1570.796327; still Parts (3) (b57, b58) | ✗ BOOL3 → now ✅ BOOL3: empty scope Error "No merge scope selected."; Merge with all ONE part 14785.398163; scope 1+3 → 14000 + 1570.796327 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |

Doc for rows 16–19: /tmp/qa5/d25b/merge.noshape (setup pass11/mkbool2.py = mkbool + Sketch 4).
BOOL1 (row 6) and BOOL3 look like the same root cause: a union with several targets is done target by target instead of as one union.

## Update from live's answer "qa5 booleans" (behaviours.md ~7190, part-studio/1601–1644), 10-22 ~01:20
Re-checked rows 2, 4 and 6 on /tmp/qa5/noshape-0014 (doc /tmp/qa5/d25c/b.noshape, shots b60–b62). Final verdicts:

| # | Live | Ours | Status | Verified |
|---|---|---|---|---|
| 1 | Tools field header has a ⇅ icon; empty dialog title red | ⇅ present (b60) | ✅ | 0.4.10+ / 2a6d0167 10-27 |
| 2 | Union 1+2 → "Part 1" (Part 1's id/colour) 9178.09724509617, Parts (2). **Default names are positional**: old Part 3 is now listed as "Part 2" | volume/name/colour ✅, but old Part 3 still reads **"Part 3"** (b60) | ✗ **NAME1** (psb): "Part N" = Nth in list order, renumbered on every change (user-renamed parts keep their names) → now ✅ NAME1: old Part 3 listed "Part 2" after the union (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| 3 | Subtract fields Tools, Targets, ☐ Offset, ☐ Keep tools; 7607.30091830128; Keep tools keeps Part 2; Tools only → red "Boolean 1 did not regenerate properly: Cannot resolve entities." | same fields/volumes | ✅ (Tools-only error text not re-checked) | 0.4.10+ / 2a6d0167 10-27 |
| 4 | Intersect → a **new body** (new id, next palette colour #eaeaea) 392.699081698724, listed **second** ("Part 2"; old Part 3 becomes "Part 1"); ☑ Keep tools → Parts (4): 1, 2, 3 unchanged + "Part 4" = the intersection | result stays **"Part 1"** in Part 1's colour, listed first (b61); ☑ Keep tools ignored | ✗ **BOOL2** confirmed + **INT1** (psb) → now ✅ BOOL2: Intersect ☑ Keep tools → Parts (4) with Part 4 = 392.699082 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| 5 | Keep tools is sticky across new Booleans | same | ✅ | 0.4.10+ / 2a6d0167 10-27 |
| 6 | **BOOL1:** Union Part 1 + Part 3 (disjoint, Part 2 overlaps Part 1 unpicked): blue bubble "ⓘ Boolean resulted in no geometry change. The parts either do not intersect or are totally contained." while the dialog is open, ✓ green; after ✓ row black, no toast, **Parts (3) all unchanged** (not joined into one multi-lump part) | still: Part 2 vanishes and a duplicate "Part 4" of Part 3 appears; no bubble (b62) | ✗ **BOOL1** (psb, severe) + bubble missing → now ✅ BOOL1: Info "Boolean resulted in no geometry change…", parts unchanged (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| 7 | **The first-picked tool survives** (name, id, colour): Pin then Part 1 → "Pin" in Pin's grey | Pin first → "Part 1" | ✗ **NAME2** (psb) → now ✅ NAME2: the first-picked "Pin" survives (skasm 10-31 CLI bool2.py) |  |
| 9 | Split ☑ Keep both sides: **both halves get new ids**, keep Part 1's colour, and are listed **at the end** ("Part 3" = x 20..40, "Part 4" = x 0..20; the others move up and renumber) | halves listed first ("Part 1" = x 20..40, "Part 4" = x 0..20 right after it), colours ✅ | ✗ **SPLIT1** (psb, list order + positional names) → now ✅ SPLIT1 (2a6d0167, row "SPLIT1" below) |  |
| 10 | ☐ Keep both sides keeps x 20..40 (+normal side), listed last | keeps +X side ✅ (list position as in row 9) | ✅ side | 0.4.10+ / 2a6d0167 10-27 |
| 11 | Part right-click with several parts: … \| **Hide, Hide other parts, Hide all parts**, Isolate…, Make transparent… \| … (1624) | **Hide other parts / Hide all parts missing** (b39) | ✗ **MENU1** (ui) → now ✅ MENU1: Hide · Hide other parts · Hide all parts · Isolate… · Make transparent… (skasm 10-31 GUI :103 (qa5 bool setup)) |  |
| 13 | Copy here… copy "Part 4" **keeps Part 3's colour #3b61b4** | grey #eaeaea (next palette colour) | ✗ **COPY1** (psb) → now ✅ COPY1: the copy keeps #3b61b4 (skasm 10-31 CLI bool2.py) |  |
| 14 | Parts list › Delete… **opens the "Delete part 1" dialog** (▾ Delete composite parts \| Dissolve composite parts \| Ignore composite parts; Entities to delete = Part 3, prefilled; preview Parts (2)); ✓ commits | commits at once, no dialog | ✗ **DEL2** (ui) → now ✅ DEL2: Parts list › Delete… opens "Delete part 1" (▾ Delete composite parts, Entities to delete Part 3) (skasm 10-31 GUI :103 (qa5 bool setup)) |  |
| 15 | chip "Part 3" | chip "Part" | ✗ **DEL1** (ui) → now ✅ DEL1: chip "Part 3" (skasm 10-31 GUI :103 (qa5 bool setup)) |  |
| 16 | **Default merge scope EMPTY** (correction: not pre-filled); Extrude opens on New, 25 mm; after Add the empty Merge scope field is **pink**, the title red and the preview red | empty ✅, New/25 mm ✅, but **no pink field / red title / red preview** (b52) | ✗ **BOOL4** (revised: error state, not pre-fill) → now ✅ BOOL4: pink empty field, red title and preview (row "BOOL4 empty merge scope"; BOOL4B-BUBBLE 64dc133e verified) |  |
| 17 | ✓ with the empty scope → row red "Extrude 4 did not regenerate properly: No merge scope selected.", parts unchanged | tool unioned into every part separately (3 overlapping parts) | ✗ **BOOL3** (psb, severe) → now ✅ BOOL3: empty scope Error "No merge scope selected."; Merge with all ONE part 14785.398163; scope 1+3 → 14000 + 1570.796327 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| 18 | ☑ Merge with all hides the scope → ONE part "Part 1" 14785.3981633975, Parts (1) | scope hidden ✅; 3 overlapping parts 11000 / 4785.398163 / 7000 | ✗ BOOL3 → now ✅ BOOL3: ONE part 14785.398163 (rows "BOOL3 ☑ Merge with all", 123) |  |
| 19 | Scope Part 1 + Part 3 → ONE part "Part 1" 14000 (x 0..80); the cylinder stays separate 1570.79632679489, Parts (2). Scope Part 1 only → Part 1 11000, Part 3 separate | Part 1 11000 + Part 3 7000 (tool merged into each), Pin untouched | ✗ BOOL3 → now ✅ BOOL3: empty scope Error "No merge scope selected."; Merge with all ONE part 14785.398163; scope 1+3 → 14000 + 1570.796327 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |

Withdrawn: none. Corrected: BOOL4 (live default is empty; the bug is the missing error state + BOOL3's behaviour on ✓).
Open for psb: BOOL1, BOOL3 (severe), BOOL2, BOOL4, INT1, NAME1, NAME2, SPLIT1, COPY1; for ui: DEL1, DEL2, MENU1.

## Re-run pass 13 (2026-10-22 ~05:20–06:40, main aa75fdf: app /tmp/qa5/noshape-0503 = /root/target-lead/debug/noshape 05:03, CLI /tmp/qa5/noshape-cli-0226 = target-engine 02:26)
Docs /tmp/qa5/d25c/b2.noshape, /tmp/qa5/d25d/s.noshape, /tmp/qa5/d25b/merge.noshape (rebuilt with pass11/mkbool2.py). Shots r01–r25.
| Row | Ours | Status | Verified |
|---|---|---|---|
| BOOL1 disjoint Union Part 1 + Part 3 | Parts (3) unchanged (8000 / 1570.796327 / 4000), message "Boolean resulted in no geometry change. The parts either do not intersect or are totally contained." | ✅ geometry **fixed**; ✗ **BOOL1b** (psb/ui): the message sits **inside the dialog** (live: blue bubble at the top centre of the graphics, dialog without message) and the committed row's hover tooltip repeats it (live: just "Boolean 1") (r01–r03) → now ✅ BOOL1b: blue bubble (row "BOOL1b no-change message"), row tooltip just "Boolean 1" (39522fd2, qa5 10-24) | 0.4.10+ / 2a6d0167 10-27 |
| NAME1 positional names | after Union 1+2 old Part 3 is listed "Part 2" | ✅ **fixed** (r04) | 0.4.10+ / 2a6d0167 10-27 |
| NAME2 first pick survives | Part 2 then Part 1 → grey cylinder body survives, 9178.097245 | ✅ **fixed** (r05) | 0.4.10+ / 2a6d0167 10-27 |
| BOOL2 Intersect ☑ Keep tools | Parts (4): 8000 / 1570.796327 / 4000 / Part 4 = 392.699082 | ✅ **fixed** (r09) | 0.4.10+ / 2a6d0167 10-27 |
| INT1 Intersect ☐ Keep tools | new grey body listed second "Part 2" 392.699082; old Part 3 → "Part 1" | ✅ **fixed** (r10) | 0.4.10+ / 2a6d0167 10-27 |
| (new) Intersect of **disjoint** Part 1 + Part 3, ☑ Keep tools | creates an extra **"Part 4" of 8000 mm³** (a copy of Part 1), Part 1 recoloured grey | ✗ **INT2** (psb; live not captured, but an empty intersection can't be 8000 mm³) (r06, r07) → now ✅ INT2: disjoint Intersect ☑ Keep tools → Info, parts unchanged, no 8000 copy (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)) |  |
| SPLIT1 | halves listed at the end: Pin, Part 2 (copy), **Part 3 = x 20..40, Part 4 = x 0..20**, both Part 1's colour | ✅ **fixed** (r16, r17) | 0.4.10+ / 2a6d0167 10-27 |
| COPY1 | Transform copy keeps Part 3's blue | ✅ **fixed** (r11) | 0.4.10+ / 2a6d0167 10-27 |
| DEL1 | chip "Part 3" | ✅ **fixed** (r12); dropdown Delete / Dissolve / Ignore composite parts ✅ (r13) | 0.4.10+ / 2a6d0167 10-27 |
| DEL2 | Parts list › Delete… opens "Delete part 2" dialog, preview Parts (2) | ✅ **fixed** (r15) | 0.4.10+ / 2a6d0167 10-27 |
| MENU1 | Hide, Hide other parts, Hide all parts present | ✅ **fixed** (r14) | 0.4.10+ / 2a6d0167 10-27 |
| BOOL4 empty merge scope | empty pink "Merge scope", red title, red preview ✅; but ours also shows a blue bubble **"Selected tools and targets do not intersect."** and the **✓ is disabled** (live: ✓ allowed → red row "Extrude 4 did not regenerate properly: No merge scope selected.") | ✗ **BOOL4b** (psb, minor) (r20, r21) → now ✅ BOOL4B-BUBBLE (64dc133e, verified): no bubble on an empty scope, ✓ allowed → "No merge scope selected." |  |
| BOOL3 ☑ Merge with all | ONE part "Part 1" 14785.398163, 17 faces | ✅ **fixed** (r22) | 0.4.10+ / 2a6d0167 10-27 |
| BOOL3 scope Part 1 + Part 3 | ONE part 14000 + cylinder 1570.796327 separate | ✅ **fixed** (r24) | 0.4.10+ / 2a6d0167 10-27 |
| BOOL3 scope Part 1 only | Part 1 11000, Part 2 1570.796327, Part 3 4000 | ✅ **fixed** (r25) | 0.4.10+ / 2a6d0167 10-27 |

## Re-run pass 19 (2026-10-22 ~11:00–11:40, app /tmp/qa5/noshape-1013 = /root/target-lead/debug/noshape 10:13: the queue's 09:58 batch build = main 3ce6952 + the ready branches of that batch; CLI 08:11)
| Row | Ours | Status | Verified |
|---|---|---|---|
| BOOL1b no-change message | blue bubble at the top centre of the graphics, dialog without message (z05) ✅; committed row tooltip **"Boolean 1 <- Extrude 1, Extrude 3"** (live: just "Boolean 1") (z06) | ✅ bubble / ✗ tooltip (minor) → now ✅ tooltip "Boolean 1" (39522fd2; qa5-routing STATUS 10-24) | 0.4.10+ / 2a6d0167 10-27 |
| INT2 disjoint Intersect ☑ Keep tools | Parts (3) unchanged (8000 / 1570.796327 / 4000) | ✅ **fixed** | 0.4.10+ / 2a6d0167 10-27 |
| BOOL4b empty merge scope | ✓ enabled, no extra bubble; ✓ → red row "Extrude 4 did not regenerate properly: No merge scope selected.", parts unchanged (z09, z10) | ✅ **fixed** | 0.4.10+ / 2a6d0167 10-27 |

## Re-check on main a0e360a3 (qa4, 2026-10-23 19:30–20:40, FRESH=1, /root/qa4-scratch/bin/noshape-main)
| Finding | Result |
|---|---|
| NAME1 positional names | ✅ after Union Part 1 + Part 2 (CLI, mk-three.py), old Part 3 is listed as "Part 2" |
| BOOL1b committed row tooltip | ✅ "Boolean 1" for a union of **overlapping** parts; the disjoint (no-change) case is still "Boolean 1 <- Extrude 1, Extrude 3" (qa5 routing, psb) |
| MENU1 part menu | ✅ Hide, Hide other parts, Hide all parts |
| COPY1 Copy here colour | ✅ the copy keeps the source's colour (dark blue) |
| INT1, SPLIT1, DEL2 | fixed in qa5's later pass → now ✅ DEL2: Parts list › Delete… opens "Delete part 1" (▾ Delete composite parts, Entities to delete Part 3) (skasm 10-31 GUI :103 (qa5 bool setup)) |
| BOOL3, BOOL4(b), INT2, NAME2, DEL1 | fixes cited in code (psb/ui), not re-run this pass → now ✅ BOOL3: empty scope Error "No merge scope selected."; Merge with all ONE part 14785.398163; scope 1+3 → 14000 + 1570.796327 (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)); ✅ BOOL4: after Add the Merge scope is empty and active, title and preview red, no bubble (skasm 10-31 GUI :103 (qa5 bool setup)); ✅ INT2: disjoint Intersect ☑ Keep tools → Info, parts unchanged, no 8000 copy (skasm 10-31 main CLI (qa-scratch/bin/boolmatrix.py: every case = live)); ✅ NAME2: the first-picked "Pin" survives (skasm 10-31 CLI bool2.py); ✅ DEL1: chip "Part 3" (skasm 10-31 GUI :103 (qa5 bool setup)) |

## Re-run pass 23 (qa5, 2026-10-24, agent/qa5 on main c703b0d0)
| BOOL1b no-change row tooltip | disjoint Union of Part 1 + Part 3 (Info "Boolean resulted in no geometry change…"): row tooltip **"Boolean 1"** | ✅ fixed |
| INT2 Intersect of disjoint Part 1 + Part 3, ☑ Keep tools (pass 24, CLI target-engine 13:51) | Info "Boolean resulted in no geometry change…"; parts unchanged 8000 / 1570.796 / 4000, no extra copy | ✅ fixed |
| BOOL4b empty merge scope | ✓ allowed, the feature errors (seen in pass 21's bracket script, which now needs a scope) | ✅ fixed |

## Release re-check v0.4.8 (qa5, 2026-10-25 02:20, release asset noshape-cli 0.4.8 linux-x86_64)
| Row | Ours | Status | Verified |
|---|---|---|---|
| INT2 Intersect of disjoint parts (8000 + 4000 mm³), ☑ Keep tools | Info "Boolean resulted in no geometry change. The parts either do not intersect or are totally contained."; parts unchanged, no copy | ✅ | 0.4.10+ / 2a6d0167 10-27 |
| BOOL1 Union of the same disjoint parts | same Info, parts unchanged | ✅ | 0.4.10+ / 2a6d0167 10-27 |
| BOOL4b Add extrude with an empty merge scope | Error "No merge scope selected.", parts unchanged | ✅ | 0.4.10+ / 2a6d0167 10-27 |
| BOOL1b row tooltips (v0.4.8 app) | disjoint Intersect / Union rows: "Boolean 1", "Boolean 2" | ✅ | 0.4.10+ / 2a6d0167 10-27 |

## Re-run 2026-10-29 09:08 (qa, published v0.4.14 CLI, Rust Boolean on by default; bin/boolmatrix.py, logs qa-scratch/cli/boolmatrix-v0414*.out)
Same setup built by the CLI; every case gives identical parts with NOSHAPE_BOOL_RUST=0 (OCCT).
| Row | Ours (v0.4.14) | Status | Verified |
|---|---|---|---|
| 2 Union 1+2 | Part 1 9178.097245 (9 faces), old Part 3 listed "Part 2" 4000 | ✅ | v0.4.14 10-29 |
| 3 Subtract 2 from 1 (☐ / ☑ Keep tools) | 7607.300918 (8 faces); ☑ keeps Part 2 1570.796327 | ✅ | v0.4.14 10-29 |
| 4 Intersect 1+2 (☐ / ☑ Keep tools) | new body 392.699082 listed second, old Part 3 → "Part 1"; ☑ → Parts (4) with Part 4 = 392.699082 | ✅ | v0.4.14 10-29 |
| 6 BOOL1 disjoint Union 1+3 | parts unchanged, Info "Boolean resulted in no geometry change. The parts either do not intersect or are totally contained." | ✅ (geometry; the bubble placement BOOL1b not re-checked) | v0.4.14 10-29 |
| INT2 disjoint Intersect 1+3 ☑ Keep tools | parts unchanged, the same Info; no 8000 copy | ✅ **fixed** | v0.4.14 10-29 |
| (new) disjoint Subtract tool Part 3 from Part 1 | Info "Selected tools and targets do not intersect."; **Part 3 is consumed** (Parts (2)) | ✅ = live (request 1592 (a): INFO, the same text, tool consumed, row black) | v0.4.14 10-29 |
| 17 empty merge scope | Error "No merge scope selected.", parts unchanged | ✅ | v0.4.14 10-29 |
| 18 Merge with all | ONE part 14785.398163, 17 faces | ✅ | v0.4.14 10-29 |
| 19 scope Part 1 + Part 3 / Part 1 only | 14000 + 1570.796327 / 11000 + 1570.796327 + 4000 | ✅ | v0.4.14 10-29 |
| (new) Extrude Remove, Merge with all | into the parts: 7000 / 785.398163 / 3000 = live; the default direction is the flipped one (= live: Remove points against the sketch normal); away from the parts: **Ok, no message** | ✗ **REMOVE-NO-HIT-INFO** (live 1592 (b): INFO + blue bubble "Selected tools and targets do not intersect.", row black) | v0.4.14 10-29 → now ✅ fixed skasm 10-31: a Remove that misses (the tool only touching the cylinder's rim tangentially) gives Info "Selected tools and targets do not intersect." and leaves the parts as they were (the touching tool no longer splits the rim; T features_a remove_touching_a_part_tangentially_reports_the_miss) |
| (live 1592) New Extrude on Sketch 4 (Top plane), switch New → Remove | ☐ Merge with all unticked, Merge scope empty and active, title red = live; but a blue bubble **"Selected tools and targets do not intersect."** shows while the scope is empty (BOOL4b's leftover; live names the missing scope: "No merge scope selected." on ✓) | ✗ BOOL4B-BUBBLE | 96a9a9eb 10-29 (tickets/remove-scope-bubble-96a9.png) → now ✅ BOOL4B fixed (core 64dc133e): no bubble while the scope is empty (skasm 10-31 GUI :103 (qa5 bool setup)) |

## Re-check (skasm, 2026-10-31, main CLI, skasm-scratch/feat/bool2.py)
| Row | Ours now | Status | Verified |
|---|---|---|---|
| 7 NAME2 Union picking Pin first, then Part 1 | the result is **"Pin"** (Pin's id, grey #a5a5a5), 9000; Part 3 → "Part 2" | ✅ fixed | skasm 10-31 (CLI) |
| 13 COPY1 Transform › Translate by XYZ, Copy part, of Part 3 | copy "Part 4" **#3b61b4** (Part 3's colour), 4000 | ✅ fixed | skasm 10-31 (CLI) |
| BOOL3 / BOOL4 / INT2 / 17–19 / REMOVE-NO-HIT-INFO / BOOL4B-BUBBLE | fixed in qa's v0.4.14 pass and by core (TICKETS 363, 365) | ✅ |  |

## Random Rust-vs-OCCT Boolean sweeps (qa 2026-10-29, v0.4.14 CLI; bin/boolrand.py, bin/boolgrid.py, logs qa-scratch/cli/bool{rand,grid}-*)
Random 2–3 boxes / cylinders (Extrude New, some with a start offset) and a random Union / Subtract / Intersect (Keep tools at times),
each case with NOSHAPE_BOOL_RUST=1 and =0. boolrand: 43 seeds × 40–60 cases; boolgrid (5 mm grid: coincident faces, coaxial and
tangent cylinders): 20 seeds × 60 cases. Differences: 2.
| Case | Rust | OCCT | Status |
|---|---|---|---|
| boolrand 17 #0: union of two r5 cylinders 1 mm apart (bottoms coplanar) | one part 1670.629 mm³ (exact), 5 faces | "Boolean resulted in no geometry change." | ✗ OCCT-UNION-OFFSET-CYL (OCCT path; Rust right) → now bool's (Rust/OCCT kernel). 10-31: qa's script now draws a different case for seed 17 #0 and both paths agree on it; the old case is not reproduced → bool 10-31: rebuilt by hand from Rust's exact volume (r5 cylinders 1 mm apart, heights 20 and 10, bottoms on Top; and 10 / 20, 10 / 10, 2.5 and 5 mm apart): both paths give one part (1670.6294 mm³, 5 faces) on main; not reproduced |
| boolgrid 15 #42: union of a cylinder on a box and two boxes with coplanar neighbouring faces | 9623.8936 mm³, 12 faces | same volume / area, 14 faces | ✗ RUST-UNION-MERGES-DISJOINT-FACES (live 1593: 14 = OCCT) → now ✗ still on main 10-31 (Rust 12 faces, OCCT and live 14): open with bool (TICKETS RUST-UNION-MERGES-DISJOINT-FACES) → bool 10-31: fixed (the cylinder's circle touches the block top's edges at (5, 0) and (15, 10); a vertex there now, as OCCT: Rust 14 faces, valid; the recorded case in tests/data/bool) |
Tangent subtracts give "Boolean operation would result in non-manifold body." on both paths (= live Bo3).
| boolgrid 38 #12: union of a box resting on a cylinder's top face, plus a separate pin | 3070.7963 mm³, 9 faces | same volume / area, 10 faces | ? (face counts; see the 09:56 live request) → now ✗ the same class on main 10-31 (Rust 9 faces, OCCT 10, coplanar neighbouring faces as 1593): added to RUST-UNION-MERGES-DISJOINT-FACES (bool) → bool 10-31: fixed with it (Rust 10 faces as OCCT; recorded case e75b7fd6 in tests/data/bool) |
| **boolmir** (bin/boolmir.py: random box / cylinder, optional pocket or hole, then Part mirror Add or Part linear pattern Add; seeds 1–15 × 50) seed 4 #25: blind half pocket on the mirror plane | 2976.4381, pocket gone | 2929.3142 (right) | ✗ **RUST-HALF-POCKET-3 (P0)** → now ✅ RUST-HALF-POCKET-3 fixed in v0.4.15 (bool e5da453f; TICKETS release notes) |
| boolmir 8 #12: notched cylinder mirrored onto itself | 523.5988 | 785.3982 (right, full cylinder) | ✗ **RUST-MIRROR-NOTCH (P0)** → now ✅ RUST-MIRROR-NOTCH fixed in v0.4.15 (bool e5da453f) |
| boolmir 12 #18: through half hole on the mirror plane | 3874.3363, 7 faces (one hole wall) | same volume, 8 faces | ✅ Rust = live (RUST-MIRROR-EXTRA-FACE answer: one wall) |

