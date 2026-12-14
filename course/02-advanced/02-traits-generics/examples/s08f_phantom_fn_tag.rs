// Lesson section 8: Const generics, GATs, marker traits and PhantomData

fn main() {
    use std::marker::PhantomData;
    use std::rc::Rc;

    fn assert_send<T: Send>() {}

    struct Tag<T> {
        _t: PhantomData<fn() -> T>,
    }

    assert_send::<Tag<Rc<i32>>>(); // compiles: fn() -> T is Send for any T
}
