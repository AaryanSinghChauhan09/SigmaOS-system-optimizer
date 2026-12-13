#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! JSON serialization for evaluations, tunables, and conf maps.

use crate::{Eval, Tuning};
use serde::Serialize;
use std::collections::BTreeMap;

/// JSON representation of a single evaluation.
#[derive(Debug, Serialize)]
pub struct EvalJson {
    pub key: String,
    pub desc: String,
    pub current: Option<String>,
    pub suggest: i64,
    pub unit: String,
    pub verdict: String,
    pub security: bool,
}

/// Serialize a slice of evaluations to a JSON array string (ends with `\n`).
pub fn evals_to_json(evals: &[Eval]) -> Result<String, serde_json::Error> {
    let items: Vec<EvalJson> = evals
        .iter()
        .map(|e| EvalJson {
            key: e.tuning.key.to_string(),
            desc: e.tuning.desc.to_string(),
            current: e.current.clone(),
            suggest: e.tuning.suggest,
            unit: e.tuning.unit.to_string(),
            verdict: e.verdict.label().to_string(),
            security: e.tuning.security_relevant,
        })
        .collect();
    let mut s = serde_json::to_string_pretty(&items)?;
    s.push('\n');
    Ok(s)
}

/// Serialize a slice of Tuning references to a JSON array string (ends with `\n`).
pub fn tunables_to_json(tunables: &[&Tuning]) -> Result<String, serde_json::Error> {
    #[derive(Serialize)]
    struct TuningJson {
        key: String,
        desc: String,
        min: Option<i64>,
        max: Option<i64>,
        suggest: i64,
        unit: String,
        security_relevant: bool,
    }
    let items: Vec<TuningJson> = tunables
        .iter()
        .map(|t| TuningJson {
            key: t.key.to_string(),
            desc: t.desc.to_string(),
            min: t.min,
            max: t.max,
            suggest: t.suggest,
            unit: t.unit.to_string(),
            security_relevant: t.security_relevant,
        })
        .collect();
    let mut s = serde_json::to_string_pretty(&items)?;
    s.push('\n');
    Ok(s)
}

/// Serialize a BTreeMap<String, String> conf to a JSON object string (ends with `\n`).
pub fn conf_to_json(conf: &BTreeMap<String, String>) -> Result<String, serde_json::Error> {
    let mut s = serde_json::to_string_pretty(conf)?;
    s.push('\n');
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluate_all;

    fn make_evals() -> Vec<Eval> {
        let mut v = BTreeMap::new();
        v.insert("vm.swappiness".to_string(), "200".to_string());
        v.insert("net.ipv4.tcp_syncookies".to_string(), "0".to_string());
        evaluate_all(&v)
    }

    #[test]
    fn evals_json_is_valid() {
        let evals = make_evals();
        let s = evals_to_json(&evals).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert!(parsed.is_array());
        assert!(s.ends_with('\n'));
    }

    #[test]
    fn evals_json_has_required_fields() {
        let evals = make_evals();
        let s = evals_to_json(&evals).unwrap();
        let arr: Vec<serde_json::Value> = serde_json::from_str(&s).unwrap();
        for item in &arr {
            assert!(item.get("key").is_some());
            assert!(item.get("desc").is_some());
            assert!(item.get("suggest").is_some());
            assert!(item.get("verdict").is_some());
            assert!(item.get("security").is_some());
        }
    }

    #[test]
    fn tunables_json_is_valid() {
        let tunables: Vec<&Tuning> = crate::TUNINGS.iter().collect();
        let s = tunables_to_json(&tunables).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert!(parsed.is_array());
        assert!(s.ends_with('\n'));
    }

    #[test]
    fn conf_json_is_valid() {
        let mut conf = BTreeMap::new();
        conf.insert("vm.swappiness".to_string(), "10".to_string());
        conf.insert("fs.file-max".to_string(), "2097152".to_string());
        let s = conf_to_json(&conf).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert!(parsed.is_object());
        assert_eq!(parsed["vm.swappiness"].as_str(), Some("10"));
        assert!(s.ends_with('\n'));
    }
}
