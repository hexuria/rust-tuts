// Overview lesson 2: Builder (quiz)
// expect-error: E0716

use std::process::Command;

fn main() {
    let cmd = Command::new("echo").arg("hi");
    println!("{}", cmd.get_args().count());
}
