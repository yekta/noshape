//! Every integration test file of this crate in one test binary (tools/tiers/merge-tests.py): one link
//! instead of one per file. Run one file's tests with `cargo test -p <crate> --test all <file>::`.

mod assembly_perf;
mod big_assembly_perf;
mod big_plate_perf;
mod bool_sweep;
mod config_dir;
mod coverage;
mod crop_fixtures;
mod derived_mirror;
mod drawing_drawn_by;
mod dx_perf;
mod e2e;
mod frame_gpu_perf;
mod hidden_edges;
mod install;
mod live;
mod many_parts;
mod mate_flip;
mod mesh_pixels;
mod notices;
mod overflow_fillets;
mod parity;
mod planar_face_mesh;
mod regen_determinism;
mod regen_profile;
mod result_keys;
mod saved_references;
mod shell_tickets;
mod sketch_open_perf;
mod sketch_recursion;
mod sketch_variable_edit;
mod smoke;
mod spawn_guard;
mod symmetric_mirror;
mod twisted_vase;
mod view_look_pictures;
