//! SigmaOS-kernel-generic — generic Linux kernel .config tooling.
//!
//! Part of the SigmaOS multi-repository component ecosystem. This
//! crate declares its interface in `COMPONENT.toml` (`provides` /
//! `depends_on`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod kconfig;
