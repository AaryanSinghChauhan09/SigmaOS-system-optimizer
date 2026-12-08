// Integration test for SigmaOS-system-optimizer
// Verifies the sysctl tuning advisor API works end to end.
#![allow(unused_imports)]

use sigmaos_system_optimizer as lib;

#[test]
fn crate_links_and_runs() {
    assert!(!lib::TUNINGS.is_empty());
    let values = lib::live_values(&[]);
    let evals = lib::evaluate_all(&values);
    assert_eq!(evals.len(), lib::TUNINGS.len());
}
