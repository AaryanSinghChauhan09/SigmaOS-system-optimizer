// Integration tests for sigmaos-system-optimizer
// Verifies the sysctl tuning advisor API works end to end.

use sigmaos_system_optimizer as lib;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// All tests that mutate process-global env vars must hold this lock for the
/// full set → act → remove sequence to prevent races on parallel test threads.
fn env_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

#[test]
fn crate_links_and_runs() {
    assert!(!lib::TUNINGS.is_empty());
    let values = lib::live_values(&[]);
    let evals = lib::evaluate_all(&values);
    assert_eq!(evals.len(), lib::TUNINGS.len());
}

/// 10.1 — apply to a temp path, assert file exists, starts with "# SigmaOS",
/// contains "key = suggest" lines for Tune verdicts, no .tmp sibling.
#[test]
fn apply_to_temp_path() {
    let dir = std::env::temp_dir().join(format!("sigmaos-int-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("99-sigmaos-test.conf");

    // Build a value map that will trigger Tune for vm.swappiness (200 > max 60)
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    values.insert("vm.swappiness".to_string(), "200".to_string());
    // Fill in in-range values for security tunables to avoid noise
    values.insert("net.ipv4.tcp_syncookies".to_string(), "1".to_string());
    values.insert("net.ipv4.conf.all.rp_filter".to_string(), "1".to_string());
    values.insert("net.ipv4.ip_forward".to_string(), "0".to_string());
    values.insert("kernel.sysrq".to_string(), "0".to_string());

    let evals = lib::evaluate_all(&values);
    let config = lib::apply::ApplyConfig {
        dest: dest.clone(),
        activate: false,
    };
    let result = lib::apply::apply(&config, &evals).expect("apply should succeed");

    assert!(dest.exists(), "drop-in file should exist");
    let content = std::fs::read_to_string(&dest).unwrap();
    assert!(
        content.starts_with("# SigmaOS"),
        "file should start with '# SigmaOS', got: {:?}",
        &content[..content.len().min(40)]
    );
    // vm.swappiness should appear
    assert!(
        content.contains("vm.swappiness = 10"),
        "should contain suggested value line"
    );
    // No .tmp sibling
    let tmp = dest.with_extension("conf.tmp");
    assert!(!tmp.exists(), ".tmp file should not remain after success");

    assert!(result.tunables_written > 0);

    let _ = std::fs::remove_dir_all(&dir);
}

/// 10.2 — after apply, state::load() returns non-None last_apply; state file is mode 0600.
#[test]
fn apply_saves_state() {
    let unique = format!("sigmaos-int-state-{}-{}", std::process::id(), {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos()
    });
    let dir = std::env::temp_dir().join(unique);
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("99-sigmaos-state-test.conf");
    let state_dir = dir.join("state");
    std::fs::create_dir_all(&state_dir).unwrap();

    // Serialise: XDG_STATE_HOME is process-global.
    let _guard = env_lock().lock().unwrap();
    std::env::set_var("XDG_STATE_HOME", state_dir.to_str().unwrap());

    let mut values: BTreeMap<String, String> = BTreeMap::new();
    values.insert("vm.swappiness".to_string(), "200".to_string());
    let evals = lib::evaluate_all(&values);
    let config = lib::apply::ApplyConfig {
        dest: dest.clone(),
        activate: false,
    };
    lib::apply::apply(&config, &evals).expect("apply should succeed");

    // Load state while XDG_STATE_HOME still points at our test dir.
    let state = lib::state::load();
    let state_file = lib::state::state_path();

    std::env::remove_var("XDG_STATE_HOME");
    drop(_guard);

    assert!(
        state.last_apply.is_some(),
        "last_apply should be set after apply"
    );
    assert!(
        state_file.exists(),
        "state file should exist at {}",
        state_file.display()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = std::fs::metadata(&state_file).unwrap();
        assert_eq!(
            meta.permissions().mode() & 0o777,
            0o600,
            "state file should be mode 0600"
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

/// 10.3 — when all tunables are within range, apply writes header-only file and returns 0.
#[test]
fn apply_no_tune_writes_header_only() {
    let dir = std::env::temp_dir().join(format!("sigmaos-int-notune-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dest = dir.join("99-sigmaos-notune.conf");

    // Build a value map where all tunables are within range.
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    values.insert("vm.swappiness".to_string(), "10".to_string());
    values.insert("vm.vfs_cache_pressure".to_string(), "100".to_string());
    values.insert("vm.overcommit_memory".to_string(), "0".to_string());
    values.insert("vm.dirty_ratio".to_string(), "20".to_string());
    values.insert("vm.dirty_background_ratio".to_string(), "5".to_string());
    values.insert("fs.file-max".to_string(), "2097152".to_string());
    values.insert("fs.nr_open".to_string(), "1048576".to_string());
    values.insert("kernel.pid_max".to_string(), "4194304".to_string());
    values.insert("net.core.somaxconn".to_string(), "4096".to_string());
    values.insert(
        "net.ipv4.tcp_max_syn_backlog".to_string(),
        "4096".to_string(),
    );
    values.insert(
        "net.ipv4.ip_local_port_range".to_string(),
        "32768 60999".to_string(),
    );
    values.insert("kernel.printk".to_string(), "4 4 1 7".to_string());
    values.insert("net.ipv4.tcp_fin_timeout".to_string(), "30".to_string());
    values.insert("kernel.nmi_watchdog".to_string(), "0".to_string());
    values.insert("kernel.sysrq".to_string(), "0".to_string());
    values.insert("net.ipv4.tcp_syncookies".to_string(), "1".to_string());
    values.insert("net.ipv4.conf.all.rp_filter".to_string(), "1".to_string());
    values.insert("net.ipv4.ip_forward".to_string(), "0".to_string());
    values.insert("vm.max_map_count".to_string(), "262144".to_string());

    let evals = lib::evaluate_all(&values);
    let config = lib::apply::ApplyConfig {
        dest: dest.clone(),
        activate: false,
    };
    let result = lib::apply::apply(&config, &evals).expect("apply should succeed");
    assert_eq!(result.tunables_written, 0);

    let content = std::fs::read_to_string(&dest).unwrap();
    assert!(content.contains("all tunables within recommended range"));

    let _ = std::fs::remove_dir_all(&dir);
}

/// 10.4 — JSON round-trip: evals_to_json output parses back with correct verdict and security fields.
#[test]
fn json_round_trip() {
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    values.insert("vm.swappiness".to_string(), "200".to_string());
    values.insert("net.ipv4.tcp_syncookies".to_string(), "0".to_string()); // security tune
    let evals = lib::evaluate_all(&values);
    let json_str = lib::json::evals_to_json(&evals).unwrap();

    let arr: Vec<serde_json::Value> = serde_json::from_str(&json_str).unwrap();
    let sw = arr
        .iter()
        .find(|v| v["key"].as_str() == Some("vm.swappiness"))
        .expect("vm.swappiness should be in JSON output");
    assert_eq!(sw["verdict"].as_str(), Some("tune"));
    assert_eq!(sw["security"].as_bool(), Some(false));

    let tcp = arr
        .iter()
        .find(|v| v["key"].as_str() == Some("net.ipv4.tcp_syncookies"))
        .expect("tcp_syncookies should be in JSON output");
    assert_eq!(tcp["verdict"].as_str(), Some("tune"));
    assert_eq!(tcp["security"].as_bool(), Some(true));
}

/// 10.5 — Mock sysctl test: set SIGMAOS_SYSCTL, call live_values, assert known keys present.
#[test]
fn mock_sysctl_live_values() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/mock_sysctl.sh");
    let _guard = env_lock().lock().unwrap();
    std::env::set_var("SIGMAOS_SYSCTL", script);
    let values = lib::live_values(&[]);
    std::env::remove_var("SIGMAOS_SYSCTL");
    drop(_guard);

    assert!(
        values.contains_key("vm.swappiness"),
        "mock should provide vm.swappiness"
    );
    assert!(
        values.contains_key("net.ipv4.tcp_syncookies"),
        "mock should provide tcp_syncookies"
    );
    assert!(
        values.contains_key("kernel.sysrq"),
        "mock should provide kernel.sysrq"
    );
    assert!(
        values.contains_key("vm.max_map_count"),
        "mock should provide vm.max_map_count"
    );
    assert!(
        values.len() >= 19,
        "mock should provide at least 19 tunables"
    );
}
