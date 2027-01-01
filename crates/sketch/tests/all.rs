//! Every integration test file of this crate in one test binary (tools/tiers/merge-tests.py): one link
//! instead of one per file. Run one file's tests with `cargo test -p <crate> --test all <file>::`.

mod bench;
mod bent_sheet;
mod constraints_more;
mod dwg;
mod free_arc;
mod free_shapes_follow;
mod fuzz;
mod led_by_a_line;
mod live_fuzz;
mod misc;
mod offset_chains;
mod offset_curves;
mod onshape_ux;
mod regions;
mod shapes;
mod slot_chains;
mod solve_time;
mod solver_basic;
mod text_and_tools;
mod tools;
