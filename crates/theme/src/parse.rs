//! Theme files: TOML to flat dotted keys, inheritance, references, and the tokens read out of them. Every problem names its
//! file, line and key, and all of a file's problems are reported at once.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use toml::de::{DeTable, DeValue};

use crate::listed::{Kind, Listed};
use crate::{Color, Theme, shipped_source};

#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub file: String,
    /// 1-based; 0 when the problem has no line (a missing key).
    pub line: usize,
    pub key: String,
    pub message: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.file)?;
        if self.line > 0 {
            write!(f, ":{}", self.line)?;
        }
        if !self.key.is_empty() {
            write!(f, ": {}", self.key)?;
        }
        write!(f, ": {}", self.message)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeError {
    pub problems: Vec<Problem>,
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, p) in self.problems.iter().enumerate() {
            write!(f, "{}{p}", if i > 0 { "\n" } else { "" })?;
        }
        Ok(())
    }
}

impl std::error::Error for ThemeError {}

#[derive(Clone, Debug)]
enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
    List(Vec<Value>),
    Table(BTreeMap<String, Value>),
    Other(&'static str),
}

impl Value {
    fn from_toml(v: &DeValue<'_>) -> Value {
        match v {
            DeValue::String(s) => Value::Text(s.to_string()),
            DeValue::Integer(i) if i.radix() == 10 => number(i.as_str()),
            DeValue::Integer(_) => Value::Other("a hexadecimal number (write colours as \"#rrggbb\")"),
            DeValue::Float(f) => number(f.as_str()),
            DeValue::Boolean(b) => Value::Bool(*b),
            DeValue::Datetime(_) => Value::Other("a date"),
            DeValue::Array(a) => Value::List(a.iter().map(|v| Value::from_toml(v.get_ref())).collect()),
            DeValue::Table(t) => Value::Table(t.iter().map(|(k, v)| (k.get_ref().to_string(), Value::from_toml(v.get_ref()))).collect()),
        }
    }

    #[cfg(test)]
    fn written(&self) -> String {
        match self {
            Value::Text(s) => s.clone(),
            Value::List(l) => l.iter().map(Value::written).collect::<Vec<_>>().join(", "),
            Value::Table(t) => format!("{{ {} }}", t.iter().map(|(k, v)| format!("{k} = {}", v.written())).collect::<Vec<_>>().join(", ")),
            other => other.describe(),
        }
    }

    fn describe(&self) -> String {
        match self {
            Value::Text(s) => format!("\"{s}\""),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::List(_) => "a list".into(),
            Value::Table(_) => "a table".into(),
            Value::Other(what) => (*what).into(),
        }
    }
}

fn number(text: &str) -> Value {
    match text.replace('_', "").parse::<f64>() {
        Ok(n) if n.is_finite() => Value::Number(n),
        _ => Value::Other("not a finite number"),
    }
}

#[derive(Clone, Debug)]
struct Entry {
    value: Value,
    file: Arc<str>,
    line: usize,
}

type Entries = BTreeMap<String, Entry>;

fn line_of(source: &str, at: usize) -> usize {
    source.as_bytes()[..at.min(source.len())].iter().filter(|b| **b == b'\n').count() + 1
}

fn flatten(table: &DeTable<'_>, prefix: &str, file: &Arc<str>, source: &str, out: &mut Entries) {
    for (key, value) in table {
        let name = join(prefix, key.get_ref());
        match value.get_ref() {
            DeValue::Table(t) => flatten(t, &name, file, source, out),
            v => {
                out.insert(name, Entry { value: Value::from_toml(v), file: file.clone(), line: line_of(source, key.span().start) });
            }
        }
    }
}

pub(crate) fn join(prefix: &str, field: &str) -> String {
    let field = field.replace('_', "-");
    if prefix.is_empty() { field } else { format!("{prefix}.{field}") }
}

/// The file's own keys over those of the themes it extends.
fn load(file: &str, source: &str, find: &dyn Fn(&str) -> Option<String>, chain: &mut Vec<String>) -> Result<Entries, ThemeError> {
    let fail = |line, key: &str, message: String| ThemeError { problems: vec![Problem { file: file.into(), line, key: key.into(), message }] };
    let table = DeTable::parse(source).map_err(|e| fail(e.span().map_or(0, |s| line_of(source, s.start)), "", e.message().trim().replace('\n', ", ")))?;
    let mut own = Entries::new();
    flatten(table.get_ref(), "", &file.into(), source, &mut own);
    let Some(extends) = own.remove("extends") else { return Ok(own) };
    let Value::Text(base) = &extends.value else {
        return Err(fail(extends.line, "extends", format!("expected a theme's name, found {}", extends.value.describe())));
    };
    if chain.contains(base) {
        return Err(fail(extends.line, "extends", format!("\"{base}\" extends this theme in turn")));
    }
    let Some(text) = find(base) else {
        return Err(fail(extends.line, "extends", format!("there is no theme \"{base}\"")));
    };
    chain.push(base.clone());
    let mut all = load(base, &text, find, chain)?;
    all.extend(own);
    Ok(all)
}

/// Reads a theme. `file` is its name in messages and what a theme that extends it calls it; `find` gives the source of
/// a theme by name.
pub fn parse(file: &str, source: &str, find: &dyn Fn(&str) -> Option<String>) -> Result<Theme, ThemeError> {
    let entries = load(file, source, find, &mut vec![file.to_string()])?;
    let mut r = Reader::new(file, entries);
    let theme = Theme::read(&mut r, "");
    r.check_palette();
    r.check_references();
    r.check_unknown();
    match theme {
        Some(theme) if r.problems.is_empty() => Ok(theme),
        _ => Err(ThemeError { problems: r.problems }),
    }
}

/// Reads a theme file of the user's own: its name and what it changes of Light or Dark. `id` is its file's name.
pub(crate) fn parse_own(id: &str, source: &str, find: &dyn Fn(&str) -> Option<String>) -> Result<Theme, ThemeError> {
    let fault = |key: &str, message: &str| ThemeError { problems: vec![Problem { file: id.into(), line: 0, key: key.into(), message: message.into() }] };
    let mut chain = vec![id.to_string()];
    let mut entries = load(id, source, find, &mut chain)?;
    if !chain.iter().any(|name| name == "light") {
        return Err(fault("extends", "must name the theme it changes: extends = \"light\" or extends = \"dark\""));
    }
    if entries.get("name").is_some_and(|e| &*e.file != id) {
        entries.remove("name");
    }
    let named = entries.contains_key("name");
    if !named {
        let name = id.trim_end_matches(".toml").to_string();
        entries.insert("name".into(), Entry { value: Value::Text(name), file: id.into(), line: 0 });
    }
    // A file that changes the selected fill alone keeps its colour under the pointer.
    let own = |key: &str| entries.get(key).is_some_and(|e| shipped_source(&e.file).is_none());
    if own("state.selected") && !own("state.selected-hover") {
        entries.insert("state.selected-hover".into(), Entry { value: Value::Text("state.selected".into()), file: id.into(), line: 0 });
    }
    let mut r = Reader::new(id, entries);
    let theme = Theme::read(&mut r, "");
    r.check_palette();
    r.check_references();
    r.check_unknown();
    r.check_limits(id);
    if let Some(theme) = &theme
        && theme.panel.style != crate::PanelStyle::Floating
    {
        r.note("panel.style", "must stay \"floating\": docked panels are the Classic look's".into());
    }
    match theme {
        Some(theme) if r.problems.is_empty() => Ok(theme),
        _ => Err(ThemeError { problems: r.problems }),
    }
}

/// Every key of the shipped theme `name` with its value as written.
#[cfg(test)]
pub(crate) fn written(name: &str) -> BTreeMap<String, String> {
    let find = crate::shipped_source;
    let entries = load(name, &find(name).unwrap(), &find, &mut vec![name.to_string()]).unwrap();
    entries.into_iter().map(|(key, e)| (key, e.value.written())).collect()
}

/// The least and the most a number of an own theme may be, by its key: beyond them the window can't be used.
fn limits(key: &str) -> (f64, f64) {
    let part = |name: &str| key.split('.').any(|p| p == name || p.ends_with(&format!("-{name}")));
    if part("weight") {
        (100., 900.)
    } else if part("opacity") {
        (0., 1.)
    } else if key.starts_with("font.size.") || (key.starts_with("size.") && (part("text") || part("icon"))) {
        (6., 64.)
    } else if key.starts_with("size.") && part("height") {
        (12., 128.)
    } else {
        (0., 2000.)
    }
}

/// A value of a theme, read by its dotted key. `None` once the problem is noted.
pub(crate) trait Token: Sized {
    fn read(r: &mut Reader, key: &str) -> Option<Self>;

    /// Adds the keys it is read from; `says` is what their field says of them.
    fn list(key: &str, says: &str, out: &mut Vec<Listed>);
}

pub(crate) struct Reader {
    file: String,
    entries: Entries,
    used: BTreeSet<String>,
    problems: Vec<Problem>,
    /// Keys whose reference can't be read: the key, what it refers to, why.
    referring: Vec<(String, String, String)>,
    /// Every colour read, by its key (`tests::classic_draws_v0_4_111s_colours`).
    #[cfg(test)]
    colors: BTreeMap<String, Color>,
}

/// Every colour of a shipped theme by its dotted key, `bridge-hex` with its old colours too.
#[cfg(test)]
pub(crate) fn colors(name: &str) -> BTreeMap<String, Color> {
    let find = crate::shipped_source;
    let entries = load(name, &find(name).unwrap(), &find, &mut vec![name.to_string()]).unwrap();
    let mut r = Reader::new(name, entries);
    Theme::read(&mut r, "").unwrap();
    r.colors
}

/// Why a value can't be read.
enum Fault {
    Here(String),
    /// What it refers to, by its key, can't be read as what this key needs.
    Elsewhere(String, String),
    Circle,
}

impl From<String> for Fault {
    fn from(message: String) -> Fault {
        Fault::Here(message)
    }
}

impl From<&str> for Fault {
    fn from(message: &str) -> Fault {
        Fault::Here(message.into())
    }
}

/// References may follow each other this far; a longer chain is a circle.
const MAX_REFERENCES: usize = 16;

impl Reader {
    fn new(file: &str, entries: Entries) -> Reader {
        Reader {
            file: file.into(),
            entries,
            used: BTreeSet::new(),
            problems: Vec::new(),
            referring: Vec::new(),
            #[cfg(test)]
            colors: BTreeMap::new(),
        }
    }

    fn note(&mut self, key: &str, message: String) {
        let (file, line) = self.entries.get(key).map_or((self.file.clone(), 0), |e| (e.file.to_string(), e.line));
        self.problems.push(Problem { file, line, key: key.into(), message });
    }

    fn take(&mut self, key: &str) -> Option<Value> {
        self.used.insert(key.into());
        let value = self.entries.get(key).map(|e| e.value.clone());
        if value.is_none() {
            self.note(key, "is missing".into());
        }
        value
    }

    fn noted<T>(&mut self, key: &str, result: Result<T, Fault>) -> Option<T> {
        match result {
            Ok(value) => return Some(value),
            Err(Fault::Here(message)) => self.note(key, message),
            Err(Fault::Circle) => self.note(key, "refers to itself".into()),
            Err(Fault::Elsewhere(at, message)) => self.referring.push((key.into(), at, message)),
        }
        None
    }

    /// Reads what a reference names, a palette colour (`gray.200`) or any other key (`text.primary`), with `read`.
    fn follow<T>(&self, name: &str, depth: usize, read: impl Fn(&Value, usize) -> Result<T, Fault>) -> Result<T, Fault> {
        if depth > MAX_REFERENCES {
            return Err(Fault::Circle);
        }
        let found = [format!("palette.{name}"), name.to_string()].into_iter().find_map(|key| self.entries.get(&key).map(|e| (key, &e.value)));
        let (at, value) = found.ok_or_else(|| format!("there is no \"{name}\" to refer to"))?;
        read(value, depth + 1).map_err(|fault| match fault {
            Fault::Here(message) | Fault::Elsewhere(_, message) => Fault::Elsewhere(at, message),
            Fault::Circle => Fault::Circle,
        })
    }

    fn color(&self, value: &Value, depth: usize) -> Result<Color, Fault> {
        let Value::Text(text) = value else { return Err(format!("expected a colour, found {}", value.describe()).into()) };
        let (base, alpha) = match text.split_once('/') {
            Some((base, alpha)) => (base.trim(), Some(alpha.trim())),
            None => (text.trim(), None),
        };
        let color = if base.starts_with('#') {
            Color::parse(base).ok_or_else(|| format!("\"{base}\" isn't a colour: write #rgb, #rrggbb or #rrggbbaa"))?
        } else {
            self.follow(base, depth, |v, d| self.color(v, d))?
        };
        let Some(alpha) = alpha else { return Ok(color) };
        let a = match (alpha.strip_suffix('%'), alpha.parse::<f64>()) {
            (Some(percent), _) => percent.trim().parse::<f64>().map_err(|_| format!("\"{alpha}\" isn't an opacity"))? / 100.0,
            (None, Ok(n)) => n,
            (None, Err(_)) => self.follow(alpha, depth, |v, d| self.number(v, d))?,
        };
        if !(0.0..=1.0).contains(&a) {
            return Err(format!("the opacity \"{alpha}\" isn't between 0 and 1 (or 0% and 100%)").into());
        }
        Ok(color.with_alpha(a as f32))
    }

    /// One part of a sum: a key, or a number.
    fn part(&self, part: &str, depth: usize) -> Result<f64, Fault> {
        match part.parse::<f64>() {
            Ok(n) if n.is_finite() => Ok(n),
            _ => self.follow(part, depth, |v, d| self.number(v, d)),
        }
    }

    fn number(&self, value: &Value, depth: usize) -> Result<f64, Fault> {
        match value {
            Value::Number(n) => Ok(*n),
            // A sum (`radius.md + menu.inset`): what wraps an item is the item plus the room around it.
            Value::Text(sum) => sum.split(" + ").try_fold(0., |all, part| Ok(all + self.part(part.trim(), depth)?)),
            other => Err(format!("expected a number, found {}", other.describe()).into()),
        }
    }

    fn layer(&self, value: &Value) -> Result<ShadowLayer, Fault> {
        let Value::Table(t) = value else { return Err(format!("expected {{ y = …, blur = …, color = … }}, found {}", value.describe()).into()) };
        if let Some(k) = t.keys().find(|k| !["x", "y", "blur", "spread", "color"].contains(&k.as_str())) {
            return Err(format!("a shadow has no \"{k}\" (it has x, y, blur, spread and color)").into());
        }
        let n = |k: &str| t.get(k).map_or(Ok(0.0), |v| self.number(v, 0)).map(|n| n as f32);
        let color = self.color(t.get("color").ok_or("a shadow needs a color")?, 0)?;
        let blur = n("blur")?;
        if blur < 0.0 {
            return Err("a shadow's blur can't be negative".into());
        }
        Ok(ShadowLayer { x: n("x")?, y: n("y")?, blur, spread: n("spread")?, color })
    }

    /// One of an enum's names.
    pub(crate) fn choice<T: Copy>(&mut self, key: &str, names: &[(&str, T)]) -> Option<T> {
        let value = self.take(key)?;
        if let Value::Text(s) = &value
            && let Some((_, t)) = names.iter().find(|(n, _)| n == s)
        {
            return Some(*t);
        }
        let all: Vec<String> = names.iter().map(|(n, _)| format!("\"{n}\"")).collect();
        self.note(key, format!("expected {}, found {}", all.join(" or "), value.describe()));
        None
    }

    /// Palette colours no role uses are still checked.
    fn check_palette(&mut self) {
        let keys: Vec<String> = self.entries.keys().filter(|k| k.starts_with("palette.")).cloned().collect();
        for key in keys {
            let result = self.color(&self.entries[&key].value, 0).map(|_| ());
            self.noted(&key, result);
            self.used.insert(key);
        }
    }

    /// The numbers written in `file` stay where the window can still be used.
    fn check_limits(&mut self, file: &str) {
        let own: Vec<String> = self.entries.iter().filter(|(k, e)| &*e.file == file && !k.starts_with("view3d.")).map(|(k, _)| k.clone()).collect();
        for key in own {
            let numbers: Vec<f64> = match &self.entries[&key].value {
                Value::List(layers) => layers.iter().filter_map(|l| if let Value::Table(t) = l { Some(t.values()) } else { None }).flatten().filter_map(|v| self.number(v, 0).ok()).collect(),
                value => self.number(value, 0).ok().into_iter().collect(),
            };
            let (least, most) = limits(&key);
            if let Some(n) = numbers.iter().find(|n| **n > most || (**n < least && **n >= 0.)) {
                self.note(&key, format!("{n} is out of range ({least} to {most})"));
            }
        }
    }

    /// A mistake is reported once, where it stands: a key that refers to a wrong one says nothing itself. One that refers
    /// to a right value of another kind (a colour to a number) is at fault.
    fn check_references(&mut self) {
        let wrong: BTreeSet<String> = self.problems.iter().map(|p| &p.key).chain(self.referring.iter().map(|(key, ..)| key)).cloned().collect();
        for (key, at, message) in std::mem::take(&mut self.referring) {
            if !wrong.contains(&at) {
                self.note(&key, format!("refers to \"{at}\": {message}"));
            }
        }
    }

    fn check_unknown(&mut self) {
        let unknown: Vec<String> = self.entries.keys().filter(|k| !self.used.contains(*k)).cloned().collect();
        for key in unknown {
            let near = self.used.iter().map(|k| (distance(&key, k), k)).min().filter(|(d, _)| *d <= 3);
            let hint = near.map_or(String::new(), |(_, k)| format!(" (did you mean \"{k}\"?)"));
            self.note(&key, format!("no such token{hint}"));
        }
    }
}

/// Edits between two keys (Levenshtein).
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let cost = (before + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            before = std::mem::replace(&mut row[j + 1], cost);
        }
    }
    row[b.len()]
}

/// One layer of a shadow, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Color,
}

/// Old hex colours and what they become, sorted: the bridge for screens that still type their colours in.
#[derive(Clone, Debug, PartialEq)]
pub struct HexMap(pub Vec<(u32, u32)>);

impl Token for Color {
    fn read(r: &mut Reader, key: &str) -> Option<Color> {
        let value = r.take(key)?;
        let result = r.color(&value, 0);
        let color = r.noted(key, result)?;
        #[cfg(test)]
        r.colors.insert(key.to_string(), color);
        Some(color)
    }

    fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
        out.push(Listed::token(key, says, "", Kind::Color));
    }
}

impl Token for f32 {
    fn read(r: &mut Reader, key: &str) -> Option<f32> {
        let value = r.take(key)?;
        let result = r.number(&value, 0).and_then(|n| if n < 0.0 { Err(format!("{n} is negative").into()) } else { Ok(n as f32) });
        r.noted(key, result)
    }

    fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
        out.push(Listed::token(key, says, "", Kind::Number));
    }
}

impl Token for String {
    fn read(r: &mut Reader, key: &str) -> Option<String> {
        match r.take(key)? {
            Value::Text(s) if !s.trim().is_empty() => Some(s),
            other => {
                r.note(key, format!("expected a text, found {}", other.describe()));
                None
            }
        }
    }

    fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
        out.push(Listed::token(key, says, "", Kind::Text));
    }
}

/// Font families, the first one that has the character wins.
impl Token for Vec<String> {
    fn read(r: &mut Reader, key: &str) -> Option<Vec<String>> {
        let value = r.take(key)?;
        let names = match &value {
            Value::List(l) => l.iter().map(|v| if let Value::Text(s) = v { Some(s.clone()) } else { None }).collect::<Option<Vec<_>>>(),
            _ => None,
        };
        if names.as_ref().is_none_or(|n| n.is_empty()) {
            r.note(key, format!("expected a list of names, found {}", value.describe()));
            return None;
        }
        names
    }

    fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
        out.push(Listed::token(key, says, "", Kind::Names));
    }
}

impl Token for Vec<ShadowLayer> {
    fn read(r: &mut Reader, key: &str) -> Option<Vec<ShadowLayer>> {
        let value = r.take(key)?;
        let result = match &value {
            Value::List(layers) => layers.iter().map(|l| r.layer(l)).collect(),
            other => Err(format!("expected a list of layers, found {}", other.describe()).into()),
        };
        r.noted(key, result)
    }

    fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
        out.push(Listed::token(key, says, "", Kind::Shadow));
    }
}

impl Token for HexMap {
    fn read(r: &mut Reader, key: &str) -> Option<HexMap> {
        let prefix = format!("{key}.");
        let keys: Vec<String> = r.entries.keys().filter(|k| k.starts_with(&prefix)).cloned().collect();
        let mut map = Vec::new();
        for key in keys {
            let from = Color::parse(&key[prefix.len()..]).filter(|c| c.a == 1.0);
            let Some(to) = Color::read(r, &key) else { continue };
            match from {
                Some(_) if to.a < 1.0 => r.note(&key, "must be opaque: the old colour's own opacity stays".into()),
                Some(from) => map.push((from.hex(), to.hex())),
                None => r.note(&key, "the key must be a colour, \"#rrggbb\"".into()),
            }
        }
        map.sort_unstable();
        Some(HexMap(map))
    }

    fn list(key: &str, _: &str, out: &mut Vec<Listed>) {
        out.push(Listed::follows(key));
    }
}
