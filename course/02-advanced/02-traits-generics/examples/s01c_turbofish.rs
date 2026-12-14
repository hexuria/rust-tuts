// Lesson section 1: Generics and monomorphization

fn main() {
    let n = "42".parse::<u64>().unwrap();
    let w = Vec::<u8>::with_capacity(4);
    let total = [1, 2, 3].iter().sum::<i32>();
    println!("{n} {} {total}", w.capacity() >= 4); // 42 true 6
}

// expect-stdout:
// 42 true 6
