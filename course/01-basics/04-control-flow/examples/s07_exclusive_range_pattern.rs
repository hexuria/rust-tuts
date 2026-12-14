// Lesson section 7: exclusive range patterns (`a..b`) and same-name `|` bindings

fn bucket(n: u32) -> &'static str {
    match n {
        0..10 => "one digit",
        10..100 => "two digits",
        _ => "more",
    }
}

fn main() {
    println!("{} {} {}", bucket(9), bucket(10), bucket(100));
    let p = (0, 7);
    match p {
        (x, 0) | (0, x) => println!("one coordinate is zero, the other is {x}"),
        _ => println!("neither is zero"),
    }
}

// expect-stdout:
// one digit two digits more
// one coordinate is zero, the other is 7
