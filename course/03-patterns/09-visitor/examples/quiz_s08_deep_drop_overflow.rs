// Lesson section 08: Choosing, non_exhaustive, and deep trees (quiz: dropping a deep tree)
//
// `quiz_program` is the quiz code unchanged. A stack overflow aborts the whole process,
// so `main` runs the quiz in a child process (this same executable, started again with
// QUIZ_CHILD=1) and reports what happened to it. Run the quiz alone with:
//   QUIZ_CHILD=1 cargo run -p patterns-09-visitor --example quiz_s08_deep_drop_overflow

#![allow(dead_code)]
enum Expr { Num(f64), Neg(Box<Expr>) }

fn quiz_program() {
    let mut e = Expr::Num(1.0);
    for _ in 0..1_000_000 {
        e = Expr::Neg(Box::new(e));
    }
    println!("built");
}

fn main() {
    if std::env::var_os("QUIZ_CHILD").is_some() {
        quiz_program();
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .env("QUIZ_CHILD", "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    print!("child stdout: {}", String::from_utf8_lossy(&out.stdout));
    println!("child exited successfully: {}", out.status.success());
    println!("stderr has 'has overflowed its stack': {}", stderr.contains("has overflowed its stack"));
    println!("stderr has 'fatal runtime error: stack overflow, aborting': {}",
        stderr.contains("fatal runtime error: stack overflow, aborting"));
    println!("stderr has 'panicked': {}", stderr.contains("panicked"));
}

// expect-stdout:
// child stdout: built
// child exited successfully: false
// stderr has 'has overflowed its stack': true
// stderr has 'fatal runtime error: stack overflow, aborting': true
// stderr has 'panicked': false
