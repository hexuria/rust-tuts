//! Lesson section 6: Tuples, unit, arrays and slices (quiz: constant index out of bounds).
//!
//! The `unconditional_panic` lint runs only in a full build, not in `cargo check`
//! (which stops after emitting metadata), so the snippet checker cannot verify this
//! block. This test compiles the quiz program with rustc twice: a full build must fail
//! with the lint's error, and a metadata-only build (what `cargo check` does) must pass.

use std::path::PathBuf;
use std::process::Command;

const QUIZ: &str = r#"fn main() {
    let a = [0; 3];
    let i = 7;
    println!("{}", a[i]);
}
"#;

fn rustc(dir: &PathBuf, emit: &str) -> std::process::Output {
    let src = dir.join("quiz.rs");
    std::fs::write(&src, QUIZ).unwrap();
    Command::new(std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into()))
        .args(["--edition", "2024", "--crate-name", "quiz"])
        .arg(format!("--emit={emit}"))
        .arg("--out-dir")
        .arg(dir)
        .arg(&src)
        .output()
        .expect("failed to run rustc")
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn full_build_rejects_constant_out_of_bounds_index() {
    let out = rustc(&scratch("unconditional_panic_link"), "link");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "expected a compile error, got:\n{stderr}"
    );
    assert!(
        stderr.contains("error: this operation will panic at runtime"),
        "{stderr}"
    );
    assert!(
        stderr.contains("index out of bounds: the length is 3 but the index is 7"),
        "{stderr}"
    );
}

#[test]
fn metadata_only_build_like_cargo_check_does_not_run_the_lint() {
    let out = rustc(&scratch("unconditional_panic_metadata"), "metadata");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
