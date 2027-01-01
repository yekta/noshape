//! `NOSHAPE_RESULTS_CODE`: a release's fingerprint of the code that computes results (build/results_code.rs), empty in
//! any other build and where it can't be told.

#[path = "build/results_code.rs"]
mod results_code;

fn main() {
    println!("cargo:rerun-if-env-changed=NOSHAPE_VERSION");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build/results_code.rs");
    let code = if std::env::var_os("NOSHAPE_VERSION").is_some() { fingerprint() } else { Ok(String::new()) };
    if let Err(e) = &code {
        println!("cargo:warning=kept results stay with this build alone: {e}");
    }
    println!("cargo:rustc-env=NOSHAPE_RESULTS_CODE={}", code.unwrap_or_default());
}

fn fingerprint() -> Result<String, String> {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?).join("../..");
    let root = std::path::absolute(&root).map_err(|e| e.to_string())?;
    let root = results_code::plain(&root);
    let (sources, files) = results_code::sources(&root)?;
    for f in &files {
        println!("cargo:rerun-if-changed={}", f.display());
    }
    let tools = results_code::tools(&|name| {
        println!("cargo:rerun-if-env-changed={name}");
        std::env::var(name).ok()
    })?;
    Ok(format!("{sources:016x}{tools:016x}"))
}
