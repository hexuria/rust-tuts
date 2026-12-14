// Overview lesson 4: RAII and guards

struct Noisy(&'static str);

impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    {
        let _c = Noisy("c");
        println!("inner scope ends");
    }
    println!("main ends");
}

// expect-stdout:
// inner scope ends
// drop c
// main ends
// drop b
// drop a
