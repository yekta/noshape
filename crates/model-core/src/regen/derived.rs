//! Derived parts: access to other Part Studios of the same document.

use super::context::Context;
use std::sync::Arc;

/// Supplies regenerated contexts of other Part Studios, identified by the
/// tab id string stored in a Derived feature's `partStudio` parameter.
pub trait DerivedProvider: Send + Sync + std::fmt::Debug {
    /// Regenerated final context of the source Part Studio.
    fn context(&self, tab: &str) -> Option<Arc<Context>>;
    /// The source regenerated in a configuration (a configured Part
    /// Studio's Derived feature); unset inputs take their defaults.
    fn context_configured(&self, tab: &str, values: &crate::configuration::ConfigValues) -> Option<Arc<Context>> {
        let _ = values;
        self.context(tab)
    }
    /// A hash that changes whenever the source's result may change.
    fn version(&self, tab: &str) -> u64;
    /// A source just regenerated elsewhere (in its default configuration), for [`Self::context`] to give instead of
    /// regenerating it again.
    fn offer(&self, _tab: &str, _regen: &super::Regenerator, _context: &Arc<Context>) {}
    /// A file tab of another document or version (`ext:` keys), for
    /// FeatureScript reference parameters.
    fn file(&self, _key: &str) -> Option<crate::file_tab::FileTab> {
        None
    }
    /// The source Part Studio's configuration inputs (PartStudioData).
    fn configuration(&self, _tab: &str) -> Option<crate::configuration::Configuration> {
        None
    }
    /// The type of a feature of the source Part Studio (`extrude`, …), for
    /// FeatureScript part queries (`<feature>.opExtrude`).
    fn feature_type(&self, _tab: &str, _feature: crate::reference::FeatureId) -> Option<String> {
        None
    }
    /// A source part's name when it was renamed there (live "qa5 derived":
    /// the rename carries over to the derived part).
    fn part_name(&self, _tab: &str, _part: &crate::reference::BodyId) -> Option<String> {
        None
    }
    /// A source part's explicit appearance (linear RGBA), which Derived
    /// carries over (live "dx (2026-10-27, P2 Derived appearance)"); a
    /// default colour is not carried.
    fn part_appearance(&self, _tab: &str, _part: &crate::reference::BodyId) -> Option<[f32; 4]> {
        None
    }
}
