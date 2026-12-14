// Lesson section 3 quiz: which `name` does each path pick?

fn name() -> &'static str { "root" }

mod outer {
    pub fn name() -> &'static str { "outer" }

    pub mod inner {
        pub fn name() -> &'static str { "inner" }

        pub fn show() {
            println!("{} {} {} {}", name(), self::name(), super::name(), crate::name());
        }
    }
}

fn main() {
    outer::inner::show();
}

// expect-stdout:
// inner inner outer root
