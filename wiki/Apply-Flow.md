# Apply Command Flow

The `apply` subcommand writes a `sysctl.d`-compatible drop-in file and
optionally activates it via `sysctl -p`.

## Steps

1. **Parse flags** — `--dest <path>` (default: `/etc/sysctl.d/99-sigmaos-optimizer.conf`)
   and `--activate` (default: off).

2. **Read live values** — call `sysctl -a` (or `$SIGMAOS_SYSCTL -a`) to get
   the current kernel state as a key=value map.

3. **Evaluate** — compare each value in the built-in `TUNINGS` table against
   its recommended range; produce a `Vec<Eval>` with verdicts `Ok`, `Tune`,
   `Absent`, or `Unknown`.

4. **Permission check** — if `dest` is under `/etc` or `/usr/lib`, verify the
   process is running as root (uid 0). Return `ApplyError::PermissionDenied`
   otherwise.

5. **Render content** — build the drop-in file text:
   - Header: `# SigmaOS system tuning recommendations` + ISO-8601 timestamp.
   - For each `Tune` verdict: a comment line with `[SECURITY]` prefix if
     security-relevant, then `key = suggest` line.
   - If no `Tune` verdicts: `# all tunables within recommended range`.

6. **Atomic write** — write to `<dest>.tmp`, set mode `0644`, then rename to
   `<dest>`. On any error, remove `.tmp` and return `ApplyError::Io`.

7. **Activate** (optional) — run `sysctl -p <dest>` (or `$SIGMAOS_SYSCTL_APPLY
   -p <dest>`). On failure, return `ApplyError::ActivationFailed(stderr)`;
   the drop-in file remains on disk.

8. **Save state** — write `last_apply`, `last_apply_dest`, and
   `tunables_written` to
   `$XDG_STATE_HOME/sigmaos/system-optimizer.json` (mode `0600`) atomically.

9. **Return** `ApplyResult { tunables_written, timestamp }` to the caller.

## Error Cases

| Error | Cause | Drop-in file on disk? |
|-------|-------|-----------------------|
| `PermissionDenied` | Non-root writing to `/etc` | No |
| `Io` | Filesystem write failure | No (.tmp cleaned up) |
| `ActivationFailed` | `sysctl -p` returned non-zero | Yes |

## Example Drop-in Output

```conf
# SigmaOS system tuning recommendations
# Generated: 2025-01-15T12:00:00Z
# [SECURITY] kernel.sysrq: SysRq key (0=disable, 1=enable all) [current: 1, suggest: 0]
kernel.sysrq = 0
# vm.swappiness: swap tendency (lower = keep RAM) [current: 60, suggest: 10]
vm.swappiness = 10
```
