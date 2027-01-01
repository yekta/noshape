//! For the tests of Classic's own colours and widths, and for those that check a behaviour in both looks. The look is the
//! process's, so each look a test asks for gets one of its own.

const THEME: &str = "NOSHAPE_THEME";

/// True where Classic shows: here, or in a process of its own once the new look is the default. `test` of the test
/// module `module`; before the GPU's lock is taken, which that process takes as well.
pub fn in_classic(module: &str, test: &str) -> bool {
    if !noshape_theme::NEW_BY_DEFAULT || shows("classic") {
        return true;
    }
    run_in("classic", module, test);
    false
}

/// [`in_classic`] for a test that runs in Classic and in the new look: true in each of its two processes.
pub fn in_both_looks(module: &str, test: &str) -> bool {
    if shows("classic") || shows("light") {
        return true;
    }
    run_in("classic", module, test);
    run_in("light", module, test);
    false
}

fn shows(look: &str) -> bool {
    if std::env::var(THEME).as_deref() != Ok(look) {
        return false;
    }
    let classic = look == "classic";
    noshape_theme::set_current(noshape_theme::shipped(if classic { "classic-light" } else { look }).unwrap());
    assert_eq!(super::view_look::new_look(), !classic, "{look} asked for");
    true
}

fn run_in(look: &str, module: &str, test: &str) {
    let name = format!("{}::{test}", module.split_once("::").map_or(module, |m| m.1));
    let run = std::process::Command::new(std::env::current_exe().unwrap()).args([&name, "--exact", "--nocapture"]).env(THEME, look).output().unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success() && said.contains("1 passed"), "{name} in {look}: {said}{}", String::from_utf8_lossy(&run.stderr));
}
