// expect-warning: unused implementer of `Future` that must be used
// Lesson section 1: The Future trait and laziness
// Forgetting `.await` is a warning, not an error.

async fn greet() {
    println!("in greet");
}

pub async fn caller() {
    greet(); // forgot .await
    println!("caller done");
}
