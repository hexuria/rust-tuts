// Lesson section 2 quiz: unwrap_or evaluates its argument, unwrap_or_else does not

fn expensive() -> u32 { println!("computing..."); 99 }

fn main() {
    let a = Some(1).unwrap_or(expensive());
    let b = Some(1).unwrap_or_else(expensive);
    println!("{a} {b}");
}

// expect-stdout:
// computing...
// 1 1
