// Lesson section 06: Partially sealed traits and sealed methods

pub mod storage {
    mod private {
        pub struct Token;
    }

    pub trait Backend {
        fn name(&self) -> String;
        fn get(&self, key: &str) -> Option<String>;

        /// Sealed method: outside this module it can be neither called
        /// nor overridden, because `private::Token` cannot be named there.
        fn audit_line(&self, key: &str, _: private::Token) -> String {
            format!("[{}] get {key}", self.name())
        }
    }

    pub fn fetch<B: Backend + ?Sized>(b: &B, key: &str, log: &mut Vec<String>) -> Option<String> {
        log.push(b.audit_line(key, private::Token));
        b.get(key)
    }
}

use std::collections::HashMap;
use storage::Backend;

struct Memory(HashMap<String, String>);

impl Backend for Memory {
    fn name(&self) -> String {
        "memory".into()
    }
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
}

fn main() {
    let db = Memory(HashMap::from([("k".to_string(), "v".to_string())]));
    let mut log = Vec::new();
    println!("{:?}", storage::fetch(&db, "k", &mut log)); // Some("v")
    println!("{:?}", storage::fetch(&db, "nope", &mut log)); // None
    println!("{log:?}"); // ["[memory] get k", "[memory] get nope"]
}

// expect-stdout:
// Some("v")
// None
// ["[memory] get k", "[memory] get nope"]
