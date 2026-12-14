// Lesson section 1: The idea: the state is the type

#![allow(dead_code)]

#[derive(Clone, Copy, Debug)]
struct Unused { id: u32 }

#[derive(Debug)]
struct Used { id: u32 }

impl Unused {
    fn redeem(self) -> Used { Used { id: self.id } }
}

fn main() {
    let t = Unused { id: 7 };
    let a = t.redeem();
    let b = t.redeem();
    println!("{a:?} {b:?}");
}

// expect-stdout:
// Used { id: 7 } Used { id: 7 }
