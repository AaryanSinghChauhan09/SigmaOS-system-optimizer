#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! system-optimizer — sysctl tuning advisor.
//!
//! Real implementation inspired by `sysctl -a`, sysctl.d(5) drop-in
//! semantics and distro tuning guides:
//! - Read `sysctl -a` or /proc/sys files → key=value map.
//! - Built-in recommendation table (swappiness, cache pressure,
//!   file-max, somaxconn, pid_max, overcommit, dirty ratios, etc.)
//!   with ideal ranges and rationale.
//! - Evaluate live values → per-key verdict (ok/tune/info).
//! - Parse sysctl.d/*.conf files (comments, key=value) and render
//!   recommended drop-ins.
//!
//! Env: SIGMAOS_SYSCTL (default "sysctl"), SIGMAOS_SYSCTL_CONF_DIRS
//! (colon-separated; default /etc/sysctl.d:/usr/lib/sysctl.d:/run/sysctl.d).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub mod apply;
pub mod json;
pub mod state;

fn sysctl_bin() -> String {
    std::env::var("SIGMAOS_SYSCTL").unwrap_or_else(|_| "sysctl".into())
}

/// A tunable with recommended range.
#[derive(Debug, Clone)]
pub struct Tuning {
    pub key: &'static str,
    pub desc: &'static str,
    /// inclusive acceptable range (None = unbounded side)
    pub min: Option<i64>,
    pub max: Option<i64>,
    /// suggested value when out of range
    pub suggest: i64,
    pub unit: &'static str,
    /// whether this tunable has security implications
    pub security_relevant: bool,
}

/// Built-in tuning table (generic Linux server/desktop guidance).
pub static TUNINGS: &[Tuning] = &[
    Tuning {
        key: "vm.swappiness",
        desc: "swap tendency (lower = keep RAM)",
        min: Some(1),
        max: Some(60),
        suggest: 10,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "vm.vfs_cache_pressure",
        desc: "inode/dentry cache reclaim",
        min: Some(50),
        max: Some(200),
        suggest: 100,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "vm.overcommit_memory",
        desc: "0=heuristic 1=always 2=strict",
        min: Some(0),
        max: Some(2),
        suggest: 0,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "vm.dirty_ratio",
        desc: "max dirty pages % before writeback",
        min: Some(5),
        max: Some(40),
        suggest: 20,
        unit: "%",
        security_relevant: false,
    },
    Tuning {
        key: "vm.dirty_background_ratio",
        desc: "background writeback %",
        min: Some(1),
        max: Some(20),
        suggest: 5,
        unit: "%",
        security_relevant: false,
    },
    Tuning {
        key: "fs.file-max",
        desc: "system-wide open files",
        min: Some(65536),
        max: None,
        suggest: 2097152,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "fs.nr_open",
        desc: "per-process open files max",
        min: Some(1048576),
        max: None,
        suggest: 1048576,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "kernel.pid_max",
        desc: "max pids",
        min: Some(32768),
        max: Some(4194304),
        suggest: 4194304,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "net.core.somaxconn",
        desc: "listen backlog",
        min: Some(128),
        max: Some(8192),
        suggest: 4096,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "net.ipv4.tcp_max_syn_backlog",
        desc: "SYN backlog",
        min: Some(128),
        max: Some(8192),
        suggest: 4096,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "net.ipv4.ip_local_port_range",
        desc: "ephemeral port range",
        min: None,
        max: None,
        suggest: 32768,
        unit: "",
        security_relevant: false,
    }, // special: "32768 60999"
    Tuning {
        key: "kernel.printk",
        desc: "console loglevel",
        min: Some(4),
        max: Some(7),
        suggest: 4,
        unit: "",
        security_relevant: false,
    }, // "4 4 1 7" → check first
    Tuning {
        key: "net.ipv4.tcp_fin_timeout",
        desc: "FIN wait seconds",
        min: Some(15),
        max: Some(60),
        suggest: 30,
        unit: "s",
        security_relevant: false,
    },
    // --- Security-relevant tunables ---
    Tuning {
        key: "kernel.nmi_watchdog",
        desc: "NMI watchdog (0=disable for performance)",
        min: Some(0),
        max: Some(1),
        suggest: 0,
        unit: "",
        security_relevant: false,
    },
    Tuning {
        key: "kernel.sysrq",
        desc: "SysRq key (0=disable, 1=enable all)",
        min: Some(0),
        max: Some(0),
        suggest: 0,
        unit: "",
        security_relevant: true,
    },
    Tuning {
        key: "net.ipv4.tcp_syncookies",
        desc: "SYN flood protection via cookies",
        min: Some(1),
        max: Some(1),
        suggest: 1,
        unit: "",
        security_relevant: true,
    },
    Tuning {
        key: "net.ipv4.conf.all.rp_filter",
        desc: "reverse path filtering (1=strict)",
        min: Some(1),
        max: Some(1),
        suggest: 1,
        unit: "",
        security_relevant: true,
    },
    Tuning {
        key: "net.ipv4.ip_forward",
        desc: "IP packet forwarding (0=disable on non-routers)",
        min: Some(0),
        max: Some(0),
        suggest: 0,
        unit: "",
        security_relevant: true,
    },
    Tuning {
        key: "vm.max_map_count",
        desc: "max virtual memory areas per process",
        min: Some(65530),
        max: None,
        suggest: 262144,
        unit: "",
        security_relevant: false,
    },
];

/// Evaluation verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// within recommended range
    Ok,
    /// outside range — tuning suggested
    Tune,
    /// key not present on this system
    Absent,
    /// non-numeric / unparseable
    Unknown,
}

impl Verdict {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Tune => "tune",
            Self::Absent => "absent",
            Self::Unknown => "?",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Eval {
    pub tuning: &'static Tuning,
    pub current: Option<String>,
    pub verdict: Verdict,
}

/// Extract a numeric value from a sysctl value string.
/// Handles "60", "4 4 1 7" (first number), "32768 60999".
pub fn first_number(v: &str) -> Option<i64> {
    v.split_whitespace().next()?.parse().ok()
}

/// Evaluate one tuning against a value map.
pub fn evaluate(t: &'static Tuning, values: &BTreeMap<String, String>) -> Eval {
    let Some(raw) = values.get(t.key) else {
        return Eval {
            tuning: t,
            current: None,
            verdict: Verdict::Absent,
        };
    };
    let Some(n) = first_number(raw) else {
        return Eval {
            tuning: t,
            current: Some(raw.clone()),
            verdict: Verdict::Unknown,
        };
    };
    let in_range = t.min.is_none_or(|lo| n >= lo) && t.max.is_none_or(|hi| n <= hi);
    let verdict = if in_range { Verdict::Ok } else { Verdict::Tune };
    tracing::debug!("evaluated key={} verdict={:?}", t.key, verdict);
    Eval {
        tuning: t,
        current: Some(raw.clone()),
        verdict,
    }
}

/// Evaluate all built-in tunings.
pub fn evaluate_all(values: &BTreeMap<String, String>) -> Vec<Eval> {
    TUNINGS.iter().map(|t| evaluate(t, values)).collect()
}

/// Parse `sysctl -a` output (`key = value` lines).
pub fn parse_sysctl_a(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        let t = line.trim();
        if let Some((k, v)) = t.split_once(" = ") {
            m.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    m
}

/// Parse a sysctl.d conf file (key=value, # comments, optional
/// `key = value` and `-` prefix ignored).
pub fn parse_sysctl_conf(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            m.insert(
                k.trim().trim_start_matches('-').to_string(),
                v.trim().to_string(),
            );
        }
    }
    m
}

/// Load all sysctl.d drop-ins in precedence order (later overrides).
/// sysctl.d(5): /etc > /run > /usr/lib; files sorted lexically.
pub fn load_sysctld(dirs: &[PathBuf]) -> BTreeMap<String, String> {
    // collect files per dir, sort dirs by precedence (first = lowest)
    let mut merged = BTreeMap::new();
    for dir in dirs {
        let Ok(rd) = fs::read_dir(dir) else { continue };
        let mut files: Vec<PathBuf> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("conf"))
            .collect();
        files.sort();
        for f in files {
            if let Ok(t) = fs::read_to_string(&f) {
                for (k, v) in parse_sysctl_conf(&t) {
                    merged.insert(k, v);
                }
            }
        }
    }
    merged
}

/// Default conf dirs in increasing precedence (applied last wins).
pub fn default_conf_dirs() -> Vec<PathBuf> {
    if let Ok(x) = std::env::var("SIGMAOS_SYSCTL_CONF_DIRS") {
        return x.split(':').map(PathBuf::from).collect();
    }
    vec![
        PathBuf::from("/usr/lib/sysctl.d"),
        PathBuf::from("/run/sysctl.d"),
        PathBuf::from("/etc/sysctl.d"),
    ]
}

/// Fetch live `sysctl -a` values.
pub fn live_values(keys: &[&str]) -> BTreeMap<String, String> {
    // single sysctl call per key is slow; use `sysctl -a` once if no keys
    let mut m = BTreeMap::new();
    if keys.is_empty() {
        if let Ok(out) = Command::new(sysctl_bin()).args(["-a"]).output() {
            if out.status.success() {
                return parse_sysctl_a(&String::from_utf8_lossy(&out.stdout));
            }
        }
        return m;
    }
    for k in keys {
        if let Ok(out) = Command::new(sysctl_bin()).arg(k).output() {
            if out.status.success() {
                let t = String::from_utf8_lossy(&out.stdout);
                // "vm.swappiness = 60"
                if let Some((kk, v)) = t.trim().split_once(" = ") {
                    m.insert(kk.trim().to_string(), v.trim().to_string());
                } else if let Some((kk, v)) = t.trim().split_once('=') {
                    m.insert(kk.trim().to_string(), v.trim().to_string());
                }
            }
        }
    }
    m
}

/// Render a sysctl.d drop-in recommending changes for Tune verdicts.
pub fn render_dropin(evals: &[Eval]) -> String {
    let mut out = String::from("# SigmaOS system tuning recommendations\n");
    let mut any = false;
    for e in evals {
        if e.verdict != Verdict::Tune {
            continue;
        }
        any = true;
        let security_prefix = if e.tuning.security_relevant {
            "[SECURITY] "
        } else {
            ""
        };
        out.push_str(&format!(
            "# {}{}: {} (current: {}, suggested: {}{})\n{} = {}\n",
            security_prefix,
            e.tuning.key,
            e.tuning.desc,
            e.current.as_deref().unwrap_or("?"),
            e.tuning.suggest,
            e.tuning.unit,
            e.tuning.key,
            e.tuning.suggest
        ));
    }
    if !any {
        out.push_str("# all tunables within recommended range\n");
    }
    out
}

/// Format one evaluation line for human-readable output.
pub fn format_eval_line(e: &Eval) -> String {
    let security_tag = if e.tuning.security_relevant && e.verdict == Verdict::Tune {
        "[SECURITY] "
    } else {
        ""
    };
    format!(
        "{:>7} {}{:<38} current={:<22} suggest={}{}  {}",
        e.verdict.label(),
        security_tag,
        e.tuning.key,
        e.current.as_deref().unwrap_or("-"),
        e.tuning.suggest,
        e.tuning.unit,
        e.tuning.desc
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_number_multi() {
        assert_eq!(first_number("60"), Some(60));
        assert_eq!(first_number("4 4 1 7"), Some(4));
        assert_eq!(first_number("32768 60999"), Some(32768));
        assert_eq!(first_number("abc"), None);
    }

    #[test]
    fn evaluate_verdicts() {
        let mut v = BTreeMap::new();
        v.insert("vm.swappiness".into(), "100".into()); // above max 60
        v.insert("fs.file-max".into(), "65536".into()); // at min
        v.insert("kernel.pid_max".into(), "32768".into()); // at min
        let evals = evaluate_all(&v);
        let sw = evals
            .iter()
            .find(|e| e.tuning.key == "vm.swappiness")
            .unwrap();
        assert_eq!(sw.verdict, Verdict::Tune);
        let fm = evals
            .iter()
            .find(|e| e.tuning.key == "fs.file-max")
            .unwrap();
        assert_eq!(fm.verdict, Verdict::Ok);
        // absent key
        let somax = evals
            .iter()
            .find(|e| e.tuning.key == "net.core.somaxconn")
            .unwrap();
        assert_eq!(somax.verdict, Verdict::Absent);
    }

    #[test]
    fn parse_sysctl_a_works() {
        let t = "vm.swappiness = 60\nkernel.pid_max = 4194304\n";
        let m = parse_sysctl_a(t);
        assert_eq!(m["vm.swappiness"], "60");
        assert_eq!(m["kernel.pid_max"], "4194304");
    }

    #[test]
    fn parse_conf() {
        let t = "# comment\nvm.swappiness=10\n; semi\nkernel.pid_max = 32768\n";
        let m = parse_sysctl_conf(t);
        assert_eq!(m["vm.swappiness"], "10");
        assert_eq!(m["kernel.pid_max"], "32768");
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn sysctld_precedence() {
        let tmp = std::env::temp_dir().join("sig-sysctl-usr");
        let tmp2 = std::env::temp_dir().join("sig-sysctl-etc");
        let _ = fs::create_dir_all(&tmp);
        let _ = fs::create_dir_all(&tmp2);
        fs::write(tmp.join("10-a.conf"), "vm.swappiness=60\n").unwrap();
        fs::write(tmp2.join("10-a.conf"), "vm.swappiness=10\n").unwrap();
        // /etc applied after /usr/lib → wins
        let m = load_sysctld(&[tmp.clone(), tmp2.clone()]);
        assert_eq!(m["vm.swappiness"], "10");
        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::remove_dir_all(&tmp2);
    }

    #[test]
    fn dropin_render() {
        let mut v = BTreeMap::new();
        v.insert("vm.swappiness".into(), "200".into());
        let evals = evaluate_all(&v);
        let out = render_dropin(&evals);
        assert!(out.contains("vm.swappiness = 10"));
    }

    #[test]
    fn security_relevant_flags() {
        let tcp_sync = TUNINGS
            .iter()
            .find(|t| t.key == "net.ipv4.tcp_syncookies")
            .unwrap();
        assert!(tcp_sync.security_relevant);

        let rp_filter = TUNINGS
            .iter()
            .find(|t| t.key == "net.ipv4.conf.all.rp_filter")
            .unwrap();
        assert!(rp_filter.security_relevant);

        let ip_forward = TUNINGS
            .iter()
            .find(|t| t.key == "net.ipv4.ip_forward")
            .unwrap();
        assert!(ip_forward.security_relevant);

        let sysrq = TUNINGS.iter().find(|t| t.key == "kernel.sysrq").unwrap();
        assert!(sysrq.security_relevant);

        // non-security tunables should be false
        let swappiness = TUNINGS.iter().find(|t| t.key == "vm.swappiness").unwrap();
        assert!(!swappiness.security_relevant);
    }

    #[test]
    fn tunings_count() {
        assert!(TUNINGS.len() >= 19);
    }

    #[test]
    fn security_label_in_check_output() {
        let mut v = BTreeMap::new();
        // Set sysrq to 1 so it needs tuning (suggest 0, max 0)
        v.insert("kernel.sysrq".into(), "1".into());
        let evals = evaluate_all(&v);
        let sysrq_eval = evals
            .iter()
            .find(|e| e.tuning.key == "kernel.sysrq")
            .unwrap();
        assert_eq!(sysrq_eval.verdict, Verdict::Tune);
        let line = format_eval_line(sysrq_eval);
        assert!(
            line.contains("[SECURITY]"),
            "expected [SECURITY] in: {}",
            line
        );
    }

    #[test]
    fn json_output_valid() {
        let mut v = BTreeMap::new();
        v.insert("vm.swappiness".into(), "200".into());
        let evals = evaluate_all(&v);
        let json_str = crate::json::evals_to_json(&evals).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert!(parsed.is_array());
        let arr = parsed.as_array().unwrap();
        assert!(!arr.is_empty());
        // Find vm.swappiness entry
        let sw = arr
            .iter()
            .find(|x| x["key"].as_str() == Some("vm.swappiness"))
            .unwrap();
        assert_eq!(sw["verdict"].as_str(), Some("tune"));
        assert!(sw.get("security").is_some());
        assert!(json_str.ends_with('\n'));
    }
}
