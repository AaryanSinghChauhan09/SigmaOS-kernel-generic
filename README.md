# SigmaOS-kernel-generic

Generic Linux kernel `.config` / Kconfig-fragment tool — parse,
merge, render, and diff kernel configuration symbol assignments.
Distro-agnostic member of the `SigmaOS-kernel-*` family (the
non-distro kernel tooling slot).

- **Category:** Boot / Kernel
- **Language:** Rust
- **Provides:** kernel, kernel-config, kconfig-fragment, defconfig-tool

## What it does

- **`kconfig::parse`** — parses `.config`/fragment text:
  `CONFIG_X=y`, `=m`, `="str"`, `=<num>`/`0x..`, and
  `# CONFIG_X is not set`; symbol names validated
  (`CONFIG_[A-Z0-9_]+`); malformed lines fail fast with line
  numbers; comments/blanks skipped.
- **`KernelConfig`** — `BTreeMap` symbol store (deterministic
  ordering), `get`/`set`/`remove`.
- **`merge(base, fragment)`** — fragment assignments override base;
  `is not set` entries *remove* the symbol (canonical unset
  semantics).
- **`render`** — canonical sorted `.config` text
  (`CONFIG_X=y`/`=m`/`=".."`/`=<num>`/`# CONFIG_X is not set`).
- **`diff(a, b)`** — `+`/`-` changed-symbol report.

## CLI

```sh
sigmaos-kernel-generic parse <file>          # symbol count
sigmaos-kernel-generic render <file>         # canonical .config
sigmaos-kernel-generic merge <base> <frag>   # merged .config
sigmaos-kernel-generic diff <a> <b>          # changed symbols
sigmaos-kernel-generic get <file> CONFIG_X   # one symbol
sigmaos-kernel-generic demo                  # built-in sample
```

## Honest limits

Symbol-level `.config` manipulation only — no Kconfig dependency
resolution, no `olddefconfig`/`savedefconfig` semantics, does not
invoke `make`. Distinct from the `SigmaOS-kernel-<distro>`
meta-components (package/initramfs/cmdline profiles) and
`SigmaOS-kernel-headers` (UAPI header index).

## See Also

- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel) — Kernel interface for SigmaOS userspace — read-only inspection: release/version, boot cmdline, loaded modules, sysctl params, feature probes (namespaces, cgroups, eBPF, io_uring, LSM)
- [SigmaOS-system-profile](https://github.com/AaryanSinghChauhan09/SigmaOS-system-profile) — system profiles
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
