UI string tables: `<code>.tsv` (an `i18n::LANGUAGES` code), one `English\tTranslation`
per line (`\n`, `\t` and `\\` escaped). Keys are the English UI texts (`crate::i18n::tr`
and the render-time lookup). Generated from Onshape's locale files by
`scripts/gen-i18n-tables.py`; don't edit by hand. Only one thing is taken out: a long text, or one naming Onshape, that
no source file has (the app's test `i18n_in_use` names such rows).

`own-<code>.tsv` is written by hand: the translations of our own texts (the tools' descriptions), in the same format.
`places-<code>.tsv` too: words that mean something else at one place (`line: Solid`), read by `i18n::word`.
They win over the generated tables. A changed English text changes its key here too, in every language.
Where ours replaces a text of Onshape's, both stand in `tools/ui-parity/own_words.tsv`, for the comparison with its recordings.

`guide-<code>.tsv`, also by hand: the lines of `assets/help/user-guide.md` without their list or heading mark (a heading that is
one of the app's words needs no row). The test `the_guide_is_translated_line_by_line` names what is missing or no longer used.
