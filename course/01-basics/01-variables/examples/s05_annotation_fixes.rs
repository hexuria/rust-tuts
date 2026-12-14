// Lesson section 5: Type annotations and inference
// The three usual ways to give inference the type it needs.

fn main() {
    let guess: u32 = "42".parse().expect("number");   // fix 1: annotate the binding
    let g2 = "42".parse::<u32>().unwrap();          // fix 2: turbofish
    let total: i64 = [1, 2, 3].iter().sum();           // sum's output type comes from the annotation
    println!("{guess} {g2} {total}");                  // 42 42 6
}

// expect-stdout:
// 42 42 6
