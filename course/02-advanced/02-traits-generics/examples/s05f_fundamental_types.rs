// Lesson section 5: Blanket impls and coherence

use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Local(i32);

// Box is fundamental, so Box<Local> counts as local
impl Add for Box<Local> {
    type Output = Box<Local>;
    fn add(self, rhs: Box<Local>) -> Box<Local> {
        Box::new(Local(self.0 + rhs.0))
    }
}

// & is fundamental too
impl Add for &Local {
    type Output = Local;
    fn add(self, rhs: &Local) -> Local {
        Local(self.0 + rhs.0)
    }
}

fn main() {
    let b = Box::new(Local(1)) + Box::new(Local(2));
    let r = &Local(3) + &Local(4);
    println!("{:?} {:?}", b, r); // Local(3) Local(7)
}

// expect-stdout:
// Local(3) Local(7)
