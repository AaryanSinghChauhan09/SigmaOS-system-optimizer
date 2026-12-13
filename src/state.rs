#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! Persistent state for sigmaos-system-optimizer.

use serde::{Deserialize, Serialize};
use std::io;
use std::path::PathBuf;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Persisted optimizer state.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OptimizerState {
    pub last_apply: Option<String>,
    pub last_apply_dest: Option<String>,
    pub tunables_written: Option<usize>,
}

/// Resolve the state file path.
/// Falls back to `~/.local/state/sigmaos/system-optimizer.json` when
/// `dirs::state_dir()` is unavailable.
pub fn state_path() -> PathBuf {
    let base = dirs_state_dir().unwrap_or_else(|| {
        let mut h = home_dir();
        h.push(".local");
        h.push("state");
        h
    });
    base.join("sigmaos").join("system-optimizer.json")
}

/// Return the XDG state dir, using $XDG_STATE_HOME or ~/.local/state.
fn dirs_state_dir() -> Option<PathBuf> {
    if let Ok(v) = std::env::var("XDG_STATE_HOME") {
        if !v.is_empty() {
            return Some(PathBuf::from(v));
        }
    }
    let mut h = home_dir();
    h.push(".local");
    h.push("state");
    Some(h)
}

fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"))
}

/// Load state from disk. Returns `Default` on missing or corrupt file.
pub fn load() -> OptimizerState {
    let path = state_path();
    match std::fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str(&text) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("state file corrupt ({}): {}", path.display(), e);
                OptimizerState::default()
            }
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => OptimizerState::default(),
        Err(e) => {
            tracing::warn!("cannot read state file ({}): {}", path.display(), e);
            OptimizerState::default()
        }
    }
}

/// Save state atomically with mode 0600.
pub fn save(s: &OptimizerState) -> io::Result<()> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    let text = serde_json::to_string_pretty(s).map_err(io::Error::other)?;
    std::fs::write(&tmp, text)?;
    #[cfg(unix)]
    {
        let perms = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(&tmp, perms)?;
    }
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trip() {
        let dir = std::env::temp_dir().join(format!("sigmaos-state-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Override state path via XDG_STATE_HOME
        std::env::set_var("XDG_STATE_HOME", dir.to_str().unwrap());

        let s = OptimizerState {
            last_apply: Some("2024-01-01T00:00:00Z".to_string()),
            last_apply_dest: Some("/tmp/test.conf".to_string()),
            tunables_written: Some(5),
        };
        save(&s).unwrap();

        let path = state_path();
        assert!(path.exists());

        #[cfg(unix)]
        {
            let meta = std::fs::metadata(&path).unwrap();
            assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        }

        let loaded = load();
        assert_eq!(loaded.last_apply.as_deref(), Some("2024-01-01T00:00:00Z"));
        assert_eq!(loaded.last_apply_dest.as_deref(), Some("/tmp/test.conf"));
        assert_eq!(loaded.tunables_written, Some(5));

        let _ = std::fs::remove_dir_all(&dir);
        std::env::remove_var("XDG_STATE_HOME");
    }
}
