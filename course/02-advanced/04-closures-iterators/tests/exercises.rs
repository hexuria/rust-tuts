use advanced_04_closures_iterators::exercises::*;

mod ex1 {
    use super::*;

    fn is_odd(x: &i32) -> bool {
        x % 2 == 1
    }

    #[test]
    fn with_a_simple_closure() {
        let v = [3, 8, 12, 5, 20];
        assert_eq!(count_matches(&v, |&x| x > 6), 3);
    }

    #[test]
    fn with_a_mutating_closure() {
        let v = [3, 8, 12, 5, 20];
        let mut seen = Vec::new();
        assert_eq!(
            count_matches(&v, |&x| {
                seen.push(x);
                x % 2 == 0
            }),
            3
        );
        assert_eq!(seen, v); // called once per item, in order
    }

    #[test]
    fn with_a_plain_fn() {
        let v = [3, 8, 12, 5, 20];
        assert_eq!(count_matches(&v, is_odd), 2);
    }

    #[test]
    fn edge_cases() {
        let empty: [i32; 0] = [];
        assert_eq!(count_matches(&empty, |_| true), 0);
        let words = ["a", "bb", "ccc"];
        assert_eq!(count_matches(&words, |w| w.len() > 1), 2);
        assert_eq!(count_matches(&words, |_| false), 0);
    }
}

mod ex2 {
    use super::*;

    #[test]
    fn counts_up_from_start() {
        let mut a = make_counter(0);
        assert_eq!(a(), 0);
        assert_eq!(a(), 1);
        assert_eq!(a(), 2);
    }

    #[test]
    fn counters_do_not_share_state() {
        let mut a = make_counter(0);
        let mut b = make_counter(100);
        assert_eq!(a(), 0);
        assert_eq!(a(), 1);
        assert_eq!(b(), 100);
        assert_eq!(a(), 2);
        assert_eq!(b(), 101);
    }

    #[test]
    fn counted_uses_a_counter() {
        assert_eq!(counted(5, 3), [5, 6, 7]);
        assert_eq!(counted(0, 0), Vec::<u32>::new());
        assert_eq!(counted(41, 2), [41, 42]);
    }
}

mod ex3 {
    use super::*;

    #[test]
    fn first_ten() {
        let first: Vec<u64> = fib().take(10).collect();
        assert_eq!(first, [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }

    #[test]
    fn even_sum_below_four_million() {
        assert_eq!(even_fib_sum(4_000_000), 4_613_732);
        assert_eq!(even_fib_sum(10), 10); // 0 + 2 + 8
        assert_eq!(even_fib_sum(0), 0);
    }

    #[test]
    fn ends_instead_of_overflowing() {
        // Finite: it stops before u64 overflows.
        let all: Vec<u64> = fib().collect();
        assert!(all.len() > 90);
        assert!(all.windows(2).all(|w| w[0] <= w[1]));
        // the last value is the largest Fibonacci number that is followed by one that fits
        assert_eq!(*all.last().unwrap(), 4_660_046_610_375_530_309);
    }
}

mod ex4 {
    use super::*;

    #[test]
    fn every_third() {
        assert_eq!((0..10).every_nth(3).collect::<Vec<_>>(), [0, 3, 6, 9]);
    }

    #[test]
    fn works_on_any_iterator() {
        assert_eq!("abcdefg".chars().every_nth(2).collect::<String>(), "aceg");
        assert_eq!((5..8).every_nth(1).collect::<Vec<_>>(), [5, 6, 7]);
        assert!(std::iter::empty::<i32>().every_nth(4).next().is_none());
    }

    #[test]
    fn same_as_step_by() {
        for n in 1..6 {
            assert_eq!(
                (0..17).every_nth(n).collect::<Vec<_>>(),
                (0..17).step_by(n).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    #[should_panic(expected = "n must be at least 1")]
    fn zero_panics() {
        let _ = (0..3).every_nth(0);
    }
}
