//! Reference solutions for lesson 10, Cargo features, cfg and build scripts.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p advanced-10-cargo-features --features solutions`.

use std::collections::{BTreeMap, BTreeSet};

/// Exercise 1: one line of build script output, parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction<'a> {
    /// `cargo::rerun-if-changed=PATH`
    RerunIfChanged(&'a str),
    /// `cargo::rustc-cfg=NAME` or `cargo::rustc-cfg=NAME="VALUE"`
    RustcCfg {
        name: &'a str,
        value: Option<&'a str>,
    },
    /// `cargo::rustc-env=KEY=VALUE`
    RustcEnv { key: &'a str, value: &'a str },
    /// `cargo::warning=MESSAGE`
    Warning(&'a str),
    /// Any other `cargo::KEY=VALUE`
    Other { key: &'a str, value: &'a str },
}

/// Exercise 1: parse one line printed by a build script.
pub fn parse_instruction(line: &str) -> Option<Instruction<'_>> {
    let rest = line
        .strip_prefix("cargo::")
        .or_else(|| line.strip_prefix("cargo:"))?;
    let (key, value) = rest.split_once('=')?;
    if key.is_empty() {
        return None;
    }
    Some(match key {
        "rerun-if-changed" => Instruction::RerunIfChanged(value),
        "warning" => Instruction::Warning(value),
        "rustc-env" => {
            let (key, value) = value.split_once('=')?;
            Instruction::RustcEnv { key, value }
        }
        "rustc-cfg" => match value.split_once('=') {
            None => Instruction::RustcCfg {
                name: value,
                value: None,
            },
            Some((name, quoted)) => {
                let inner = quoted.strip_prefix('"')?.strip_suffix('"')?;
                Instruction::RustcCfg {
                    name,
                    value: Some(inner),
                }
            }
        },
        _ => Instruction::Other { key, value },
    })
}

/// Exercise 2: the result of resolving a feature request.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Resolved {
    /// Features of this package that end up enabled (including `default`).
    pub features: BTreeSet<String>,
    /// Optional dependencies that end up enabled.
    pub deps: BTreeSet<String>,
    /// Features enabled on dependencies, as `"dep/feature"`.
    pub dep_features: BTreeSet<String>,
}

/// Exercise 2: expand the requested features through a `[features]` table.
pub fn resolve_features(
    table: &BTreeMap<&str, Vec<&str>>,
    requested: &[&str],
    default_features: bool,
) -> Result<Resolved, String> {
    let mut out = Resolved::default();
    let mut todo: Vec<&str> = requested.to_vec();
    if default_features && table.contains_key("default") {
        todo.push("default");
    }
    while let Some(feature) = todo.pop() {
        let Some(entries) = table.get(feature) else {
            return Err(format!("unknown feature `{feature}`"));
        };
        if !out.features.insert(feature.to_string()) {
            continue; // already expanded
        }
        for &entry in entries {
            if let Some(dep) = entry.strip_prefix("dep:") {
                out.deps.insert(dep.to_string());
            } else if let Some((dep, _)) = entry.split_once('/') {
                out.deps.insert(dep.to_string());
                out.dep_features.insert(entry.to_string());
            } else {
                todo.push(entry);
            }
        }
    }
    Ok(out)
}

/// Exercise 3: find the pairs of features that, enabled together, turn on
/// both halves of a mutually exclusive pair.
pub fn find_conflicts(
    table: &BTreeMap<&str, Vec<&str>>,
    exclusive: &[(&str, &str)],
) -> Result<Vec<(String, String)>, String> {
    let names: Vec<&str> = table.keys().copied().collect();
    let mut found = Vec::new();
    for (i, &a) in names.iter().enumerate() {
        for &b in &names[i..] {
            let on = resolve_features(table, &[a, b], false)?.features;
            if exclusive
                .iter()
                .any(|(x, y)| on.contains(*x) && on.contains(*y))
            {
                found.push((a.to_string(), b.to_string()));
            }
        }
    }
    Ok(found)
}

/// Exercise 4: one `[profile.NAME]` table; `None` means "not set here".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfileSpec {
    pub inherits: Option<String>,
    pub opt_level: Option<u8>,
    pub debug: Option<bool>,
    pub lto: Option<bool>,
    pub codegen_units: Option<u32>,
    pub overflow_checks: Option<bool>,
    pub panic_abort: Option<bool>,
}

/// Exercise 4: a fully resolved profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub opt_level: u8,
    pub debug: bool,
    pub lto: bool,
    pub codegen_units: u32,
    pub overflow_checks: bool,
    pub panic_abort: bool,
}

/// Exercise 4: Cargo's built-in `dev` and `release` defaults (simplified).
pub fn builtin_profile(name: &str) -> Option<Profile> {
    match name {
        "dev" => Some(Profile {
            opt_level: 0,
            debug: true,
            lto: false,
            codegen_units: 256,
            overflow_checks: true,
            panic_abort: false,
        }),
        "release" => Some(Profile {
            opt_level: 3,
            debug: false,
            lto: false,
            codegen_units: 16,
            overflow_checks: false,
            panic_abort: false,
        }),
        _ => None,
    }
}

/// Exercise 4: resolve a profile by name through its `inherits` chain.
pub fn resolve_profile(
    profiles: &BTreeMap<&str, ProfileSpec>,
    name: &str,
) -> Result<Profile, String> {
    let mut chain: Vec<&str> = Vec::new();
    let mut current = name;
    let mut base = loop {
        if chain.contains(&current) {
            return Err(format!("profile inheritance cycle at `{current}`"));
        }
        chain.push(current);
        if let Some(builtin) = builtin_profile(current) {
            if profiles.get(current).is_some_and(|s| s.inherits.is_some()) {
                return Err(format!("`inherits` must not be set on `{current}`"));
            }
            break builtin;
        }
        let spec = profiles
            .get(current)
            .ok_or_else(|| format!("unknown profile `{current}`"))?;
        current = spec
            .inherits
            .as_deref()
            .ok_or_else(|| format!("profile `{current}` needs `inherits`"))?;
    };
    // Apply the overrides from the root of the chain down to `name`.
    for link in chain.iter().rev() {
        if let Some(spec) = profiles.get(link) {
            base.opt_level = spec.opt_level.unwrap_or(base.opt_level);
            base.debug = spec.debug.unwrap_or(base.debug);
            base.lto = spec.lto.unwrap_or(base.lto);
            base.codegen_units = spec.codegen_units.unwrap_or(base.codegen_units);
            base.overflow_checks = spec.overflow_checks.unwrap_or(base.overflow_checks);
            base.panic_abort = spec.panic_abort.unwrap_or(base.panic_abort);
        }
    }
    Ok(base)
}

/// Exercise 5: evaluate a cfg predicate against the active cfgs.
pub fn eval_cfg(predicate: &str, active: &[&str]) -> Result<bool, String> {
    let mut p = Parser {
        src: predicate,
        pos: 0,
    };
    let value = p.pred(active)?;
    p.skip_ws();
    if p.pos != p.src.len() {
        return Err(format!("unexpected input at byte {}", p.pos));
    }
    Ok(value)
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    fn skip_ws(&mut self) {
        let trimmed = self.rest().trim_start();
        self.pos = self.src.len() - trimmed.len();
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip_ws();
        if self.rest().starts_with(c) {
            self.pos += c.len_utf8();
            true
        } else {
            false
        }
    }

    fn ident(&mut self) -> Result<&'a str, String> {
        self.skip_ws();
        let len = self
            .rest()
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(self.rest().len());
        if len == 0 {
            return Err(format!("expected a name at byte {}", self.pos));
        }
        let start = self.pos;
        self.pos += len;
        Ok(&self.src[start..self.pos])
    }

    fn pred(&mut self, active: &[&str]) -> Result<bool, String> {
        let name = self.ident()?;
        match name {
            "all" | "any" | "not" => {
                if !self.eat('(') {
                    return Err(format!("expected `(` after `{name}`"));
                }
                let args = self.list(active)?;
                match name {
                    "all" => Ok(args.iter().all(|&b| b)),
                    "any" => Ok(args.iter().any(|&b| b)),
                    _ if args.len() == 1 => Ok(!args[0]),
                    _ => Err(format!("`not` takes 1 argument, got {}", args.len())),
                }
            }
            _ => {
                if !self.eat('=') {
                    return Ok(active.contains(&name));
                }
                self.skip_ws();
                let rest = self.rest();
                let inner = rest
                    .strip_prefix('"')
                    .ok_or_else(|| format!("expected a string after `{name} =`"))?;
                let end = inner
                    .find('"')
                    .ok_or_else(|| "unterminated string".to_string())?;
                let value = &inner[..end];
                self.pos += end + 2;
                let wanted = format!("{name}=\"{value}\"");
                Ok(active.contains(&wanted.as_str()))
            }
        }
    }

    /// Parses `p, p, ... )` after an opening parenthesis; a trailing comma is allowed.
    fn list(&mut self, active: &[&str]) -> Result<Vec<bool>, String> {
        let mut out = Vec::new();
        loop {
            if self.eat(')') {
                return Ok(out);
            }
            out.push(self.pred(active)?);
            if !self.eat(',') {
                return if self.eat(')') {
                    Ok(out)
                } else {
                    Err(format!("expected `,` or `)` at byte {}", self.pos))
                };
            }
        }
    }
}
