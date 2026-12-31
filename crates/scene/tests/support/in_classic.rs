//! For the tests of Classic's own colours and widths.

/// True where Classic shows: here, or in a process of its own once the new look is the default (the look is the
/// process's). `test` of the test module `module`; before the GPU's lock is taken, which that process takes as well.
pub fn in_classic(module: &str, test: &str) -> bool {
    const THEME: &str = "NOSHAPE_THEME";
    if !noshape_theme::NEW_BY_DEFAULT {
        return true;
    }
    if std::env::var(THEME).as_deref() == Ok("classic") {
        noshape_theme::set_current(noshape_theme::shipped("classic-light").unwrap());
        return true;
    }
    let name = format!("{}::{test}", module.split_once("::").map_or(module, |m| m.1));
    let run = std::process::Command::new(std::env::current_exe().unwrap()).args([&name, "--exact", "--nocapture"]).env(THEME, "classic").output().unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    assert!(run.status.success() && said.contains("1 passed"), "{name}: {said}{}", String::from_utf8_lossy(&run.stderr));
    false
}
