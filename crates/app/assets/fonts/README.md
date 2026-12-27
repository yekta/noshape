# UI font

Onshape's UI font is Flama (commercial). noshape bundles Roboto, the closest
freely licensed match (see docs/ONSHAPE_UI_SPEC.md section 2.1).

| File | Source | Licence |
|---|---|---|
| DMSans-Regular/Medium/SemiBold/Bold.ttf (the `light` and `dark` themes): static weights at optical size 14 with tabular figures added, made by `tools/fonts/make-ui-font.py` | github.com/google/fonts `ofl/dmsans/DMSans[opsz,wght].ttf` | SIL OFL 1.1, `OFL-DMSans.txt` |
| NoshapeSymbols.ttf (tolerance, hole and note symbols and the interface's arrows and marks, where the system has no symbol font): made by `tools/fonts/make-symbol-font.py` from the drawing's own stroke glyphs and its `INTERFACE` table | Noshape | ours |
| Roboto-Regular/Medium/Bold/Italic/BoldItalic.ttf | github.com/googlefonts/roboto (v2.138, `src/hinted`) | Apache 2.0, `LICENSE-Roboto.txt` |
| Roboto-LightItalic.ttf (input placeholders: Onshape's `::placeholder` is italic 300) | github.com/googlefonts/roboto (v2.138, `src/hinted`) | Apache 2.0, `LICENSE-Roboto.txt` |
| Roboto-SemiBold.ttf | Roboto v3 (Fontsource static 600 instance, Latin) | SIL OFL 1.1, `OFL-Roboto-SemiBold.txt` |
| Inconsolata-Regular/Bold.ttf (measure values: Onshape's `.measurement-value` is `Inconsolata, Monospace` 14 px / 600, which picks the Bold face) | github.com/googlefonts/Inconsolata (v3.000 release, `fonts_ttf.zip`) | SIL OFL 1.1, `OFL-Inconsolata.txt` |
