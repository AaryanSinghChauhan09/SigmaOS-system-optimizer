# Development

## Build & Test

```sh
# Build
cargo build

# Run all tests
cargo test

# Run with mock sysctl (no root, no live kernel required)
SIGMAOS_SYSCTL=tests/mock_sysctl.sh cargo test

# Format check
cargo fmt --all -- --check

# Lint
cargo clippy --all-targets --all-features -- -D warnings

# Security audit
cargo audit --deny warnings
```

## Mock Sysctl

`tests/mock_sysctl.sh` is a shell script that emulates `sysctl`. It is used
in CI and for local testing without root or a live kernel.

```sh
# Returns all 19+ tunable values
SIGMAOS_SYSCTL=tests/mock_sysctl.sh sigmaos-system-optimizer check

# Used for apply activation testing
SIGMAOS_SYSCTL_APPLY=tests/mock_sysctl.sh sigmaos-system-optimizer apply \
  --dest /tmp/test.conf --activate
```

Env overrides:

| Variable | Purpose |
|----------|---------|
| `SIGMAOS_SYSCTL` | Path to `sysctl` binary for reading values (`live_values`) |
| `SIGMAOS_SYSCTL_APPLY` | Path to `sysctl` binary for activation (`apply --activate`) |

## Contribution Workflow

1. Fork and clone the repository.
2. Create a feature branch: `git checkout -b feat/my-change`.
3. Make changes following the rules below.
4. Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` — all must pass.
5. Commit with a conventional message (`feat:`, `fix:`, `chore:`, `docs:`, `refactor:`).
6. Open a pull request against `main`.

## AI-Agent Rules

**Domain:** sysctl tuning advisor for SigmaOS (not an init system, not a service supervisor).

**Principles:**
- `#![forbid(unsafe_code)]` at all crate roots.
- Use `tracing` (not `log`/`env_logger`); filter via `SIGMAOS_LOG`.
- Atomic writes for all state and drop-in files.
- Env-var overrides for external binaries (`SIGMAOS_SYSCTL`, `SIGMAOS_SYSCTL_APPLY`).
- SigmaOS identity only in user-facing output — no references to external projects.
- Tests follow AAA (Arrange-Act-Assert); run all gates before committing.

**Current Status:** Implemented — 19+ tunables, apply command, JSON output, tracing, property tests.

**Known Gaps (planned):**
- GPU tunables (e.g. `dev.i915.*`, `kernel.perf_event_paranoid`).
- Per-profile switching (desktop vs server vs embedded profiles).
- NixOS-like declarative configuration (desired-state file → apply diff).
- TUI for interactive tuning review.
- Integration with `SigmaOS-update-system` as a planned post-update hook.

**Future Agent Guidance:**
When adding a new tunable, add it to the `TUNINGS` slice in `src/lib.rs`,
set `security_relevant` appropriately, and add it to `tests/mock_sysctl.sh`.
Update `wiki/Tunables.md` to reflect the new entry.
