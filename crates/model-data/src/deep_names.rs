//! Names as deep as their history: each cut of a face nests its name once more, so nothing here walks a name on the
//! thread's stack, and one nested deeper than a JSON reader goes is written as a flat list of its parts
//! (`{"Nodes": [...]}`, a part naming the ones inside it by their places in the list).

use crate::reference::{FeatureId, Role, Source, TopoName};
use serde::{de::DeserializeOwned, de::Error as _, Deserialize, Deserializer, Serialize, Serializer};
use smallvec::SmallVec;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock};

/// A name's JSON levels up to which it is written nested, as every release reads it: serde_json stops at 128, what
/// holds the name in a tab takes up to 27 of them.
const NESTED_LEVELS: usize = 100;
/// The parts a name may have once written out in full.
const MOST_PARTS: u64 = 1 << 24;

/// What [`TopoName::look`] does at a name.
pub enum Look {
    Found,
    /// On with the names inside it.
    Inside,
    Past,
}

impl Source {
    fn inner(&self) -> Option<&Arc<TopoName>> {
        match self {
            Source::Topo(n) => Some(n),
            _ => None,
        }
    }

    fn inner_mut(&mut self) -> Option<&mut Arc<TopoName>> {
        match self {
            Source::Topo(n) => Some(n),
            _ => None,
        }
    }
}

impl Role {
    fn inner(&self) -> Option<&Arc<TopoName>> {
        match self {
            Role::Side(s) | Role::Profile(s) | Role::CapStart(Some(s)) | Role::CapEnd(Some(s)) => s.inner(),
            Role::Blend(n) | Role::Generated(n) | Role::Offset(n) | Role::Copy { of: n, .. } => Some(n),
            _ => None,
        }
    }

    fn inner_mut(&mut self) -> Option<&mut Arc<TopoName>> {
        match self {
            Role::Side(s) | Role::Profile(s) | Role::CapStart(Some(s)) | Role::CapEnd(Some(s)) => s.inner_mut(),
            Role::Blend(n) | Role::Generated(n) | Role::Offset(n) | Role::Copy { of: n, .. } => Some(n),
            _ => None,
        }
    }
}

impl TopoName {
    /// The names directly inside this one, in order.
    fn inner(&self) -> SmallVec<[&Arc<TopoName>; 4]> {
        match self {
            TopoName::Face { role, .. } => role.inner().into_iter().collect(),
            TopoName::Wire { source, .. } => source.inner().into_iter().collect(),
            TopoName::Split { parent: n, .. } | TopoName::Boundary { face: n, .. } => SmallVec::from_iter([n]),
            TopoName::Edge { faces, .. } => faces.iter().collect(),
            TopoName::Vertex { faces, .. } => faces.iter().collect(),
        }
    }

    /// This name with `names` in place of the ones inside it.
    fn holding(&self, names: Vec<Arc<TopoName>>) -> TopoName {
        match self {
            TopoName::Edge { ordinal, .. } => match <[_; 2]>::try_from(names) {
                Ok([a, b]) => TopoName::edge(a, b, *ordinal),
                Err(_) => self.clone(),
            },
            TopoName::Vertex { ordinal, .. } => TopoName::vertex(names, *ordinal),
            _ => {
                let mut new = self.clone();
                let place = match &mut new {
                    TopoName::Face { role, .. } => role.inner_mut(),
                    TopoName::Wire { source, .. } => source.inner_mut(),
                    TopoName::Split { parent: n, .. } | TopoName::Boundary { face: n, .. } => Some(n),
                    _ => None,
                };
                if let (Some(place), Some(n)) = (place, names.into_iter().next()) {
                    *place = n;
                }
                new
            }
        }
    }

    /// Goes through the name and those inside it, outermost first, as `at` says; whether it found one.
    pub fn look<'a>(&'a self, mut at: impl FnMut(&'a TopoName) -> Look) -> bool {
        let mut todo: SmallVec<[&TopoName; 8]> = SmallVec::from_iter([self]);
        while let Some(n) = todo.pop() {
            match at(n) {
                Look::Found => return true,
                Look::Inside => todo.extend(n.inner().into_iter().rev().map(|i| &**i)),
                Look::Past => {}
            }
        }
        false
    }

    /// The name made anew from the inside out: `is` says what a name becomes (else it is looked into), `feature` what
    /// a looked into one's own feature does. What doesn't change stays the same `Arc`.
    pub fn remade(self: &Arc<Self>, mut is: impl FnMut(&Arc<TopoName>) -> Option<Arc<TopoName>>, feature: impl Fn(FeatureId) -> FeatureId) -> Arc<TopoName> {
        let mut todo = vec![(self, false)];
        let mut made: Vec<Arc<TopoName>> = Vec::new();
        while let Some((n, inner_done)) = todo.pop() {
            let inner = n.inner();
            if !inner_done {
                if let Some(to) = is(n) {
                    made.push(to);
                    continue;
                }
                todo.push((n, true));
                todo.extend(inner.into_iter().rev().map(|i| (i, false)));
                continue;
            }
            let names = made.split_off(made.len() - inner.len());
            let moved = names.iter().zip(&inner).any(|(a, b)| !Arc::ptr_eq(a, b));
            let mut new = if moved { Arc::new(n.holding(names)) } else { n.clone() };
            if let TopoName::Face { feature: f, .. } | TopoName::Wire { feature: f, .. } | TopoName::Split { by: f, .. } = &**n
                && feature(*f) != *f
                && let TopoName::Face { feature: to, .. } | TopoName::Wire { feature: to, .. } | TopoName::Split { by: to, .. } = Arc::make_mut(&mut new)
            {
                *to = feature(*f);
            }
            made.push(new);
        }
        made.pop().unwrap_or_else(|| self.clone())
    }

    fn is_plain(&self) -> bool {
        match self {
            TopoName::Face { role, .. } => role.inner().is_none(),
            TopoName::Wire { source, .. } => source.inner().is_none(),
            _ => false,
        }
    }

    fn rank(&self) -> u8 {
        match self {
            TopoName::Face { .. } => 0,
            TopoName::Split { .. } => 1,
            TopoName::Edge { .. } => 2,
            TopoName::Vertex { .. } => 3,
            TopoName::Wire { .. } => 4,
            TopoName::Boundary { .. } => 5,
        }
    }

    /// The JSON levels from this name's own braces to those of the names inside it.
    fn levels(&self) -> usize {
        let of_role = |r: &Role| match r {
            Role::Blend(_) | Role::Generated(_) | Role::Offset(_) => 1,
            _ => 2,
        };
        match self {
            TopoName::Face { role, .. } => 2 + of_role(role),
            TopoName::Split { .. } | TopoName::Boundary { .. } => 2,
            TopoName::Edge { .. } | TopoName::Vertex { .. } | TopoName::Wire { .. } => 3,
        }
    }

    /// Whether this name's nested JSON goes deeper than [`NESTED_LEVELS`].
    fn is_deep(&self) -> bool {
        // A plain name's own: {"Face":{"role":{"Side":{"Region":{"key":[
        const PLAIN: usize = 6;
        let mut todo: SmallVec<[(&TopoName, usize); 16]> = SmallVec::from_iter([(self, 0)]);
        while let Some((n, at)) = todo.pop() {
            if at + PLAIN > NESTED_LEVELS {
                return true;
            }
            let below = at + n.levels();
            todo.extend(n.inner().into_iter().map(|i| (&**i, below)));
        }
        false
    }

    fn node<'a, N>(&'a self, mut inner: impl FnMut(&'a Arc<TopoName>) -> N) -> Node<N> {
        match self {
            TopoName::Face { feature, role } => Node::Face { feature: *feature, role: role.node(inner) },
            TopoName::Split { parent, by, ordinal } => Node::Split { parent: inner(parent), by: *by, ordinal: *ordinal },
            TopoName::Edge { faces: [a, b], ordinal } => Node::Edge { faces: [inner(a), inner(b)], ordinal: *ordinal },
            TopoName::Vertex { faces, ordinal } => Node::Vertex { faces: faces.iter().map(inner).collect(), ordinal: *ordinal },
            TopoName::Wire { feature, source } => Node::Wire { feature: *feature, source: source.node(inner) },
            TopoName::Boundary { face, ordinal } => Node::Boundary { face: inner(face), ordinal: *ordinal },
        }
    }

    /// The flat list: each part once, after the ones inside it; the last is the name.
    fn nodes(&self) -> Vec<Node<u32>> {
        let (mut out, mut places, mut met) = (Vec::new(), HashMap::<Node<u32>, u32>::new(), HashMap::<*const TopoName, u32>::new());
        let mut todo = vec![(self, false)];
        while let Some((n, inner_done)) = todo.pop() {
            if met.contains_key(&(n as *const _)) {
                continue;
            }
            if !inner_done {
                todo.push((n, true));
                todo.extend(n.inner().into_iter().rev().map(|i| (&**i, false)));
                continue;
            }
            let node = n.node(|i| met[&Arc::as_ptr(i)]);
            let place = *places.entry(node).or_insert_with_key(|node| {
                out.push(node.clone());
                out.len() as u32 - 1
            });
            met.insert(n, place);
        }
        out
    }
}

impl Source {
    fn node<'a, N>(&'a self, mut inner: impl FnMut(&'a Arc<TopoName>) -> N) -> SourceNode<N> {
        match self {
            Source::Sketch { sketch, entity, segment } => SourceNode::Sketch { sketch: *sketch, entity: *entity, segment: *segment },
            Source::Topo(n) => SourceNode::Topo(inner(n)),
            Source::Region { sketch, key } => SourceNode::Region { sketch: *sketch, key: key.clone() },
            Source::Index(i) => SourceNode::Index(*i),
        }
    }
}

impl Role {
    fn node<'a, N>(&'a self, mut inner: impl FnMut(&'a Arc<TopoName>) -> N) -> RoleNode<N> {
        match self {
            Role::Side(s) => RoleNode::Side(s.node(inner)),
            Role::CapStart(s) => RoleNode::CapStart(s.as_ref().map(|s| s.node(inner))),
            Role::CapEnd(s) => RoleNode::CapEnd(s.as_ref().map(|s| s.node(inner))),
            Role::Profile(s) => RoleNode::Profile(s.node(inner)),
            Role::Blend(n) => RoleNode::Blend(inner(n)),
            Role::Generated(n) => RoleNode::Generated(inner(n)),
            Role::New(i) => RoleNode::New(*i),
            Role::Copy { instance, of } => RoleNode::Copy { instance: *instance, of: inner(of) },
            Role::Offset(n) => RoleNode::Offset(inner(n)),
            Role::Datum(i) => RoleNode::Datum(*i),
        }
    }
}

/// A [`TopoName`] with the names inside it held as `N`: the form it has in a file.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
enum Node<N> {
    Face { feature: FeatureId, role: RoleNode<N> },
    Split { parent: N, by: FeatureId, ordinal: u16 },
    Edge { faces: [N; 2], ordinal: u16 },
    Vertex { faces: Vec<N>, ordinal: u16 },
    Wire { feature: FeatureId, source: SourceNode<N> },
    Boundary { face: N, ordinal: u16 },
    Nodes(Vec<Node<u32>>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
enum SourceNode<N> {
    Sketch { sketch: FeatureId, entity: u32, segment: u16 },
    Topo(N),
    Region { sketch: FeatureId, key: Vec<u32> },
    Index(u32),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
enum RoleNode<N> {
    Side(SourceNode<N>),
    CapStart(Option<SourceNode<N>>),
    CapEnd(Option<SourceNode<N>>),
    Profile(SourceNode<N>),
    Blend(N),
    Generated(N),
    New(u32),
    Copy { instance: u32, of: N },
    Offset(N),
    Datum(u32),
}

/// A name written nested, whatever its depth.
struct Nested<'a>(&'a TopoName);

impl Serialize for Nested<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.node(|n| Nested(n)).serialize(s)
    }
}

impl fmt::Debug for Nested<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.node(|n| Nested(n)).fmt(f)
    }
}

impl Serialize for TopoName {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.is_deep() { Node::<u32>::Nodes(self.nodes()).serialize(s) } else { Nested(self).serialize(s) }
    }
}

impl fmt::Debug for TopoName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_deep() { Node::<u32>::Nodes(self.nodes()).fmt(f) } else { Nested(self).fmt(f) }
    }
}

impl<'de> Deserialize<'de> for TopoName {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let nodes = match Node::<Arc<TopoName>>::deserialize(d)? {
            Node::Nodes(nodes) => nodes,
            one => return one.named(&mut Ok).map_err(|e: &str| D::Error::custom(e)),
        };
        let mut names: Vec<(Arc<TopoName>, u64)> = Vec::with_capacity(nodes.len());
        for node in nodes {
            let mut parts = 1u64;
            let name = node.named(&mut |i| {
                let (n, p) = names.get(i as usize).ok_or("a name's part is missing")?;
                parts = parts.saturating_add(*p);
                Ok(n.clone())
            });
            let name = name.map_err(D::Error::custom)?;
            if parts > MOST_PARTS {
                return Err(D::Error::custom("a name has too many parts"));
            }
            names.push((Arc::new(name), parts));
        }
        names.pop().map(|(n, _)| (*n).clone()).ok_or_else(|| D::Error::custom("a name has no parts"))
    }
}

type Inner<'a, N> = &'a mut dyn FnMut(N) -> Result<Arc<TopoName>, &'static str>;

impl<N> Node<N> {
    fn named(self, inner: Inner<N>) -> Result<TopoName, &'static str> {
        Ok(match self {
            Node::Face { feature, role } => TopoName::Face { feature, role: role.named(inner)? },
            Node::Split { parent, by, ordinal } => TopoName::Split { parent: inner(parent)?, by, ordinal },
            Node::Edge { faces: [a, b], ordinal } => TopoName::Edge { faces: [inner(a)?, inner(b)?], ordinal },
            Node::Vertex { faces, ordinal } => TopoName::Vertex { faces: faces.into_iter().map(inner).collect::<Result<_, _>>()?, ordinal },
            Node::Wire { feature, source } => TopoName::Wire { feature, source: source.named(inner)? },
            Node::Boundary { face, ordinal } => TopoName::Boundary { face: inner(face)?, ordinal },
            Node::Nodes(_) => return Err("a name's part is a list of parts"),
        })
    }
}

impl<N> SourceNode<N> {
    fn named(self, inner: Inner<N>) -> Result<Source, &'static str> {
        Ok(match self {
            SourceNode::Sketch { sketch, entity, segment } => Source::Sketch { sketch, entity, segment },
            SourceNode::Topo(n) => Source::Topo(inner(n)?),
            SourceNode::Region { sketch, key } => Source::Region { sketch, key },
            SourceNode::Index(i) => Source::Index(i),
        })
    }
}

impl<N> RoleNode<N> {
    fn named(self, inner: Inner<N>) -> Result<Role, &'static str> {
        Ok(match self {
            RoleNode::Side(s) => Role::Side(s.named(inner)?),
            RoleNode::CapStart(s) => Role::CapStart(s.map(|s| s.named(inner)).transpose()?),
            RoleNode::CapEnd(s) => Role::CapEnd(s.map(|s| s.named(inner)).transpose()?),
            RoleNode::Profile(s) => Role::Profile(s.named(inner)?),
            RoleNode::Blend(n) => Role::Blend(inner(n)?),
            RoleNode::Generated(n) => Role::Generated(inner(n)?),
            RoleNode::New(i) => Role::New(i),
            RoleNode::Copy { instance, of } => Role::Copy { instance, of: inner(of)? },
            RoleNode::Offset(n) => Role::Offset(inner(n)?),
            RoleNode::Datum(i) => Role::Datum(i),
        })
    }
}

enum Compared<'a> {
    Names(&'a Arc<TopoName>, &'a Arc<TopoName>),
    /// What follows the names inside, already compared.
    Rest(Ordering),
}

type Comparisons<'a> = SmallVec<[Compared<'a>; 8]>;

fn compare_sources<'a>(a: &'a Source, b: &'a Source, todo: &mut Comparisons<'a>) -> Ordering {
    let (Source::Topo(x), Source::Topo(y)) = (a, b) else { return a.cmp(b) };
    todo.push(Compared::Names(x, y));
    Ordering::Equal
}

fn compare_roles<'a>(a: &'a Role, b: &'a Role, todo: &mut Comparisons<'a>) -> Ordering {
    match (a, b) {
        (Role::Side(x), Role::Side(y)) | (Role::Profile(x), Role::Profile(y)) | (Role::CapStart(Some(x)), Role::CapStart(Some(y))) | (Role::CapEnd(Some(x)), Role::CapEnd(Some(y))) => compare_sources(x, y, todo),
        (Role::Blend(x), Role::Blend(y)) | (Role::Generated(x), Role::Generated(y)) | (Role::Offset(x), Role::Offset(y)) => {
            todo.push(Compared::Names(x, y));
            Ordering::Equal
        }
        (Role::Copy { instance: i, of: x }, Role::Copy { instance: j, of: y }) => {
            todo.push(Compared::Names(x, y));
            i.cmp(j)
        }
        _ => a.cmp(b),
    }
}

/// The order of two names by their fields in turn; with `ALIKE`, only whether they are equal (sooner).
fn compare<'a, const ALIKE: bool>(a: &'a TopoName, b: &'a TopoName) -> Ordering {
    let mut todo = Comparisons::new();
    let (mut a, mut b) = (a, b);
    loop {
        let rest = |o: Ordering, todo: &mut Comparisons<'a>| {
            todo.push(Compared::Rest(o));
            if ALIKE { o } else { Ordering::Equal }
        };
        let order = match (a, b) {
            (TopoName::Face { feature: f, role: r }, TopoName::Face { feature: g, role: s }) => f.cmp(g).then_with(|| compare_roles(r, s, &mut todo)),
            (TopoName::Wire { feature: f, source: r }, TopoName::Wire { feature: g, source: s }) => f.cmp(g).then_with(|| compare_sources(r, s, &mut todo)),
            (TopoName::Split { parent: x, by: f, ordinal: i }, TopoName::Split { parent: y, by: g, ordinal: j }) => {
                let o = rest(f.cmp(g).then(i.cmp(j)), &mut todo);
                todo.push(Compared::Names(x, y));
                o
            }
            (TopoName::Boundary { face: x, ordinal: i }, TopoName::Boundary { face: y, ordinal: j }) => {
                let o = rest(i.cmp(j), &mut todo);
                todo.push(Compared::Names(x, y));
                o
            }
            (TopoName::Edge { faces: [p, q], ordinal: i }, TopoName::Edge { faces: [r, s], ordinal: j }) => {
                let o = rest(i.cmp(j), &mut todo);
                todo.extend([Compared::Names(q, s), Compared::Names(p, r)]);
                o
            }
            (TopoName::Vertex { faces: x, ordinal: i }, TopoName::Vertex { faces: y, ordinal: j }) => {
                let o = rest(x.len().cmp(&y.len()).then(i.cmp(j)), &mut todo);
                let both = x.len().min(y.len());
                todo.extend(x[..both].iter().zip(&y[..both]).rev().map(|(x, y)| Compared::Names(x, y)));
                o
            }
            _ => a.rank().cmp(&b.rank()),
        };
        if order.is_ne() {
            return order;
        }
        loop {
            match todo.pop() {
                None => return Ordering::Equal,
                Some(Compared::Rest(o)) if o.is_ne() => return o,
                Some(Compared::Names(x, y)) if !Arc::ptr_eq(x, y) => {
                    (a, b) = (x, y);
                    break;
                }
                _ => {}
            }
        }
    }
}

impl PartialEq for TopoName {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other) || compare::<true>(self, other).is_eq()
    }
}

impl Eq for TopoName {}

impl Ord for TopoName {
    fn cmp(&self, other: &Self) -> Ordering {
        compare::<false>(self, other)
    }
}

impl PartialOrd for TopoName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// What `#[derive(Hash)]` feeds the hasher, in its order.
impl Hash for TopoName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        enum Next<'a> {
            Name(&'a TopoName),
            Split(FeatureId, u16),
            Ordinal(u16),
        }
        fn source<'a>(s: &'a Source, state: &mut impl Hasher) -> Option<&'a Arc<TopoName>> {
            let Source::Topo(n) = s else {
                s.hash(state);
                return None;
            };
            std::mem::discriminant(s).hash(state);
            Some(n)
        }
        fn role<'a>(r: &'a Role, state: &mut impl Hasher) -> Option<&'a Arc<TopoName>> {
            if r.inner().is_none() {
                r.hash(state);
                return None;
            }
            std::mem::discriminant(r).hash(state);
            match r {
                Role::CapStart(s) | Role::CapEnd(s) => {
                    std::mem::discriminant(s).hash(state);
                    s.as_ref().and_then(|s| source(s, state))
                }
                Role::Side(s) | Role::Profile(s) => source(s, state),
                Role::Copy { instance, of } => {
                    instance.hash(state);
                    Some(of)
                }
                _ => r.inner(),
            }
        }
        let mut todo: SmallVec<[Next; 8]> = SmallVec::from_iter([Next::Name(self)]);
        while let Some(next) = todo.pop() {
            let n = match next {
                Next::Name(n) => n,
                Next::Split(by, ordinal) => {
                    by.hash(state);
                    ordinal.hash(state);
                    continue;
                }
                Next::Ordinal(o) => {
                    o.hash(state);
                    continue;
                }
            };
            std::mem::discriminant(n).hash(state);
            match n {
                TopoName::Face { feature, role: r } => {
                    feature.hash(state);
                    todo.extend(role(r, state).map(|n| Next::Name(n)));
                }
                TopoName::Wire { feature, source: s } => {
                    feature.hash(state);
                    todo.extend(source(s, state).map(|n| Next::Name(n)));
                }
                TopoName::Split { parent, by, ordinal } => todo.extend([Next::Split(*by, *ordinal), Next::Name(parent)]),
                TopoName::Boundary { face, ordinal } => todo.extend([Next::Ordinal(*ordinal), Next::Name(face)]),
                TopoName::Edge { faces: [a, b], ordinal } => {
                    2usize.hash(state);
                    todo.extend([Next::Ordinal(*ordinal), Next::Name(b), Next::Name(a)]);
                }
                TopoName::Vertex { faces, ordinal } => {
                    faces.len().hash(state);
                    todo.push(Next::Ordinal(*ordinal));
                    todo.extend(faces.iter().rev().map(|n| Next::Name(n)));
                }
            }
        }
    }
}

/// A name nobody else holds gives up the names inside it one after another.
impl Drop for TopoName {
    fn drop(&mut self) {
        static PLAIN: LazyLock<Arc<TopoName>> = LazyLock::new(|| Arc::new(TopoName::Wire { feature: FeatureId(0), source: Source::Index(0) }));
        fn give_up(n: &mut TopoName, own: &mut Vec<Arc<TopoName>>) {
            let mut take = |n: &mut Arc<TopoName>| {
                if Arc::strong_count(n) == 1 && !n.is_plain() {
                    own.push(std::mem::replace(n, PLAIN.clone()));
                }
            };
            match n {
                TopoName::Face { role, .. } => role.inner_mut().into_iter().for_each(take),
                TopoName::Wire { source, .. } => source.inner_mut().into_iter().for_each(take),
                TopoName::Split { parent: n, .. } | TopoName::Boundary { face: n, .. } => take(n),
                TopoName::Edge { faces, .. } => faces.iter_mut().for_each(take),
                TopoName::Vertex { faces, .. } => Arc::get_mut(faces).into_iter().flatten().for_each(take),
            }
        }
        let mut own = Vec::new();
        give_up(self, &mut own);
        while let Some(mut n) = own.pop() {
            if let Some(n) = Arc::get_mut(&mut n) {
                give_up(n, &mut own);
            }
        }
    }
}

/// `bytes` as serde_json reads them; names saved nested deeper than it goes (v0.4.126 and before) are made flat first.
pub fn read_json<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, serde_json::Error> {
    let e = match serde_json::from_slice(bytes) {
        Ok(t) => return Ok(t),
        Err(e) => e,
    };
    if !e.to_string().starts_with("recursion limit exceeded") {
        return Err(e);
    }
    match flat_names(bytes) {
        Some(flat) => serde_json::from_slice(&flat),
        None => Err(e),
    }
}

/// Whether [`read_json`] gets through text nested this deep: how a tab is checked before it is saved. Names never nest
/// too deep (they are written flat); this is for whatever else ever does.
pub fn is_readable(json: &[u8]) -> bool {
    const SERDE_LEVELS: usize = 127;
    let (mut open, mut i) = (0usize, 0);
    while let Some(c) = json.get(i) {
        match c {
            b'"' => {
                i += 1;
                while json.get(i).is_some_and(|c| *c != b'"') {
                    i += if json[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' | b'[' if open == SERDE_LEVELS => return false,
            b'{' | b'[' => open += 1,
            b'}' | b']' => open = open.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    true
}

/// JSON text with its deep names made flat; `None` when it has none or isn't JSON.
fn flat_names(json: &[u8]) -> Option<Vec<u8>> {
    const FEATURE: u8 = 1;
    const ROLE: u8 = 2;
    const PARENT: u8 = 4;
    const FACES: u8 = 8;
    const FACE: u8 = 16;
    const SOURCE: u8 = 32;
    #[derive(Default)]
    struct Open {
        start: usize,
        object: bool,
        keys: u32,
        known: u8,
        /// What the only key's value must hold for this to be a name.
        wanted: u8,
        /// The known keys of the value closed last.
        value: u8,
        deepest: usize,
        /// How many names had closed when this opened.
        before: usize,
    }
    struct Found {
        start: usize,
        end: usize,
        first: usize,
        levels: usize,
    }
    // In the order they end: the names inside one come right before it, from `first` on.
    let mut found: Vec<Found> = Vec::new();
    let mut open: Vec<Open> = Vec::new();
    let mut i = 0;
    while i < json.len() {
        match json[i] {
            b'"' => {
                let from = i + 1;
                i = from;
                while *json.get(i)? != b'"' {
                    i += if json[i] == b'\\' { 2 } else { 1 };
                }
                let after = json[i + 1..].iter().find(|c| !c.is_ascii_whitespace());
                if let (Some(o), Some(b':')) = (open.last_mut().filter(|o| o.object), after) {
                    o.keys += 1;
                    let (known, wanted) = match &json[from..i] {
                        b"feature" => (FEATURE, 0),
                        b"role" => (ROLE, 0),
                        b"parent" => (PARENT, 0),
                        b"faces" => (FACES, 0),
                        b"face" => (FACE, 0),
                        b"source" => (SOURCE, 0),
                        b"Face" => (0, FEATURE | ROLE),
                        b"Split" => (0, PARENT),
                        b"Edge" | b"Vertex" => (0, FACES),
                        b"Wire" => (0, FEATURE | SOURCE),
                        b"Boundary" => (0, FACE),
                        _ => (0, 0),
                    };
                    o.known |= known;
                    o.wanted = wanted;
                }
            }
            c @ (b'{' | b'[') => open.push(Open { start: i, object: c == b'{', before: found.len(), ..Open::default() }),
            c @ (b'}' | b']') => {
                let o = open.pop().filter(|o| o.object == (c == b'}'))?;
                let levels = o.deepest + 1;
                if o.keys == 1 && o.wanted != 0 && o.value & o.wanted == o.wanted {
                    found.push(Found { start: o.start, end: i + 1, first: o.before, levels });
                }
                if let Some(around) = open.last_mut() {
                    around.deepest = around.deepest.max(levels);
                    around.value = if o.object { o.known } else { 0 };
                }
            }
            _ => {}
        }
        i += 1;
    }
    if !open.is_empty() {
        return None;
    }
    // The names in no other, last first.
    let mut whole = Vec::new();
    let mut k = found.len();
    while k > 0 {
        let n = &found[k - 1];
        if n.levels > NESTED_LEVELS {
            whole.push(k - 1);
        }
        k = n.first;
    }
    if whole.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(json.len());
    let mut at = 0;
    for &k in whole.iter().rev() {
        let n = &found[k];
        out.extend_from_slice(&json[at..n.start]);
        out.extend_from_slice(b"{\"Nodes\":[");
        // The parts no other holds yet.
        let mut loose: Vec<usize> = Vec::new();
        for (place, part) in found[n.first..=k].iter().enumerate() {
            let inside = loose.partition_point(|&l| n.first + l < part.first);
            if place > 0 {
                out.push(b',');
            }
            let mut from = part.start;
            for l in loose.drain(inside..) {
                let l_at = &found[n.first + l];
                out.extend_from_slice(&json[from..l_at.start]);
                out.extend_from_slice(l.to_string().as_bytes());
                from = l_at.end;
            }
            out.extend_from_slice(&json[from..part.end]);
            loose.push(place);
        }
        out.extend_from_slice(b"]}");
        at = n.end;
    }
    out.extend_from_slice(&json[at..]);
    Some(out)
}

#[cfg(test)]
#[path = "deep_names_tests.rs"]
mod tests;
