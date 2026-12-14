// Primer: Before the exercises

fn main() {
    let v = vec![4, 9, 1, 9];
    let a = &v[1];
    let b = &v[3];
    println!("{}", a == b);                 // true: == compares the values
    println!("{}", a > &1);                 // true: so do < and >
    println!("{}", std::ptr::eq(a, b));     // false: two different addresses
    println!("{}", std::ptr::eq(a, &v[1])); // true: the same element
    println!("{}", v == [4, 9, 1, 9]);      // true: a Vec compares with an array
}

// expect-stdout:
// true
// true
// false
// true
// true
