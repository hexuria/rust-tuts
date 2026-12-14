// Lesson section 6: Builders in std

use std::process::Command;

fn main() {
    let mut cmd = Command::new("cargo");
    cmd.arg("build");
    let release = true;
    if release {
        cmd.arg("--release");
    }
    cmd.args(["--features", "a,b"]);
    let quiet = false;
    if quiet {
        cmd.arg("-q");
    }
    println!("{}", cmd.get_args().count());
}

// expect-stdout:
// 4
