// Primer: Before the exercises
// expect-error: E0038
use std::fmt::Write;

trait Command {
    fn execute(&mut self, v: &mut Vec<i32>);
    fn describe<W: Write>(&self, out: &mut W);
}

struct Push(i32);

impl Command for Push {
    fn execute(&mut self, v: &mut Vec<i32>) {
        v.push(self.0);
    }
    fn describe<W: Write>(&self, out: &mut W) {
        let _ = write!(out, "push {}", self.0);
    }
}

fn main() {
    let history: Vec<Box<dyn Command>> = vec![Box::new(Push(1))];
    println!("{}", history.len());
}
