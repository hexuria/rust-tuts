// Lesson section 5: a custom cfg declared in [lints.rust] check-cfg
// Cargo.toml: unexpected_cfgs = { level = "warn", check-cfg = ["cfg(tuts_extra_checks)"] }
// Turn it on with: RUSTFLAGS="--cfg tuts_extra_checks" cargo run -p advanced-10-cargo-features --example s05_custom_cfg

fn checked_div(a: i32, b: i32) -> i32 {
    #[cfg(tuts_extra_checks)]
    assert!(b != 0, "extra check: division by zero");
    a.checked_div(b).unwrap_or(0)
}

fn main() {
    println!("extra checks: {}", if cfg!(tuts_extra_checks) { "on" } else { "off" });
    println!("{}", checked_div(7, 0));
}

// expect-stdout:
// extra checks: off
// 0
