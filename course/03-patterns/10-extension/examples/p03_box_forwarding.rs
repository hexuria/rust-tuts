// Primer: Before the exercises
// expect-stdout:
// codec upper
// codec upper
// codec upper
trait Codec {
    fn name(&self) -> &'static str;
}

struct Upper;

impl Codec for Upper {
    fn name(&self) -> &'static str {
        "upper"
    }
}

// Inside this impl, `self` is `&Box<C>`. `*self` is the `Box<C>` and
// `**self` is the `C` inside it, so `(**self).name()` calls C's method.
impl<C: Codec + ?Sized> Codec for Box<C> {
    fn name(&self) -> &'static str {
        (**self).name()
    }
}

fn describe<C: Codec + ?Sized>(c: &C) -> String {
    format!("codec {}", c.name())
}

fn main() {
    let plain = Upper;
    let boxed: Box<dyn Codec> = Box::new(Upper);
    println!("{}", describe(&plain)); // codec upper
    println!("{}", describe(&boxed)); // codec upper (C = Box<dyn Codec>)
    println!("{}", describe(&*boxed)); // codec upper (C = dyn Codec)
}
