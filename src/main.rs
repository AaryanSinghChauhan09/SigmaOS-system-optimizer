#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-system-optimizer — sysctl tuning advisor.

use sigmaos_system_optimizer as lib;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: sigmaos-system-optimizer <cmd> [args]");
    eprintln!("  check               evaluate all tunings against live sysctl");
    eprintln!("  get <key>           live value of one sysctl");
    eprintln!("  conf                merged sysctl.d drop-in values");
    eprintln!("  recommend           render recommended sysctl.d drop-in");
    eprintln!("  list                list known tunings");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
    }
    match args[1].as_str() {
        "check" => {
            let values = lib::live_values(&[]);
            let evals = lib::evaluate_all(&values);
            let mut bad = 0;
            for e in &evals {
                println!(
                    "{:>7} {:<38} current={:<22} suggest={}{}  {}",
                    e.verdict.label(),
                    e.tuning.key,
                    e.current.as_deref().unwrap_or("-"),
                    e.tuning.suggest,
                    e.tuning.unit,
                    e.tuning.desc
                );
                if e.verdict == lib::Verdict::Tune {
                    bad += 1;
                }
            }
            eprintln!("{} tunables need attention", bad);
            if bad > 0 {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        "get" if args.len() == 3 => {
            let v = lib::live_values(&[&args[2]]);
            match v.get(&args[2]) {
                Some(val) => {
                    println!("{}", val);
                    ExitCode::SUCCESS
                }
                None => ExitCode::FAILURE,
            }
        }
        "conf" => {
            let merged = lib::load_sysctld(&lib::default_conf_dirs());
            for (k, v) in &merged {
                println!("{k} = {v}");
            }
            eprintln!("{} drop-in values", merged.len());
            ExitCode::SUCCESS
        }
        "recommend" => {
            let values = lib::live_values(&[]);
            let evals = lib::evaluate_all(&values);
            print!("{}", lib::render_dropin(&evals));
            ExitCode::SUCCESS
        }
        "list" => {
            for t in lib::TUNINGS {
                println!("{:<38} {}", t.key, t.desc);
            }
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
