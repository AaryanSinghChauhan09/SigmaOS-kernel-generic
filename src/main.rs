// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(clippy::all)]
//! sigmaos-kernel-generic — Linux kernel .config/Kconfig fragment CLI.
//!
//! Commands:
//!   parse <file>            print parsed symbol count
//!   render <file>           print canonical .config
//!   merge <base> <frag>     print merged .config (fragment wins)
//!   diff <a> <b>            print +/- changed symbols
//!   get <file> <CONFIG_X>   print a symbol's value
//!   demo                    built-in sample parse/merge/render/diff

use sigmaos_kernel_generic_lib::kconfig::{self, ConfigError, KernelConfig};
use std::process::ExitCode;

const USAGE: &str = "usage: sigmaos-kernel-generic parse|render|merge|diff|get|demo ...";

fn load(path: &str) -> Result<KernelConfig, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    kconfig::parse(&text).map_err(|e: ConfigError| e.to_string())
}

fn print_cfg(cfg: &KernelConfig) {
    print!("{}", kconfig::render(cfg));
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let rest = &args[1..];
    match cmd {
        "-h" | "--help" => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        "parse" => {
            let Some(f) = rest.first() else {
                eprintln!("parse needs a file");
                return ExitCode::from(2);
            };
            match load(f) {
                Ok(cfg) => {
                    println!("{} symbols", cfg.symbols.len());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-kernel-generic: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "render" => {
            let Some(f) = rest.first() else {
                eprintln!("render needs a file");
                return ExitCode::from(2);
            };
            match load(f) {
                Ok(cfg) => {
                    print_cfg(&cfg);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("sigmaos-kernel-generic: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "merge" => {
            if rest.len() < 2 {
                eprintln!("merge needs <base> <frag>");
                return ExitCode::from(2);
            }
            match (load(&rest[0]), load(&rest[1])) {
                (Ok(base), Ok(frag)) => {
                    print_cfg(&kconfig::merge(&base, &frag));
                    ExitCode::SUCCESS
                }
                (Err(e), _) | (_, Err(e)) => {
                    eprintln!("sigmaos-kernel-generic: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "diff" => {
            if rest.len() < 2 {
                eprintln!("diff needs <a> <b>");
                return ExitCode::from(2);
            }
            match (load(&rest[0]), load(&rest[1])) {
                (Ok(a), Ok(b)) => {
                    let (changed, removed) = kconfig::diff(&a, &b);
                    for l in removed.iter().chain(changed.iter()) {
                        println!("{l}");
                    }
                    ExitCode::SUCCESS
                }
                (Err(e), _) | (_, Err(e)) => {
                    eprintln!("sigmaos-kernel-generic: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "get" => {
            if rest.len() < 2 {
                eprintln!("get needs <file> <CONFIG_X>");
                return ExitCode::from(2);
            }
            match load(&rest[0]) {
                Ok(cfg) => match kconfig::get(&cfg, &rest[1]) {
                    Some(v) => {
                        println!("{v:?}");
                        ExitCode::SUCCESS
                    }
                    None => {
                        eprintln!("sigmaos-kernel-generic: {} not set", rest[1]);
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("sigmaos-kernel-generic: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "demo" => {
            let base = kconfig::parse(
                "# SigmaOS base .config\nCONFIG_64BIT=y\nCONFIG_BTRFS_FS=m\nCONFIG_DEBUG_INFO=y\n# CONFIG_KASAN is not set\n",
            )
            .unwrap();
            let frag = kconfig::parse(
                "CONFIG_DEBUG_INFO is not set\nCONFIG_KASAN=y\nCONFIG_CMDLINE=\"root=/dev/sda1 ro\"\n",
            )
            .unwrap();
            let merged = kconfig::merge(&base, &frag);
            println!("== base ==");
            print_cfg(&base);
            println!("== fragment ==");
            print_cfg(&frag);
            println!("== merged ==");
            print_cfg(&merged);
            println!("== diff base->merged ==");
            let (c, r) = kconfig::diff(&base, &merged);
            for l in r.iter().chain(c.iter()) {
                println!("{l}");
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("sigmaos-kernel-generic: unknown command '{other}'");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
