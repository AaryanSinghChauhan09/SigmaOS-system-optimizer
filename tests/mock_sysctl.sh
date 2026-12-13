#!/bin/bash
# mock_sysctl.sh — mock sysctl binary for testing
# When called as: mock_sysctl.sh -a
# Prints a fixed known sysctl output covering all 19+ tunables.
#
# Env overrides:
#   SIGMAOS_SYSCTL       — path to this script (used by lib.rs live_values)
#   SIGMAOS_SYSCTL_APPLY — path to this script (used by apply.rs activation)
#
# Values here are intentionally mixed: some within range (ok), some outside (tune).

set -eu

if [ "${1:-}" = "-a" ]; then
    cat <<'EOF'
vm.swappiness = 60
vm.vfs_cache_pressure = 100
vm.overcommit_memory = 0
vm.dirty_ratio = 20
vm.dirty_background_ratio = 5
fs.file-max = 2097152
fs.nr_open = 1048576
kernel.pid_max = 4194304
net.core.somaxconn = 4096
net.ipv4.tcp_max_syn_backlog = 4096
net.ipv4.ip_local_port_range = 32768 60999
kernel.printk = 4 4 1 7
net.ipv4.tcp_fin_timeout = 30
kernel.nmi_watchdog = 1
kernel.sysrq = 1
net.ipv4.tcp_syncookies = 1
net.ipv4.conf.all.rp_filter = 1
net.ipv4.ip_forward = 0
vm.max_map_count = 262144
EOF
elif [ "${1:-}" = "-p" ]; then
    # Simulate successful sysctl -p <file>
    exit 0
else
    # Single key lookup: mock_sysctl.sh <key>
    key="${1:-}"
    case "$key" in
        vm.swappiness)              echo "vm.swappiness = 60" ;;
        vm.vfs_cache_pressure)      echo "vm.vfs_cache_pressure = 100" ;;
        vm.overcommit_memory)       echo "vm.overcommit_memory = 0" ;;
        vm.dirty_ratio)             echo "vm.dirty_ratio = 20" ;;
        vm.dirty_background_ratio)  echo "vm.dirty_background_ratio = 5" ;;
        fs.file-max)                echo "fs.file-max = 2097152" ;;
        fs.nr_open)                 echo "fs.nr_open = 1048576" ;;
        kernel.pid_max)             echo "kernel.pid_max = 4194304" ;;
        net.core.somaxconn)         echo "net.core.somaxconn = 4096" ;;
        net.ipv4.tcp_max_syn_backlog) echo "net.ipv4.tcp_max_syn_backlog = 4096" ;;
        net.ipv4.ip_local_port_range) echo "net.ipv4.ip_local_port_range = 32768 60999" ;;
        kernel.printk)              echo "kernel.printk = 4 4 1 7" ;;
        net.ipv4.tcp_fin_timeout)   echo "net.ipv4.tcp_fin_timeout = 30" ;;
        kernel.nmi_watchdog)        echo "kernel.nmi_watchdog = 1" ;;
        kernel.sysrq)               echo "kernel.sysrq = 1" ;;
        net.ipv4.tcp_syncookies)    echo "net.ipv4.tcp_syncookies = 1" ;;
        net.ipv4.conf.all.rp_filter) echo "net.ipv4.conf.all.rp_filter = 1" ;;
        net.ipv4.ip_forward)        echo "net.ipv4.ip_forward = 0" ;;
        vm.max_map_count)           echo "vm.max_map_count = 262144" ;;
        *) exit 1 ;;
    esac
fi
