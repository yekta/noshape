//! What a test that draws does where nothing can be drawn.

/// What `made` holds, or None (and why, on stderr) for the test to skip itself. With `NOSHAPE_REQUIRE_GPU=1` (the land
/// check, T1 and CI on Linux, which have at least lavapipe) the test fails instead of passing without having run.
#[track_caller]
pub fn gpu_or_skip<T, E: std::fmt::Display>(made: Result<T, E>) -> Option<T> {
    made_or_skip(made, std::env::var("NOSHAPE_REQUIRE_GPU").is_ok_and(|v| v == "1"))
}

#[track_caller]
fn made_or_skip<T, E: std::fmt::Display>(made: Result<T, E>, required: bool) -> Option<T> {
    match made {
        Ok(t) => Some(t),
        Err(e) if required => panic!("NOSHAPE_REQUIRE_GPU=1, but no GPU to test on: {e}"),
        Err(e) => {
            eprintln!("skipping: {e}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::made_or_skip;

    #[test]
    fn a_test_without_a_gpu_skips() {
        assert_eq!(made_or_skip(Ok::<_, String>(1), true), Some(1));
        assert_eq!(made_or_skip(Err::<i32, _>("no adapter"), false), None);
    }

    #[test]
    #[should_panic(expected = "no GPU to test on: no adapter")]
    fn a_test_without_a_required_gpu_fails() {
        made_or_skip(Err::<i32, _>("no adapter"), true);
    }
}
