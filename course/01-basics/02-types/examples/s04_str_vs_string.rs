// Lesson section 4: bool, char, and a first look at &str vs String

fn main() {
    let lit: &str = "héllo";
    println!("{}", lit.len());            // 6: bytes, because é is 2 bytes
    println!("{}", lit.chars().count());  // 5: chars
    // lit[0]                 // E0277: the type `str` cannot be indexed by `{integer}`
    // &lit[0..2]             // panics: end byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)

    let mut owned: String = lit.to_string();  // or String::from(lit)
    owned.push_str("!");
    let view: &str = &owned;                 // deref coercion; or owned.as_str()
    println!("{view}");                       // héllo!
    let joined = owned + " world";            // String + &str works (consumes owned)
    // let bad = " world" + joined;           // E0369: cannot add `String` to `&str`
    println!("{joined}");                     // héllo! world
}

// expect-stdout:
// 6
// 5
// héllo!
// héllo! world
