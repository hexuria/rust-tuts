// Lesson section 8: Choosing a shape, and the command pattern in the wild
// Quiz: Command::arg returns a reborrow of the same Command.

use std::process::Command;

fn main() {
    let mut c = Command::new("ls");
    c.arg("-l");
    let c2 = c.arg("-a");
    c2.arg("/tmp");
    println!("{}", c.get_args().count());
}

// expect-stdout:
// 3
