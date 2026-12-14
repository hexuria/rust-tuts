// Overview lesson 10: Extension and sealed traits (exercise solution)

trait IterStats: Iterator<Item = i32> + Sized {
    fn sum_squares(self) -> i32 {
        self.map(|x| x * x).sum()
    }
    fn min_max(self) -> Option<(i32, i32)> {
        self.fold(None, |acc, x| match acc {
            None => Some((x, x)),
            Some((lo, hi)) => Some((lo.min(x), hi.max(x))),
        })
    }
}

impl<I: Iterator<Item = i32>> IterStats for I {}

fn main() {
    assert_eq!([1, 2, 3].into_iter().sum_squares(), 14);
    assert_eq!((1..=4).sum_squares(), 30);
    assert_eq!([5, -2, 9].into_iter().filter(|x| *x != 9).min_max(), Some((-2, 5)));
    assert_eq!(std::iter::empty::<i32>().min_max(), None);
    println!("ok");
}

// expect-stdout:
// ok
