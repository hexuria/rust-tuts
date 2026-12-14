// Lesson section 5: Subscription handles: unsubscribe on drop
// Quiz: let _ = drops the token at once.

struct Subscription(&'static str);

impl Drop for Subscription {
    fn drop(&mut self) {
        println!("unsubscribe {}", self.0);
    }
}

fn main() {
    let _ = Subscription("a");
    let _b = Subscription("b");
    println!("publishing");
}

// expect-stdout:
// unsubscribe a
// publishing
// unsubscribe b
