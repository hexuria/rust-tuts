// Lesson section 4: Closures as strategies

struct Retry<B: Fn(u32) -> u64> {
    max_attempts: u32,
    backoff: B, // attempt number -> wait in ms
}

impl<B: Fn(u32) -> u64> Retry<B> {
    fn new(max_attempts: u32, backoff: B) -> Self { Retry { max_attempts, backoff } }

    // Returns the result and the waits it would have slept.
    fn run<T, E>(&self, mut op: impl FnMut(u32) -> Result<T, E>) -> (Result<T, E>, Vec<u64>) {
        let mut waits = Vec::new();
        let mut attempt = 0;
        loop {
            match op(attempt) {
                Ok(v) => return (Ok(v), waits),
                Err(e) if attempt + 1 >= self.max_attempts => return (Err(e), waits),
                Err(_) => {
                    waits.push((self.backoff)(attempt));
                    attempt += 1;
                }
            }
        }
    }
}

// A strategy factory: captures its configuration, returns an unnameable closure.
fn exponential(base_ms: u64, cap_ms: u64) -> impl Fn(u32) -> u64 {
    move |n| (base_ms << n).min(cap_ms)
}

fn main() {
    let fixed = Retry::new(4, |_| 250);
    let expo = Retry::new(5, exponential(100, 1000));
    let flaky = |n: u32| if n < 3 { Err("busy") } else { Ok(n) };
    println!("{:?}", fixed.run(flaky));
    println!("{:?}", expo.run(|_| Err::<(), _>("down")));
}

// expect-stdout:
// (Ok(3), [250, 250, 250])
// (Err("down"), [100, 200, 400, 800])
