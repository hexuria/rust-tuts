use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

// Exercise 1: temperatures

mod ex1 {
    use patterns_01_newtype::exercises::temperature::{Celsius, Fahrenheit, is_freezing};

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn celsius_to_fahrenheit() {
        assert_eq!(Fahrenheit::from(Celsius(100.0)), Fahrenheit(212.0));
        assert_eq!(Fahrenheit::from(Celsius(0.0)), Fahrenheit(32.0));
        assert_eq!(Fahrenheit::from(Celsius(-40.0)), Fahrenheit(-40.0));
        let f: Fahrenheit = Celsius(37.0).into();
        assert!(close(f.0, 98.6));
    }

    #[test]
    fn fahrenheit_to_celsius() {
        assert_eq!(Celsius::from(Fahrenheit(212.0)), Celsius(100.0));
        assert_eq!(Celsius::from(Fahrenheit(32.0)), Celsius(0.0));
        assert_eq!(Celsius::from(Fahrenheit(-40.0)), Celsius(-40.0));
    }

    #[test]
    fn round_trip() {
        for c in [-273.15, -12.5, 0.0, 21.5, 1000.0] {
            let back = Celsius::from(Fahrenheit::from(Celsius(c)));
            assert!(close(back.0, c), "{c} came back as {}", back.0);
        }
    }

    #[test]
    fn freezing() {
        assert!(is_freezing(Fahrenheit(14.0).into()));
        assert!(is_freezing(Fahrenheit(32.0).into())); // exactly 0 °C
        assert!(is_freezing(Celsius(0.0)));
        assert!(is_freezing(Celsius(-0.1)));
        assert!(!is_freezing(Celsius(3.5)));
        assert!(!is_freezing(Fahrenheit(33.0).into()));
    }
}

// Exercise 2: Slug

mod ex2 {
    use super::*;
    use patterns_01_newtype::exercises::slug::{Slug, SlugError};

    #[test]
    fn valid_slugs_round_trip() {
        for s in ["a", "newtype-deep-dive", "rust-2024", "0", "a-b-c"] {
            let slug: Slug = s.parse().unwrap();
            assert_eq!(slug.to_string(), s);
            assert_eq!(slug.as_ref(), s);
        }
        let forty = "a".repeat(40);
        assert!(forty.parse::<Slug>().is_ok());
    }

    #[test]
    fn length_errors() {
        assert_eq!("".parse::<Slug>(), Err(SlugError::Length));
        assert_eq!("a".repeat(41).parse::<Slug>(), Err(SlugError::Length));
    }

    #[test]
    fn bad_characters() {
        assert_eq!(Slug::try_from("Hello"), Err(SlugError::BadChar('H')));
        assert_eq!(Slug::try_from("a_b"), Err(SlugError::BadChar('_')));
        assert_eq!(Slug::try_from("a b"), Err(SlugError::BadChar(' ')));
        assert_eq!(Slug::try_from("café"), Err(SlugError::BadChar('é')));
        // The first bad character is reported.
        assert_eq!(Slug::try_from("aXbY"), Err(SlugError::BadChar('X')));
    }

    #[test]
    fn dash_rules() {
        assert_eq!(Slug::try_from("a--b"), Err(SlugError::Dashes));
        assert_eq!(Slug::try_from("-a"), Err(SlugError::Dashes));
        assert_eq!(Slug::try_from("a-"), Err(SlugError::Dashes));
        assert_eq!(Slug::try_from("-"), Err(SlugError::Dashes));
    }

    #[test]
    fn check_order_length_then_chars_then_dashes() {
        // Too long and with bad characters: length wins.
        assert_eq!(
            Slug::try_from("A".repeat(41).as_str()),
            Err(SlugError::Length)
        );
        // Bad character and bad dashes: the character wins.
        assert_eq!(Slug::try_from("-A-"), Err(SlugError::BadChar('A')));
    }

    #[test]
    fn map_lookup_by_str() {
        let post: Slug = "newtype-deep-dive".parse().unwrap();
        let mut views: HashMap<Slug, u32> = HashMap::new();
        views.insert(post.clone(), 41);
        *views.get_mut("newtype-deep-dive").unwrap() += 1;
        assert_eq!(views.get("newtype-deep-dive"), Some(&42));
        assert_eq!(views.get("other"), None);
        assert_eq!(post.as_ref().len(), 17);

        let mut set: HashSet<Slug> = HashSet::new();
        set.insert("a-b".parse().unwrap());
        assert!(set.contains("a-b"));
    }
}

// Exercise 3: phantom IDs and Store

mod ex3 {
    use super::*;
    use patterns_01_newtype::exercises::store::{Id, Store};

    // Holds an Rc, implements nothing: not Send, not Hash, not Ord, not Clone.
    struct Book {
        title: Rc<str>,
    }

    struct Author;

    fn assert_send_sync<S: Send + Sync>() {}
    fn assert_copy<C: Copy>() {}

    #[test]
    fn id_capabilities_do_not_depend_on_t() {
        assert_send_sync::<Id<Book>>();
        assert_copy::<Id<Book>>();

        let mut books = Store::new();
        let id = books.insert(Book {
            title: "SICP".into(),
        });
        // Usable as a key in both kinds of map.
        let mut index: BTreeMap<Id<Book>, &str> = BTreeMap::new();
        index.insert(id, "first");
        let mut seen: HashSet<Id<Book>> = HashSet::new();
        seen.insert(id);
        assert!(seen.contains(&id) && index[&id] == "first");
        // Send: the ID can cross a thread boundary even though Book cannot.
        let raw = std::thread::spawn(move || id.get()).join().unwrap();
        assert_eq!(raw, 1);
    }

    #[test]
    fn insert_get_remove() {
        let mut books = Store::new();
        let a = books.insert(Book {
            title: "SICP".into(),
        });
        let b = books.insert(Book {
            title: "TAPL".into(),
        });
        let c = books.insert(Book {
            title: "PFDS".into(),
        });
        assert_eq!((a.get(), b.get(), c.get()), (1, 2, 3));

        let copy = b; // Copy: `b` stays usable
        assert_eq!(books.get(b).map(|bk| &*bk.title), Some("TAPL"));
        assert_eq!(
            books.remove(copy).map(|bk| bk.title.to_string()),
            Some("TAPL".to_string())
        );
        assert!(books.get(b).is_none());
        assert!(books.remove(b).is_none());

        let ids: Vec<u64> = books.ids().into_iter().map(Id::get).collect();
        assert_eq!(ids, vec![a.get(), c.get()]);
    }

    #[test]
    fn ids_are_not_reused_and_come_back_sorted() {
        let mut s: Store<&str> = Store::default();
        assert!(s.ids().is_empty());
        let x = s.insert("x");
        let y = s.insert("y");
        s.remove(x);
        let z = s.insert("z");
        assert_eq!(z.get(), 3);
        assert!(s.ids() == vec![y, z]);
    }

    #[test]
    fn eq_ord_hash_use_the_raw_value() {
        let mut s: Store<Author> = Store::new();
        let a = s.insert(Author);
        let b = s.insert(Author);
        assert!(a < b);
        assert_eq!(a.cmp(&b), std::cmp::Ordering::Less);
        #[allow(clippy::clone_on_copy)]
        let a2 = a.clone();
        assert!(a == a2);
        assert!(a != b);
        assert!(std::cmp::max(a, b) == b);

        let set: HashSet<Id<Author>> = [a, b, a].into_iter().collect();
        assert_eq!(set.len(), 2);
    }
}

// Exercise 4: NonEmptyVec

mod ex4 {
    use patterns_01_newtype::exercises::non_empty::NonEmptyVec;

    #[test]
    fn push_first_last_max_len() {
        let mut v = NonEmptyVec::new(3);
        assert_eq!((*v.first(), *v.last(), *v.max(), v.len()), (3, 3, 3, 1));
        v.push(9);
        v.push(4);
        assert_eq!((*v.first(), *v.last(), *v.max(), v.len()), (3, 4, 9, 3));
    }

    #[test]
    fn pop_never_removes_the_last_element() {
        let mut v = NonEmptyVec::new(3);
        v.push(9);
        v.push(4);
        assert_eq!(v.pop(), Some(4));
        assert_eq!(v.pop(), Some(9));
        assert_eq!(v.pop(), None);
        assert_eq!(v.pop(), None);
        assert_eq!(v.as_slice(), &[3]);
        assert_eq!(v.len(), 1);
    }

    #[test]
    fn try_from_vec() {
        let empty: Vec<i32> = Vec::new();
        assert_eq!(NonEmptyVec::try_from(empty), Err(vec![]));
        let w = NonEmptyVec::try_from(vec![1, 2, 3]).unwrap();
        assert_eq!(w.as_slice(), &[1, 2, 3]);
        assert_eq!(w.into_vec(), vec![1, 2, 3]);
    }

    #[test]
    fn iteration() {
        let w = NonEmptyVec::try_from(vec![1, 2, 3]).unwrap();
        let mut sum = 0;
        for x in &w {
            sum += x;
        }
        assert_eq!(sum, 6);
        assert_eq!(w.iter().rev().copied().collect::<Vec<_>>(), vec![3, 2, 1]);
        assert_eq!(
            w.clone().into_iter().map(|x| x * 10).collect::<Vec<_>>(),
            vec![10, 20, 30]
        );
        let mut seen = Vec::new();
        for x in w {
            seen.push(x);
        }
        assert_eq!(seen, vec![1, 2, 3]);
    }

    #[test]
    fn works_for_non_copy_types() {
        let mut v = NonEmptyVec::new(String::from("b"));
        v.push("c".into());
        v.push("a".into());
        assert_eq!(v.max(), "c");
        assert_eq!(v.first(), "b");
        assert_eq!(v.last(), "a");
    }
}
