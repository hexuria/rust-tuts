// Lesson section 4: 'static: the bound versus the reference (quiz)

fn needs_static<T: 'static + std::fmt::Debug>(t: T) -> String {
    format!("{t:?}")
}

fn main() {
    let s = String::from("owned");
    let out = needs_static(s);
    let v = vec![1, 2, 3];
    drop(v); // Vec<i32>: 'static, yet it dies right here
    println!("{out}");
}

// expect-stdout:
// "owned"
