// Lesson section 8: Choosing a shape, and the command pattern in the wild
// std::process::Command is a builder.

use std::process::Command;

fn main() {
    let mut cmd = Command::new("git");
    cmd.arg("log").args(["--oneline", "-n", "3"]).current_dir("/tmp");
    println!("{:?}", cmd.get_program());
    let args: Vec<_> = cmd.get_args().collect();
    println!("{args:?}");
    // cmd.status() would run it; nothing is executed until then
}

// expect-stdout:
// "git"
// ["log", "--oneline", "-n", "3"]
