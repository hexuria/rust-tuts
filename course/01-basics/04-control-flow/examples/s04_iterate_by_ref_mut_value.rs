// Lesson section 4: Iterating arrays and vectors: by value, &, &mut

fn main() {
    let names = vec![String::from("ana"), String::from("bo")];
    for n in &names { print!("{} ", n.len()); }     // n: &String
    println!("{}", names.len());                   // 3 2 2: still usable

    let mut nums = vec![1, 2, 3];
    for x in &mut nums { *x *= 10; }               // x: &mut i32, deref to write
    for x in nums.iter_mut() { *x += 1; }          // same thing, spelled out
    println!("{nums:?}");                          // [11, 21, 31]

    for s in names { let owned: String = s; println!("{owned}"); } // consumes names
}

// expect-stdout:
// 3 2 2
// [11, 21, 31]
// ana
// bo
