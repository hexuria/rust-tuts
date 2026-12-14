// Overview section 3: Functions and expressions

fn add(a: i32, b: i32) -> i32 {
    a + b              // returned
}

fn main() {
    let sum = add(2, 3);
    let y = {
        let t = 3;
        t * t          // the block's value: 9
    };
    println!("{sum} {y}"); // 5 9
}

// expect-stdout:
// 5 9
