// Integration test for SigmaOS-gnu-xz
use sigmaos_xz::*;

#[test]
fn crate_links_and_runs() {
    assert_eq!(mode_from_argv0("xz"), Mode::Compress);
    assert!(find_backend().is_some());
}
