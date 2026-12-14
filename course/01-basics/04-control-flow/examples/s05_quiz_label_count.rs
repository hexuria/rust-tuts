// Lesson section 5: quiz. What is `count` at the end?

fn main() {
    let mut count = 0;
    'outer: for i in 0..3 {
        for j in 0..3 {
            if j == 2 { continue 'outer; }
            if i == 2 { break 'outer; }
            count += 1;
        }
    }
    println!("{count}");
}

// expect-stdout:
// 4
