// Lesson section 1: What a newtype is, and what it costs

#![allow(dead_code)]
use std::marker::PhantomData;
use std::mem::size_of;

struct UserId(u64);
struct Tagged<T>(u64, PhantomData<T>);

fn main() {
    println!(
        "{} {} {}",
        size_of::<UserId>(),
        size_of::<Tagged<String>>(),
        size_of::<Option<UserId>>()
    );
}

// expect-stdout:
// 8 8 16
