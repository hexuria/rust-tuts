// Exercise 2: Predict the drops. Write down the output before running it.

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}

fn eat(n: Noisy) { println!("eating {}", n.0); }

fn main() {
    let x = Noisy("x");
    let y = Noisy("y");
    eat(x);
    let _z = Noisy("z");
    let _ = y;
    println!("end");
}

// expect-stdout:
// eating x
// drop x
// end
// drop z
// drop y
