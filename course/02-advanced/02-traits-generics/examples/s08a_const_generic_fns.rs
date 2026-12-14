// Lesson section 8: Const generics, GATs, marker traits and PhantomData

fn sum<const N: usize>(a: [i32; N]) -> i32 {
    a.iter().sum()
}

fn first_n<T: Copy + Default, const N: usize>(xs: &[T]) -> [T; N] {
    let mut out = [T::default(); N];
    for (o, x) in out.iter_mut().zip(xs) {
        *o = *x;
    }
    out
}

fn main() {
    println!("{} {}", sum([1, 2, 3]), sum([0; 0])); // 6 0
    let a: [u8; 2] = first_n(&[7, 8, 9]);
    println!("{:?}", a); // [7, 8]
}

// expect-stdout:
// 6 0
// [7, 8]
