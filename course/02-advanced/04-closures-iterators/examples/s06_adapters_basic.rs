// Lesson section 6: The Iterator trait and laziness

fn main() {
    let v = [1, 2, 3, 4, 5, 6];

    // windows and chunks are slice methods, not iterator adapters
    let diffs: Vec<i32> = v.windows(2).map(|p| p[1] - p[0]).collect();
    assert_eq!(diffs, [1, 1, 1, 1, 1]);
    let c: Vec<&[i32]> = v.chunks(4).collect();
    assert_eq!(c, [&[1, 2, 3, 4][..], &[5, 6][..]]);

    // zip stops at the shorter side; enumerate counts from 0
    let z: Vec<(char, i32)> = "abc".chars().zip(v).collect();
    assert_eq!(z, [('a', 1), ('b', 2), ('c', 3)]);
    let e: Vec<(usize, char)> = "hey".chars().enumerate().collect();
    assert_eq!(e, [(0, 'h'), (1, 'e'), (2, 'y')]);

    // chain, then rev (needs DoubleEndedIterator)
    let cr: Vec<i32> = (1..3).chain(7..9).rev().collect();
    assert_eq!(cr, [8, 7, 2, 1]);

    // step_by always yields the first element
    let sb: Vec<i32> = (0..10).step_by(4).collect();
    assert_eq!(sb, [0, 4, 8]);
}
