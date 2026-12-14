// Lesson section 4: Rc and Weak: shared ownership by counting

use std::rc::Rc;

fn main() {
    // try_unwrap succeeds only for the last strong reference
    let a = Rc::new(String::from("only"));
    let b = Rc::clone(&a);
    let a = match Rc::try_unwrap(a) {
        Ok(s) => panic!("unexpected: {s}"),
        Err(rc) => rc, // handed back unchanged
    };
    drop(b);
    let s: String = Rc::try_unwrap(a).unwrap();
    println!("unwrapped: {s}");

    // into_inner: like try_unwrap(..).ok(); for Arc it also avoids a race
    let c = Rc::new(7);
    println!("into_inner: {:?}", Rc::into_inner(c));

    // make_mut: clone-on-write
    let mut x = Rc::new(vec![1, 2, 3]);
    let y = Rc::clone(&x);
    Rc::make_mut(&mut x).push(4); // shared: clones the Vec first
    println!("x = {:?}, y = {:?}", x, y);
    println!("ptr_eq after cow: {}", Rc::ptr_eq(&x, &y));
    Rc::make_mut(&mut x).push(5); // unique now: mutates in place, no clone
    println!("x = {:?}, strong = {}", x, Rc::strong_count(&x));

    // get_mut: Some only when unique (no other Rc or Weak)
    let mut z = Rc::new(1);
    *Rc::get_mut(&mut z).unwrap() += 1;
    let z2 = Rc::clone(&z);
    println!("get_mut while shared: {:?}", Rc::get_mut(&mut z));
    println!("z = {z}, z2 = {z2}");
}

// expect-stdout:
// unwrapped: only
// into_inner: Some(7)
// x = [1, 2, 3, 4], y = [1, 2, 3]
// ptr_eq after cow: false
// x = [1, 2, 3, 4, 5], strong = 1
// get_mut while shared: None
// z = 2, z2 = 2
