// Lesson section 7: Type inference, annotations and the turbofish

fn main() {
    // 1. Annotate the binding
    let n: i32 = "42".parse().unwrap();

    // 2. Turbofish: ::<T> on the method or function
    let n = "42".parse::<i32>().unwrap();
    let total = [1, 2, 3].iter().sum::<i32>();
    let v = (1..=4).collect::<Vec<_>>();     // _ = "infer this part": Vec<i32>

    // 3. Let a later use constrain it
    fn takes_u8(x: u8) {}
    let m = "7".parse().unwrap();
    takes_u8(m);                                // m: u8
    println!("{n} {total} {v:?} {m}");          // 42 6 [1, 2, 3, 4] 7
}

// expect-stdout:
// 42 6 [1, 2, 3, 4] 7
