//! Values as bytes another process reads (the kept results' attributes and variables). Types and units are numbers of
//! this process's tables, so they go by declaration and by map; functions, boxes and the runtime's objects belong to
//! the run that made them: a value holding one isn't stored.

use crate::map::Map;
use crate::value::{Compact, Tag, UnitId, Value, VecLen, interned, register_type, type_info, unit_id, unit_value};
use std::collections::HashMap;
use std::sync::Arc;

/// How deep a stored value's arrays and maps may nest.
const DEEPEST: usize = 200;

/// Strings up to this long are shared between the values read (the programs' keys are found by address).
const SHARED_TEXT: usize = 64;

/// Whether [`Writer::value`] can write `v`.
pub fn storable(v: &Value) -> bool {
    fn at(v: &Value, depth: usize) -> bool {
        depth <= DEEPEST
            && match v {
                Value::Array(a, _) => a.iter().all(|x| at(x, depth + 1)),
                Value::Map(m, _) => m.iter().all(|(k, x)| at(k, depth + 1) && at(x, depth + 1)),
                Value::Box(..) | Value::Builtin(..) | Value::Function(..) => false,
                _ => true,
            }
    }
    at(v, 0)
}

/// Writes values; the types, units and strings it met come first in [`Writer::finish`]'s bytes.
#[derive(Default)]
pub struct Writer {
    body: Vec<u8>,
    types: HashMap<u32, u32>,
    type_list: Vec<u8>,
    units: HashMap<u32, u32>,
    unit_list: Vec<u8>,
    texts: HashMap<Arc<str>, u32>,
    text_list: Vec<u8>,
}

fn number(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn text(out: &mut Vec<u8>, s: &str) {
    number(out, s.len() as u64);
    out.extend_from_slice(s.as_bytes());
}

impl Writer {
    fn tag(&mut self, t: Tag) -> u32 {
        if t.is_none() {
            return 0;
        }
        if let Some(i) = self.types.get(&t.0) {
            return *i;
        }
        let info = type_info(t);
        text(&mut self.type_list, &info.key);
        text(&mut self.type_list, &info.name);
        self.type_list.push(info.is_enum as u8);
        number(&mut self.type_list, info.members.len() as u64);
        for m in &info.members {
            text(&mut self.type_list, m);
        }
        let i = self.types.len() as u32 + 1;
        self.types.insert(t.0, i);
        i
    }

    fn unit(&mut self, u: UnitId) -> Option<u32> {
        if u.0 == 0 {
            return Some(0);
        }
        if let Some(i) = self.units.get(&u.0) {
            return Some(*i);
        }
        // (Its map stands in a list of its own: units are made before the values that name them.)
        let values = std::mem::take(&mut self.body);
        let stored = self.put(unit_value(u), 0);
        let map = std::mem::replace(&mut self.body, values);
        stored?;
        self.unit_list.extend_from_slice(&map);
        let i = self.units.len() as u32 + 1;
        self.units.insert(u.0, i);
        Some(i)
    }

    fn head(&mut self, kind: u8, t: Tag) {
        let t = self.tag(t);
        self.body.push(kind);
        number(&mut self.body, t as u64);
    }

    fn string(&mut self, s: &Arc<str>) {
        let i = match self.texts.get(s) {
            Some(i) => *i,
            None => {
                text(&mut self.text_list, s);
                let i = self.texts.len() as u32;
                self.texts.insert(s.clone(), i);
                i
            }
        };
        number(&mut self.body, i as u64);
    }

    /// Writes `v`; `None` where it holds what only this run can (a function, a box, an object of the runtime).
    pub fn value(&mut self, v: &Value) -> Option<()> {
        self.put(v, 0)
    }

    fn put(&mut self, v: &Value, depth: usize) -> Option<()> {
        if depth > DEEPEST {
            return None;
        }
        match v {
            Value::Undefined => self.body.push(0),
            Value::TaggedUndefined(t) => self.head(1, *t),
            Value::Bool(b, t) => self.head(2 + *b as u8, *t),
            Value::Number(n, t) => {
                self.head(4, *t);
                self.body.extend_from_slice(&n.to_le_bytes());
            }
            Value::Str(s, t) => {
                self.head(5, *t);
                self.string(s);
            }
            Value::Enum(t, i) => {
                self.head(6, *t);
                number(&mut self.body, *i as u64);
            }
            Value::Array(a, t) => {
                self.head(7, *t);
                number(&mut self.body, a.len() as u64);
                for x in a.iter() {
                    self.put(x, depth + 1)?;
                }
            }
            Value::Map(m, t) => {
                self.head(8, *t);
                number(&mut self.body, m.len() as u64);
                for (k, x) in m.iter() {
                    self.put(k, depth + 1)?;
                    self.put(x, depth + 1)?;
                }
            }
            Value::Quantity(n, u) => {
                let u = self.unit(*u)?;
                self.body.push(9);
                number(&mut self.body, u as u64);
                self.body.extend_from_slice(&n.to_le_bytes());
            }
            Value::Vector(c) => {
                let u = self.unit(c.unit)?;
                self.body.push(10);
                number(&mut self.body, u as u64);
                self.body.push(c.len as u8);
                for n in &c.v[..c.len()] {
                    self.body.extend_from_slice(&n.to_le_bytes());
                }
            }
            Value::Box(..) | Value::Builtin(..) | Value::Function(..) => return None,
        }
        Some(())
    }

    pub fn finish(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.body.len() + self.type_list.len() + self.text_list.len() + self.unit_list.len() + 32);
        for (count, list) in [(self.texts.len(), &self.text_list), (self.types.len(), &self.type_list), (self.units.len(), &self.unit_list)] {
            number(&mut out, count as u64);
            out.extend_from_slice(list);
        }
        out.extend_from_slice(&self.body);
        out
    }
}

/// Reads what a [`Writer`] wrote, in its order; `None` for bytes it can't be.
pub struct Reader<'a> {
    rest: &'a [u8],
    texts: Vec<Arc<str>>,
    types: Vec<Tag>,
    units: Vec<UnitId>,
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Option<Self> {
        let mut r = Reader { rest: bytes, texts: Vec::new(), types: Vec::new(), units: Vec::new() };
        for _ in 0..r.number()? {
            let s = r.text()?;
            r.texts.push(if s.len() <= SHARED_TEXT { interned(s) } else { s.into() });
        }
        for _ in 0..r.number()? {
            let (key, name, is_enum) = (r.text()?.to_string(), r.text()?, r.byte()? != 0);
            let members = (0..r.number()?).map(|_| r.text().map(Arc::from)).collect::<Option<Vec<Arc<str>>>>()?;
            r.types.push(register_type(key, name, is_enum, members));
        }
        for _ in 0..r.number()? {
            let map = r.get(0)?;
            r.units.push(unit_id(&map)?);
        }
        Some(r)
    }

    fn byte(&mut self) -> Option<u8> {
        let (b, rest) = self.rest.split_first()?;
        self.rest = rest;
        Some(*b)
    }

    fn number(&mut self) -> Option<u64> {
        let mut n = 0;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            n |= ((b & 0x7f) as u64) << shift;
            if b < 0x80 {
                return Some(n);
            }
        }
        None
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, rest) = self.rest.split_at_checked(n)?;
        self.rest = rest;
        Some(a)
    }

    fn text(&mut self) -> Option<&'a str> {
        let n = self.number()? as usize;
        std::str::from_utf8(self.take(n)?).ok()
    }

    fn float(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn tag(&mut self) -> Option<Tag> {
        match self.number()? as usize {
            0 => Some(Tag::NONE),
            i => self.types.get(i - 1).copied(),
        }
    }

    fn unit(&mut self) -> Option<UnitId> {
        match self.number()? as usize {
            0 => Some(UnitId(0)),
            i => self.units.get(i - 1).copied(),
        }
    }

    pub fn value(&mut self) -> Option<Value> {
        self.get(0)
    }

    fn get(&mut self, depth: usize) -> Option<Value> {
        if depth > DEEPEST {
            return None;
        }
        Some(match self.byte()? {
            0 => Value::Undefined,
            1 => Value::TaggedUndefined(self.tag()?),
            b @ (2 | 3) => Value::Bool(b == 3, self.tag()?),
            4 => {
                let t = self.tag()?;
                Value::Number(self.float()?, t)
            }
            5 => {
                let t = self.tag()?;
                let i = self.number()? as usize;
                Value::Str(self.texts.get(i)?.clone(), t)
            }
            6 => {
                let t = self.tag().filter(|t| !t.is_none())?;
                let i = self.number()?;
                (i < type_info(t).members.len() as u64).then_some(Value::Enum(t, i as u32))?
            }
            7 => {
                let t = self.tag()?;
                let n = self.number()? as usize;
                // (A value is a byte at least: a count past the bytes left is no count.)
                let mut a = Vec::with_capacity(n.min(self.rest.len()));
                for _ in 0..n {
                    a.push(self.get(depth + 1)?);
                }
                Value::Array(Arc::new(a), t)
            }
            8 => {
                let t = self.tag()?;
                let n = self.number()? as usize;
                // (Sorted again: types are numbered as this process met them.)
                let mut m = Vec::with_capacity(n.min(self.rest.len() / 2));
                for _ in 0..n {
                    m.push((self.get(depth + 1)?, self.get(depth + 1)?));
                }
                Value::Map(Arc::new(m.into_iter().collect::<Map>()), t)
            }
            9 => {
                let u = self.unit().filter(|u| u.0 != 0)?;
                Value::Quantity(self.float()?, u)
            }
            10 => {
                let unit = self.unit()?;
                let len = match self.byte()? {
                    2 => VecLen::Two,
                    3 => VecLen::Three,
                    _ => return None,
                };
                let mut v = [0.0; 3];
                for x in &mut v[..len as usize] {
                    *x = self.float()?;
                }
                Value::Vector(Compact { v, unit, len })
            }
            _ => return None,
        })
    }
}
