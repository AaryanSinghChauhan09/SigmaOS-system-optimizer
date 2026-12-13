# sigmaos-system-optimizer

A sysctl tuning advisor for SigmaOS. It reads live kernel parameters,
compares them against a built-in recommendation table, and reports which
values need attention. It can write a ready-to-use `sysctl.d` drop-in file.

## Quick Start

```sh
# Build
cargo build

# Check live kernel tunables
sigmaos-system-optimizer check

# Apply recommended settings to a temp path (no root needed)
sigmaos-system-optimizer apply --dest /tmp/99-sigmaos.conf

# Apply to /etc/sysctl.d and activate (requires root)
sudo sigmaos-system-optimizer apply \
  --dest /etc/sysctl.d/99-sigmaos.conf \
  --activate
```

## Navigation

- [Architecture](Architecture.md) — module layout, data flow, design decisions
- [Development](Development.md) — build instructions, mock sysctl, contribution workflow, AI-agent rules
- [Tunables](Tunables.md) — full table of all 19+ built-in tunables
- [Apply Flow](Apply-Flow.md) — step-by-step apply command walkthrough
- [Changelog](Changelog.md) — version history
