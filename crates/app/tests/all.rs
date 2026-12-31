//! Every integration test file of this crate in one test binary (tools/tiers/merge-tests.py): one link
//! instead of one per file. Run one file's tests with `cargo test -p <crate> --test all <file>::`.

mod cli_mode;
mod i18n_in_use;
mod i18n_literals;
mod interface_glyphs;
mod no_onshape_assets;
mod quit_signal;
mod style_guard;
