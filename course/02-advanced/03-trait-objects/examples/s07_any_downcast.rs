// Lesson section 7: Upcasting and downcasting

use std::any::{Any, TypeId};

fn describe(v: &dyn Any) -> String {
    if let Some(n) = v.downcast_ref::<i32>() {
        format!("i32 {n}")
    } else if let Some(s) = v.downcast_ref::<String>() {
        format!("String {s:?}")
    } else if v.is::<&str>() {
        "a &str".to_string()
    } else {
        "unknown".to_string()
    }
}

fn main() {
    assert_eq!(describe(&5i32), "i32 5");
    assert_eq!(describe(&String::from("x")), "String \"x\"");
    assert_eq!(describe(&"lit"), "a &str");
    assert_eq!(describe(&5u8), "unknown");

    // Box<dyn Any>::downcast moves the value out, or hands the box back on failure
    let b: Box<dyn Any> = Box::new(String::from("owned"));
    let b = match b.downcast::<i32>() {
        Ok(_) => unreachable!(),
        Err(original) => original,
    };
    let s: Box<String> = b.downcast::<String>().unwrap();
    assert_eq!(*s, "owned");

    assert_ne!(TypeId::of::<i32>(), TypeId::of::<u32>());
    println!("ok");
}

// expect-stdout:
// ok
