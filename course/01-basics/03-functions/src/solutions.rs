//! Reference solutions for the "Functions and expressions" lesson.

/// Exercise 1: the larger of two is bound with `let`, the final `if` is the tail.
pub fn max3(a: i32, b: i32, c: i32) -> i32 {
    let ab = if a > b { a } else { b };
    if ab > c { ab } else { c } // no semicolon: this is the return value
}

/// Exercise 2: each `else` block has type `!`, because `return None` diverges.
// The exercise asks for let-else; Clippy would suggest `?` (see the bonus).
#[allow(clippy::question_mark)]
pub fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let Some((l, r)) = s.split_once(',') else {
        return None;
    };
    let Ok(a) = l.trim().parse::<i32>() else {
        return None;
    };
    let Ok(b) = r.trim().parse::<i32>() else {
        return None;
    };
    Some((a, b))
}

/// Exercise 2, bonus: `?` on an `Option` returns `None` early.
pub fn parse_pair_q(s: &str) -> Option<(i32, i32)> {
    let (l, r) = s.split_once(',')?;
    Some((l.trim().parse().ok()?, r.trim().parse().ok()?))
}

/// Exercise 3: `move` puts `n` inside the closure; mutating it makes the closure `FnMut`.
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || {
        n += 1; // mutates the closure's own copy of n
        n
    }
}

/// Exercise 4: the returned closure owns `f` and `g` (`move`).
pub fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    move |x| g(f(x))
}
