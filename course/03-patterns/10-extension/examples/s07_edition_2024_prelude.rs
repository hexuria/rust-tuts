// Lesson section 07: Preludes: the std prelude and edition preludes

fn answer() -> impl Future<Output = u32> {
    async { 42 }
}

fn main() {
    let small = u8::try_from(200u32).unwrap(); // TryFrom, 2021+
    let r: Result<u8, _> = 300u32.try_into(); // TryInto, 2021+
    let v = Vec::<char>::from_iter("abc".chars()); // FromIterator, 2021+
    let _fut = answer().into_future(); // IntoFuture, 2024
    println!("{small} {} {v:?}", r.is_err()); // 200 true ['a', 'b', 'c']
}

// expect-stdout:
// 200 true ['a', 'b', 'c']
