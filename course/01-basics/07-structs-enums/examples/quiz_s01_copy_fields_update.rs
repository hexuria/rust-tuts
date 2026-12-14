// Lesson section 1 quiz: struct update with only Copy fields leaves the base usable

#[derive(Debug, Clone, Copy)]
struct P3 { x: i32, y: i32, z: i32 }

fn main() {
    let p1 = P3 { x: 1, y: 2, z: 3 };
    let p2 = P3 { z: 9, ..p1 };
    println!("{:?} {:?}", p1, p2);
}

// expect-stdout:
// P3 { x: 1, y: 2, z: 3 } P3 { x: 1, y: 2, z: 9 }
