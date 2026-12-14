// Lesson section 3: Fn, FnMut and FnOnce

fn with_default<T, F: FnOnce() -> T>(opt: Option<T>, make: F) -> T {
    match opt {
        Some(v) => v,
        None => make(), // called at most once
    }
}

fn retain_where<T, P: FnMut(&T) -> bool>(v: &mut Vec<T>, mut keep: P) {
    let mut i = 0;
    while i < v.len() {
        if keep(&v[i]) { i += 1; } else { v.remove(i); }
    }
}

fn main() {
    let fallback = String::from("default");
    assert_eq!(with_default(None, move || fallback), "default");

    let mut seen = 0;
    let mut v = vec![1, 2, 3, 4, 5];
    retain_where(&mut v, |x| { seen += 1; x % 2 == 1 });
    assert_eq!(v, [1, 3, 5]);
    assert_eq!(seen, 5);
}
