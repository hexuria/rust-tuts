// Lesson section 6: pitfall. On a Vec<Option<T>>, `pop()` returns Option<Option<T>>,
// so a `None` element does not stop `while let Some(x) = v.pop()`.

fn main() {
    let mut v = vec![Some(1), None, Some(3)];
    while let Some(x) = v.pop() {
        print!("{x:?} ");
    }
    println!();
}

// expect-stdout:
// Some(3) None Some(1)
