// Lesson section 3: with an annotated type, `let q: &mut i32 = p;` reborrows
// (this is also version (B) of the section 3 quiz)

fn main() {
    let mut a = 1;
    let p = &mut a;
    let q: &mut i32 = p;     // annotated: reborrow, compiles
    *q += 1;
    *p += 1;
    println!("{a}");        // 3
}

// expect-stdout:
// 3
