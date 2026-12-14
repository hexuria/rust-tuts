// Lesson section 4: Temporaries, guards and the 2024 edition

struct N(&'static str);
impl Drop for N { fn drop(&mut self) { println!("drop {}", self.0); } }

fn f() -> usize {
    let _local = N("local");
    N("temp").0.len()
}

fn main() {
    println!("{}", f());
}

// expect-stdout:
// drop temp
// drop local
// 4
