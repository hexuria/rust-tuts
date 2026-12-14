// Lesson section 1: Box: an owning pointer with one special power

fn main() {
    let mut v: Vec<i32> = Vec::with_capacity(10);
    v.extend([1, 2, 3]);
    println!("vec: len {} cap {}", v.len(), v.capacity());

    let b: Box<[i32]> = v.into_boxed_slice(); // shrinks to fit: no spare capacity
    println!("boxed: len {}", b.len());

    let back: Vec<i32> = b.into_vec();
    println!("back: len {} cap {}", back.len(), back.capacity());

    let name: Box<str> = String::from("ferris").into_boxed_str();
    println!("{name}");
}

// expect-stdout:
// vec: len 3 cap 10
// boxed: len 3
// back: len 3 cap 3
// ferris
