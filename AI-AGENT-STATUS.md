# sigmaos-system-optimizer — Agent Status & Rules

_Reflects live repo state. Regenerate rather than hand-editing; per-repo
truth lives in `COMPONENT.toml`, the registry, and git._

## Current working status

- **Component:** sigmaos-system-optimizer
- **Description:** sysctl tuning advisor for SigmaOS
- **Implementation:** Rust crate — 7 source file(s)
- **Language:** rust · **Maturity:** Implemented
- **Tests:** 15 unit + 6 integration + 4 property-based (256 cases each) · **CI workflows:** 1 (ci.yml)
- **Working tree:** clean

## Connection status

- **Origin:** https://github.com/AaryanSinghChauhan09/SigmaOS-arch-system-optimizer.git
- **Unpushed commits:** 0
- **Provides:** component
- **Depends on:** SigmaOS-system
- **Consumed by:** SigmaOS-update-system, SigmaOS-first-boot

## AI agent rules for future development

**Domain:** sysctl tuning advisor for SigmaOS. NOT an init system or service supervisor.

Fleet-wide rules (apply to every change in this repo):

- SigmaOS-native code and docs only — no upstream project references;
  GPL-3.0-or-later; SigmaOS identity.
- `#![forbid(unsafe_code)]` at crate root.
- NO DEMO & NO STUB — real working code only; every change must build and
  pass tests before commit.
- AAA test pattern; run `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt` before committing.
- Keep `COMPONENT.toml`, `README.md`, `tools-sigmaos.sh`, and `AGENTS.md`
  truthful and current.
- Single `main` branch.
- Never commit secrets/keys/tokens — env vars only.

Domain rules:

- New tunables go in `TUNINGS` slice in `src/lib.rs`; mark `security_relevant` correctly.
- Add new tunables to `tests/mock_sysctl.sh` and `wiki/Tunables.md`.
- All file writes are atomic (`.tmp` → rename).
- Use `tracing` (not `println!` or `eprintln!` for diagnostic output).
- State lives at `$XDG_STATE_HOME/sigmaos/system-optimizer.json`.
