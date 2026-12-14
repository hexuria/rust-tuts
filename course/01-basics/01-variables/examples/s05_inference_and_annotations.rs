// Lesson section 5: Type annotations and inference
// The README lines, then a check of the type inference picked for each binding.

fn type_of<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

fn main() {
    let n = 42;                    // i32: the fallback for an unconstrained integer literal
    let half = 0.5;                // f64: the fallback for float literals
    let big = 3_000_000_000u64;     // literal suffix instead of an annotation
    let f = 2.0_f32;               // suffixes may follow an underscore
    let v: Vec<i32> = Vec::new();  // annotation on the binding
    let w = Vec::<i32>::new();     // or a turbofish on the call

    for t in [type_of(&n), type_of(&half), type_of(&big), type_of(&f), type_of(&v), type_of(&w)] {
        println!("{t}");
    }
}

// expect-stdout:
// i32
// f64
// u64
// f32
// alloc::vec::Vec<i32>
// alloc::vec::Vec<i32>
