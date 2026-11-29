# SigmaOS-kernel-generic

Generic Linux kernel configuration for SigmaOS.

## Purpose

Provides a baseline kernel configuration that works across most x86_64 hardware. This is the fallback kernel variant when distro-specific kernels are not available.

## Features

- **Generic x86_64 support** — Works on most modern hardware
- **Essential drivers** — Storage, network, USB, graphics
- **Security hardening** — AppArmor, SELinux-compatible, secure defaults
- **Performance tuning** — Scheduler optimizations, I/O schedulers

## Configuration

The kernel configuration is based on the generic Linux kernel with SigmaOS-specific patches:

- `CONFIG_SLAB_FREELIST_HARDENED=y` — Slab freelist hardening
- `CONFIG_SLAB_FREELIST_RANDOM=y` — Randomize slab freelist
- `CONFIG_HARDENED_USERCOPY=y` — Usercopy hardening
- `CONFIG_FORTIFY_SOURCE=y` — Buffer overflow protection
- `CONFIG_STACKPROTECTOR=y` — Stack protector
- `CONFIG_VIRTIO=y` — VirtIO drivers for virtualized environments
- `CONFIG_BTRFS_FS=y` — Btrfs filesystem support
- `CONFIG_OVERLAY_FS=y` — Overlay filesystem for containers

## Usage

This kernel variant is automatically selected when no distro-specific kernel is chosen during installation.

```bash
# Build the kernel
make defconfig
./scripts/config --enable CONFIG_VIRTIO --enable CONFIG_BTRFS_FS
make -j$(nproc)
make modules_install install
```

## See Also

- [SigmaOS-kernel-arch](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-arch) — Arch-optimized kernel
- [SigmaOS-kernel-debian](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-debian) — Debian-optimized kernel
- [SigmaOS-sigma-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-kernel) — SigmaOS native kernel
