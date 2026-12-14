// Lesson section 01: Extension traits: methods on types you don't own

pub trait StrExt {
    fn shout(&self) -> String;
    fn word_count(&self) -> usize;
}

impl StrExt for str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
    fn word_count(&self) -> usize {
        self.split_whitespace().count()
    }
}

pub trait VecExt<T> {
    /// Pushes `x` unless an equal element is already present.
    fn push_unique(&mut self, x: T) -> bool;
}

impl<T: PartialEq> VecExt<T> for Vec<T> {
    fn push_unique(&mut self, x: T) -> bool {
        if self.contains(&x) {
            false
        } else {
            self.push(x);
            true
        }
    }
}

pub trait OptionExt<T> {
    fn ok_or_msg(self, msg: &str) -> Result<T, String>;
}

impl<T> OptionExt<T> for Option<T> {
    fn ok_or_msg(self, msg: &str) -> Result<T, String> {
        self.ok_or_else(|| msg.to_string())
    }
}

pub trait ResultExt<T> {
    /// Prints the error and turns it into None.
    fn log_err(self) -> Option<T>;
}

impl<T, E: std::fmt::Display> ResultExt<T> for Result<T, E> {
    fn log_err(self) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(e) => {
                println!("error: {e}");
                None
            }
        }
    }
}

fn main() {
    println!("{}", "hello".shout()); // HELLO!
    let owned = String::from("two words");
    println!("{}", owned.word_count()); // 2: String auto-derefs to str
    let mut tags = vec!["rust"];
    println!("{}", tags.push_unique("rust")); // false
    println!("{}", tags.push_unique("wasm")); // true
    println!("{:?}", None::<u8>.ok_or_msg("empty")); // Err("empty")
    let n = "12x".parse::<i32>().log_err(); // error: invalid digit found in string
    println!("{n:?}"); // None
}

// expect-stdout:
// HELLO!
// 2
// false
// true
// Err("empty")
// error: invalid digit found in string
// None
