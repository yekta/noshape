//! Instance counts typed as expressions: they follow their variables, and the copies a smaller count takes away come back
//! with a larger one, with the mates on them.

use super::{Assembly, InstanceId, Instance, InstancePattern, MateId, PatternInstance, PatternKind};
use crate::sketch_pattern::{count_text, whole_count};
use noshape_units::ExprValue;
use serde::{Deserialize, Serialize};

/// What an instance count takes.
pub const INSTANCE_COUNTS: std::ops::RangeInclusive<usize> = 1..=2500;

/// The expressions of a pattern's counts along its directions (none for a plain number), and the copies their values hide.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TypedCounts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<ExprValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second: Option<ExprValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub third: Option<ExprValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hidden: Vec<HiddenCopy>,
}

/// A copy a count hides, and its place in the instance list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HiddenCopy {
    pub copy: PatternInstance,
    pub instance: Instance,
    pub place: usize,
}

impl TypedCounts {
    /// Of the texts typed for the three directions.
    pub fn of(texts: [&str; 3]) -> Self {
        let [first, second, third] = texts.map(count_text);
        TypedCounts { first, second, third, hidden: Vec::new() }
    }

    pub fn is_empty(&self) -> bool {
        !self.any() && self.hidden.is_empty()
    }

    pub fn any(&self) -> bool {
        self.texts().iter().any(|t| t.is_some())
    }

    pub fn texts(&self) -> [Option<&ExprValue>; 3] {
        [self.first.as_ref(), self.second.as_ref(), self.third.as_ref()]
    }
}

impl InstancePattern {
    /// The counts along the directions it has.
    pub fn counts(&self) -> [Option<u32>; 3] {
        match &self.kind {
            PatternKind::Linear { count, second, third, .. } => [Some(*count), second.as_ref().map(|d| d.count), third.as_ref().map(|d| d.count)],
            PatternKind::Circular { count, .. } => [Some(*count), None, None],
            _ => [None; 3],
        }
    }

    /// A count as its field shows it: as typed.
    pub fn count_shown(&self, direction: usize) -> Option<String> {
        let n = self.counts()[direction]?;
        Some(self.typed.texts()[direction].map_or_else(|| n.to_string(), |t| t.text.clone()))
    }

    fn set_counts(&mut self, n: [u32; 3]) {
        match &mut self.kind {
            PatternKind::Linear { count, second, third, .. } => {
                *count = n[0];
                if let Some(d) = second {
                    d.count = n[1];
                }
                if let Some(d) = third {
                    d.count = n[2];
                }
            }
            PatternKind::Circular { count, .. } => *count = n[0],
            _ => {}
        }
    }

    /// The counts its expressions come to (`value` of a text); None when one is no count.
    pub fn counts_by(&self, value: impl Fn(&str) -> Option<f64>) -> Option<[u32; 3]> {
        let (now, texts) = (self.counts(), self.typed.texts());
        let mut out = [1; 3];
        for d in 0..3 {
            let Some(n) = now[d] else { continue };
            out[d] = match texts[d] {
                Some(t) => whole_count(value(&t.text)?, &INSTANCE_COUNTS)? as u32,
                None => n,
            };
        }
        Some(out)
    }
}

impl Assembly {
    pub fn has_typed_counts(&self) -> bool {
        self.patterns.iter().any(|p| p.typed.any())
    }

    /// The patterns whose typed counts now come to something else than made.
    pub fn counts_to_follow(&self, value: impl Fn(&str) -> Option<f64>) -> Vec<(MateId, [u32; 3])> {
        let moved = |p: &InstancePattern, n: &[u32; 3]| p.counts().iter().zip(n).any(|(now, n)| now.is_some_and(|now| now != *n));
        self.patterns.iter().filter(|p| p.typed.any()).filter_map(|p| Some((p.id, p.counts_by(&value).filter(|n| moved(p, n))?))).collect()
    }

    pub fn follow_counts(&mut self, counts: &[(MateId, [u32; 3])]) {
        for (id, n) in counts {
            if let Some(p) = self.patterns.iter_mut().find(|p| p.id == *id) {
                p.set_counts(*n);
            }
            self.sync_pattern(*id);
        }
    }

    /// Hides the copies an expression's smaller count leaves out (what is mated to them waits for them, in error), and
    /// shows those it holds again.
    pub(super) fn hide_and_show_copies(&mut self, id: MateId, wanted: &[(InstanceId, u64)]) {
        let Some(at) = self.patterns.iter().position(|p| p.id == id) else { return };
        let wants = |c: &PatternInstance| wanted.contains(&(c.seed, c.index));
        let (mut shown, mut hidden): (Vec<HiddenCopy>, Vec<HiddenCopy>) = std::mem::take(&mut self.patterns[at].typed.hidden).into_iter().partition(|h| wants(&h.copy));
        shown.sort_by_key(|h| h.place);
        for h in shown {
            // (The seed may have been replaced meanwhile.)
            let Some(seed) = self.instance(h.copy.seed).cloned() else { continue };
            self.instances.insert(h.place.min(self.instances.len()), Instance { source: seed.source, ..h.instance });
            self.patterns[at].generated.push(h.copy);
        }
        if !self.patterns[at].typed.any() {
            for h in hidden {
                self.remove_instance(h.copy.instance);
            }
            return;
        }
        let (stay, go): (Vec<_>, Vec<_>) = std::mem::take(&mut self.patterns[at].generated).into_iter().partition(wants);
        self.patterns[at].generated = stay;
        let places: Vec<Option<usize>> = go.iter().map(|c| self.instances.iter().position(|i| i.id == c.instance)).collect();
        for (copy, place) in go.into_iter().zip(places) {
            let (Some(place), Some(now)) = (place, self.instances.iter().position(|i| i.id == copy.instance)) else { continue };
            hidden.push(HiddenCopy { instance: self.instances.remove(now), copy, place });
        }
        self.patterns[at].typed.hidden = hidden;
    }
}
