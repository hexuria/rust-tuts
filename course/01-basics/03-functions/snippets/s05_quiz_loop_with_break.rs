// expect-error: E0308
// Lesson section 5: quiz. A loop with `break` has type (), not !.

fn g() -> ! {
    loop { break; }
}
