// Lesson section 3: Outlives bounds and implied bounds

#[derive(Debug)]
struct Ref<'a, T> {
    r: &'a T, // no `T: 'a` needed on the struct
}

fn wrap<'a, T>(r: &'a T) -> Ref<'a, T> {
    Ref { r } // and none here: implied by the argument type
}

fn main() {
    let x = vec![1, 2];
    let w = wrap(&x);
    println!("{:?}", w.r);
}

// expect-stdout:
// [1, 2]
