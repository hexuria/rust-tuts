// Overview section 5: Ownership

fn main() {
    let a = 5;
    let b = a;              // i32 is Copy: both usable

    let s1 = String::from("hi");
    let s2 = s1;            // moved: s1 is no longer valid
    let s3 = s2.clone();    // explicit deep copy: both valid

    fn take(s: String) { println!("{s}"); } // s dropped here
    take(s3);
    // println!("{s3}");  // error[E0382]: borrow of moved value
}

// expect-stdout:
// hi
