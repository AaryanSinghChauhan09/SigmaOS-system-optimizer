// Property-based tests for sigmaos-system-optimizer.
// Uses proptest with 256 cases minimum.

use proptest::prelude::*;
use sigmaos_system_optimizer as lib;
use std::collections::BTreeMap;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Property 1 — parse_sysctl_a never panics for any generated String.
    #[test]
    fn parse_sysctl_a_never_panics(s in ".*") {
        let _ = lib::parse_sysctl_a(&s);
    }

    /// Property 2 — For every Tuning with both min and max Some, any i64 in
    /// [min, max] → verdict Ok; any value outside → verdict Tune.
    #[test]
    fn tuning_verdict_matches_range(
        tuning_idx in 0usize..lib::TUNINGS.len(),
        value in i64::MIN..i64::MAX,
    ) {
        let t = &lib::TUNINGS[tuning_idx];
        // Only test tunables that have both bounds defined
        if let (Some(min), Some(max)) = (t.min, t.max) {
            let mut values = BTreeMap::new();
            values.insert(t.key.to_string(), value.to_string());
            let evals = lib::evaluate_all(&values);
            let eval = evals.iter().find(|e| e.tuning.key == t.key).unwrap();

            if value >= min && value <= max {
                prop_assert_eq!(eval.verdict, lib::Verdict::Ok,
                    "value {} in [{}, {}] should be Ok for key {}", value, min, max, t.key);
            } else {
                prop_assert_eq!(eval.verdict, lib::Verdict::Tune,
                    "value {} outside [{}, {}] should be Tune for key {}", value, min, max, t.key);
            }
        }
    }

    /// Property 3 — render_dropin is deterministic: same input → same output.
    #[test]
    fn render_dropin_is_deterministic(
        // Generate a subset of tuning keys with values that may be in or out of range
        seed in 0u64..=u64::MAX,
    ) {
        let mut values = BTreeMap::new();
        // Use seed to vary which tunables are in/out of range
        for (i, t) in lib::TUNINGS.iter().enumerate() {
            let v = if (seed >> (i % 64)) & 1 == 0 {
                t.suggest
            } else {
                t.suggest.saturating_add(1000)
            };
            values.insert(t.key.to_string(), v.to_string());
        }
        let evals = lib::evaluate_all(&values);
        let out1 = lib::render_dropin(&evals);
        let out2 = lib::render_dropin(&evals);
        prop_assert_eq!(out1, out2);
    }

    /// Property 4 — evals_to_json output is valid UTF-8 and ends with '\n'.
    #[test]
    fn evals_to_json_valid_utf8_ends_newline(
        seed in 0u64..=u64::MAX,
    ) {
        let mut values = BTreeMap::new();
        for (i, t) in lib::TUNINGS.iter().enumerate() {
            let v = if (seed >> (i % 64)) & 1 == 0 {
                t.suggest
            } else {
                t.suggest.saturating_add(999)
            };
            values.insert(t.key.to_string(), v.to_string());
        }
        let evals = lib::evaluate_all(&values);
        let json_str = lib::json::evals_to_json(&evals).unwrap();
        // Valid UTF-8 (String is always valid UTF-8 in Rust)
        prop_assert!(std::str::from_utf8(json_str.as_bytes()).is_ok());
        prop_assert!(json_str.ends_with('\n'),
            "JSON output should end with newline, got: {:?}", &json_str[json_str.len().saturating_sub(5)..]);
    }
}
