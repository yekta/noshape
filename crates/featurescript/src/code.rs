//! What a top-level item's meaning depends on in its own module: its code and that of the items it names. Two
//! versions of a Feature Studio give one of its features the same version while nothing it uses changed; comments
//! and items moved up or down don't count.

use crate::ast::{Module, Name, TopKind, TopLevel};
use crate::lexer::{Tok, Token};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

/// One top-level item's own code.
#[derive(Clone, Debug)]
pub struct Code {
    /// Where it starts (its annotation too).
    pub line: u32,
    /// Its tokens and where they stand from its first line on (a notice in it stays right when only whole items
    /// moved).
    pub hash: u64,
    /// The names and strings in it.
    pub names: Vec<Name>,
}

impl Code {
    pub(crate) fn of(tokens: &[Token]) -> Option<Self> {
        let line = tokens.first()?.pos.line;
        let mut h = DefaultHasher::new();
        let mut names = HashSet::new();
        for t in tokens {
            ((t.pos.line - line, t.pos.col), std::mem::discriminant(&t.tok)).hash(&mut h);
            match &t.tok {
                Tok::Ident(s) | Tok::Str(s) => {
                    s.hash(&mut h);
                    if !names.contains(s) {
                        names.insert(s.clone());
                    }
                }
                Tok::Builtin(s) => s.hash(&mut h),
                Tok::Number(n) => n.to_bits().hash(&mut h),
                Tok::Kw(k) => k.hash(&mut h),
                Tok::Op(o) => o.hash(&mut h),
                Tok::Eof => {}
            }
        }
        Some(Self { line, hash: h.finish(), names: names.into_iter().collect() })
    }
}

/// The name an item is used by; none for those that apply without being named (imports, operators, conversions).
fn used_as(item: &TopLevel) -> Option<&Name> {
    match &item.kind {
        TopKind::Function(f) if !f.name.is_empty() => Some(&f.name),
        TopKind::Const { name, .. } | TopKind::Enum { name, .. } | TopKind::Type { name, .. } => Some(name),
        _ => None,
    }
}

/// A module's items by the names they are used by.
pub struct CodeGraph<'a> {
    module: &'a Module,
    named: HashMap<&'a str, Vec<usize>>,
    unnamed: Vec<usize>,
}

impl<'a> CodeGraph<'a> {
    pub fn new(module: &'a Module) -> Self {
        let mut named: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut unnamed = Vec::new();
        for (i, item) in module.items.iter().enumerate() {
            match used_as(item) {
                Some(n) => named.entry(n).or_default().push(i),
                None => unnamed.push(i),
            }
        }
        Self { module, named, unnamed }
    }

    /// The version of the item `name`: it changes with its code, the code it can reach and the module's version and
    /// imports. None where the module was parsed without its items' code.
    pub fn version(&self, name: &str) -> Option<u64> {
        let mut todo = self.unnamed.clone();
        todo.extend(self.named.get(name)?);
        let mut reached: HashSet<usize> = todo.iter().copied().collect();
        while let Some(i) = todo.pop() {
            for n in &self.module.items[i].code.as_ref()?.names {
                todo.extend(self.named.get(&**n).into_iter().flatten().copied().filter(|&j| reached.insert(j)));
            }
        }
        let mut reached: Vec<usize> = reached.into_iter().collect();
        reached.sort_unstable();
        let mut h = DefaultHasher::new();
        (name, self.module.version, self.module.recovered.is_some()).hash(&mut h);
        for i in reached {
            self.module.items[i].code.as_ref()?.hash.hash(&mut h);
        }
        Some(h.finish())
    }
}

/// Where a module's items start, to find a line of one version in another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout(Vec<(Name, u32)>);

impl Layout {
    pub fn of(module: &Module) -> Self {
        Self(module.items.iter().filter_map(|i| Some((used_as(i).cloned().unwrap_or_else(|| "".into()), i.code.as_ref()?.line))).collect())
    }

    /// `line` of this layout's version in `now`'s, by the item it stands in; as it is where that item is gone.
    pub fn moved(&self, line: u32, now: &Layout) -> u32 {
        let Some(i) = self.0.partition_point(|(_, l)| *l <= line).checked_sub(1) else { return line };
        let (name, start) = &self.0[i];
        let nth = self.0[..i].iter().filter(|(n, _)| n == name).count();
        now.0.iter().filter(|(n, _)| n == name).nth(nth).map_or(line, |(_, l)| l + (line - start))
    }
}
