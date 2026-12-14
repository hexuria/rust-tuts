//! Course checker.
//!
//! `cargo xtask check [LESSON_DIR...]` validates every lesson crate (or only the
//! ones given, e.g. `course/01-basics/01-variables`):
//!
//! 1. builds the crate, its examples and tests with the `solutions` feature,
//! 2. runs every example and checks its `// expect...` header,
//! 3. compiles every file in `snippets/` with rustc and checks that it fails
//!    (or warns) the way its header says,
//! 4. runs `cargo test --features solutions` for the crate,
//! 5. checks that every Rust block in the lesson's `primer.md` matches the
//!    example or snippet its `▶` line names (see `sync.rs`).
//!
//! `cargo xtask list` prints the lesson crates in course order.
//!
//! `cargo xtask book` builds the PDF books (see `book.rs` and `book/README.md`).
//!
//! Example expectations (comments anywhere in the example file):
//! - nothing: the example must exit with status 0
//! - `// expect: panic`: the example must panic
//! - `// expect: exit-code N`: the example must exit with status N (e.g. `main` returning `Err`)
//! - `// expect: no-run`: only build it (servers, sleeps, interactive input)
//! - `// expect-stdout:` followed by `// <line>` comment lines: exact stdout
//!   (trailing whitespace ignored)
//!
//! Snippet expectations (first comment lines of a file in `snippets/`):
//! - `// expect-error: E0382`: rustc must fail and report that error code
//! - `// expect-error`: rustc must fail (for errors without a code)
//! - `// expect-warning: <text>`: must compile, with a warning containing `<text>`

mod book;
mod sync;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .map(|p| if p.is_absolute() { p } else { root().join(p) })
        .unwrap_or_else(|| root().join("target"))
}

/// All lesson crates: course/<part>/<lesson>/Cargo.toml, sorted.
fn lessons() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let course = root().join("course");
    let mut parts: Vec<_> = fs::read_dir(&course)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    parts.sort();
    for part in parts {
        let mut ls: Vec<_> = fs::read_dir(&part)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("Cargo.toml").exists())
            .collect();
        ls.sort();
        out.extend(ls);
    }
    out
}

fn package_name(dir: &Path) -> String {
    let toml = fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    for line in toml.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("name") {
            let v = rest.trim().trim_start_matches('=').trim().trim_matches('"');
            return v.to_string();
        }
    }
    panic!("no package name in {}", dir.display());
}

fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = match fs::read_dir(dir) {
        Ok(rd) => rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "rs"))
            .collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

struct Report {
    ok: usize,
    failures: Vec<String>,
}

impl Report {
    fn pass(&mut self) {
        self.ok += 1;
    }
    fn fail(&mut self, what: String) {
        eprintln!("  FAIL {what}");
        self.failures.push(what);
    }
}

fn cargo(args: &[&str]) -> std::process::Output {
    Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(args)
        .current_dir(root())
        .output()
        .expect("failed to run cargo")
}

fn check_example(pkg: &str, file: &Path, r: &mut Report) {
    let name = file.file_stem().unwrap().to_string_lossy().to_string();
    let src = fs::read_to_string(file).unwrap();
    let label = format!("{pkg} example {name}");
    if src.lines().any(|l| l.trim() == "// expect: no-run") {
        r.pass();
        return;
    }
    let expect_panic = src.lines().any(|l| l.trim() == "// expect: panic");
    let expect_code: Option<i32> = src
        .lines()
        .find_map(|l| l.trim().strip_prefix("// expect: exit-code "))
        .and_then(|c| c.trim().parse().ok());
    let mut expected_stdout: Option<Vec<String>> = None;
    let mut lines = src.lines();
    while let Some(l) = lines.next() {
        if l.trim() == "// expect-stdout:" {
            let mut exp = Vec::new();
            for l in lines.by_ref() {
                let t = l.trim_start();
                if let Some(rest) = t.strip_prefix("//") {
                    exp.push(
                        rest.strip_prefix(' ')
                            .unwrap_or(rest)
                            .trim_end()
                            .to_string(),
                    );
                } else {
                    break;
                }
            }
            expected_stdout = Some(exp);
            break;
        }
    }
    let exe = target_dir().join("debug").join("examples").join(&name);
    let out = match Command::new(&exe).output() {
        Ok(o) => o,
        Err(e) => return r.fail(format!("{label}: cannot run {}: {e}", exe.display())),
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if expect_panic {
        if out.status.success() || !stderr.contains("panicked") {
            return r.fail(format!(
                "{label}: expected a panic, got status {:?}",
                out.status.code()
            ));
        }
    } else if let Some(code) = expect_code {
        if out.status.code() != Some(code) {
            return r.fail(format!(
                "{label}: expected exit code {code}, got {:?}",
                out.status.code()
            ));
        }
    } else if !out.status.success() {
        return r.fail(format!(
            "{label}: exited with {:?}\n{stderr}",
            out.status.code()
        ));
    }
    if let Some(exp) = expected_stdout {
        let got: Vec<String> = stdout.lines().map(|l| l.trim_end().to_string()).collect();
        let mut exp = exp;
        while exp.last().is_some_and(|l| l.is_empty()) {
            exp.pop();
        }
        if got != exp {
            return r.fail(format!(
                "{label}: stdout mismatch\n--- expected\n{}\n--- got\n{}",
                exp.join("\n"),
                got.join("\n")
            ));
        }
    }
    r.pass();
}

fn check_snippet(pkg: &str, file: &Path, r: &mut Report) {
    let name = file.file_name().unwrap().to_string_lossy().to_string();
    let label = format!("{pkg} snippet {name}");
    let src = fs::read_to_string(file).unwrap();
    let mut want_error: Option<Option<String>> = None;
    let mut want_warning: Option<String> = None;
    for l in src
        .lines()
        .take_while(|l| l.trim_start().starts_with("//") || l.trim().is_empty())
    {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("// expect-error") {
            let code = rest.trim_start_matches(':').trim();
            want_error = Some(if code.is_empty() {
                None
            } else {
                Some(code.to_string())
            });
        } else if let Some(rest) = t.strip_prefix("// expect-warning:") {
            want_warning = Some(rest.trim().to_string());
        }
    }
    if want_error.is_none() && want_warning.is_none() {
        return r.fail(format!(
            "{label}: no `// expect-error` or `// expect-warning` header"
        ));
    }
    let crate_type = if src.contains("fn main") {
        "bin"
    } else {
        "lib"
    };
    let tmp = target_dir().join("snippets").join(pkg);
    fs::create_dir_all(&tmp).unwrap();
    let out = Command::new("rustc")
        .args([
            "--edition",
            "2024",
            "--crate-type",
            crate_type,
            "--emit=metadata",
            "--crate-name",
            "snippet",
            "--out-dir",
        ])
        .arg(&tmp)
        .arg(file)
        .output()
        .expect("failed to run rustc");
    let stderr = String::from_utf8_lossy(&out.stderr);
    match (want_error, want_warning) {
        (Some(code), _) => {
            if out.status.success() {
                return r.fail(format!(
                    "{label}: expected a compile error, but it compiled"
                ));
            }
            if let Some(code) = code
                && !stderr.contains(&format!("error[{code}]"))
            {
                let first: String = stderr
                    .lines()
                    .filter(|l| l.starts_with("error"))
                    .take(3)
                    .collect::<Vec<_>>()
                    .join("\n");
                return r.fail(format!("{label}: expected error[{code}], got:\n{first}"));
            }
        }
        (None, Some(w)) => {
            if !out.status.success() {
                return r.fail(format!(
                    "{label}: expected it to compile with a warning, but it failed:\n{stderr}"
                ));
            }
            if !stderr.contains(&w) {
                return r.fail(format!(
                    "{label}: expected a warning containing {w:?}, got:\n{stderr}"
                ));
            }
        }
        (None, None) => unreachable!(),
    }
    r.pass();
}

fn check_lesson(dir: &Path, r: &mut Report, run_tests: bool) {
    let pkg = package_name(dir);
    let rel = dir.strip_prefix(root()).unwrap_or(dir);
    eprintln!("== {} ({pkg})", rel.display());
    let b = cargo(&[
        "build",
        "-q",
        "-p",
        &pkg,
        "--examples",
        "--tests",
        "--features",
        "solutions",
    ]);
    if !b.status.success() {
        r.fail(format!(
            "{pkg}: build failed\n{}",
            String::from_utf8_lossy(&b.stderr)
        ));
        return;
    }
    for ex in rs_files(&dir.join("examples")) {
        check_example(&pkg, &ex, r);
    }
    for sn in rs_files(&dir.join("snippets")) {
        check_snippet(&pkg, &sn, r);
    }
    if dir.join("primer.md").exists() {
        let problems = sync::primer_problems(dir);
        if problems.is_empty() {
            r.pass();
        }
        for p in problems {
            r.fail(format!("{pkg} {p}"));
        }
    }
    if run_tests {
        let t = cargo(&["test", "-q", "-p", &pkg, "--features", "solutions"]);
        if t.status.success() {
            r.pass();
        } else {
            r.fail(format!(
                "{pkg}: tests failed\n{}{}",
                String::from_utf8_lossy(&t.stdout),
                String::from_utf8_lossy(&t.stderr)
            ));
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("list") => {
            for l in lessons() {
                println!(
                    "{}\t{}",
                    package_name(&l),
                    l.strip_prefix(root()).unwrap().display()
                );
            }
            ExitCode::SUCCESS
        }
        Some("check") => {
            let no_tests = args.iter().any(|a| a == "--no-tests");
            let picked: Vec<PathBuf> = args[1..]
                .iter()
                .filter(|a| !a.starts_with("--"))
                .map(|a| {
                    let p = PathBuf::from(a);
                    if p.is_absolute() {
                        p
                    } else {
                        std::env::current_dir().unwrap().join(p)
                    }
                })
                .map(|p| p.canonicalize().unwrap_or(p))
                .collect();
            let all = if picked.is_empty() { lessons() } else { picked };
            let mut r = Report {
                ok: 0,
                failures: Vec::new(),
            };
            for l in &all {
                check_lesson(l, &mut r, !no_tests);
            }
            eprintln!("\n{} checks passed, {} failed", r.ok, r.failures.len());
            if r.failures.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("book") => book::run(&root(), &lessons(), &args[1..]),
        _ => {
            eprintln!(
                "usage: cargo xtask check [--no-tests] [LESSON_DIR...]\n       cargo xtask list\n       cargo xtask book [--no-pdf] [--verbose] [LESSON_DIR...]"
            );
            ExitCode::from(2)
        }
    }
}
