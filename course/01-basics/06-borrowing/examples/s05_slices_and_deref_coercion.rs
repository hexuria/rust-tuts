// Lesson section 5: slices and deref coercion for arguments

fn count_a(s: &str) -> usize { s.chars().filter(|&c| c == 'a').count() }
fn sum(xs: &[i32]) -> i32 { xs.iter().sum() }

fn main() {
    let owned = String::from("banana");
    let boxed: Box<String> = Box::new(String::from("aardvark"));
    assert_eq!(count_a(&owned), 3);        // &String      -> &str        (deref coercion)
    assert_eq!(count_a("abracadabra"), 5); // a literal is already &'static str
    assert_eq!(count_a(&boxed), 3);        // &Box<String> -> &String -> &str (chained)
    assert_eq!(count_a(&owned[1..4]), 2);  // a sub-slice: "ana"

    let v = vec![1, 2, 3, 4];
    assert_eq!(sum(&v), 10);               // &Vec<i32>    -> &[i32]
    assert_eq!(sum(&[10, 20, 30]), 60);    // &[i32; 3]    -> &[i32]      (unsized coercion)
    assert_eq!(sum(&v[1..]), 9);
    println!("all assertions passed");
}

// expect-stdout:
// all assertions passed
