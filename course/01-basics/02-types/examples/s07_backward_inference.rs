// Lesson section 7: Type inference, annotations and the turbofish

fn main() {
    let x = 5;               // {integer} for now...
    let y: u64 = x + 1;      // ...this line makes x a u64

    let mut v = Vec::new();  // Vec<?>
    v.push('a');           // now Vec<char>
    println!("{y} {v:?}");  // 6 ['a']
}

// expect-stdout:
// 6 ['a']
