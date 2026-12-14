// Overview lesson 3: Typestate (quiz)
// expect-error: E0599

use std::marker::PhantomData;

struct Draft;
struct Published;
struct Post<S>(String, PhantomData<S>);
impl Post<Published> { fn body(&self) -> &str { &self.0 } }

fn main() {
    let draft: Post<Draft> = Post(String::new(), PhantomData);
    println!("{}", draft.body());
}
