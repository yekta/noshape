//! noshape-sketch: the 2D sketcher core.
//!
//! * [`Sketch`] stores [`Entity`]s (points, lines, circles, arcs, ellipses,
//!   B-splines, fit splines, conics) and [`Constraint`]s (geometric
//!   constraints and driving/driven dimensions).
//! * [`Sketch::solve`] / [`Sketch::drag`] run the geometric constraint solver
//!   (damped Gauss-Newton / Levenberg-Marquardt with exact Jacobians, sparse
//!   envelope Cholesky, component decomposition) and report degrees of
//!   freedom and per-entity constraint state.
//! * [`Sketch::regions`] builds the planar arrangement of all
//!   non-construction curves and returns every bounded region (with holes);
//!   [`Sketch::wires`] returns connected chains of curves.
//! * [`tools`] implements editing operations (trim, extend, split, offset,
//!   fillet, mirror, patterns, transform, use/convert) and [`shapes`] the
//!   compound creation tools (rectangles, polygons, slots, arcs, circles).
//! * [`text`] lays out sketch text (bundled Liberation fonts) in text boxes.
//! * [`inference`] computes snapping / auto-constraint candidates for the UI.
//!
//! All quantities are SI (meters, radians) in `f64`.

pub mod constraints;
mod constructive;
mod dof;
mod drag_hold;
mod dual;
pub mod entities;
mod equations;
pub mod dxf;
pub mod cad;
pub mod dwg;
pub mod eval;
pub mod geom;
pub mod ids;
pub mod inference;
pub mod intersect;
mod linalg;
pub mod nurbs;
mod fillet_leg;
mod offset;
mod offset_chain;
mod offset_corner;
mod offset_cut;
mod offset_fold;
mod offset_loop;
mod offset_open;
mod offset_room;
mod offset_tips;
mod offset_untied;
mod parted;
mod renumber;
pub mod regions;
pub mod select;
pub mod shapes;
pub mod sketch;
mod slot_caps;
mod slot_drag;
pub mod solver;
mod spline_drag;
pub mod text;
pub mod tools;

pub use constraints::{reflect, Constraint, ConstraintKind, DistanceMode, Hints};
pub use entities::{Entity, EntityKind, Geometry};
pub use geom::{BBox, Curve2, ScreenMetric};
pub use ids::{ConstraintId, EntityId};
pub use inference::{infer, wakes_middle, AutoConstraint, Inference, InferenceContext, InferenceKind, SketchTool, ORIGIN};
pub use nurbs::Nurbs;
pub use parted::Parted;
pub use renumber::NewSketchIds;
pub use select::RelatedSelection;
pub use regions::{ProfileIssue, ProfileLoop, ProfileSegment, Region, RegionId, SegmentSource, Wire};
pub use shapes::*;
pub use sketch::{Sketch, SketchError};
pub use solver::{ConstraintState, DragHandle, SolveOptions, SolveReport, SolveStatus};
pub use tools::{EditResult, Transform};

pub use glam::DVec2;
