// Lesson section 6: When the state is only known at runtime
// expect-error: E0308

use std::marker::PhantomData;

struct Draft;
struct Published;
struct Post<S> { body: String, _s: PhantomData<S> }

fn main() {
    let a: Post<Draft> = Post { body: "a".into(), _s: PhantomData };
    let b: Post<Published> = Post { body: "b".into(), _s: PhantomData };
    let posts = vec![a, b];
    println!("{}", posts.len());
}
