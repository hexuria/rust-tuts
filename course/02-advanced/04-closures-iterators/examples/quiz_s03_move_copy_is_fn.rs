// Lesson section 3: Fn, FnMut and FnOnce

// Each helper accepts only closures that implement that trait.
fn needs_fn<F: Fn() -> i32>(f: &F) -> i32 { f() }
fn needs_fn_mut<F: FnMut() -> i32>(f: &mut F) -> i32 { f() }
fn needs_fn_once<F: FnOnce() -> i32>(f: F) -> i32 { f() }

fn main() {
    let x = 5;
    let mut get = move || x;
    // `get` passes all three bounds, so it implements all three traits
    println!("{} {} {}", needs_fn(&get), needs_fn_mut(&mut get), needs_fn_once(get));
}

// expect-stdout:
// 5 5 5
