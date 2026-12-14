// Lesson section 1: Type agreement. A diverging branch (type !) fits any type.

fn main() {
    let n = 5;
    let x: u32 = if n > 0 { n as u32 } else { panic!("negative") };  // ok: ! coerces to u32
    println!("{x}");
}

// expect-stdout:
// 5
