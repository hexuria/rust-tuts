// Overview lesson 4: RAII and guards (quiz)

struct Noisy(&'static str);

impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    let _ = Noisy("a");
    let _b = Noisy("b");
    println!("end");
}

// expect-stdout:
// drop a
// end
// drop b
