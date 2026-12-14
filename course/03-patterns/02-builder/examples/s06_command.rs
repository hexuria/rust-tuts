// Lesson section 6: Builders in std

use std::process::Command;

fn main() {
    let mut cmd = Command::new("git");
    cmd.arg("log")
        .args(["--oneline", "-n", "5"])
        .env("GIT_PAGER", "cat")
        .current_dir("/tmp");
    let color = false;
    if !color {
        cmd.arg("--no-color"); // in place, no reassignment
    }

    println!("{:?}", cmd.get_program());
    println!("{:?}", cmd.get_args().collect::<Vec<_>>());
    println!("{:?}", cmd.get_envs().collect::<Vec<_>>());
    println!("{:?}", cmd.get_current_dir());
    // cmd.output() would run it; cmd.output() again would run it again.
}

// expect-stdout:
// "git"
// ["log", "--oneline", "-n", "5", "--no-color"]
// [("GIT_PAGER", Some("cat"))]
// Some("/tmp")
