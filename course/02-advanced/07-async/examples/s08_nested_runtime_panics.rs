// Lesson section 8: Blocking and runtime hygiene
// Calling Runtime::block_on from inside an async context panics with
// "Cannot start a runtime from within a runtime".
// expect: panic

#[tokio::main]
async fn main() {
    let inner = tokio::runtime::Runtime::new().unwrap();
    inner.block_on(async { 1 });
}
