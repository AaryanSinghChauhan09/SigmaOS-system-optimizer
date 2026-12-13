# Tunables Reference

All built-in tunables checked by `sigmaos-system-optimizer`. Values are
compared against the recommended range; values outside the range get a `Tune`
verdict.

| Key | Description | Min | Max | Suggest | Unit | Security |
|-----|-------------|-----|-----|---------|------|----------|
| `vm.swappiness` | swap tendency (lower = keep RAM) | 1 | 60 | 10 | | No |
| `vm.vfs_cache_pressure` | inode/dentry cache reclaim | 50 | 200 | 100 | | No |
| `vm.overcommit_memory` | 0=heuristic 1=always 2=strict | 0 | 2 | 0 | | No |
| `vm.dirty_ratio` | max dirty pages % before writeback | 5 | 40 | 20 | % | No |
| `vm.dirty_background_ratio` | background writeback % | 1 | 20 | 5 | % | No |
| `vm.max_map_count` | max virtual memory areas per process | 65530 | — | 262144 | | No |
| `fs.file-max` | system-wide open files | 65536 | — | 2097152 | | No |
| `fs.nr_open` | per-process open files max | 1048576 | — | 1048576 | | No |
| `kernel.pid_max` | max pids | 32768 | 4194304 | 4194304 | | No |
| `kernel.printk` | console loglevel | 4 | 7 | 4 | | No |
| `kernel.nmi_watchdog` | NMI watchdog (0=disable for performance) | 0 | 1 | 0 | | No |
| `kernel.sysrq` | SysRq key (0=disable, 1=enable all) | 0 | 0 | 0 | | **Yes** |
| `net.core.somaxconn` | listen backlog | 128 | 8192 | 4096 | | No |
| `net.ipv4.tcp_fin_timeout` | FIN wait seconds | 15 | 60 | 30 | s | No |
| `net.ipv4.tcp_max_syn_backlog` | SYN backlog | 128 | 8192 | 4096 | | No |
| `net.ipv4.ip_local_port_range` | ephemeral port range | — | — | 32768 | | No |
| `net.ipv4.tcp_syncookies` | SYN flood protection via cookies | 1 | 1 | 1 | | **Yes** |
| `net.ipv4.conf.all.rp_filter` | reverse path filtering (1=strict) | 1 | 1 | 1 | | **Yes** |
| `net.ipv4.ip_forward` | IP packet forwarding (0=disable on non-routers) | 0 | 0 | 0 | | **Yes** |

## Security Tunables

Tunables marked **Yes** in the Security column appear with a `[SECURITY]`
prefix in human-readable output when their verdict is `Tune`. In JSON output
the `security` field is `true`.

These four tunables directly affect attack surface:

- **`kernel.sysrq`** — SysRq allows low-level kernel access from the keyboard;
  should be `0` on production systems.
- **`net.ipv4.tcp_syncookies`** — protects against SYN flood DoS; must be `1`.
- **`net.ipv4.conf.all.rp_filter`** — strict reverse path filtering prevents
  IP spoofing; must be `1`.
- **`net.ipv4.ip_forward`** — disabling prevents the host from acting as a
  router; should be `0` on non-routers.

## Adding a New Tunable

1. Add a `Tuning { ... }` entry to the `TUNINGS` slice in `src/lib.rs`.
2. Set `security_relevant: true` if the key has security implications.
3. Add a corresponding line to `tests/mock_sysctl.sh`.
4. Update this table.
