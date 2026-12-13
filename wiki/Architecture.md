# Architecture

## Module Layout

```
src/
  lib.rs      — core types (Tuning, Verdict, Eval), TUNINGS table, evaluate*,
                parse_sysctl_a, parse_sysctl_conf, load_sysctld, live_values,
                render_dropin, format_eval_line
  main.rs     — CLI: check, get, conf, recommend, list, apply subcommands
  apply.rs    — apply module: ApplyConfig, ApplyResult, ApplyError, apply()
  json.rs     — JSON serialisation: EvalJson, evals_to_json, tunables_to_json, conf_to_json
  state.rs    — OptimizerState, state_path(), load(), save()

tests/
  integration_test.rs  — integration tests (apply, state, JSON, mock sysctl)
  prop_tests.rs        — property-based tests (proptest, 256 cases each)
  mock_sysctl.sh       — mock sysctl binary for CI and non-root testing
```

## Data Flow

```mermaid
graph TD
    A[sysctl -a] -->|parse_sysctl_a| B[BTreeMap key=value]
    B -->|evaluate_all| C[Vec<Eval>]
    C -->|render_dropin| D[sysctl.d drop-in text]
    C -->|evals_to_json| E[JSON array]
    C -->|apply::apply| F[drop-in file on disk]
    F -->|sysctl -p| G[live kernel update]
    F -->|state::save| H[~/.local/state/sigmaos/system-optimizer.json]
```

## Evaluation Pipeline

```mermaid
sequenceDiagram
    participant CLI
    participant lib
    participant sysctl
    participant fs

    CLI->>lib: live_values(&[])
    lib->>sysctl: sysctl -a
    sysctl-->>lib: key = value lines
    lib-->>CLI: BTreeMap<String,String>
    CLI->>lib: evaluate_all(&values)
    lib-->>CLI: Vec<Eval> with verdict per tunable
    CLI->>lib: apply::apply(&config, &evals)
    lib->>fs: write dest.tmp (mode 0644)
    lib->>fs: rename dest.tmp → dest
    lib->>lib: state::save(last_apply, dest, count)
```

## File Permission Table

| File | Mode | Notes |
|------|------|-------|
| State file (`system-optimizer.json`) | `0600` | User-readable only; contains timestamps and paths |
| Drop-in file (sysctl.d `*.conf`) | `0644` | World-readable; standard for sysctl.d |
| Temporary write (`.tmp`) | `0644` | Set before rename; cleaned up on error |

## Design Decisions

| Decision | Rationale |
|----------|-----------|
| Atomic rename for all writes | Prevents partial files being read by sysctl or concurrent processes |
| `tracing` over `log`/`env_logger` | Structured, filterable, composable with async runtimes |
| `SIGMAOS_SYSCTL` env override | Allows mock binary in CI without root or a live kernel |
| `BTreeMap` for all key-value maps | Deterministic ordering in output and tests |
| `security_relevant` on `Tuning` | Lets both human-readable and JSON output flag security-sensitive changes |
| State in `$XDG_STATE_HOME` | Follows XDG Base Directory spec; not in `$HOME` directly |

## Cross-Component Integration

`SigmaOS-update-system` and `SigmaOS-first-boot` should invoke this component as:

```sh
# Check if any tunables need attention (exit 0 = all ok, exit 1 = needs tuning)
sigmaos-system-optimizer check --json

# Apply recommended settings during first boot
sigmaos-system-optimizer apply \
  --dest /etc/sysctl.d/99-sigmaos-optimizer.conf \
  --activate
```

Both components are listed in `COMPONENT.toml` under `[dependencies] consumed_by`.
