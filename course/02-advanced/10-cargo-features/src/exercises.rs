//! Exercises for lesson 10, Cargo features, cfg and build scripts.
//!
//! Replace each `todo!()` and run `cargo test -p advanced-10-cargo-features`.
//! The reference solutions are in `src/solutions.rs`.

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

/// Exercise 1 (warm-up): parse one line printed by a build script.
///
/// Accept the `cargo::` prefix and the older `cargo:` prefix. Split the rest
/// at the first `=` into a key and a value; a missing `=` or an empty key
/// gives `None`, and so does any line that does not start with a prefix.
///
/// - `rerun-if-changed` and `warning` keep the whole value.
/// - `rustc-env` splits its value again at the first `=`
///   (`rustc-env=A=b=c` is key `A`, value `b=c`); no second `=` gives `None`.
/// - `rustc-cfg` is `NAME` or `NAME="VALUE"`; the value loses its quotes.
///   A value that is not wrapped in double quotes gives `None`.
/// - Any other key becomes `Instruction::Other`.
pub fn parse_instruction(line: &str) -> Option<Instruction<'_>> {
    let _ = line;
    todo!("exercise 1")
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

/// Exercise 2 (easy-medium): expand the requested features through a
/// `[features]` table, the way Cargo does for one package.
///
/// Start from `requested`, plus `"default"` when `default_features` is true
/// and the table has a `default` key. Every feature you reach must be a key of
/// `table` (otherwise return `Err("unknown feature `NAME`")`); add it to
/// `features` and look at its entries:
///
/// - `"dep:NAME"` enables the optional dependency `NAME` (add it to `deps`),
/// - `"NAME/FEAT"` enables dependency `NAME` and its feature `FEAT`
///   (add `NAME` to `deps` and the whole entry to `dep_features`),
/// - anything else is another feature of this package to expand.
///
/// Tables may contain cycles (`a = ["b"]`, `b = ["a"]`); that must not loop.
pub fn resolve_features(
    table: &BTreeMap<&str, Vec<&str>>,
    requested: &[&str],
    default_features: bool,
) -> Result<Resolved, String> {
    let _ = (table, requested, default_features);
    todo!("exercise 2")
}

/// Exercise 3 (medium): find the pairs of features that, enabled together,
/// turn on both halves of a mutually exclusive pair.
///
/// For every pair `(a, b)` of keys of `table` with `a <= b` (in the table's
/// sorted order, so `a == b` is included), resolve `[a, b]` with default
/// features off. If the resolved `features` contain both `x` and `y` of any
/// pair in `exclusive`, push `(a, b)`. Return the pairs in order of `a`, then
/// `b`. Propagate errors from `resolve_features`.
pub fn find_conflicts(
    table: &BTreeMap<&str, Vec<&str>>,
    exclusive: &[(&str, &str)],
) -> Result<Vec<(String, String)>, String> {
    let _ = (table, exclusive);
    todo!("exercise 3")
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
///
/// This one is given. `dev`: opt-level 0, debug on, lto off, 256 codegen
/// units, overflow checks on, unwind. `release`: opt-level 3, debug off, lto
/// off, 16 codegen units, overflow checks off, unwind.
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

/// Exercise 4 (harder): resolve a profile by name through its `inherits` chain.
///
/// - `dev` and `release` start from [`builtin_profile`]; an entry for them in
///   `profiles` overrides some settings, and must not set `inherits`
///   (return `Err` if it does).
/// - Any other name must be in `profiles` (else `Err`) and must set
///   `inherits` (else `Err`). Resolve the parent first, then apply this
///   profile's `Some` fields on top.
/// - A cycle (`a` inherits `b`, `b` inherits `a`) is an `Err`, not a hang.
pub fn resolve_profile(
    profiles: &BTreeMap<&str, ProfileSpec>,
    name: &str,
) -> Result<Profile, String> {
    let _ = (profiles, name);
    todo!("exercise 4")
}

/// Exercise 5 (hard): evaluate a cfg predicate against the active cfgs.
///
/// `active` lists the active cfgs in `rustc --print cfg` form: `unix`,
/// `debug_assertions`, `target_os="linux"`, `feature="color"`.
///
/// The grammar is the Reference's: a predicate is `NAME`, `NAME = "VALUE"`,
/// `all(p, ...)`, `any(p, ...)` or `not(p)`. Whitespace may appear between
/// tokens, lists may end with a trailing comma, `all()` is true and `any()` is
/// false. Names are made of letters, digits and `_`.
///
/// Return `Err` for anything malformed: a missing parenthesis, `not` with
/// other than one argument, a value that is not a quoted string, or input
/// left over after the predicate.
pub fn eval_cfg(predicate: &str, active: &[&str]) -> Result<bool, String> {
    let _ = (predicate, active);
    todo!("exercise 5")
}
