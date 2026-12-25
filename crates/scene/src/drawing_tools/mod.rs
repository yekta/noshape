//! The drawing editor's tools, GUI-free, shared by the app's Drawing tab and
//! the agent API (docs/handoff/agent-api.md, "Drawing tools extraction
//! plan"). Slice 1: the tool, pick, selection, drag and overlay types and the
//! vector helpers. Slice 2: picking ([`SheetPick`]). Slice 3: the smart
//! dimension, grips and drags, and the pending annotation / view previews.
//! Slice 4: the dialogs' options as plain values ([`ViewOptions`] etc.).
//! Slice 5: what the tools commit (`commit.rs`).

pub mod geom;
mod commit;
mod jog;
mod measure;
mod opts;
mod overlay;
mod pending;
mod pick;
mod smart;
mod sketch;
mod types;
pub mod annotation_edit;
pub mod paste_html;
pub mod table_edit;
pub mod replicate;
pub mod view_edit;

pub use commit::*;
pub use overlay::{Overlay, SnapMark, SNAP_DISC_PX};
pub use jog::{AutoArm, CentermarkArms, seg_dist};
pub use measure::{MEASURE_UNITS, MeasurePick, Measured, measure_pick_names, measure_rows};
pub use annotation_edit::LeaderHit;
pub use opts::*;
pub use pending::ToolValues;
pub use pick::{GRIPSIZE_PX, PICKBOX_PX, SELECT_TEXT_REACH_PX, SheetPick, VIEW_REACH_MM, closed_circle, in_view_reach, view_frame_box};
pub use smart::{Refs, same, view_of};
pub use sketch::{SkCon, SkTool, constraint_ready, sketch_constraint};
pub use types::*;
