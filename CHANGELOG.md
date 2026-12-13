# Changelog

> **Note:** SigmaOS uses a rolling-release model; no version tags are created.

## [0.2.0] - 2025-01-01

### Added

- `apply [--dest <path>] [--activate]` subcommand: writes a sysctl.d drop-in
  file atomically (mode 0644) and optionally activates settings via `sysctl -p`.
- `--json` flag for `check`, `recommend`, `list`, and `conf` subcommands.
- 6 new security-relevant tunables: `kernel.nmi_watchdog`, `kernel.sysrq`,
  `net.ipv4.tcp_syncookies`, `net.ipv4.conf.all.rp_filter`,
  `net.ipv4.ip_forward`, `vm.max_map_count`.
- `security_relevant` field on `Tuning` struct; `[SECURITY]` prefix in
  human-readable output for security tunables with `Tune` verdict.
- `tracing`-based structured logging controlled by `SIGMAOS_LOG` env var.
- `state` module: atomic state persistence at `$XDG_STATE_HOME/sigmaos/system-optimizer.json` (mode 0600).
- `json` module: `evals_to_json`, `tunables_to_json`, `conf_to_json`.
- `apply` module: `ApplyConfig`, `ApplyResult`, `ApplyError`; root check for `/etc` paths.
- 15 unit tests, 6 integration tests, 4 property-based tests (256 cases each).
- `tests/mock_sysctl.sh` covering all 19+ tunables for CI and local testing.
- Consolidated CI (`ci.yml`) with `fmt`, `clippy`, `build`, `test`, `audit` jobs and Cargo cache.
- Wiki pages: `Home.md`, `Architecture.md`, `Development.md`, `Tunables.md`, `Apply-Flow.md`, `Changelog.md`.
- Updated `COMPONENT.toml` with capabilities, dependencies, and correct maturity.

### Fixed

- `Cargo.toml`: added `[[bin]]` section, corrected package name to `sigmaos-system-optimizer`, bumped version to `0.2.0`.
- `STATUS.md` and `AI-AGENT-STATUS.md`: corrected domain from "Init System" to "sysctl tuning advisor".
- All user-facing strings now use `sigmaos-system-optimizer:` prefix.

## [0.1.0] - 2024-12-08

### Added

- Initial implementation: `check`, `get`, `conf`, `recommend`, `list` subcommands.
- 13 built-in sysctl tunables with recommended ranges.
- Unit tests: `first_number_multi`, `evaluate_verdicts`, `parse_sysctl_a_works`, `parse_conf`, `sysctld_precedence`, `dropin_render`.
- `#![forbid(unsafe_code)]` at crate roots.
