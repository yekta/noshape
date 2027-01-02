//! Every integration test file of this crate in one test binary (tools/tiers/merge-tests.py): one link
//! instead of one per file. Run one file's tests with `cargo test -p <crate> --test all <file>::`.

mod bench;
mod bent_sheet;
mod carried_with_projected;
mod constraints_more;
mod corners;
mod drag_over_split_copy;
mod dwg;
mod free_arc;
mod free_line_ends_stay;
mod free_plate_keeps_its_base;
mod free_shapes_follow;
mod fuzz;
mod led_by_a_line;
mod live_fuzz;
mod misc;
mod moved_projected_corner;
mod offset_arcs_stay_concentric;
mod offset_chains;
mod offset_curves;
mod offset_of_used;
mod onshape_ux;
mod projected;
mod rail_keeps_its_free_side;
mod regions;
mod shapes;
mod slot_chains;
mod solve_time;
mod solver_basic;
mod text_and_tools;
mod tools;
mod zero_length_line;
