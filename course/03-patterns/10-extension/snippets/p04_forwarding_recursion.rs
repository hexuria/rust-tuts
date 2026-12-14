// Primer: Before the exercises
// expect-warning: function cannot return without recursing
trait Codec {
    fn name(&self) -> &'static str;
}

struct Upper;

impl Codec for Upper {
    fn name(&self) -> &'static str {
        "upper"
    }
}

impl<C: Codec + ?Sized> Codec for Box<C> {
    fn name(&self) -> &'static str {
        // `self` is `&Box<C>`, and `Box<C>: Codec` matches first:
        // this calls the very method it is in.
        self.name()
    }
}

fn main() {
    let boxed: Box<dyn Codec> = Box::new(Upper);
    let _ = boxed.name();
}
