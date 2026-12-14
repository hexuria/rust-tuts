// expect-error: E0733
// Lesson section 2: async fn as a state machine

async fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fib(n - 1).await + fib(n - 2).await
    }
}
