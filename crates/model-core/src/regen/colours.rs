//! The colours of parts without an appearance of their own.

use super::PART_COLORS;
use super::context::{Body, Context};
use crate::partstudio::PartStudio;
use crate::reference::FeatureId;

/// Which colour each body has. A feature gets its colour once, when it first makes new parts: the one after the highest
/// used above it then. It keeps it ([`PartStudio::part_colours`]), whatever is added or changed above it later (live
/// hm0101-rowreapply and the six studios after it).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartColours {
    /// The features that made parts, in list order: the first colour each took in this run, and the one drawn for it.
    starts: Vec<(FeatureId, usize, usize)>,
}

impl PartColours {
    pub fn new(ctx: &Context, studio: &PartStudio) -> Self {
        let mut free = 0;
        let ends = ctx.colour_starts.iter().skip(1).map(|s| s.1).chain([ctx.next_color]);
        let starts = ctx
            .colour_starts
            .iter()
            .zip(ends)
            .filter(|(s, end)| *end > s.1)
            .map(|(&(feature, start), end)| {
                let drawn = studio.part_colour(feature).unwrap_or(free);
                free = free.max(drawn + end - start);
                (feature, start, drawn)
            })
            .collect();
        Self { starts }
    }

    /// The place of a body's colour in the palette's order, counted from 0.
    pub fn index(&self, b: &Body) -> usize {
        self.starts.iter().rev().find(|s| s.1 <= b.color).map_or(b.color, |(_, start, drawn)| drawn + b.color - start)
    }

    pub fn of(&self, b: &Body) -> [f32; 4] {
        PART_COLORS[self.index(b) % PART_COLORS.len()]
    }

    /// Each feature's first colour, as a document stores it.
    pub fn made(&self) -> Vec<(FeatureId, usize)> {
        self.starts.iter().map(|s| (s.0, s.2)).collect()
    }
}
