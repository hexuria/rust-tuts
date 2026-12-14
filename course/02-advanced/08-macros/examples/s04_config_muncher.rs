// Lesson section 4: Recursion and tt munchers

macro_rules! config {
    // Internal rules come first so that the catch-all entry rule cannot steal them.
    (@munch [$($acc:tt)*]) => { vec![$($acc)*] };
    (@munch [$($acc:tt)*] $k:ident = $v:literal $(, $($rest:tt)*)?) => {
        config!(@munch [$($acc)* (stringify!($k), $v.to_string()),] $($($rest)*)?)
    };
    (@munch [$($acc:tt)*] $k:ident = [$($item:literal),* $(,)?] $(, $($rest:tt)*)?) => {
        config!(@munch [$($acc)* (stringify!($k), [$($item.to_string()),*].join(",")),] $($($rest)*)?)
    };
    // Public entry point.
    ($($input:tt)*) => { config!(@munch [] $($input)*) };
}
fn main() {
    let c: Vec<(&str, String)> = config! {
        name = "server",
        port = 8080,
        tags = ["a", "b"],
        debug = true,
    };
    println!("{c:?}");
    assert_eq!(c[2], ("tags", "a,b".to_string()));
}

// expect-stdout:
// [("name", "server"), ("port", "8080"), ("tags", "a,b"), ("debug", "true")]
