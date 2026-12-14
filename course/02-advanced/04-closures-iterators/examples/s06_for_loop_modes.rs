// Lesson section 6: The Iterator trait and laziness

fn main() {
    let v = vec![String::from("a"), String::from("b")];

    for s in &v {          // IntoIterator for &Vec<T>: yields &String
        let _: &String = s;
    }
    let mut w = v.clone();
    for s in &mut w {      // IntoIterator for &mut Vec<T>: yields &mut String
        s.push('!');
    }
    assert_eq!(w, ["a!", "b!"]);
    for s in v {           // IntoIterator for Vec<T>: yields String, consumes v
        let _: String = s;
    }

    // roughly what `for x in &data { sum += x }` expands to
    let data = vec![1, 2, 3];
    let mut iter = IntoIterator::into_iter(&data);
    let mut sum = 0;
    while let Some(x) = iter.next() {
        sum += x;
    }
    assert_eq!(sum, 6);

    // arrays iterate by value on edition 2021 and later
    let arr = [String::from("x"), String::from("y")];
    let owned: Vec<String> = arr.into_iter().collect();
    assert_eq!(owned, ["x", "y"]);
}
