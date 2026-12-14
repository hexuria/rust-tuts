// Lesson section 6: Send, 'static and tokio::spawn
// Not a block from the lesson text: join! may borrow locals, because the
// joined futures cannot outlive the statement that awaits them.

async fn count(names: &[String], prefix: &str) -> usize {
    tokio::task::yield_now().await;
    names.iter().filter(|n| n.starts_with(prefix)).count()
}

#[tokio::main]
async fn main() {
    let names = vec![String::from("ann"), String::from("bob"), String::from("abe")];
    let (a, b) = tokio::join!(count(&names, "a"), count(&names, "b"));
    println!("{a} {b}");
}

// expect-stdout:
// 2 1
