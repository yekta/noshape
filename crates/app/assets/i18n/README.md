UI string tables: `<code>.tsv` (an `i18n::LANGUAGES` code), one `English\tTranslation`
per line (`\n`, `\t` and `\\` escaped). Keys are the English UI texts (`crate::i18n::tr`
and the render-time lookup). Generated from Onshape's locale files by
`scripts/gen-i18n-tables.py`; don't edit by hand.

`own-<code>.tsv` is written by hand: the translations of our own texts (the tools' descriptions), in the same format.
They win over the generated tables. A changed English text changes its key here too, in every language.
Where ours replaces a text of Onshape's, both stand in `tools/ui-parity/own_words.tsv`, for the comparison with its recordings.
