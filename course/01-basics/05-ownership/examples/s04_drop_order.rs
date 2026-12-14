// Lesson section 4: Drop and scope-based cleanup (RAII)

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
#[allow(dead_code)] // the fields are only here to be dropped
struct Pair { first: Noisy, second: Noisy }

fn main() {
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        {
            let _c = Noisy("c");
            println!("inner scope ends");
        }                               // drop c
        let _ = Noisy("temp");          // drop temp, immediately
        let d = Noisy("d");
        drop(d);                        // drop d, now (moved into std::mem::drop)
        println!("outer scope ends");
    }                                   // drop b, then drop a (reverse order)
    {
        let _pair = Pair { first: Noisy("first"), second: Noisy("second") };
        let _v = vec![Noisy("v0"), Noisy("v1")];
        println!("--");
    }   // _v first (declared last): v0, v1; then _pair's fields: first, second
}

// expect-stdout:
// inner scope ends
// drop c
// drop temp
// drop d
// outer scope ends
// drop b
// drop a
// --
// drop v0
// drop v1
// drop first
// drop second
