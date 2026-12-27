//! Linux kernel .config / Kconfig fragment model.
//!
//! Parses `CONFIG_*` assignment lines (`=y`, `=m`, `="str"`, `=<int>`,
//! `is not set`), merges fragments over a base config, renders
//! canonical `.config` text, and diffs two configs. Mechanism
//! layer only — does not run `make`/`scripts/config`.

use std::collections::BTreeMap;

/// A single `CONFIG_*` symbol value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigValue {
    /// `CONFIG_X=y` — built in.
    Yes,
    /// `CONFIG_X=m` — module.
    Module,
    /// `CONFIG_X is not set` / `# CONFIG_X is not set`.
    NotSet,
    /// `CONFIG_X="string"`.
    String(String),
    /// `CONFIG_X=123` (hex `0x..` allowed).
    Number(String),
}

/// Symbol name → value map, ordered for deterministic render.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KernelConfig {
    /// Symbols keyed by `CONFIG_*` name.
    pub symbols: BTreeMap<String, ConfigValue>,
}

/// Errors parsing a config fragment.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    /// Malformed assignment line.
    #[error("line {line}: malformed config line: {text}")]
    Malformed {
        /// 1-based line number.
        line: usize,
        /// Offending line text.
        text: String,
    },
    /// `CONFIG_X is not set` used in an assignment position with a value.
    #[error("line {line}: unexpected value after 'is not set'")]
    NotSetWithValue {
        /// 1-based line number.
        line: usize,
    },
}

/// Parse `.config`/fragment text into a `KernelConfig`.
///
/// Accepted forms per line (comments/blank skipped):
/// `CONFIG_NAME=y|m|="str"|=<num>` and `# CONFIG_NAME is not set`.
/// A bare `CONFIG_NAME is not set` is also accepted.
pub fn parse(text: &str) -> Result<KernelConfig, ConfigError> {
    let mut cfg = KernelConfig::default();
    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with("# ") && !line.contains("CONFIG_") {
            // plain comment
            if !line.contains("CONFIG_") {
                continue;
            }
        }
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("# ") {
            // `# CONFIG_X is not set`
            if let Some(name) = rest.strip_suffix(" is not set") {
                let name = name.trim();
                if is_valid_symbol(name) {
                    cfg.symbols.insert(name.to_string(), ConfigValue::NotSet);
                    continue;
                }
            }
            // fall through: may be `CONFIG_X=y` inside a comment — skip comments entirely
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if let Some((name, val)) = line.split_once('=') {
            let name = name.trim();
            if !is_valid_symbol(name) {
                return Err(ConfigError::Malformed {
                    line: line_no,
                    text: line.to_string(),
                });
            }
            let value = val.trim();
            let cv = match value {
                "y" => ConfigValue::Yes,
                "m" => ConfigValue::Module,
                s if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 => {
                    ConfigValue::String(s[1..s.len() - 1].to_string())
                }
                s if is_number(s) => ConfigValue::Number(s.to_string()),
                _ => {
                    return Err(ConfigError::Malformed {
                        line: line_no,
                        text: line.to_string(),
                    })
                }
            };
            cfg.symbols.insert(name.to_string(), cv);
        } else if let Some(name) = line.strip_suffix(" is not set") {
            let name = name.trim();
            if !is_valid_symbol(name) {
                return Err(ConfigError::Malformed {
                    line: line_no,
                    text: line.to_string(),
                });
            }
            cfg.symbols.insert(name.to_string(), ConfigValue::NotSet);
        } else {
            return Err(ConfigError::Malformed {
                line: line_no,
                text: line.to_string(),
            });
        }
    }
    Ok(cfg)
}

fn is_valid_symbol(name: &str) -> bool {
    name.starts_with("CONFIG_")
        && name.len() > "CONFIG_".len()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn is_number(s: &str) -> bool {
    let t = s.strip_prefix("0x").unwrap_or(s);
    !t.is_empty()
        && t.chars()
            .all(|c| c.is_ascii_hexdigit() || c == 'x' || c == 'X')
        && t.chars().any(|c| c.is_ascii_digit())
}

/// Get a symbol's value (`None` if absent).
pub fn get<'a>(cfg: &'a KernelConfig, name: &str) -> Option<&'a ConfigValue> {
    cfg.symbols.get(name)
}

/// Set/replace a symbol value. `None` removes the symbol.
pub fn set(cfg: &mut KernelConfig, name: &str, value: Option<ConfigValue>) {
    if let Some(v) = value {
        cfg.symbols.insert(name.to_string(), v);
    } else {
        cfg.symbols.remove(name);
    }
}

/// Merge `fragment` over `base`: fragment assignments win;
/// `# CONFIG_X is not set` removes the symbol from the result
/// (canonical .config still renders it as not-set).
pub fn merge(base: &KernelConfig, fragment: &KernelConfig) -> KernelConfig {
    let mut out = base.clone();
    for (name, val) in &fragment.symbols {
        match val {
            ConfigValue::NotSet => {
                out.symbols.remove(name);
            }
            v => {
                out.symbols.insert(name.clone(), v.clone());
            }
        }
    }
    out
}

/// Render canonical `.config` text (sorted by symbol name).
pub fn render(cfg: &KernelConfig) -> String {
    let mut out = String::new();
    for (name, val) in &cfg.symbols {
        match val {
            ConfigValue::Yes => out.push_str(&format!("{name}=y\n")),
            ConfigValue::Module => out.push_str(&format!("{name}=m\n")),
            ConfigValue::String(s) => out.push_str(&format!("{name}=\"{s}\"\n")),
            ConfigValue::Number(n) => out.push_str(&format!("{name}={n}\n")),
            ConfigValue::NotSet => out.push_str(&format!("# {name} is not set\n")),
        }
    }
    out
}

/// Diff `a` vs `b`: lines `+`/`−`/context-free changed entries only.
/// Returns (added_or_changed, removed_or_changed) as rendered lines.
pub fn diff(a: &KernelConfig, b: &KernelConfig) -> (Vec<String>, Vec<String>) {
    let mut changed = Vec::new();
    let mut removed = Vec::new();
    for (name, vb) in &b.symbols {
        match a.symbols.get(name) {
            Some(va) if va == vb => {}
            _ => changed.push(format!("+ {}", render_one(name, vb))),
        }
    }
    for (name, va) in &a.symbols {
        if !b.symbols.contains_key(name) {
            removed.push(format!("- {}", render_one(name, va)));
        }
    }
    (changed, removed)
}

fn render_one(name: &str, v: &ConfigValue) -> String {
    match v {
        ConfigValue::Yes => format!("{name}=y"),
        ConfigValue::Module => format!("{name}=m"),
        ConfigValue::String(s) => format!("{name}=\"{s}\""),
        ConfigValue::Number(n) => format!("{name}={n}"),
        ConfigValue::NotSet => format!("# {name} is not set"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_all_value_forms() {
        let cfg = parse("CONFIG_A=y\nCONFIG_B=m\nCONFIG_C=\"hello\"\nCONFIG_D=0x1F\n# CONFIG_E is not set\nCONFIG_F=4096\n").unwrap();
        assert_eq!(cfg.symbols.len(), 6);
        assert_eq!(cfg.symbols["CONFIG_A"], ConfigValue::Yes);
        assert_eq!(cfg.symbols["CONFIG_B"], ConfigValue::Module);
        assert_eq!(cfg.symbols["CONFIG_C"], ConfigValue::String("hello".into()));
        assert_eq!(cfg.symbols["CONFIG_D"], ConfigValue::Number("0x1F".into()));
        assert_eq!(cfg.symbols["CONFIG_E"], ConfigValue::NotSet);
        assert_eq!(cfg.symbols["CONFIG_F"], ConfigValue::Number("4096".into()));
    }

    #[test]
    fn malformed_lines_rejected() {
        assert!(parse("CONFIG_A=maybe\n").is_err());
        assert!(parse("NOT_A_CONFIG=y\n").is_err());
        assert!(parse("CONFIG_A\n").is_err());
        assert!(parse("garbage line\n").is_err());
    }

    #[test]
    fn comments_and_blanks_skipped() {
        let cfg = parse("# comment\n\nCONFIG_A=y\n# CONFIG_B=m\n").unwrap();
        assert_eq!(cfg.symbols.len(), 1); // commented CONFIG_B ignored
    }

    #[test]
    fn merge_fragment_overrides() {
        let base = parse("CONFIG_A=y\nCONFIG_B=m\nCONFIG_C=\"x\"\n").unwrap();
        let frag = parse("CONFIG_B=y\nCONFIG_C is not set\nCONFIG_D=m\n").unwrap();
        let merged = merge(&base, &frag);
        assert_eq!(merged.symbols["CONFIG_A"], ConfigValue::Yes);
        assert_eq!(merged.symbols["CONFIG_B"], ConfigValue::Yes);
        assert!(!merged.symbols.contains_key("CONFIG_C"));
        assert_eq!(merged.symbols["CONFIG_D"], ConfigValue::Module);
    }

    #[test]
    fn render_roundtrip() {
        let cfg =
            parse("CONFIG_B=m\nCONFIG_A=y\n# CONFIG_C is not set\nCONFIG_D=\"str\"\n").unwrap();
        let txt = render(&cfg);
        assert!(txt.starts_with("CONFIG_A=y\n")); // sorted
        let cfg2 = parse(&txt).unwrap();
        assert_eq!(cfg, cfg2);
    }

    #[test]
    fn diff_reports_changes() {
        let a = parse("CONFIG_A=y\nCONFIG_B=m\n").unwrap();
        let b = parse("CONFIG_A=m\nCONFIG_C=y\n").unwrap();
        let (changed, removed) = diff(&a, &b);
        assert!(changed.iter().any(|l| l.contains("CONFIG_A=m")));
        assert!(changed.iter().any(|l| l.contains("CONFIG_C=y")));
        assert!(removed.iter().any(|l| l.contains("CONFIG_B=m")));
    }

    #[test]
    fn set_and_get() {
        let mut cfg = KernelConfig::default();
        set(&mut cfg, "CONFIG_X", Some(ConfigValue::Yes));
        assert_eq!(get(&cfg, "CONFIG_X"), Some(&ConfigValue::Yes));
        set(&mut cfg, "CONFIG_X", None);
        assert!(get(&cfg, "CONFIG_X").is_none());
    }
}
