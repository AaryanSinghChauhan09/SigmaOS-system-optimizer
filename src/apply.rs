#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! Apply module: write sysctl.d drop-in files and optionally activate them.

use crate::state;
use crate::{Eval, Verdict};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Configuration for an apply run.
pub struct ApplyConfig {
    /// Destination path for the drop-in file.
    pub dest: PathBuf,
    /// Whether to run `sysctl` to activate the settings immediately.
    pub activate: bool,
}

/// Result of a successful apply.
pub struct ApplyResult {
    /// Number of tunables written to the drop-in file.
    pub tunables_written: usize,
    /// ISO-8601 timestamp of this apply.
    pub timestamp: String,
}

/// Errors that can occur during apply.
#[derive(Debug)]
pub enum ApplyError {
    /// Root privileges required (dest is under /etc or /usr/lib).
    PermissionDenied(String),
    /// Filesystem I/O error.
    Io(io::Error),
    /// sysctl activation failed.
    ActivationFailed(String),
}

impl std::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PermissionDenied(msg) => write!(f, "permission denied: {}", msg),
            Self::Io(e) => write!(f, "I/O error: {}", e),
            Self::ActivationFailed(msg) => write!(f, "activation failed: {}", msg),
        }
    }
}

impl From<io::Error> for ApplyError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

fn sysctl_apply_bin() -> String {
    std::env::var("SIGMAOS_SYSCTL_APPLY").unwrap_or_else(|_| "sysctl".into())
}

fn is_privileged_path(p: &Path) -> bool {
    p.starts_with("/etc") || p.starts_with("/usr/lib")
}

fn now_iso8601() -> String {
    // Use a simple timestamp from the system
    let output = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output();
    match output {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => "unknown".to_string(),
    }
}

/// Apply tuning recommendations to a drop-in file.
pub fn apply(config: &ApplyConfig, evals: &[Eval]) -> Result<ApplyResult, ApplyError> {
    tracing::info!(
        "sigmaos-system-optimizer: apply start dest={}",
        config.dest.display()
    );

    // Permission check for privileged paths
    #[cfg(unix)]
    if is_privileged_path(&config.dest) {
        let uid = nix::unistd::geteuid();
        if !uid.is_root() {
            let msg = format!(
                "writing to {} requires root (uid={})",
                config.dest.display(),
                uid
            );
            return Err(ApplyError::PermissionDenied(msg));
        }
    }

    let timestamp = now_iso8601();

    // Build drop-in content
    let mut content = format!(
        "# SigmaOS system tuning recommendations\n# Generated: {}\n",
        timestamp
    );
    let mut count = 0usize;

    for e in evals {
        if e.verdict != Verdict::Tune {
            continue;
        }
        count += 1;
        let security_prefix = if e.tuning.security_relevant {
            "[SECURITY] "
        } else {
            ""
        };
        content.push_str(&format!(
            "# {}{}: {} [current: {}, suggest: {}{}]\n{} = {}\n",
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

    if count == 0 {
        content.push_str("# all tunables within recommended range\n");
    }

    // Write atomically: dest.tmp → rename to dest
    let tmp = {
        let mut t = config.dest.clone();
        let fname = t
            .file_name()
            .map(|n| {
                let mut s = n.to_os_string();
                s.push(".tmp");
                s
            })
            .unwrap_or_else(|| std::ffi::OsString::from("dropin.tmp"));
        t.set_file_name(fname);
        t
    };

    if let Some(parent) = config.dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| {
                tracing::error!(
                    "sigmaos-system-optimizer: failed to create parent dir {}: {}",
                    parent.display(),
                    e
                );
                ApplyError::Io(e)
            })?;
        }
    }

    std::fs::write(&tmp, &content).map_err(|e| {
        tracing::error!(
            "sigmaos-system-optimizer: failed to write tmp file {}: {}",
            tmp.display(),
            e
        );
        ApplyError::Io(e)
    })?;

    #[cfg(unix)]
    {
        let perms = std::fs::Permissions::from_mode(0o644);
        if let Err(e) = std::fs::set_permissions(&tmp, perms) {
            let _ = std::fs::remove_file(&tmp);
            tracing::error!(
                "sigmaos-system-optimizer: failed to set permissions on {}: {}",
                tmp.display(),
                e
            );
            return Err(ApplyError::Io(e));
        }
    }

    std::fs::rename(&tmp, &config.dest).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        tracing::error!(
            "sigmaos-system-optimizer: failed to rename {} -> {}: {}",
            tmp.display(),
            config.dest.display(),
            e
        );
        ApplyError::Io(e)
    })?;

    // Activate if requested
    if config.activate {
        let status = Command::new(sysctl_apply_bin())
            .arg("-p")
            .arg(&config.dest)
            .output();
        match status {
            Ok(out) if out.status.success() => {}
            Ok(out) => {
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                return Err(ApplyError::ActivationFailed(stderr));
            }
            Err(e) => {
                return Err(ApplyError::ActivationFailed(e.to_string()));
            }
        }
    }

    // Save state
    let mut s = state::load();
    s.last_apply = Some(timestamp.clone());
    s.last_apply_dest = Some(config.dest.to_string_lossy().into_owned());
    s.tunables_written = Some(count);
    if let Err(e) = state::save(&s) {
        tracing::warn!("sigmaos-system-optimizer: failed to save state: {}", e);
    }

    tracing::info!(
        "sigmaos-system-optimizer: apply complete {} tunables written to {}",
        count,
        config.dest.display()
    );

    Ok(ApplyResult {
        tunables_written: count,
        timestamp,
    })
}
