# AGENTS — SigmaOS-kernel-generic

Generic Linux kernel configuration for SigmaOS.

Automated agents working on this component must:
- Maintain kernel config compatibility with Linux 6.6.x.
- Keep all documentation SigmaOS-native (no foreign distro references in code comments).
- Follow kernel development best practices.
- Keep `COMPONENT.toml`, `README.md` (`## See Also`), and `tools-sigmaos.sh` up to date.

## Build & Test

```sh
# Build kernel
make defconfig
./scripts/config --enable CONFIG_VIRTIO --enable CONFIG_BTRFS_FS
make -j$(nproc)
make modules_install install
```

## Rules

- GPL-2.0 license for kernel code.
- No hardcoded secrets.
- Secure defaults (hardening enabled).
- Component manifest: `COMPONENT.toml`.

## Repository Skill

- Read `.agents/skills/sigmaos-kernel-generic-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-kernel-and-system-maintenance/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
