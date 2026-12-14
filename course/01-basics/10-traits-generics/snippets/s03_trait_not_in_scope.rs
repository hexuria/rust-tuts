// Lesson section 3: a trait method can only be called when the trait is in scope
// expect-error: E0599

mod news {
    pub trait Summary {
        fn summarize(&self) -> String;
    }

    pub struct Post {
        pub username: String,
    }

    impl Summary for Post {
        fn summarize(&self) -> String {
            format!("@{}", self.username)
        }
    }
}

// use news::Summary;   // the fix

fn main() {
    let p = news::Post { username: String::from("ferris") };
    println!("{}", p.summarize());   // error[E0599]: no method named `summarize` found for struct `Post`
}
