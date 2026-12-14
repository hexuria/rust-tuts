// Lesson section 3: Fn, FnMut and FnOnce

fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}
fn call_mut<F: FnMut()>(mut f: F) {
    f();
    f();
}
fn call_fn<F: Fn() -> usize>(f: F) -> usize {
    f() + f()
}

fn main() {
    let s = String::from("abc");
    // an Fn closure satisfies all three bounds
    assert_eq!(call_fn(|| s.len()), 6);
    call_mut(|| { let _ = s.len(); });
    assert_eq!(call_once(|| s.clone()), "abc");

    // a closure that moves out of its captures is only FnOnce
    let owned = String::from("xyz");
    assert_eq!(call_once(move || owned), "xyz");

    // lend a FnMut closure to reuse it: &mut F is FnMut too
    let mut count = 0;
    let mut bump = || count += 1;
    call_mut(&mut bump);
    call_mut(&mut bump);
    assert_eq!(count, 4);
}
