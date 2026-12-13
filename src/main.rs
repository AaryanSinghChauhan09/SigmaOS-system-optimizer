#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-system-optimizer — sysctl tuning advisor.

use sigmaos_system_optimizer as lib;
use std::path::PathBuf;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: sigmaos-system-optimizer: <cmd> [args]");
    eprintln!("  check [--json]              evaluate all tunings against live sysctl");
    eprintln!("  get <key>                   live value of one sysctl");
    eprintln!("  conf [--json]               merged sysctl.d drop-in values");
    eprintln!("  recommend [--json]          render recommended sysctl.d drop-in");
    eprintln!("  list [--json]               list known tunings");
    eprintln!("  apply [--dest <path>] [--activate]  write drop-in and optionally activate");
    std::process::exit(2);
}

fn main() -> ExitCode {
    // Initialise tracing subscriber filtered by SIGMAOS_LOG env var.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_env("SIGMAOS_LOG"))
        .init();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
    }

    match args[1].as_str() {
        "check" => {
            let json_mode = args.iter().any(|a| a == "--json");
            let values = lib::live_values(&[]);
            let evals = lib::evaluate_all(&values);

            if json_mode {
                match lib::json::evals_to_json(&evals) {
                    Ok(s) => print!("{}", s),
                    Err(e) => {
                        eprintln!("sigmaos-system-optimizer: JSON error: {}", e);
                        return ExitCode::FAILURE;
                    }
                }
                return ExitCode::SUCCESS;
            }

            let mut bad = 0;
            for e in &evals {
                println!("{}", lib::format_eval_line(e));
                if e.verdict == lib::Verdict::Tune {
                    bad += 1;
                }
            }
            eprintln!("sigmaos-system-optimizer: {} tunables need attention", bad);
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
                None => {
                    eprintln!("sigmaos-system-optimizer: key not found: {}", args[2]);
                    ExitCode::FAILURE
                }
            }
        }

        "get" => {
            eprintln!("sigmaos-system-optimizer: get requires exactly one key argument");
            ExitCode::from(2)
        }

        "conf" => {
            let json_mode = args.iter().any(|a| a == "--json");
            let merged = lib::load_sysctld(&lib::default_conf_dirs());

            if json_mode {
                match lib::json::conf_to_json(&merged) {
                    Ok(s) => print!("{}", s),
                    Err(e) => {
                        eprintln!("sigmaos-system-optimizer: JSON error: {}", e);
                        return ExitCode::FAILURE;
                    }
                }
                return ExitCode::SUCCESS;
            }

            for (k, v) in &merged {
                println!("{k} = {v}");
            }
            eprintln!("sigmaos-system-optimizer: {} drop-in values", merged.len());
            ExitCode::SUCCESS
        }

        "recommend" => {
            let json_mode = args.iter().any(|a| a == "--json");
            let values = lib::live_values(&[]);
            let evals = lib::evaluate_all(&values);

            if json_mode {
                match lib::json::evals_to_json(&evals) {
                    Ok(s) => print!("{}", s),
                    Err(e) => {
                        eprintln!("sigmaos-system-optimizer: JSON error: {}", e);
                        return ExitCode::FAILURE;
                    }
                }
                return ExitCode::SUCCESS;
            }

            print!("{}", lib::render_dropin(&evals));
            ExitCode::SUCCESS
        }

        "list" => {
            let json_mode = args.iter().any(|a| a == "--json");

            if json_mode {
                let tunables: Vec<&lib::Tuning> = lib::TUNINGS.iter().collect();
                match lib::json::tunables_to_json(&tunables) {
                    Ok(s) => print!("{}", s),
                    Err(e) => {
                        eprintln!("sigmaos-system-optimizer: JSON error: {}", e);
                        return ExitCode::FAILURE;
                    }
                }
                return ExitCode::SUCCESS;
            }

            for t in lib::TUNINGS {
                let sec = if t.security_relevant {
                    " [SECURITY]"
                } else {
                    ""
                };
                println!("{:<38} {}{}", t.key, t.desc, sec);
            }
            ExitCode::SUCCESS
        }

        "apply" => {
            // Parse: apply [--dest <path>] [--activate]
            let mut dest: PathBuf = PathBuf::from("/etc/sysctl.d/99-sigmaos-optimizer.conf");
            let mut activate = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--dest" => {
                        if i + 1 >= args.len() {
                            eprintln!("sigmaos-system-optimizer: --dest requires a path argument");
                            return ExitCode::from(2);
                        }
                        dest = PathBuf::from(&args[i + 1]);
                        i += 2;
                    }
                    "--activate" => {
                        activate = true;
                        i += 1;
                    }
                    other => {
                        eprintln!("sigmaos-system-optimizer: unknown flag: {}", other);
                        return ExitCode::from(2);
                    }
                }
            }

            let values = lib::live_values(&[]);
            let evals = lib::evaluate_all(&values);
            let config = lib::apply::ApplyConfig { dest, activate };

            match lib::apply::apply(&config, &evals) {
                Ok(result) => {
                    eprintln!(
                        "sigmaos-system-optimizer: applied {} tunables to {}",
                        result.tunables_written,
                        config.dest.display()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-system-optimizer: apply failed: {}", e);
                    ExitCode::FAILURE
                }
            }
        }

        _ => usage(),
    }
}
