// Lesson section 7: Lazy and once-initialized cells

use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

static UNITS: LazyLock<HashMap<&'static str, u64>> = LazyLock::new(|| {
    println!("building UNITS");
    HashMap::from([("KiB", 1024), ("MiB", 1024 * 1024)])
});

static START_ARG: OnceLock<String> = OnceLock::new();

fn start_arg() -> &'static str {
    START_ARG.get_or_init(|| String::from("default"))
}

fn main() {
    println!("main started");
    println!("{}", UNITS["KiB"]);
    println!("{}", UNITS["MiB"]);
    println!("{}", start_arg());
    println!("set later: {:?}", START_ARG.set(String::from("too late")));
}

// expect-stdout:
// main started
// building UNITS
// 1024
// 1048576
// default
// set later: Err("too late")
