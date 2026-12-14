// Lesson section 8: Function pointers vs closures

fn double(x: i32) -> i32 { x * 2 }
fn negate(x: i32) -> i32 { -x }

// Generic bounds accept everything: fn items, fn pointers, closures.
fn apply_gen<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }

fn main() {
    // A homogeneous table needs one type: fn pointers.
    let ops: [fn(i32) -> i32; 3] = [double, negate, |x| x + 100]; // closure captures nothing
    for op in ops { print!("{} ", op(5)); }                       // 10 -5 105
    println!();

    println!("{}", std::mem::size_of_val(&double));  // 0: a function item is zero-sized
    let p: fn(i32) -> i32 = double;
    println!("{}", std::mem::size_of_val(&p) == std::mem::size_of::<usize>()); // true: a real pointer

    let k = 3;
    println!("{}", apply_gen(|x| x * k, 2));  // 6  (capturing closure: fine)
    println!("{}", apply_gen(double, 2));     // 4

    // Paths to functions/methods can be passed directly:
    let words: Vec<String> = ["a", "bc"].iter().map(|s| s.to_uppercase()).collect();
    let lens: Vec<usize> = words.iter().map(String::len).collect();
    println!("{words:?} {lens:?}");           // ["A", "BC"] [1, 2]
}

// expect-stdout:
// 10 -5 105
// 0
// true
// 6
// 4
// ["A", "BC"] [1, 2]
