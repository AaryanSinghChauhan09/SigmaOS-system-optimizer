# sigmaos-system-optimizer

A sysctl tuning advisor for SigmaOS. It reads live kernel parameters via
`sysctl -a`, compares them against a built-in table of recommendations, and
reports which values need attention. It can also write a ready-to-use
`sysctl.d` drop-in file.

- **Category:** System Services
- **Language:** Rust
- **License:** GPL-3.0-or-later
- **Version:** 0.2.0

## Subcommands

| Command | Flags | Description |
|---------|-------|-------------|
| `check` | `--json` | Evaluate all tunables against live sysctl values |
| `get <key>` | | Print the live value of one sysctl key |
| `conf` | `--json` | Show merged values from all sysctl.d drop-in directories |
| `recommend` | `--json` | Print a ready-to-use sysctl.d drop-in for all Tune verdicts |
| `list` | `--json` | List all known tunables with descriptions |
| `apply` | `--dest <path>` `--activate` | Write drop-in file and optionally activate via sysctl |

### Examples

```sh
# Check all tunables against live kernel values
sigmaos-system-optimizer check

# Check with JSON output
sigmaos-system-optimizer check --json

# Write recommended drop-in to a temp path (no root needed)
sigmaos-system-optimizer apply --dest /tmp/99-sigmaos.conf

# Write to /etc/sysctl.d and activate immediately (requires root)
sudo sigmaos-system-optimizer apply --dest /etc/sysctl.d/99-sigmaos.conf --activate

# List all known tunables as JSON
sigmaos-system-optimizer list --json

# Get one live value
sigmaos-system-optimizer get vm.swappiness
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `SIGMAOS_LOG` | _(none)_ | Tracing filter, e.g. `info`, `debug`, `sigmaos_system_optimizer=debug` |
| `SIGMAOS_SYSCTL` | `sysctl` | Path to `sysctl` binary used for reading values |
| `SIGMAOS_SYSCTL_APPLY` | `sysctl` | Path to `sysctl` binary used for activation (`apply --activate`) |
| `SIGMAOS_SYSCTL_CONF_DIRS` | `/usr/lib/sysctl.d:/run/sysctl.d:/etc/sysctl.d` | Colon-separated list of sysctl.d directories |

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

To test without a live kernel (CI or non-root environments):

```sh
SIGMAOS_SYSCTL=tests/mock_sysctl.sh cargo test
```

## Security Notes

- Writing to `/etc` or `/usr/lib` requires root; `apply` will return an error
  otherwise.
- State files are written with mode `0600`; drop-in files with `0644`.
- Security-relevant tunables (`tcp_syncookies`, `rp_filter`, `ip_forward`,
  `sysrq`) are flagged with `[SECURITY]` in human-readable output when they
  need tuning.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the wiki [Development](wiki/Development.md) page.

## What's next

- Declared next milestone: GPU tunables, per-profile switching, TUI
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — base system orchestration and resource management
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — system update orchestration (consumes this component) — SigmaOS rolling release update system — channel/pocket-based update manager
- [SigmaOS-mirror](https://github.com/AaryanSinghChauhan09/SigmaOS-mirror) — package mirror management
