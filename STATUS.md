# sigmaos-system-optimizer — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-21 | **Component ID:** `sigmaos-system-optimizer` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** sysctl tuning advisor for SigmaOS
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `sigmaos-system-optimizer` · Version `0.2.0` · Kind `system_optimizer` · Category `System Services`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** 15 unit tests + 6 integration tests + 4 property-based tests (256 cases each)
- **Next Milestone:** GPU tunables, per-profile switching, TUI
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 7 source file(s), 2 test file(s), 1 mock script
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml` (consolidated: fmt, clippy, build, test, audit)
- **Git State:** Branch `main`

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** `sigmaos-system-optimizer`
- **Consumed By:** `SigmaOS-update-system`, `SigmaOS-first-boot`
- **Declared Dependencies:** `SigmaOS-system`
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present
- **GitHub Wiki Staging (`wiki/`):** Present — no `$comp` placeholders

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root.
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert.
- **Security & Git Hygiene:** Single `main` branch. Never commit secrets/keys/tokens. Maintain `GPL-3.0-or-later` licensing.

### 3.2 Domain-Specific Rules (sysctl tuning advisor)

**Domain:** sysctl tuning advisor for SigmaOS. This is NOT an init system,
service supervisor, or daemon manager.

- Tunables live in the `TUNINGS` static slice in `src/lib.rs`.
- Security-relevant tunables must set `security_relevant: true` and appear
  in `tests/mock_sysctl.sh`.
- All file writes must be atomic (write `.tmp`, set permissions, rename).
- State is persisted at `$XDG_STATE_HOME/sigmaos/system-optimizer.json` (mode 0600).
- Use `tracing` for all logging; controlled by `SIGMAOS_LOG`.
- Use env-var overrides (`SIGMAOS_SYSCTL`, `SIGMAOS_SYSCTL_APPLY`) for
  all external binary invocations.

## 4. Future Development Plan

### 4.1 Immediate Actions

- Keep `wiki/Tunables.md` updated when adding new tunables.
- Run `cargo audit` before merging dependency updates.

### 4.2 Architecture & Feature Roadmap (sysctl Tuning Advisor)

1. Add GPU tunables (e.g. `dev.i915.*`, `kernel.perf_event_paranoid`).
2. Per-profile switching: desktop, server, and embedded profiles with different recommended ranges.
3. NixOS-like declarative configuration: a desired-state file that the tool diffs against live values.
4. TUI for interactive tuning review and one-key apply.
5. Integration with `SigmaOS-update-system` as a post-update hook.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `implemented`
- **Next milestone:** GPU tunables, per-profile switching, TUI
- **Test evidence:** 15 unit tests + 6 integration tests + 4 property-based tests (256 cases each)
- Declared next milestone: GPU tunables, per-profile switching, TUI
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
