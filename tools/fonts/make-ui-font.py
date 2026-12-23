"""Makes the UI font's files from Google Fonts' variable DM Sans (OFL): one file per weight, with tabular figures
(`tnum`), which DM Sans lacks, so numbers line up in columns and don't jump while they change.

    python3 tools/fonts/make-ui-font.py "DMSans[opsz,wght].ttf" crates/app/assets/fonts
"""

import sys
from pathlib import Path

from fontTools.otlLib.builder import buildLookup, buildSingleSubstSubtable
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables import otTables
from fontTools.varLib.instancer import instantiateVariableFont

WEIGHTS = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}
OPTICAL_SIZE = 14
FAMILY = "DM Sans"


def tabular_figures(font):
    glyphs, metrics, names = font.getGlyphSet(), font["hmtx"], font.getBestCmap()
    digits = [names[ord(c)] for c in "0123456789"]
    width = sorted(metrics[d][0] for d in digits)[len(digits) // 2]
    made = {}
    for digit in digits:
        outline = DecomposingRecordingPen(glyphs)
        glyphs[digit].draw(outline)
        pen = TTGlyphPen(None)
        shift = round((width - metrics[digit][0]) / 2)
        outline.replay(TransformPen(pen, (1, 0, 0, 1, shift, 0)))
        made[digit] = pen.glyph()
    for digit, glyph in made.items():
        name = f"{digit}.tf"
        font.setGlyphOrder(font.getGlyphOrder() + [name])
        font["glyf"][name] = glyph
        glyph.recalcBounds(font["glyf"])
        metrics[name] = (width, glyph.xMin)
    add_feature(font, digits)


def add_feature(font, digits):
    gsub = font["GSUB"].table
    gsub.LookupList.Lookup.append(buildLookup([buildSingleSubstSubtable({d: f"{d}.tf" for d in digits})]))
    gsub.LookupList.LookupCount = len(gsub.LookupList.Lookup)
    feature = otTables.Feature()
    feature.FeatureParams = None
    feature.LookupListIndex = [gsub.LookupList.LookupCount - 1]
    feature.LookupCount = 1
    record = otTables.FeatureRecord()
    record.FeatureTag = "tnum"
    record.Feature = feature
    gsub.FeatureList.FeatureRecord.append(record)
    gsub.FeatureList.FeatureCount = len(gsub.FeatureList.FeatureRecord)
    at = gsub.FeatureList.FeatureCount - 1
    for script in gsub.ScriptList.ScriptRecord:
        systems = [script.Script.DefaultLangSys] + [r.LangSys for r in script.Script.LangSysRecord]
        for system in filter(None, systems):
            system.FeatureIndex.append(at)
            system.FeatureCount = len(system.FeatureIndex)


def main(source, out):
    for weight, style in WEIGHTS.items():
        font = instantiateVariableFont(TTFont(source), {"wght": weight, "opsz": OPTICAL_SIZE}, inplace=True)
        tabular_figures(font)
        plain = style in ("Regular", "Bold")
        family = FAMILY if plain else f"{FAMILY} {style}"
        for id, text in {1: family, 2: style if plain else "Regular", 4: f"{FAMILY} {style}", 6: f"DMSans-{style}", 16: FAMILY, 17: style}.items():
            font["name"].setName(text, id, 3, 1, 0x409)
        font["OS/2"].usWeightClass = weight
        font.save(Path(out) / f"DMSans-{style}.ttf")


if __name__ == "__main__":
    main(*sys.argv[1:])
