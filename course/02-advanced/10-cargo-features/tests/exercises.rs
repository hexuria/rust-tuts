use advanced_10_cargo_features::exercises::*;
use std::collections::BTreeMap;

// Exercise 1
#[test]
fn ex1_known_keys() {
    assert_eq!(
        parse_instruction("cargo::rerun-if-changed=build.rs"),
        Some(Instruction::RerunIfChanged("build.rs"))
    );
    assert_eq!(
        parse_instruction("cargo::warning=careful: a = b"),
        Some(Instruction::Warning("careful: a = b"))
    );
    assert_eq!(
        parse_instruction("cargo::rustc-env=GIT_HASH=abc=123"),
        Some(Instruction::RustcEnv {
            key: "GIT_HASH",
            value: "abc=123"
        })
    );
}

#[test]
fn ex1_cfgs() {
    assert_eq!(
        parse_instruction("cargo::rustc-cfg=has_simd"),
        Some(Instruction::RustcCfg {
            name: "has_simd",
            value: None
        })
    );
    assert_eq!(
        parse_instruction("cargo::rustc-cfg=backend=\"gl\""),
        Some(Instruction::RustcCfg {
            name: "backend",
            value: Some("gl")
        })
    );
    assert_eq!(parse_instruction("cargo::rustc-cfg=backend=gl"), None);
}

#[test]
fn ex1_legacy_other_and_garbage() {
    assert_eq!(
        parse_instruction("cargo:rustc-link-lib=z"),
        Some(Instruction::Other {
            key: "rustc-link-lib",
            value: "z"
        })
    );
    assert_eq!(parse_instruction("cargo::rustc-env=NOVALUE"), None);
    assert_eq!(parse_instruction("cargo::rerun-if-changed"), None);
    assert_eq!(parse_instruction("cargo::=x"), None);
    assert_eq!(parse_instruction("compiling foo"), None);
    assert_eq!(parse_instruction(""), None);
}

fn table() -> BTreeMap<&'static str, Vec<&'static str>> {
    BTreeMap::from([
        ("default", vec!["std", "color"]),
        ("std", vec![]),
        ("color", vec!["dep:termcolor"]),
        ("emoji", vec!["color", "unicode-width/emoji"]),
        ("full", vec!["emoji", "serde"]),
        ("serde", vec!["dep:serde", "serde/derive"]),
    ])
}

fn set(items: &[&str]) -> std::collections::BTreeSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

// Exercise 2
#[test]
fn ex2_defaults() {
    let r = resolve_features(&table(), &[], true).unwrap();
    assert_eq!(r.features, set(&["color", "default", "std"]));
    assert_eq!(r.deps, set(&["termcolor"]));
    assert!(r.dep_features.is_empty());
}

#[test]
fn ex2_no_default_features() {
    let r = resolve_features(&table(), &[], false).unwrap();
    assert_eq!(r, Resolved::default());
    let r = resolve_features(&table(), &["std"], false).unwrap();
    assert_eq!(r.features, set(&["std"]));
}

#[test]
fn ex2_transitive_and_dep_features() {
    let r = resolve_features(&table(), &["full"], false).unwrap();
    assert_eq!(r.features, set(&["color", "emoji", "full", "serde"]));
    assert_eq!(r.deps, set(&["serde", "termcolor", "unicode-width"]));
    assert_eq!(
        r.dep_features,
        set(&["serde/derive", "unicode-width/emoji"])
    );
}

#[test]
fn ex2_unknown_and_cycles() {
    let err = resolve_features(&table(), &["colour"], false).unwrap_err();
    assert!(err.contains("colour"), "{err}");
    let cyclic = BTreeMap::from([("a", vec!["b"]), ("b", vec!["a"])]);
    let r = resolve_features(&cyclic, &["a"], true).unwrap();
    assert_eq!(r.features, set(&["a", "b"]));
    let broken = BTreeMap::from([("a", vec!["missing"])]);
    assert!(resolve_features(&broken, &["a"], false).is_err());
}

// Exercise 3
#[test]
fn ex3_finds_pairs() {
    let t = BTreeMap::from([
        ("default", vec!["rustls"]),
        ("native", vec![]),
        ("rustls", vec![]),
        ("fast", vec![]),
    ]);
    let got = find_conflicts(&t, &[("native", "rustls")]).unwrap();
    let want: Vec<(String, String)> = [("default", "native"), ("native", "rustls")]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    assert_eq!(got, want);
}

#[test]
fn ex3_single_feature_and_additive_table() {
    let t = BTreeMap::from([("a", vec![]), ("b", vec![]), ("both", vec!["a", "b"])]);
    let got = find_conflicts(&t, &[("a", "b")]).unwrap();
    let names: Vec<(&str, &str)> = got.iter().map(|(x, y)| (x.as_str(), y.as_str())).collect();
    assert_eq!(
        names,
        [("a", "b"), ("a", "both"), ("b", "both"), ("both", "both")]
    );
    assert!(find_conflicts(&table(), &[]).unwrap().is_empty());
    assert!(
        find_conflicts(&table(), &[("std", "serde")])
            .unwrap()
            .contains(&("default".to_string(), "full".to_string()))
    );
}

#[test]
fn ex3_propagates_errors() {
    let broken = BTreeMap::from([("a", vec!["missing"])]);
    assert!(find_conflicts(&broken, &[("a", "b")]).is_err());
}

// Exercise 4
fn spec() -> ProfileSpec {
    ProfileSpec::default()
}

#[test]
fn ex4_builtins_and_overrides() {
    let none = BTreeMap::new();
    assert_eq!(
        resolve_profile(&none, "dev"),
        Ok(builtin_profile("dev").unwrap())
    );
    let p = BTreeMap::from([(
        "release",
        ProfileSpec {
            lto: Some(true),
            codegen_units: Some(1),
            ..spec()
        },
    )]);
    let r = resolve_profile(&p, "release").unwrap();
    assert!(r.lto);
    assert_eq!(r.codegen_units, 1);
    assert_eq!(r.opt_level, 3);
    assert!(!r.overflow_checks);
}

#[test]
fn ex4_inherits_chain() {
    let p = BTreeMap::from([
        (
            "release",
            ProfileSpec {
                debug: Some(true),
                ..spec()
            },
        ),
        (
            "profiling",
            ProfileSpec {
                inherits: Some("release".into()),
                overflow_checks: Some(true),
                ..spec()
            },
        ),
        (
            "dist",
            ProfileSpec {
                inherits: Some("profiling".into()),
                debug: Some(false),
                panic_abort: Some(true),
                ..spec()
            },
        ),
    ]);
    let profiling = resolve_profile(&p, "profiling").unwrap();
    assert!(profiling.debug && profiling.overflow_checks);
    assert_eq!(profiling.opt_level, 3);
    let dist = resolve_profile(&p, "dist").unwrap();
    assert_eq!(
        dist,
        Profile {
            opt_level: 3,
            debug: false,
            lto: false,
            codegen_units: 16,
            overflow_checks: true,
            panic_abort: true,
        }
    );
}

#[test]
fn ex4_errors() {
    let p = BTreeMap::from([
        (
            "a",
            ProfileSpec {
                inherits: Some("b".into()),
                ..spec()
            },
        ),
        (
            "b",
            ProfileSpec {
                inherits: Some("a".into()),
                ..spec()
            },
        ),
        ("orphan", spec()),
        (
            "lost",
            ProfileSpec {
                inherits: Some("nowhere".into()),
                ..spec()
            },
        ),
        (
            "dev",
            ProfileSpec {
                inherits: Some("release".into()),
                ..spec()
            },
        ),
    ]);
    assert!(resolve_profile(&p, "a").is_err());
    assert!(resolve_profile(&p, "orphan").is_err());
    assert!(resolve_profile(&p, "lost").is_err());
    assert!(resolve_profile(&p, "missing").is_err());
    assert!(resolve_profile(&p, "dev").is_err());
}

// Exercise 5
const LINUX_DEBUG: &[&str] = &[
    "debug_assertions",
    "unix",
    "target_os=\"linux\"",
    "target_pointer_width=\"64\"",
    "feature=\"color\"",
];

#[test]
fn ex5_atoms() {
    assert_eq!(eval_cfg("unix", LINUX_DEBUG), Ok(true));
    assert_eq!(eval_cfg("windows", LINUX_DEBUG), Ok(false));
    assert_eq!(eval_cfg("target_os = \"linux\"", LINUX_DEBUG), Ok(true));
    assert_eq!(eval_cfg("target_os=\"macos\"", LINUX_DEBUG), Ok(false));
    assert_eq!(eval_cfg("feature = \"color\"", LINUX_DEBUG), Ok(true));
    // A name with a value does not match the bare name, and vice versa.
    assert_eq!(eval_cfg("feature", LINUX_DEBUG), Ok(false));
    assert_eq!(eval_cfg("unix = \"yes\"", LINUX_DEBUG), Ok(false));
}

#[test]
fn ex5_combinators() {
    assert_eq!(
        eval_cfg("all(unix, not(debug_assertions))", LINUX_DEBUG),
        Ok(false)
    );
    assert_eq!(
        eval_cfg("all(unix, not(debug_assertions))", &["unix"]),
        Ok(true)
    );
    assert_eq!(
        eval_cfg("any(windows, target_os = \"linux\")", LINUX_DEBUG),
        Ok(true)
    );
    assert_eq!(eval_cfg("all()", &[]), Ok(true));
    assert_eq!(eval_cfg("any()", LINUX_DEBUG), Ok(false));
    assert_eq!(eval_cfg("not(any())", &[]), Ok(true));
    assert_eq!(
        eval_cfg(
            " all( unix , any(feature=\"color\", feature=\"emoji\",), not( windows ) ) ",
            LINUX_DEBUG
        ),
        Ok(true)
    );
}

#[test]
fn ex5_errors() {
    for bad in [
        "",
        "all(unix",
        "all unix",
        "not()",
        "not(unix, windows)",
        "target_os = linux",
        "target_os = \"linux",
        "unix)",
        "unix windows",
        "any(,)",
    ] {
        assert!(
            eval_cfg(bad, LINUX_DEBUG).is_err(),
            "{bad:?} should be an error"
        );
    }
}
