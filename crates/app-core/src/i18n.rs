//! UI language (My account › Preferences › Language) and the string table.
//!
//! Strings are keyed by their English text, as Onshape's bundle does: `tr("Save
//! language")` returns the current language's text, or the English key when
//! the table has none. Tables are `assets/i18n/<code>.tsv` (`English\tTranslated`
//! per line, `\n` / `\t` escaped), loaded on first use of a language; the texts
//! we wrote ourselves are in `own-<code>.tsv`.
//! The language is stored with the preferences; changing it re-renders every
//! window (live: the page reloads in the new language).
//!
//! Plain UI text is translated where it's drawn: the patched gpui looks every
//! `&str` / `String` / `SharedString` text child up in the current table
//! (`gpui_kit::set_text_translator`). User-authored text (document, tab,
//! part, feature… names, notes, properties) must render through
//! [`crate::ui::user_text`], which the lookup skips: a part named "Extrude"
//! stays "Extrude" in every language.
//!
//! QA: `NOSHAPE_PSEUDO_LOCALE=1` translates every plain text to `⟦text⟧`,
//! and `NOSHAPE_I18N_LOG=<file>` logs each painted text, where, and whether
//! it was looked up (the guard `scripts/qa-i18n-user-text.sh` checks that
//! user content never is).

use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Onshape's languages, in its select's order (live prefs, behaviours "My
/// account › Preferences"): (code, name as listed).
pub const LANGUAGES: [(&str, &str); 9] = [
    ("zh-TW", "繁體中文"),
    ("fr", "Français"),
    ("en", "English"),
    ("de", "Deutsch"),
    ("zh-CN", "简体中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("es", "Español"),
    ("it", "Italiano"),
];

/// The default language.
pub const DEFAULT: &str = "en";

#[derive(rust_embed::RustEmbed)]
#[folder = "../app/assets"]
#[include = "i18n/*.tsv"]
struct Tables;

static CURRENT: RwLock<&'static str> = RwLock::new(DEFAULT);
static TABLES: OnceLock<RwLock<HashMap<&'static str, &'static HashMap<String, String>>>> = OnceLock::new();

/// Set when the user picks another language, for what isn't drawn anew with the windows (the Mac's app menu).
pub struct LanguageChosen;

impl gpui_kit::Global for LanguageChosen {}

/// The current language code.
pub fn current() -> &'static str {
    *CURRENT.read().unwrap_or_else(|e| e.into_inner())
}

/// Switch the UI language (a code of [`LANGUAGES`]; unknown codes mean English).
pub fn set_current(code: &str) {
    let code = LANGUAGES.iter().map(|(c, _)| *c).find(|c| *c == code).unwrap_or(DEFAULT);
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = code;
    install_translator(code);
}

fn install_translator(code: &str) {
    if std::env::var_os("NOSHAPE_PSEUDO_LOCALE").is_some() {
        gpui_kit::set_text_translator(Some(pseudo));
    } else if code == DEFAULT {
        gpui_kit::set_text_translator(None);
    } else {
        gpui_kit::set_text_translator(Some(lookup));
    }
    // New features are named in the language ("Linear austragen 1", "Fest 1").
    noshape_model::default_names::set_localizer((code != DEFAULT).then_some(default_name as noshape_model::default_names::Localizer));
    if let Some(path) = std::env::var_os("NOSHAPE_I18N_LOG") {
        let _ = LOG.set(std::sync::Mutex::new((std::fs::File::create(path).ok(), Default::default())));
        gpui_kit::set_translated_text_log(Some(log_text));
    }
}

/// The current table's text for a UI string: the string itself, else a
/// formatted text matching one of its `__name__` templates ("Parts (3)" by
/// "Parts (__numberOfParts__)" → "Bauteile (3)").
fn lookup(english: &str) -> Option<&'static str> {
    let code = current();
    if let Some(t) = table(code).get(english) {
        return Some(t.as_str());
    }
    if !english.chars().any(char::is_alphabetic) {
        return None;
    }
    formatted(code, english)
}

/// A table entry with `__name__` placeholders: its literal pieces around
/// them, their names, and the translation.
struct Template {
    pieces: Vec<String>,
    names: Vec<String>,
    text: String,
}

impl Template {
    fn parse(english: &str, text: &str) -> Option<Self> {
        let mut pieces = Vec::new();
        let mut names = Vec::new();
        let mut rest = english;
        while let Some(at) = rest.find("__") {
            let end = rest[at + 2..].find("__")? + at + 2;
            let name = &rest[at + 2..end];
            if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return None;
            }
            pieces.push(rest[..at].to_string());
            names.push(name.to_string());
            rest = &rest[end + 2..];
        }
        pieces.push(rest.to_string());
        // Only templates with words around the values ("__a__ __b__" would
        // match any text).
        (!names.is_empty() && pieces.iter().any(|p| p.chars().any(char::is_alphabetic))).then(|| Self { pieces, names, text: text.to_string() })
    }

    /// The translation of `s` if it's this template filled in (values
    /// non-empty, each up to the next piece's first occurrence).
    #[cfg(test)]
    fn fill(&self, s: &str) -> Option<String> {
        self.fill_with(s, |_, _| None)
    }

    /// [`Template::fill`], a type or label value ("Hide other __label__":
    /// "planes") in the language too through `word` (live: "Andere
    /// „Ebenen“ ausblenden"), and so an error's message (true); names stay as they are.
    fn fill_with(&self, s: &str, word: impl Fn(&str, bool) -> Option<String>) -> Option<String> {
        let mut rest = s.strip_prefix(self.pieces[0].as_str())?;
        let mut values = Vec::with_capacity(self.names.len());
        for (i, piece) in self.pieces[1..].iter().enumerate() {
            let last = i + 2 == self.pieces.len();
            let at = if last {
                rest.len().checked_sub(piece.len()).filter(|&at| rest.is_char_boundary(at) && rest[at..] == **piece)?
            } else if piece.is_empty() {
                return None;
            } else {
                rest.char_indices().skip(1).find(|(at, _)| rest[*at..].starts_with(piece.as_str()))?.0
            };
            if at == 0 {
                return None;
            }
            values.push(&rest[..at]);
            rest = &rest[at + piece.len()..];
        }
        let mut out = self.text.clone();
        for (name, value) in self.names.iter().zip(values) {
            let lower = name.to_lowercase();
            let counts = lower.starts_with("number") || (lower.ends_with("count") && lower != "account");
            if counts && !value.contains(|c: char| c.is_ascii_digit()) {
                return None;
            }
            let message = lower.ends_with("message") || matches!(lower.as_str(), "error" | "reason" | "warning");
            let typed = (message || lower.ends_with("label") || lower.contains("type")).then(|| word(value, message)).flatten();
            out = out.replace(&format!("__{name}__"), typed.as_deref().unwrap_or(value));
        }
        Some(out)
    }
}

/// The templates of a language, by their first character (None: they start
/// with a value), and the formatted texts looked up so far.
struct Formatted {
    templates: HashMap<Option<char>, Vec<Template>>,
    seen: HashMap<String, Option<&'static str>>,
}

static FORMATTED: OnceLock<std::sync::Mutex<HashMap<&'static str, Formatted>>> = OnceLock::new();

impl Formatted {
    fn new(code: &'static str) -> Self {
        let mut templates: HashMap<Option<char>, Vec<Template>> = HashMap::new();
        for (english, text) in table(code).iter().filter(|(k, _)| k.contains("__")) {
            if let Some(t) = Template::parse(english, text) {
                templates.entry(t.pieces[0].chars().next()).or_default().push(t);
            }
        }
        // The most specific first: "Edit __name__…" before "Edit __aliasName__".
        for list in templates.values_mut() {
            // Ties: the generic `__name__` before a specific value
            // ("Delete __name__" → „…“ löschen, not "Delete __companyType__"), then by name, so that one always wins.
            list.sort_by_key(|t| (std::cmp::Reverse(t.pieces.iter().map(|p| p.chars().count()).sum::<usize>()), !t.names.iter().all(|n| n == "name"), std::cmp::Reverse(t.names.clone())));
        }
        Formatted { templates, seen: HashMap::new() }
    }

    /// `s` in the language: by a template, by its label before a count or a shortcut, or sentence by sentence;
    /// of these the one that leaves the fewest English words, as "Select __companyType__" fits any "Select …".
    fn translate(&self, texts: &HashMap<String, String>, s: &str) -> Option<String> {
        // Spacing around a text (a no-break space before a link) stays around its translation.
        let trimmed = s.trim();
        if let Some(t) = texts.get(trimmed).filter(|_| trimmed.len() != s.len()) {
            return Some(s.replacen(trimmed, t, 1));
        }
        let word = |w: &str, message: bool| texts.get(w).cloned().or_else(|| message.then(|| self.translate(texts, w)).flatten());
        let by_template = [s.chars().next(), None].iter().filter_map(|k| self.templates.get(k)).flatten().find_map(|t| t.fill_with(s, word));
        // "Mate features (2)" → "Verknüpfungs-Features (2)", "Extrude (shift+e)" → "Linear austragen (shift+e)" (live).
        let by_label = || {
            let (label, suffix) = s.strip_suffix(')')?.rsplit_once(" (")?;
            (!suffix.is_empty() && suffix.len() <= 20 && !suffix.contains(' ')).then_some(())?;
            texts.get(label).map(|t| format!("{t} ({suffix})"))
        };
        let by_sentence = || {
            let (first, rest) = s.split_once(". ").filter(|(_, rest)| rest.starts_with(char::is_uppercase))?;
            let known = |s: &str| texts.get(s).cloned().or_else(|| self.translate(texts, s));
            let (first, rest) = (known(&format!("{first}."))?, known(rest)?);
            Some(if first.ends_with('。') { first + &rest } else { format!("{first} {rest}") })
        };
        if by_template.as_ref().is_some_and(|t| english_words(s, t) == 0) {
            return by_template;
        }
        [by_template, by_label(), by_sentence()].into_iter().flatten().min_by_key(|t| english_words(s, t))
    }
}

/// How many plain words of `english` its translation still has.
fn english_words(english: &str, translation: &str) -> usize {
    let words = |s: &str| -> Vec<String> { s.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect() };
    let plain = |w: &String| w.len() > 2 && w.chars().all(|c| c.is_ascii_lowercase()) && w.contains(['a', 'e', 'i', 'o', 'u']);
    let left = words(translation);
    words(english).iter().filter(|w| plain(w) && left.contains(w)).count()
}

/// [`lookup`] of a formatted text, by the language's templates.
fn formatted(code: &'static str, s: &str) -> Option<&'static str> {
    let mut all = FORMATTED.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let f = all.entry(code).or_insert_with(|| Formatted::new(code));
    if let Some(hit) = f.seen.get(s) {
        return *hit;
    }
    let hit = marked(code, s).or_else(|| f.translate(table(code), s));
    // Each distinct text is kept (and its translation leaked) once; the
    // texts a session formats are few (counts, names).
    let hit: Option<&'static str> = hit.map(|t| &*Box::leak(t.into_boxed_str()));
    if f.seen.len() < 20_000 {
        f.seen.insert(s.to_string(), hit);
    }
    hit
}

/// A word of the table with a sign behind it: a value's label ("Area:"), or a shortcut that has a note ("Line*").
fn marked(code: &'static str, s: &str) -> Option<String> {
    let word = s.strip_suffix([':', '*'])?;
    let gap = if code == "fr" && s.ends_with(':') { " " } else { "" };
    table(code).get(word).map(|t| format!("{t}{gap}{}", &s[word.len()..]))
}

/// Whether a UI text is built from a template around an entity's name
/// ("Show dependencies of __name__ …", "Create Drawing of __name__…"),
/// not a fixed label: live context menus cut those with "…" on one line
/// and wrap the fixed ones (behaviours "ui2 (10-24 08:40)"). Judged by the
/// German table, the most complete; a label or type value ("Hide all
/// __label__") doesn't count as a name.
pub fn names_an_entity(english: &str) -> bool {
    const CODE: &str = "de";
    if table(CODE).contains_key(english) || !english.contains(' ') {
        return false;
    }
    // Live puts these two together from the word and the name ("Unterdrücken Part 1 <1>"): no text of the table has them.
    if english.starts_with("Suppress ") || english.starts_with("Unsuppress ") {
        return true;
    }
    let mut all = FORMATTED.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let f = all.entry(CODE).or_insert_with(|| Formatted::new(CODE));
    let named = |t: &&Template| t.names.iter().any(|n| {
        let lower = n.to_lowercase();
        !(lower == "label" || lower.ends_with("label") || lower.contains("type"))
    });
    [english.chars().next(), None].iter().filter_map(|k| f.templates.get(k)).flatten().filter(named).any(|t| t.fill_with(english, |_, _| None).is_some())
}

/// QA pseudo-locale: every plain text shows as `⟦text⟧` (interned).
fn pseudo(english: &str) -> Option<&'static str> {
    static SEEN: OnceLock<std::sync::Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    if english.trim().is_empty() || english.starts_with('⟦') {
        return None;
    }
    let mut seen = SEEN.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    Some(*seen.entry(english.to_string()).or_insert_with(|| Box::leak(format!("⟦{english}⟧").into_boxed_str())))
}

/// The `NOSHAPE_I18N_LOG` file and the lines written so far (each text is
/// painted every frame; it's logged once per place).
type TextLog = (Option<std::fs::File>, std::collections::HashSet<String>);
static LOG: OnceLock<std::sync::Mutex<TextLog>> = OnceLock::new();

/// One painted text for the QA log: `x  y  w  h  T|U  text`, `T` for plain
/// text (looked up in the table), `U` for user text (never).
fn log_text(text: &str, b: gpui_kit::Bounds<gpui_kit::Pixels>, looked_up: bool) {
    use std::io::Write as _;
    if let Some(Ok(mut log)) = LOG.get().map(|m| m.lock()) {
        let line = format!("{}\t{}\t{}\t{}\t{}\t{}", f32::from(b.origin.x).round(), f32::from(b.origin.y).round(), f32::from(b.size.width).round(), f32::from(b.size.height).round(), if looked_up { 'T' } else { 'U' }, text.replace('\n', " "));
        let (file, seen) = &mut *log;
        if let Some(f) = file.as_mut()
            && seen.insert(line.clone())
        {
            let _ = writeln!(f, "{line}");
        }
    }
}

/// A text naming a stored entity ("Face of Extrude 1"): translated only by
/// a `__name__` template, keeping the name as it is ("Fläche von Extrude
/// 1"); never looked up whole, as the text may be just a name.
pub fn filled(text: &str) -> Option<String> {
    let code = current();
    if code == DEFAULT || !text.contains(' ') {
        return None;
    }
    // A selection chip "Edge of Extrude 1" (live bundle buildDisplayName):
    // "__selectionName__ of __featureNodeDisplayName__", the entity word in
    // the server strings ("Kante von Extrude 1", "Extrude 1 の 面").
    if let Some((word, name)) = text.split_once(" of ")
        && let Some(local) = default_name(word)
        && let Some(t) = table(code).get("__selectionName__ of __featureNodeDisplayName__")
    {
        return Some(t.replace("__selectionName__", local).replace("__featureNodeDisplayName__", name));
    }
    let mut all = FORMATTED.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let f = all.entry(code).or_insert_with(|| Formatted::new(code));
    // Only templates that open with words ("Face of __featureName__"): one
    // starting with a value ("__a__ on __b__") could rewrite a bare name.
    let first = text.chars().next();
    let word = |w: &str, _| table(code).get(w).cloned();
    f.templates.get(&first)?.iter().filter(|t| t.pieces[0].chars().any(char::is_alphabetic)).find_map(|t| t.fill_with(text, word))
}

/// Onshape's template `key` filled in as it builds a text, in the UI
/// language: label values translated as words ("Hide all __label__" with
/// "instances" → "Alle „Instanzen“ ausblenden", where the table's own
/// "Hide all instances" lacks the quotes live shows). The result is drawn
/// as it is (no English key looks like it).
pub fn template(key: &str, args: &[(&str, &str)]) -> String {
    let code = current();
    let localized = code != DEFAULT;
    let mut out = if localized { table(code).get(key).cloned().unwrap_or_else(|| key.to_string()) } else { key.to_string() };
    for (name, value) in args {
        let word = localized.then(|| table(code).get(*value).cloned()).flatten();
        out = out.replace(&format!("__{name}__"), word.as_deref().unwrap_or(value));
    }
    out
}

/// A feature type's name in the UI language, as the server strings have it
/// ("Extrude" → "Linear austragen"; English otherwise).
pub fn type_name(english: &str) -> String {
    if current() == DEFAULT {
        return english.to_string();
    }
    default_name(english).unwrap_or(english).to_string()
}

/// A feature dialog's string (parameter label, enum option, group name) in
/// the UI language: as the localised feature specs have it (`specs-<code>.tsv`;
/// live keeps a spec string in English when the spec does), else as the UI
/// text. Render the result with [`crate::ui::spec_text`] (never looked up
/// again).
pub fn spec(english: &str) -> String {
    if current() == DEFAULT {
        return english.to_string();
    }
    let table = side_table("specs", current());
    match table.get(english) {
        Some(t) => t.clone(),
        None => lookup(english).unwrap_or(english).to_string(),
    }
}

/// `english` in the current language where it means something of its own at one `place`: a "line" is "Solid" in other
/// words than a body (`places-<code>.tsv`, "line: Solid"). Without such a row it is translated where it's drawn.
pub fn word(place: &str, english: &'static str) -> &'static str {
    if current() == DEFAULT {
        return english;
    }
    side_table("places", current()).get(&format!("{place}: {english}")).map_or(english, String::as_str)
}

/// The current language's base for a new feature's default name
/// (`names-<code>.tsv`: Part Studio features as the `server` strings, mates
/// as their mate type, see `scripts/gen-i18n-tables.py`); also the entity
/// words of selection chips ("Edge"); None: English.
fn default_name(english: &str) -> Option<&'static str> {
    side_table("names", current()).get(english).map(|s| s.as_str())
}

/// The user guide's line `english`, without its list or heading mark, in the language `code` (`guide-<code>.tsv`; a
/// heading that is one of the app's words stands in the app's table).
pub fn guide_line(code: &'static str, english: &str) -> Option<&'static str> {
    side_table("guide", code).get(english).map(String::as_str).or_else(|| entry(code, english))
}

/// The user guide's `text` (Markdown) in the current language.
pub fn guide(text: &str) -> String {
    let code = current();
    if code == DEFAULT {
        return text.to_string();
    }
    let line = |line: &str| {
        let (mark, words) = line.split_at(line.len() - line.trim_start_matches(['#', '-', ' ']).len());
        format!("{mark}{}", guide_line(code, words).unwrap_or(words))
    };
    text.lines().map(line).collect::<Vec<_>>().join("\n")
}

/// The table `<kind>-<code>.tsv`, read when first asked for.
fn side_table(kind: &'static str, code: &'static str) -> &'static HashMap<String, String> {
    type Tables = HashMap<(&'static str, &'static str), &'static HashMap<String, String>>;
    static SIDE: OnceLock<RwLock<Tables>> = OnceLock::new();
    let tables = SIDE.get_or_init(Default::default);
    if let Some(t) = tables.read().unwrap_or_else(|e| e.into_inner()).get(&(kind, code)) {
        return t;
    }
    let parsed: &'static HashMap<String, String> = Box::leak(Box::new(load(&format!("{kind}-{code}"))));
    tables.write().unwrap_or_else(|e| e.into_inner()).insert((kind, code), parsed);
    parsed
}

fn table(code: &'static str) -> &'static HashMap<String, String> {
    let tables = TABLES.get_or_init(Default::default);
    if let Some(t) = tables.read().unwrap_or_else(|e| e.into_inner()).get(code) {
        return t;
    }
    let mut parsed = load(code);
    parsed.extend(load(&format!("own-{code}")));
    let parsed: &'static HashMap<String, String> = Box::leak(Box::new(parsed));
    tables.write().unwrap_or_else(|e| e.into_inner()).insert(code, parsed);
    parsed
}

fn load(code: &str) -> HashMap<String, String> {
    let unescape = |s: &str| {
        let mut out = String::with_capacity(s.len());
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        }
        out
    };
    Tables::get(&format!("i18n/{code}.tsv"))
        .and_then(|f| String::from_utf8(f.data.into_owned()).ok())
        .map(|text| text.lines().filter_map(|l| l.split_once('\t')).map(|(k, v)| (unescape(k), unescape(v))).collect())
        .unwrap_or_default()
}

/// The UI text for `english` in the current language.
pub fn tr(english: &str) -> String {
    let code = current();
    if code == DEFAULT {
        return english.to_string();
    }
    table(code).get(english).cloned().unwrap_or_else(|| english.to_string())
}

/// The UI text for a text with values in it ("3 parts"), by its template, for a place that can't hold it alone.
pub fn tr_filled(english: &str) -> String {
    if current() == DEFAULT {
        return english.to_string();
    }
    lookup(english).unwrap_or(english).to_string()
}

/// The UI text for a sentence about `name`, and where the name stands in it, so that it can be drawn in bold (the name
/// itself is never translated).
pub fn tr_named(sentence: impl Fn(&str) -> String, name: &str) -> (String, Vec<std::ops::Range<usize>>) {
    const NAME: char = '\u{1a}';
    let text = tr_filled(&sentence(NAME.encode_utf8(&mut [0; 4])));
    let mut parts = text.split(NAME);
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut places = Vec::new();
    for part in parts {
        places.push(out.len()..out.len() + name.len());
        out.push_str(name);
        out.push_str(part);
    }
    (out, places)
}

/// Where the UI text `shown` holds the app's word `word` (a button's name), as the button has it or in small letters.
pub fn place_of(shown: &str, word: &str) -> Option<std::ops::Range<usize>> {
    let word = tr(word);
    [word.to_lowercase(), word].iter().find_map(|word| shown.find(word.as_str()).map(|at| at..at + word.len()))
}

/// A window's title: `place` (a fixed text) and the app's name.
pub fn window_title(place: &str) -> String {
    format!("{} — Noshape", tr(place))
}

/// The entry of `english` in the table of `code`; for tests that guard a screen's texts.
pub fn entry(code: &'static str, english: &str) -> Option<&'static str> {
    table(code).get(english).map(String::as_str).filter(|t| !t.is_empty())
}

/// The languages that have no text for `english`, by itself or by a template; for tests. In a language with letters of
/// its own, a text that keeps an English word has none.
pub fn missing(english: &str) -> Vec<&'static str> {
    let own_letters = |code: &str| ["ja", "ko", "zh-CN", "zh-TW"].contains(&code);
    let known = |code: &'static str| entry(code, english).is_some() || formatted(code, english).is_some_and(|t| !own_letters(code) || english_words(english, t) == 0);
    LANGUAGES.iter().map(|(code, _)| *code).filter(|code| *code != DEFAULT && !known(code)).collect()
}

/// `english` has its own entry in the table of `code`.
#[cfg(test)]
pub(crate) fn translated(code: &'static str, english: &str) -> bool {
    entry(code, english).is_some_and(|t| t != english)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_the_key_and_the_fallback() {
        set_current("en");
        assert_eq!(tr("Save language"), "Save language");
        set_current("xx");
        assert_eq!(current(), "en");
        assert_eq!(LANGUAGES.iter().position(|(c, _)| *c == DEFAULT), Some(2));
    }

    #[test]
    fn menu_labels_around_names_are_told_from_fixed_ones() {
        assert!(names_an_entity("Create Drawing of skb analysis asm…"));
        assert!(names_an_entity("Show dependencies of Extrude 1…"));
        assert!(!names_an_entity("Show dependencies…"));
        assert!(!names_an_entity("Add mate connector to instance origin…"));
        assert!(!names_an_entity("Hide all instances"));
        assert!(names_an_entity("Suppress Part 1 <1>"));
        assert!(names_an_entity("Unsuppress Part 1 <1>"));
        assert!(!names_an_entity("Suppress"));
    }

    #[test]
    fn formatted_texts_match_templates() {
        let t = Template::parse("Parts (__numberOfParts__)", "Bauteile (__numberOfParts__)").unwrap();
        assert_eq!(t.fill("Parts (12)").as_deref(), Some("Bauteile (12)"));
        assert_eq!(t.fill("Parts ()"), None);
        assert_eq!(t.fill("Parts 12"), None);
        let t = Template::parse("Features (__shownCount__ of __featureCount__)", "Features (__shownCount__ von __featureCount__)").unwrap();
        assert_eq!(t.fill("Features (3 of 8)").as_deref(), Some("Features (3 von 8)"));
        assert!(Template::parse("__a__ __b__", "x").is_none(), "no words: would match anything");
        assert_eq!(Template::parse("Edit __name__", "Modifier __name__").unwrap().fill("Edit Extrude 1").as_deref(), Some("Modifier Extrude 1"));
        // A label value is translated, a name isn't.
        let t = Template::parse("Hide other __label__", "Andere „__label__“ ausblenden").unwrap();
        assert_eq!(t.fill_with("Hide other planes", |w, _| (w == "planes").then(|| "Ebenen".to_string())).as_deref(), Some("Andere „Ebenen“ ausblenden"));
        let t = Template::parse("Edit __name__…", "„__name__“ bearbeiten …").unwrap();
        assert_eq!(t.fill_with("Edit planes…", |_, _| Some("x".into())).as_deref(), Some("„planes“ bearbeiten …"));
    }

    #[test]
    fn a_counted_label_translates_its_label() {
        assert_eq!(formatted("de", "Mate features (2)"), Some("Verknüpfungs-Features (2)"));
        assert_eq!(formatted("de", "Extrude (shift+e)"), Some("Linear austragen (shift+e)"));
        assert_eq!(formatted("de", "Mate features\u{a0}"), Some("Verknüpfungs-Features\u{a0}"));
        assert_eq!(formatted("de", "Redo (ctrl+y/shift+cmd+z)"), Some("Wiederholen (ctrl+y/shift+cmd+z)"));
        // An error's message is translated inside its line.
        assert_eq!(formatted("de", "Fillet 1 did not regenerate properly: Error regenerating."), Some("Fillet 1 wurde nicht richtig neu generiert: Fehler beim Neuaufbau."));
        // A label the table has is translated whole, not by a template that fits any label.
        assert_eq!(formatted("de", "Snap mode (shift+s)"), table("de").get("Snap mode").map(|t| &*format!("{t} (shift+s)").leak()));
        // A value's label, and a shortcut with a note: the word's own translation and the sign.
        assert_eq!(formatted("de", "Area:"), Some("Fläche:"));
        assert_eq!(formatted("fr", "Area:"), Some("Aire :"));
        assert_eq!(formatted("de", "Dimension*"), Some("Bemaßung*"));
        // What a brackets' template says about a name leaves the name.
        assert_eq!(formatted("de", "Extrude (Suppressed)"), Some("Extrude (unterdrückt)"));
    }

    #[test]
    fn no_translation_stays_half_english() {
        // Each used to be filled into a template for any name: "a vertex を選択".
        for text in ["Select a vertex", "Could not open document: 7", "Select point to create isoparametric curve.", "Import failed: the files could not be read in 7 s."] {
            assert_eq!(missing(text), Vec::<&str>::new(), "{text}");
        }
        assert_eq!(missing("Select the wrong words"), ["zh-TW", "zh-CN", "ja", "ko"], "a template fits it, and leaves its words");
        assert_eq!(english_words("Row 7: fields like {part.name} and `noshape` (shift+r)", "7 行: {part.name} fields (shift+r)"), 1);
    }

    #[test]
    fn several_sentences_are_translated_one_by_one() {
        let both = "No documents available. Select a vertex";
        assert_eq!(formatted("de", both), Some("Keine Dokumente verfügbar. Einen Scheitelpunkt auswählen"));
        assert_eq!(formatted("ja", both).map(|t| t.contains(' ')), Some(false));
        for message in ["Standard content component failed to solve. Enter a valid number.", "Insertable standard content failed to generate. This size can't be built."] {
            assert_eq!(missing(message), Vec::<&str>::new(), "{message}");
        }
    }

    /// A failed feature's row: the sentence around its error and the error itself.
    #[test]
    fn a_failed_features_error_is_translated() {
        let failed = |error: &str| format!("Fillet 1 did not regenerate properly: {error}");
        assert_eq!(formatted("de", &failed("Failed to fillet selections.")), Some("Fillet 1 wurde nicht richtig neu generiert: Die Auswahl konnte nicht verrundet werden."));
        for error in ["Overlapping fillets.", "Sheet metal model cannot be unfolded.", "Mate connector was deleted or is suppressed", "The Feature Studio no longer defines \"Slot\""] {
            assert_eq!(missing(error), Vec::<&str>::new(), "{error}");
            assert_eq!(missing(&failed(error)), Vec::<&str>::new(), "{error}");
        }
    }

    #[test]
    fn every_language_has_its_table() {
        for (code, _) in LANGUAGES.iter().filter(|(c, _)| *c != DEFAULT) {
            assert!(load(code).len() > 5000, "{code}");
        }
        assert_eq!(load("de").get("Default geometry").map(String::as_str), Some("Standardgeometrie"));
        assert_eq!(load("fr").get("Extrude").map(String::as_str), Some("Extruder"));
    }

    /// A text we wrote ourselves stands in every language, and so does a word with a place of its own.
    #[test]
    fn our_own_texts_are_in_every_language() {
        let codes = || LANGUAGES.iter().map(|(c, _)| *c).filter(|c| *c != DEFAULT);
        let places = |code| side_table("places", code);
        for key in codes().flat_map(|code| places(code).keys()) {
            assert_eq!(codes().find(|code| !places(code).contains_key(key)), None, "{key}");
        }
        for key in codes().flat_map(|code| load(&format!("own-{code}")).into_keys()) {
            assert_eq!(codes().find(|code| entry(code, &key).is_none()), None, "{key}");
        }
        assert_eq!(places("de").get("line: Solid").map(String::as_str), Some("Durchgezogen"));
    }

    #[test]
    fn entity_texts_keep_their_names() {
        let t = Template::parse("Face of __featureName__", "Fläche von __featureName__").unwrap();
        assert_eq!(t.fill("Face of Extrude 1").as_deref(), Some("Fläche von Extrude 1"));
        // Templates opening with a value never apply to entity texts.
        let t = Template::parse("__annotationType__ on __partName__", "__annotationType__ für __partName__").unwrap();
        assert!(!t.pieces[0].chars().any(char::is_alphabetic));
    }

    #[test]
    fn dialogs_take_the_feature_specs_strings() {
        // Live German Extrude: "Formschräge" (the UI text has "Entwurf"),
        // "Tiefe"; a spec string the spec leaves English stays English.
        let de = load("specs-de");
        assert_eq!(de.get("Draft").map(String::as_str), Some("Formschräge"));
        assert_eq!(de.get("Depth").map(String::as_str), Some("Tiefe"));
        assert_eq!(de.get("Move").map(String::as_str), Some("Move"));
        assert_eq!(load("de").get("Draft").map(String::as_str), Some("Entwurf"));
    }

    #[test]
    fn default_names_follow_their_sources() {
        // Live: Part Studio features as the server strings, mates as their
        // mate type (German "Verrundung 1", "Fest 1"; Japanese "固定 1").
        let de = load("names-de");
        assert_eq!(de.get("Fillet").map(String::as_str), Some("Verrundung"));
        assert_eq!(de.get("Fastened").map(String::as_str), Some("Fest"));
        assert_eq!(de.get("Mate connector").map(String::as_str), Some("Verknüpfungsverbindung"));
        assert_eq!(load("names-ja").get("Fastened").map(String::as_str), Some("固定"));
    }

    /// A modelling tool is called the same in the toolbar and its search as in the names of its features.
    #[test]
    fn a_tool_is_named_as_its_features() {
        for (code, _) in LANGUAGES.iter().filter(|(c, _)| *c != DEFAULT) {
            let names = load(&format!("names-{code}"));
            for tool in ["Draft", "Rib", "Shell", "Loft", "Sweep", "Hole"] {
                let Some(name) = names.get(tool) else { continue };
                assert_eq!(table(code).get(tool), Some(name), "{code}: {tool}");
            }
        }
        assert_eq!(table("zh-CN").get("Draft").map(String::as_str), Some("拔模"));
    }
}
