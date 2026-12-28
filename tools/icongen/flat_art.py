"""The flat icons' drawings (flat.py)."""
from flat import F, GAP, ICONS, S, arc, arc_arrow, arrow, at, block, box, clear, cross, dashes, dot, dots, head, icon, move, n, outline, plus, poly, ring, toned  # noqa: F401

# ---------- the pen ----------
PEN = S("M4 20L5.1 15.2L15.6 4.7A2.4 2.4 0 0 1 19.3 8.4L8.8 18.9ZM13.2 7.1L16.9 10.8")
icon("sketch", PEN)
SMALL_PEN = S("M4 16.5L4.9 12.6L12.9 4.6A2.12 2.12 0 0 1 15.9 7.6L7.9 15.6Z")
icon("edit edit-pencil shortcut-edit", SMALL_PEN, S("M4 20H20"))

# ---------- signs that lie on others, in the lower right corner ----------
PEN_SIGN = poly((17.9, 11.6), (21.2, 14.9), (15.6, 20.5), (11.8, 21.2), (12.3, 17.2), r=0.9)
TICK = S("M13.5 17.5L16 20L20 14.5")
DOWN = S("M17 12.75V20.5M13.75 17.25L17 20.5L20.25 17.25")
UP_RIGHT = S("M13 11L20 4M14.5 4H20V9.5")
BRACES = S("M15.25 14L13 16.75L15.25 19.5M18.75 14L21 16.75L18.75 19.5")
EYE_AT = lambda x, y: S(f"M{x - 8.5} {y}A9.9 9.9 0 0 1 {x + 8.5} {y}A9.9 9.9 0 0 1 {x - 8.5} {y}Z") + dot(x, y)
UNDO_SIGN = arc((17.25, 17.25), 3.5, 215, 480) + S("M13.25 12.75V16H16")
CLOCK_SIGN = F("M12 16.75a4.75 4.75 0 1 0 9.5 0a4.75 4.75 0 1 0 -9.5 0ZM16.5 14A0.6 0.6 0 0 0 15.9 14.6V17.3A0.6 0.6 0 0 0 16.5 17.9H18.7A0.6 0.6 0 0 0 19.3 17.3V17A0.6 0.6 0 0 0 18.7 16.4H17.4V14.6A0.6 0.6 0 0 0 16.8 14Z")
LENS_SIGN = ring(16, 15.75, 3) + S("M18.2 17.95L20.75 20.5")
TRIANGLE_SIGN = poly((17, 11.75), (22, 21), (12, 21), r=1)
RING_SIGN = ring(17, 16.75, 3.75)
BEAM_SIGN = S("M13 13H21M13 20.5H21M17 13V20.5")
NUMBER_SIGN = S("M15.25 13.5V20.25M18.75 13.5V20.25M13.25 15.1H20.75M13.25 18.6H20.75")
EYE_SIGN = S("M13 17A4.05 4.05 0 0 1 21 17A4.05 4.05 0 0 1 13 17Z") + dot(17, 17, 1.1)

# ---------- sheets, pages, folders ----------
SHEET = box(4, 5, 20, 19)
PLATE = block(12.5, 13.5, 17.5, 16.5)
PAGE = S("M12.67 4H7A2 2 0 0 0 5 6V18A2 2 0 0 0 7 20H17A2 2 0 0 0 19 18V10.33A2 2 0 0 0 18.41 8.91L14.09 4.59A2 2 0 0 0 12.67 4Z")
SOLID_ON_PAGE = poly((12, 8.25), (15.9, 10.5), (15.9, 15), (12, 17.25), (8.1, 15), (8.1, 10.5), r=0.7)
FOLDER = S("M4 7A2 2 0 0 1 6 5H9.2A2 2 0 0 1 10.6 5.6L12 7H18A2 2 0 0 1 20 9V17A2 2 0 0 1 18 19H6A2 2 0 0 1 4 17Z")
icon("sheet-page", SHEET, PLATE)
icon("title-block dp-formats", SHEET, S("M12 19V13H20"))
icon("drawing tab-drawing menu-create-drawing", SHEET, PLATE, S("M7.5 9H12"))
icon("note-drawing-prop", SHEET, S("M7.75 9.5H14M7.75 14.5H9.5"), PLATE)
icon("sheet-width", box(4, 4, 20, 13.5), arrow((4, 19), (20, 19), 2.75, True))
icon("sheet-height", box(10.5, 4, 20, 20), arrow((5, 4), (5, 20), 2.75, True))
icon("sheet-insert", clear(SHEET, plus()))
icon("dwt-template", S("M8.5 5H6A2 2 0 0 0 4 7V8.5M15.5 5H18A2 2 0 0 1 20 7V8.5M20 15.5V17A2 2 0 0 1 18 19H15.5M8.5 19H6A2 2 0 0 1 4 17V15.5"), S("M8.5 12H15.5"))
icon("drawing-standard-views dp-views", block(3, 3, 12, 8), poly((3, 10), (7, 10), (7, 15), (12, 15), (12, 21), (3, 21)), block(14.5, 10, 21, 21))
icon("drawing-suggested-views", SHEET, block(6.75, 7.75, 11, 10.25), block(6.75, 12.25, 11, 16.25), block(13, 12.25, 17.25, 16.25))
icon("document page-document", PAGE, SOLID_ON_PAGE)
icon("page-created src-created", clear(PAGE, poly((19.6, 9.7), (22, 12.1), (14.2, 20), (10.7, 20.7), (11.6, 17.4), r=0.9), least=3))
icon("file", PAGE, S("M13 4.5V8A2 2 0 0 0 15 10H18.5"), poly((13, 4.5), (18.5, 10), (13, 10), r=0.3))
icon("new-document", clear(PAGE, plus()))
icon("file-txt", PAGE, S("M9 11.5H12M9 15.5H15"))
icon("file-zip", PAGE, dots((10.75, 8), (13.25, 10), (10.75, 12), r=1), block(10.25, 14.25, 13.75, 17.5))
icon("file-geometry", PAGE, dot(9.75, 9.5, 2), block(12, 12.25, 16.25, 16.5))
icon("file-image", PAGE, dot(9.6, 10.25, 1.4), poly((13.25, 11), (16.75, 16.75), (7.5, 16.75), r=0.7))
icon("doc-notes notes-empty", clear(PAGE + S("M8.5 9H10.5M8.5 13H11"), PEN_SIGN))
icon("configuration-exclude-properties", clear(PAGE + S("M8.5 10H12M8.5 14H11"), cross(17.75, 17.75)))
icon("properties", box(5, 4, 19, 20), S("M8.75 8.5H15.25M8.75 12H15.25M8.75 15.5H12"))
icon("paste", S("M8 5H7A2 2 0 0 0 5 7V18A2 2 0 0 0 7 20H17A2 2 0 0 0 19 18V7A2 2 0 0 0 17 5H16"), block(8.5, 3, 15.5, 7.5, r=1.25), S("M9 11.5H15M9 15.5H13"))
icon("folder feature-folder page-folder", FOLDER, S("M4 11H20"))
icon("new-folder", clear(FOLDER, plus()))
icon("page-folder-library", FOLDER, S("M8.5 11.5V15M12 11.5V15M15.5 11.5V15"))
icon("page-folder-list", S("M7.5 9.5A2 2 0 0 1 9.5 7.5H11.45A2 2 0 0 1 12.85 8.1L14.25 9.5H18A2 2 0 0 1 20 11.5V18A2 2 0 0 1 18 20H9.5A2 2 0 0 1 7.5 18Z"), S("M4 14.5V6A2 2 0 0 1 6 4H8.5"))
icon("src-shared", clear(PAGE, dot(16.5, 14, 2.1) + F("M12.4 21.1A4.15 4.15 0 0 1 20.6 21.1A0.65 0.65 0 0 1 19.95 21.75H13.05A0.65 0.65 0 0 1 12.4 21.1Z")))
icon("release-drawings", S("M8 5H18A2 2 0 0 1 20 7V16"), box(4, 9, 16, 20), poly((10, 11.75), (13, 17), (7, 17), r=0.6))
icon("note-sheet-prop", S("M8 5H18A2 2 0 0 1 20 7V16"), box(4, 9, 16, 20), S("M7.75 14.5H12.25"))

icon("tab-search", S("M4 18V7A2 2 0 0 1 6 5H11.2A2 2 0 0 1 13 6.2L14 8H20"), ring(15.25, 15, 3.5), S("M17.8 17.55L20.25 20"))
icon("copy menu-copy", S("M4 15V6A2 2 0 0 1 6 4H15"), box(8, 8, 20, 20))
icon("cell-duplicate", S("M4 14V7A2 2 0 0 1 6 5H16"), F("M8.7 9.5H13.75V19.5H8.7A1.2 1.2 0 0 1 7.5 18.3V10.7A1.2 1.2 0 0 1 8.7 9.5ZM15.25 9.5H20.3A1.2 1.2 0 0 1 21.5 10.7V18.3A1.2 1.2 0 0 1 20.3 19.5H15.25Z"))

# ---------- tables ----------
TABLE = box(4, 4, 20, 20)
GRID = S("M4 9H20M9.5 9V20M4 14.5H20")
OPEN_TABLE = S("M4 9H20V6A2 2 0 0 0 18 4H6A2 2 0 0 0 4 6V18A2 2 0 0 0 6 20H9.5V9")
icon("table dp-tables", F("M4.1 3H19.9A1.1 1.1 0 0 1 21 4.1V9H3V4.1A1.1 1.1 0 0 1 4.1 3Z"), S("M4 9V18A2 2 0 0 0 6 20H18A2 2 0 0 0 20 18V9M9.5 9V20M4 14.5H20"))
icon("configuration configuration-table", TABLE, GRID, F("M10.5 10H19V13.5H10.5Z"))
ROWS = S("M4 9H20") + dots((7.75, 12.5), (7.75, 16.5), r=1.1) + S("M11.5 12.5H16.5M11.5 16.5H16.5")
icon("bom drawing-bom callout-bom", TABLE, ROWS)
SIGNED = lambda sign: OPEN_TABLE + sign
icon("add-custom-table", SIGNED(plus(17, 16.75, 3)))
icon("drawing-custom-table featurescript-table", SIGNED(BRACES))
icon("cut-list drawing-cutlist-table", SIGNED(BEAM_SIGN))
icon("hole-table drawing-hole-table", SIGNED(RING_SIGN))
icon("revision-table", SIGNED(TRIANGLE_SIGN))
icon("inspection-table", SIGNED(LENS_SIGN))
icon("table-insert", SIGNED(DOWN))
icon("sheet-metal-table", SIGNED(S("M13 13V18.5A2 2 0 0 0 15 20.5H21")))
VALUE = S("M6.25 11.5A10 10 0 0 0 6.25 20M17.75 11.5A10 10 0 0 1 17.75 20M9.75 13.5L14.25 18M14.25 13.5L9.75 18")
icon("variable-table variables-panel", SIGNED(NUMBER_SIGN))
icon("cfg-last-viewed", SIGNED(CLOCK_SIGN))
icon("cfg-reset-default", SIGNED(UNDO_SIGN))
icon("config-show configuration-visibiliity", SIGNED(EYE_SIGN))
HEADED = F("M5 3H19A2 2 0 0 1 21 5V8.5H3V5A2 2 0 0 1 5 3Z") + S("M4 8.5V18A2 2 0 0 0 6 20H18A2 2 0 0 0 20 18V8.5")
icon("variable-studio", block(3, 3, 21, 8, r=1.5), VALUE)
icon("cfg-filter-variable", HEADED, S("M10.25 11.25V16.5M13.75 11.25V16.5M8.25 12.15H15.75M8.25 15.6H15.75"))
icon("feature-studio", HEADED, S("M10.25 11L7.5 13.75L10.25 16.5M13.75 11L16.5 13.75L13.75 16.5"))
icon("cfg-filter-checkbox", HEADED, S("M8.5 14L11 16.5L15.5 12"))
icon("cfg-filter-list", HEADED, S("M8 12.25H16M8 16H16"))
icon("custom-tables-illustration", S("M7 4H6.5A2 2 0 0 0 4.5 6V9.5L3 12L4.5 14.5V18A2 2 0 0 0 6.5 20H7M17 4H17.5A2 2 0 0 1 19.5 6V9.5L21 12L19.5 14.5V18A2 2 0 0 1 17.5 20H17"), S("M8.5 8.5H15.5M8.5 12H15.5M8.5 15.5H15.5"))
icon("cell-insert-col-left", plus(5.5, 12), S("M12.5 6A2 2 0 0 1 14.5 4H18A2 2 0 0 1 20 6V18A2 2 0 0 1 18 20H14.5A2 2 0 0 1 12.5 18ZM12.5 12H20"))
icon("cell-insert-col-right", plus(18.5, 12), S("M4 6A2 2 0 0 1 6 4H9.5A2 2 0 0 1 11.5 6V18A2 2 0 0 1 9.5 20H6A2 2 0 0 1 4 18ZM4 12H11.5"))
icon("cell-insert-row-above", plus(12, 5.5), box(4, 12.5, 20, 20), S("M12 12.5V20"))
icon("cell-insert-row-below", plus(12, 18.5), box(4, 4, 20, 11.5), S("M12 4V11.5"))
icon("cell-remove-cols", cross(18, 12), S("M4 6A2 2 0 0 1 6 4H9.5A2 2 0 0 1 11.5 6V18A2 2 0 0 1 9.5 20H6A2 2 0 0 1 4 18ZM4 12H11.5"))
icon("cell-remove-rows", cross(12, 18), box(4, 4, 20, 11.5), S("M12 4V11.5"))
icon("cell-merge", box(4, 5, 20, 19), S("M12 5V7.5M12 16.5V19M7.75 9.5L10.25 12L7.75 14.5M16.25 9.5L13.75 12L16.25 14.5"))
icon("cell-unmerge", S("M4 5H20M4 19H20M12 5V19M7.75 9.5L5.25 12L7.75 14.5M16.25 9.5L18.75 12L16.25 14.5"))
icon("tm-preview", SHEET, poly((8, 8.5), (11, 8.5), (11, 11.5), (16, 11.5), (16, 15.5), (8, 15.5)))
icon("base-view", box(4, 4, 20, 20), poly((8, 7.75), (11.5, 7.75), (11.5, 11.5), (16.25, 11.5), (16.25, 16.25), (8, 16.25)))

# ---------- dimensions ----------
DIMENSION = S("M4 4V20M20 4V20") + arrow((7.5, 12), (16.5, 12), 3, True)
icon("dimension dim-line-to-line", DIMENSION)
icon("measure-min-dist", block(7, 10, 10, 20.5, r=1.2), block(14, 10, 17, 20.5, r=1.2), arrow((3, 5.5), (9.25, 5.5), 3), arrow((21, 5.5), (14.75, 5.5), 3))
icon("dim-point-to-line", S("M5 4V18"), dot(5, 18.75), S("M20 4V20"), arrow((8.5, 9), (16.5, 9), 3, True))
icon("dim-point-to-point", S("M4.25 4V18M19.75 4V18"), dots((4.75, 18.75), (19.25, 18.75)), arrow((7.75, 8.5), (16.25, 8.5), 2.75, True))
icon("dim-foreshorten", S("M20 4V20M4 17H11L8.25 8.5H16.5M13.5 5.5L16.5 8.5L13.5 11.5"))
icon("measure-max-dist", block(3, 10, 6, 20.5, r=1.2), block(18, 10, 21, 20.5, r=1.2), arrow((4, 5.5), (20, 5.5), 3, True))
icon("linear-dim dp-dimensions", S("M4 17L7 20M17 4L20 7"), arrow((8, 16), (16, 8), 3.25, True))
icon("radial-dim", S("M6 4A14 14 0 0 1 20 18"), dot(6, 18), arrow((6, 18), (13.4, 10.6), 3.25))
icon("diameter-dim", ring(12, 12, 8.5), arrow((8.75, 15.25), (15.25, 8.75), 3, True))
icon("angular-dim", S("M15 4L4 20H20"), arc((4, 20), 10, -55.5, 0))
icon("dim-angular-3pt", S("M13.5 6L4.75 19H19"), dots((14, 5.25), (5, 19), (19, 19)), arc((5, 19), 8.25, -56.5, 0))
icon("chamfer-dim", S("M4 11H8L13 16V20"), arrow((20, 4), (13.1, 10.9), 3.25))
icon("drawing-edge-condition drawing-edge-condition-preview", S("M4 12H12V20"), arrow((20.5, 3.5), (14.7, 9.3), 3.25))
icon("hole-callout", ring(7.75, 12.5, 4.25), S("M3.5 16.75L12 8.25"), S("M15.75 6.5H20.25M18 6.5V18.5M15.75 16.25L18 18.5L20.25 16.25"))
icon("ordinate-dim", S("M4 4V13M12 4V13M20 4V13M4 17V20H20V17"))
icon("insp-default-tol", plus(7, 6.5, 2.5), S("M14.5 6.5H19.5"), S("M4 13V20M20 13V20"), arrow((7.5, 16.5), (16.5, 16.5), 2.5, True))
icon("dim-palette-launcher", box(4, 4, 20, 20), arrow((7.5, 12), (16.5, 12), 3, True))
icon("dp-units", S("M6 7H18A2 2 0 0 1 20 9V15A2 2 0 0 1 18 17H6A2 2 0 0 1 4 15V9A2 2 0 0 1 6 7ZM8 7V11M12 7V11M16 7V11"))
icon("gdt", box(3.5, 6, 20.5, 18), S("M13.5 6V18M8.5 10V14M6.9 14H10.1M17 10V14"))
icon("insp-gtol", box(3.5, 6, 20.5, 18), S("M13.5 6V18M17 10V14M8.5 10.25V13.75M6.9 12H10.1"))

# ---------- constraints and sketch tools ----------
icon("coincident", S("M4 20L8.6 15.4M15.4 8.6L20 4"), dot(12, 12))
icon("centerline", S("M4 20L9.2 14.8M12 12H12.01M14.8 9.2L20 4"))
icon("centermark", S("M12 9.5V14.5M9.5 12H14.5M12 3.5V6M12 18V20.5M3.5 12H6M18 12H20.5"))
icon("centerline-circle2", dots((4, 12), (20, 12), r=2), dashes((12, 12), 8, *((s + a, s + a + 22) for s in (0, 180) for a in (32, 79, 126))))
icon("centerline-circle3", dots(*(at((12, 12), 8, a) for a in (-90, 30, 150)), r=2), dashes((12, 12), 8, *((s + a, s + a + 15.5) for s in (-90, 30, 150) for a in (32, 72.5))))
icon("normal", S("M4 19A9.5 9.5 0 0 1 20 19M12 4V14.6"))
icon("perpendicular", S("M4 19H20M12 4V19"))
icon("tangent", S("M4 5H20"), ring(12, 12.5, 7.5))
icon("quadrant", ring(12, 13.5, 7), dot(12, 6.5), dot(12, 13.5, 1.25))
icon("pierce", S("M20 14A8 5 0 0 1 4 14A8 5 0 0 1 20 14Z"), S("M12 3.5V14"), dot(12, 14))
icon("intersection", S("M4 12H20M12 4V20"), dot(12, 12, 3))
icon("point-sketch", S("M4 12H7.25M16.75 12H20M12 4V7.25M12 16.75V20"), dot(12, 12))
icon("virtual-sharp", S("M6 20A14 14 0 0 1 20 6"), plus(6, 6))
icon("spline-point", S("M6 20A14 14 0 0 1 20 6"), dot(*at((20, 20), 14, 225)), plus(17.5, 17.5))
icon("bezier", S("M5 18.5C5 8.5 19 8.5 19 18.5"), dots((5, 18.5), (19, 18.5)), S("M4 5H20"), dots((4.75, 5), (19.25, 5), r=1.75))
icon("conic", S("M5 18.5C6 11 9 8.5 12 8.5S18 11 19 18.5"), dots((5, 18.5), (19, 18.5)), dot(12, 4, 2))
icon("ellipse", S("M20 12A8 5.5 0 0 1 4 12A8 5.5 0 0 1 20 12Z"), dots((4, 12), (12, 6.5), r=2), dot(12, 12, 1.25))
icon("sketch-fillet", S("M4 5H8A11 11 0 0 1 19 16V20"), dots((8, 5), (19, 16)))
icon("sketch-chamfer", S("M4 5H8L19 16V20"), dots((8, 5), (19, 16)))
icon("extend", S("M20 4V20"), S("M4 12H7M10.5 12H16.5M13.5 9L16.5 12L13.5 15"))
icon("split-sketch", S("M4 20L9 15M15 9L20 4M8.5 8.5L15.5 15.5"))
icon("tangent-arc", S("M4 19H7A12 12 0 0 0 19 7V6.5"), dots((9, 18.8), (19, 6)))
icon("sketch-mirror", S("M12 4V6.5M12 10.75V13.25M12 17.5V20"), poly((9.5, 4.5), (9.5, 19), (3, 19)), poly((14.5, 4.5), (21, 19), (14.5, 19)))
icon("mirror-symmetric", S("M12 4V20"), poly((9.5, 4.5), (9.5, 19), (3, 19)), poly((14.5, 4.5), (21, 19), (14.5, 19)))
icon("asymmetric", S("M12 4V20"), poly((9.5, 4.5), (9.5, 19), (3, 19)), poly((14.5, 11), (21, 19), (14.5, 19)))
INNER = "M12 7.5L15.9 9.75V14.25L12 16.5L8.1 14.25V9.75Z"
icon("polygon-inscribed", ring(12, 12, 8.5), S(INNER))
icon("polygon-circumscribed", S("M12 3.5L19.4 7.75V16.25L12 20.5L4.6 16.25V7.75Z"), ring(12, 12, 3.75))
icon("dp-construction", S("M4 8V6A2 2 0 0 1 6 4H8M16 4H18A2 2 0 0 1 20 6V8M20 16V18A2 2 0 0 1 18 20H16M8 20H6A2 2 0 0 1 4 18V16M4 11.99V12.01M20 11.99V12.01M11.99 4H12.01M11.99 20H12.01"))
icon("fit-spline", S("M4 17C6 5 10 5 12 12S18 19 20 7"), dots((4.25, 16.5), (19.75, 7.5)), dot(12, 12))
icon("offset-curve", arc((20, 20), 16, 180, 270), dashes((20, 20), 9.5, (180, 196), (217, 233), (254, 270)))
icon("offset", S("M4 20V12A8 8 0 0 1 12 4H20M9.5 20V12A2.5 2.5 0 0 1 12 9.5H20"))
icon("trim-curve", S("M4 20C5 11 11 5 20 4M4 4L5.75 5.75M13 13L20 20"))
icon("bridging-curve", S("M4 6H7M17 18H20"), dots((8, 6), (16, 18)), S("M8 6C15 6 9 18 16 18"))
icon("routing-curve", S("M5 5H14A5 5 0 0 1 19 10V19"), dots((5, 5), (19, 19)))
icon("composite-curve", S("M4.5 19.5A7.5 7.5 0 0 1 12 12L19.5 4.5"), dots((4.75, 19.25), (12, 12), (19.25, 4.75)))
icon("edit-curve", clear(S("M4 4V11A9 9 0 0 0 13 20H15"), move(PEN_SIGN, -0.5, -9)), S("M4 4V4.01"))
icon("insert-sketches", clear(box(4, 4, 14, 14), ring(14.75, 14.75, 5.25)))
icon("sketches-empty", S("M6 10L13 5H19V18H6Z"), dots((6, 10), (13, 5), (19, 5), (19, 18), (6, 18), r=2))
icon("drawing-polygon", S("M7 6L18.5 8.5L18 18.5L5 17.5Z"), dots((7, 6), (18.5, 8.5), (18, 18.5), (5, 17.5), r=2))

# ---------- drawing views ----------
VIEW = poly((3, 9), (7.5, 9), (7.5, 14), (11.5, 14), (11.5, 21), (3, 21))
icon("projected-view", VIEW, block(14.5, 9, 21, 21), arrow((4, 4.75), (20, 4.75), 2.5))
icon("projected-view-linked", VIEW, UP_RIGHT)
WEDGE = poly((3, 6), (18, 21), (3, 21))
icon("auxiliary-view", WEDGE, poly((8.3, 8.7), (12.9, 4.1), (19.9, 11.1), (15.3, 15.7)))
icon("auxiliary-view-linked", WEDGE, UP_RIGHT)
icon("aux-format-arrow", WEDGE, arrow((20, 4), (13.25, 10.75), 3.25))
icon("aux-format-line", WEDGE, S("M9 7L17 15M9 7L11.5 4.5M17 15L19.5 12.5"))
BROKEN = poly((3, 6), (9.5, 6), (7.5, 11.5), (10.5, 13), (8.5, 18), (3, 18))
icon("broken-view", BROKEN, poly((13.5, 6), (21, 6), (21, 18), (12.5, 18), (14.5, 13), (11.5, 11.5)))
icon("broken-view-linked", move(BROKEN, 0, 3), UP_RIGHT)
icon("broken-out-section", S("M11 4H6A2 2 0 0 0 4 6V18A2 2 0 0 0 6 20H18A2 2 0 0 0 20 18V16.25M11.5 9.5L17 4M13 13L20 6M18 13L20 11"))
icon("section-view", S("M20 5.25H7A2 2 0 0 0 5 7.25V16.75A2 2 0 0 0 7 18.75H20M17.75 3L20 5.25L17.75 7.5M17.75 16.5L20 18.75L17.75 21"))
icon("drawing-aligned-section", S("M20 5.25H5.5V12L10.5 18.75H20M17.75 3L20 5.25L17.75 7.5M17.75 16.5L20 18.75L17.75 21"))
icon("section-flip-back", arrow((12, 12), (4, 4), 4), S("M13 20L20 13"))
icon("detail-view", clear(S("M4 10V18A2 2 0 0 0 6 20H15A2 2 0 0 0 17 18V15.5M4 10A2 2 0 0 1 6 8H7"), ring(14.75, 9.25, 5.25)))
icon("detail-view-linked", clear(ring(10, 14, 6), UP_RIGHT), S("M10 14H10.01"))
icon("crop-view", S("M7 3.5V17H20.5M3.5 7H17V20.5"))
icon("projection-first-angle", S("M4 8.5L10 6V18L4 15.5Z"), ring(16.75, 12, 3.25))
icon("projection-third-angle", ring(7.25, 12, 3.25), S("M14 8.5L20 6V18L14 15.5Z"))
icon("display-states", S("M12 4L20 8L12 12L4 8ZM4 12L12 16L20 12M4 16L12 20L20 16"))
icon("callout-part", dots((4.25, 6), (4.25, 12), (4.25, 18), r=1.25), S("M8.25 6H20M8.25 12H8.3M8.25 18H8.3"), S("M16 10.5L20 12.8V17.4L16 19.7L12 17.4V12.8Z"))
icon("callout-instance", S("M8.5 4L12.4 6.25V10.75L8.5 13L4.6 10.75V6.25Z"), poly((16.25, 12), (20.6, 14.5), (20.6, 19), (16.25, 21.5), (11.9, 19), (11.9, 14.5)))
icon("balloon", ring(14, 10, 6.5), S("M4 20L9.4 14.6M12.75 8L14.25 7V13"))
icon("callout", ring(14.5, 9.5, 6), S("M5.5 18.5L10.25 13.75M13.5 7.9L14.75 7V12"), dot(5.25, 18.75))
icon("insp-weld", S("M4 10.5H20L15.5 6M7 10.5V18L14.5 10.5"))


# ---------- variables and Feature Studios ----------
VALUE_TOP = move(VALUE, 0, -7.75)
icon("variable", S("M6.5 4.5A12 12 0 0 0 6.5 19.5M17.5 4.5A12 12 0 0 1 17.5 19.5M9.25 9.25L14.75 14.75M14.75 9.25L9.25 14.75"))
icon("create-variable", VALUE_TOP, plus(12, 18.25, 2.25))
icon("insert-variable", VALUE_TOP, S("M12 15.5V20.25M9.5 17.75L12 20.25L14.5 17.75"))
icon("auto-variable-reference", VALUE_TOP, S("M9.25 18L11.25 20L15.25 16", "success"))
LENS = ring(10.5, 10.5, 6.5) + S("M15.1 15.1L20 20")
icon("query-variable", S("M6.5 4.5A12 12 0 0 0 6.5 19.5M17.5 4.5A12 12 0 0 1 17.5 19.5"), ring(11.5, 11.5, 2.75), S("M13.5 13.5L15.25 15.25"))
CURLY = S("M8 4H7.5A2.5 2.5 0 0 0 5 6.5V9.5L3.5 12L5 14.5V17.5A2.5 2.5 0 0 0 7.5 20H8M16 4H16.5A2.5 2.5 0 0 1 19 6.5V9.5L20.5 12L19 14.5V17.5A2.5 2.5 0 0 1 16.5 20H16")
icon("fs-error fs-notices-error", CURLY, S("M12 7.5V12.25", "danger"), F("M10.75 16.25a1.25 1.25 0 1 0 2.5 0a1.25 1.25 0 1 0 -2.5 0Z", "danger"))
icon("fs-notices", CURLY, S("M9 12.25L11.25 14.5L15 9.75"))
icon("fs-info", ring(12, 12, 8.5), S("M12 11.75V16"), dot(12, 8, 1.25))
PULSE = S("M7.5 12H9.5L11 9L13.25 15L14.5 12H16.5")
icon("fs-monitor", SHEET, PULSE)
icon("page-profile", S("M3.75 12H7L10 5L14 19L17 12H20.25"))
icon("fs-snip-math", S("M13.5 5H21M13.5 9.75H21M13.5 14.5H21M13.5 19.25H21"), S("M3 12.5L5.25 18L9.5 6.5"))
icon("page-code-function", S("M12.5 4.75C10.6 3.8 9.3 4.7 8.95 6.75L6.7 17.6C6.35 19.5 5.2 20.4 3.75 20M5 10.25H11.5"), S("M14.25 12.5L20 19M20 12.5L14.25 19"))

# ---------- lens, tick, clock, turning ----------
icon("cm-driven", LENS, S("M10.5 13V8M8.25 10L10.5 7.75L12.75 10"))
icon("cm-solved dp-inspection inspection-item", LENS, S("M8 10.75L9.75 12.5L13 8.75"))
icon("cm-errors", LENS, S("M10.5 7.25V9.75", "danger"), F("M9.3 13.5a1.2 1.2 0 1 0 2.4 0a1.2 1.2 0 1 0 -2.4 0Z", "danger"))
icon("sketch-diagnostics", LENS, S("M10.5 7.25V9.75"), dot(10.5, 13.5, 1.2))
icon("page-search", LENS)
icon("inspection-hide", clear(LENS, S("M4 20L20 4")))
icon("check-repeat", S("M4 8L7.5 11.5L13.5 4.5"), S("M11.75 14H17A3 3 0 0 1 17 20H12.5M14 11.75L11.75 14L14 16.25"))
TURN = arc_arrow((12, 12), 8, -20, -325, 3.5)
BACK = S("M4.75 8.6A8 8 0 1 1 4 12.5M4.5 4.25V8.5H8.75")
icon("history recent", BACK, S("M12 8.75V12.5L14.75 14.25"))
ROUND = S("M19.25 8.6A8 8 0 1 0 20 12.5M19.5 4.25V8.5H15.25")
icon("auto-version", ROUND, dot(12, 12, 2))
icon("hide-auto-versions", clear(ROUND, S("M4.5 4.5L19.5 19.5")))
icon("rotation-reverse", arc_arrow((12, 13.25), 7, 150, 390, 3.25, True))
HALVES = S("M4 11A8 8 0 0 1 18.5 7.4M19 4V7.75H15.25M20 13A8 8 0 0 1 5.5 16.6M5 20V16.25H8.75")
icon("sync-view", HALVES, dot(12, 12, 2.25))
icon("release-auto-obsolete", HALVES, poly((12, 8.5), (15, 14), (9, 14), r=0.6))
icon("page-recent", ring(12, 12, 8.5), S("M12 7V12.25L15.25 14.25"))
icon("regen-timer", ring(12, 13.75, 6.5), S("M10 3.75H14M12 10.75V13.75M18.75 5.75L19.5 6.5"))
icon("performance", ring(14.25, 13.25, 6.25), S("M12.5 3.5H16M14.25 10.5V13.25M3.75 9.25H5.5M3.5 13.25H4.5M3.75 17.25H5.5"))

# ---------- files, exchange, trash, calendar ----------
CAP = S("M5 9.5V6A2 2 0 0 1 7 4H12.67A2 2 0 0 1 14.09 4.59L18.75 9.25")


def letter(c, x, w):
    """A capital's line, `w` wide between its lines' middles, from `x` on, between 14.5 and 20.9."""
    e, m, k = x + w, x + w / 2, x + w - 1.6
    bowl = f"A1.6 1.7 0 0 1 {n(k)} 17.9H{n(x)}"
    return {
        "3": f"M{n(x)} 14.5H{n(e)}L{n(m)} 17.1H{n(e - 1.9)}A1.9 1.9 0 0 1 {n(e - 1.9)} 20.9H{n(x)}",
        "B": f"M{n(x)} 17.7H{n(k)}A1.6 1.6 0 0 1 {n(k)} 20.9H{n(x)}V14.5H{n(k - 0.2)}A1.6 1.6 0 0 1 {n(k - 0.2)} 17.7",
        "D": f"M{n(x)} 14.5V20.9H{n(x + 0.7)}A{n(w - 0.7)} 3.2 0 0 0 {n(x + 0.7)} 14.5Z",
        "F": f"M{n(e)} 14.5H{n(x)}V20.9M{n(x)} 17.7H{n(e - 0.6)}",
        "G": f"M{n(e - 0.3)} 15A{n(w / 2)} 2 0 0 0 {n(x)} 16.5V18.9A{n(w / 2)} 2 0 0 0 {n(e)} 18.9V18.4H{n(m + 0.4)}",
        "J": f"M{n(e)} 14.5V18.9A{n(w / 2)} 2 0 0 1 {n(x)} 19.2",
        "L": f"M{n(x)} 14.5V20.9H{n(e)}",
        "M": f"M{n(x)} 20.9V14.5L{n(m)} 18.2L{n(e)} 14.5V20.9",
        "P": f"M{n(x)} 20.9V14.5H{n(k)}{bowl}",
        "S": f"M{n(e)} 15.4A{n(w / 2)} 1.6 0 0 0 {n(m)} 14.5A{n(w / 2)} 1.6 0 0 0 {n(m)} 17.7A{n(w / 2)} 1.6 0 0 1 {n(m)} 20.9A{n(w / 2)} 1.6 0 0 1 {n(x)} 20",
        "T": f"M{n(x)} 14.5H{n(e)}M{n(m)} 14.5V20.9",
        "V": f"M{n(x)} 14.5L{n(m)} 20.9L{n(e)} 14.5",
        "W": f"M{n(x)} 14.5V20.9L{n(m)} 17.2L{n(e)} 20.9V14.5",
        "X": f"M{n(x)} 14.5L{n(e)} 20.9M{n(e)} 14.5L{n(x)} 20.9",
        "Z": f"M{n(x)} 14.5H{n(e)}L{n(x)} 20.9H{n(e)}",
    }[c]


def word(t):
    w = 3.7 if len(t) == 3 else 4.2
    x = 12 - (len(t) * w + (len(t) - 1) * 3.5) / 2
    return S("".join(letter(c, x + i * (w + 3.5), w) for i, c in enumerate(t)))


for _names, _text in {"file-cad export-step": "STP", "file-stl export-stl": "STL", "file-3mf": "3MF", "file-pdf": "PDF", "file-dwg": "DWG",
                      "file-dwt": "DWT", "file-pvz": "PVZ", "file-sw": "SW", "file-x_b": "XB", "file-x_t": "XT", "file-jt": "JT"}.items():
    icon(_names, CAP, word(_text))
BIN = S("M4 7.5H20M9 7.5V5.5A1.5 1.5 0 0 1 10.5 4H13.5A1.5 1.5 0 0 1 15 5.5V7.5M6 7.5L7 18.2A2 2 0 0 0 9 20H15A2 2 0 0 0 17 18.2L18 7.5M10.25 11.5V15.75M13.75 11.5V15.75")
icon("delete menu-delete page-trash", BIN)
MONTH = box(4, 5.5, 20, 20) + S("M8 3.75V5.5M16 3.75V5.5M4 10.5H20")
icon("calendar", MONTH, S("M8 15.24V15.26M12 15.24V15.26M16 15.24V15.26"))
icon("note-date", MONTH, block(12.5, 13.5, 16.5, 17))
TRAY = S("M4 15V18A2 2 0 0 0 6 20H18A2 2 0 0 0 20 18V15")
icon("page-import import import-file", TRAY, arrow((12, 4), (12, 15), 3.5))
icon("export", TRAY, arrow((12, 15), (12, 4), 3.5))
OPEN_BOX = S("M7.5 9H6A2 2 0 0 0 4 11V18A2 2 0 0 0 6 20H18A2 2 0 0 0 20 18V11A2 2 0 0 0 18 9H16.5")
icon("page-open open-document", OPEN_BOX, arrow((12, 15), (12, 3.5), 3.5))
icon("dwg-insert", OPEN_BOX, arrow((12, 3.5), (12, 15), 3.5))
icon("page-code-import", CURLY, S("M12 7.5V15.5M9 12.75L12 15.75L15 12.75"))
icon("import-foreign", clear(box(7, 7, 20, 20), S("M4 4H9.5A4 4 0 0 1 13.5 8V15M10.5 12.5L13.5 15.5L16.5 12.5")))
icon("camera", S("M4 9A2 2 0 0 1 6 7H7.75L9.5 4.5H14.5L16.25 7H18A2 2 0 0 1 20 9V18A2 2 0 0 1 18 20H6A2 2 0 0 1 4 18Z"), ring(12, 13, 3))
icon("calculate-button", box(5, 4, 19, 20), S("M8.75 8.25H15.25"), dots((9.25, 12), (14.75, 12), (9.25, 16), (14.75, 16), r=1.25))

# ---------- history: versions, branches, releases ----------
icon("branch", S("M6.5 20V6.5M6.5 16A4 4 0 0 1 10.5 12H13.5A4 4 0 0 0 17.5 8V7"), dots((6.5, 6), (17.5, 6), r=2.5))
icon("page-workspace", S("M6.5 18V6M6.5 16A4 4 0 0 1 10.5 12H13.5A4 4 0 0 0 17.5 8V7"), dots((6.5, 5.75), (17.5, 5.75), (6.5, 18.25), r=2.5))
icon("merge", S("M7 20V4M7 6A10 10 0 0 0 17 16"), dot(17, 16, 2.5))
icon("merge-both", ring(7, 5.75, 2.75), S("M7 8.5V20M7 8.5A5 5 0 0 0 12 13.5H13A4.5 4.5 0 0 1 17.5 18V20"))
icon("legend-workspace", ring(12, 12, 3.5), S("M12 3.75V5M12 19V20.25"))
icon("list-versioned", S("M12 4V20"), dot(12, 12, 4.5))
icon("version", dot(12, 12, 4), S("M12 3.75V5.5M12 18.5V20.25"))
icon("legend-release-candidate-pin", S("M12 8.5L17 16.5H7Z"), S("M12 3.75V4.5M12 20V20.25"))
icon("legend-obsoletion", poly((10.5, 7.5), (18.5, 21), (2.5, 21), r=1.2), dot(18.5, 5.5, 2.5))
RELEASE = S("M11.5 4.5L19.75 19H3.75Z")
icon("release-create", clear(RELEASE, plus(17.5, 17.5)))
icon("release-drafts", clear(RELEASE, PEN_SIGN))
icon("release-obsolete", clear(RELEASE, cross(17.75, 17.75)))
icon("instances-newer-version", block(3, 3, 10, 10, r=1.2), block(3, 14, 10, 21, r=1.2), arrow((16.25, 20), (16.25, 4), 3.75))

# ---------- people, pages, lists, signs ----------
icon("user-avatar page-owned", ring(12, 7.5, 3.5), S("M5 20A4.5 4.5 0 0 1 9.5 15.5H14.5A4.5 4.5 0 0 1 19 20"))
icon("page-user src-owned", ring(12, 12, 8.5), dot(12, 9.1, 2.4), S("M7.4 17.5A4.8 4.8 0 0 1 16.6 17.5"))
icon("help help-dot help-faint help-filled help-gray help-outline page-help", ring(12, 12, 8.5), S("M9.5 9.75C9.5 8.25 10.5 7.25 12 7.25S14.5 8.25 14.5 9.65C14.5 11.3 12 11.4 12 13"), dot(12, 16.75, 1.25))
icon("page-home", S("M4 11.25L12 4.5L20 11.25M6.5 9.25V18A2 2 0 0 0 8.5 20H15.5A2 2 0 0 0 17.5 18V9.25M12 15.5V20"))
icon("page-grid", block(3, 3, 11, 11, r=1.5), block(13, 3, 21, 11, r=1.5), block(3, 13, 11, 21, r=1.5), block(13, 13, 21, 21, r=1.5))
icon("page-code-outline", S("M5 4V14.75A2 2 0 0 0 7 16.75H9.5M5 7.75H9.5"), block(12.5, 4.5, 21, 11, r=1.2), block(12.5, 13.5, 21, 20, r=1.2))
icon("treelist", S("M8.5 5H20M5 5V17A2 2 0 0 0 7 19H8M5 12H8M11.5 12H20M11.5 19H20"))
TAG = S("M4 6A2 2 0 0 1 6 4H11.2A2 2 0 0 1 12.6 4.6L19.4 11.4A2 2 0 0 1 19.4 14.2L14.2 19.4A2 2 0 0 1 11.4 19.4L4.6 12.6A2 2 0 0 1 4 11.2Z") + dot(8.5, 8.5, 1.5)
icon("tag page-label", TAG)
icon("page-label-add", clear(TAG, plus(17.75, 17.75)))
icon("lock", box(5, 11, 19, 20), S("M8 11V8A4 4 0 0 1 16 8V11"), dot(12, 15.5, 1.5))
icon("unlock", box(5, 11, 19, 20), S("M8 11V8A4 4 0 0 1 15.6 6.2"), dot(12, 15.5, 1.5))
icon("pin", S("M9 4H15M10 4V9.5L7 13.5H17L14 9.5V4M12 13.5V20.25"))
icon("rename", S("M11.5 7H6A2 2 0 0 0 4 9V15A2 2 0 0 0 6 17H11.5M14 4H19M16.5 4V20M14 20H19"))
icon("repair", F("M20.6 7.1A5.6 5.6 0 0 1 13.2 13.4L7.3 19.8A2.2 2.2 0 0 1 4.2 16.7L10.6 10.8A5.6 5.6 0 0 1 16.9 3.4A0.5 0.5 0 0 1 17.1 4.2L14.6 6.7V9.4H17.3L19.8 6.9A0.5 0.5 0 0 1 20.6 7.1Z"))
icon("format-painter", box(4, 4, 16, 9), S("M16 6.5H20V12.5H12V15"), block(10.25, 15, 13.75, 21))
icon("labs", S("M9 4H15M10 4V9.5L5.2 17.2A1.8 1.8 0 0 0 6.7 20H17.3A1.8 1.8 0 0 0 18.8 17.2L14 9.5V4M6.6 15H17.4"))
icon("labs-blue", toned(ICONS["labs"], "accent"))
icon("unlink", S("M10 7.5L12.2 5.3A4.6 4.6 0 0 1 18.7 11.8L16.5 14M14 16.5L11.8 18.7A4.6 4.6 0 0 1 5.3 12.2L7.5 10M4.5 4.5L6 6M18 18L19.5 19.5"))
icon("flow", S("M4 14C6 7 9.5 7 11.5 12S16 17.5 18.5 8.5"), head((18.5, 8.25), -74, 3.25))
icon("appearance drawing-styles", S("M12 3.5A8.5 8.5 0 0 0 12 20.5C13.6 20.5 14.2 19.4 13.8 18.2C13.3 16.6 14.2 15.25 15.9 15.25H17.5A3 3 0 0 0 20.5 12.2C20.5 7.3 16.7 3.5 12 3.5Z"), dots((7.75, 13), (9.25, 8.5), (14, 7.75), r=1.35))
icon("add-appearance", arc((12, 12), 8.5, 95, 350), dots((7.75, 13), (9.25, 8.5), (14, 7.75), r=1.35), plus(17.5, 17.5))
icon("note-strike", S("M4 12H20M16 7.25A3.4 3.4 0 0 0 12.6 4.5H11.25A3.25 3.25 0 0 0 8 7.5M8 16.75A3.4 3.4 0 0 0 11.4 19.5H12.75A3.25 3.25 0 0 0 16 16.5"))
icon("note-text-format", S("M3.75 18L7.6 5.5L11.45 18M5 14H10.2"), ring(17.1, 15.1, 2.9), S("M20 12.2V18"))
icon("material-library", S("M5 4V20M9.75 8V20M14.25 4V20M18 8L20 20"))
icon("material", poly((9.6, 4), (14.4, 4), (16.25, 11), (7.75, 11), r=0.7), poly((4.6, 13), (9.4, 13), (11.2, 20), (2.8, 20), r=0.7), poly((14.6, 13), (19.4, 13), (21.2, 20), (12.8, 20), r=0.7))
icon("mass-properties", poly((6.5, 9), (17.5, 9), (20.75, 20.75), (3.25, 20.75), r=1.5), ring(12, 6, 2.75))
icon("com-indicator", ring(12, 12, 8.5), F("M12 12V3.5A8.5 8.5 0 0 1 20.5 12ZM12 12V20.5A8.5 8.5 0 0 1 3.5 12Z"))
icon("where-used menu-where-used", block(3, 3.5, 10, 9.5, r=1), block(14, 3.5, 21, 9.5, r=1), block(8.5, 14.5, 15.5, 20.5, r=1), S("M6.5 9V12H17.5V9M12 12V15"))
icon("page-new-feature", clear(S("M10.5 5L17 8.75V16.25L10.5 20L4 16.25V8.75Z"), plus(18, 5.75)))
icon("insp-derived", poly((15.25, 9.5), (20.75, 12.6), (20.75, 18.4), (15.25, 21.5), (9.75, 18.4), (9.75, 12.6), r=1), S("M4 14V8A3 3 0 0 1 7 5H12.5M10 2.95L12.5 5L10 7.05"))

# ---------- mates and tools ----------
icon("cm-external", block(3, 13, 11, 21, r=1.2), arrow((13, 11), (20, 4), 4.25))
icon("cm-internal", block(3, 13, 11, 21, r=1.2), arrow((20, 4), (13, 11), 4.25))
icon("list-fixed", block(4, 4, 20, 9, r=1.2), S("M4 12.5H20M9 12.5L5 19.5M14.5 12.5L10.5 19.5M20 12.5L16 19.5"))
icon("list-grounded", S("M4 13H20M9 13L5 20M14.5 13L10.5 20M20 13L16 20"), arrow((12, 3.75), (12, 9.25), 3))
icon("mate-limits", S("M4 4V20M20 4V20M7.5 12H16.5"), dot(12, 12, 2.75))
icon("mate-limit-cone", S("M5 4.5L12 20L19 4.5M12 4V10.25"))
icon("realign-mate-dialog", S("M5 4V19H20"), arc_arrow((5, 19), 10.5, -69, -21, 3.25))
icon("show-mates", S("M8 5H16"), dots((6.5, 5), (17.5, 5), r=2), EYE_AT(12, 15.25))
icon("show-preview", SHEET, arrow((12, 15.25), (12, 8.75), 3))
icon("snap-mode", S("M4 20V12A8 8 0 0 1 20 12V20H15V12A3 3 0 0 0 9 12V20ZM4 15.5H9M15 15.5H20"))
_BOARD = box(6, 6, 18, 18) + S("M9.5 3.5V6M14.5 3.5V6M9.5 18V20.5M14.5 18V20.5M3.5 9.5H6M3.5 14.5H6M18 9.5H20.5M18 14.5H20.5")
icon("pcb-start", box(4, 4, 20, 20), S("M9 9H13A2 2 0 0 1 15 11V15"), dots((8.75, 9), (15, 15.25), r=1.9))
icon("pcb-end", _BOARD, S("M9.5 12.25L11.25 14L14.5 10.25"))
_BARS = lambda a, b: toned(block(6, 2.5, 18, 8.5, r=1.2) + block(8.5, 15.5, 15.5, 21.5, r=1.2), a) + toned(block(2.5, 10.25, 21.5, 13.75, r=1.2), b)
icon("stack-closest", _BARS("primary", "accent"))
icon("stack-furthest", _BARS("accent", "primary"))

# ---------- turning round, zooming, pictures ----------
icon("flip-direction", S("M4.5 12.5L11.5 19.5"), arrow((8, 16), (19.5, 4.5), 4.5))
icon("flip-direction-opposite", S("M12.5 4.5L19.5 11.5"), arrow((16, 8), (4.5, 19.5), 4.5))
icon("flip-circular", arc_arrow((12, 15.25), 8, 180, 340, 3.75), dot(12, 15.25))
icon("flip-circular-opposite", arc_arrow((12, 15.25), 8, 360, 200, 3.75), dot(12, 15.25))
icon("insp-text-align", S("M4 19L8 8L12 19M5.6 15H10.4"), arrow((15.75, 19), (19, 5), 3))
icon("perf-graphics", S("M7.5 4.5H16.5L20.25 9.5L12 20L3.75 9.5ZM3.75 9.5H20.25"))
icon("zoom-fit", S("M4 8V6A2 2 0 0 1 6 4H8M16 4H18A2 2 0 0 1 20 6V8M20 16V18A2 2 0 0 1 18 20H16M8 20H6A2 2 0 0 1 4 18V16"), block(7.5, 7.5, 16.5, 16.5, r=1.5))
icon("orthographic", S("M4 5V19"), box(8, 5, 20, 19))
icon("perspective", S("M4 9V15"), outline((8, 7), (20, 4), (20, 20), (8, 17)))
icon("zones-horizontal", box(4, 4, 20, 20), S("M9.25 8V10M9.25 14V16M14.75 8V10M14.75 14V16"))
icon("zones-vertical", box(4, 4, 20, 20), S("M8 9.25H10M14 9.25H16M8 14.75H10M14 14.75H16"))
icon("image", SHEET, dot(9, 9.75, 1.5), poly((13.75, 9.5), (17.5, 16.5), (7, 16.5), r=0.8))

# ---------- drawings that only lose their pale tone (flat.py `retone`) ----------
RETONED = """
hatch-region ac-function ac-unit add-custom-features analysis-tools arc-length-dim auto-size bell cell-size-cols-equal
cell-size-rows-equal centerline-edge center-point-arc change-version checkbox-input collinear compare concentric curvature
custom-feature dp-annotations elliptical-arc flip fs-snip-e fs-snip-op fs-snip-p fs-snip-q fs-snip-sketch function hide-merges
inserted-version-update instance-list-view legend-change legend-release-pin legend-version link
merge-card-keep-x merge-card-merge merge-card-replace midpoint note-align-center note-align-justify note-align-left
note-align-right note-line-spacing note-list-bullets note-list-letters note-list-numbers note note-underline
note-valign-bottom note-valign-middle note-valign-top open-external origin page-code-symbol page-collapse-all page-expand-all
page-format page-list page-sort page-tiles parallel part-number perf-system point reorder-items-button reset-default rollback
section-flip section-view-linked select-box shortcut-reset sketch-circular-pattern sketch-flip-horizontal sketch-flip-vertical
sketch-linear-pattern slot sort-asc sort-desc src-public symmetric tm-detailed tm-list tm-sort use version-graph wire-body
zoom-window
""".split() + [f"hatch-{i}-{k}" for i, m in ((0, 9), (1, 14), (2, 31)) for k in range(m)]
