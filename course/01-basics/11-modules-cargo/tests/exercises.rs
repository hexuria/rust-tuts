use basics_11_modules_cargo::exercises::*;

// Exercise 1
#[test]
fn ex1_open_and_read() {
    let a = Account::open("ada");
    assert_eq!(a.owner(), "ada");
    assert_eq!(a.balance(), 0);
}

#[test]
fn ex1_deposit_and_withdraw() {
    let mut a = Account::open("grace");
    assert_eq!(a.deposit(100), Ok(100));
    assert_eq!(a.deposit(50), Ok(150));
    assert_eq!(a.withdraw(30), Ok(120));
    assert_eq!(a.withdraw(120), Ok(0));
    assert_eq!(a.balance(), 0);
}

#[test]
fn ex1_errors_leave_balance_unchanged() {
    let mut a = Account::open("linus");
    assert_eq!(a.deposit(0), Err(BankError::ZeroAmount));
    assert_eq!(a.deposit(40), Ok(40));
    assert_eq!(a.withdraw(0), Err(BankError::ZeroAmount));
    assert_eq!(
        a.withdraw(41),
        Err(BankError::InsufficientFunds {
            balance: 40,
            requested: 41
        })
    );
    assert_eq!(a.balance(), 40);
}

// Exercise 2
#[test]
fn ex2_caret_default() {
    assert_eq!(satisfies("1.2.3", "1.2.3"), Some(true));
    assert_eq!(satisfies("1.2.3", "1.9.0"), Some(true));
    assert_eq!(satisfies("^1.2.3", "1.10.0"), Some(true));
    assert_eq!(satisfies("^1.2.3", "1.2.2"), Some(false));
    assert_eq!(satisfies("^1.2.3", "2.0.0"), Some(false));
    assert_eq!(satisfies("1.2", "1.2.0"), Some(true));
    assert_eq!(satisfies("1", "1.99.99"), Some(true));
    assert_eq!(satisfies("1", "0.9.0"), Some(false));
}

#[test]
fn ex2_caret_zero_major() {
    assert_eq!(satisfies("^0.2.3", "0.2.9"), Some(true));
    assert_eq!(satisfies("^0.2.3", "0.3.0"), Some(false));
    assert_eq!(satisfies("0.2", "0.2.0"), Some(true));
    assert_eq!(satisfies("0.2", "0.3.0"), Some(false));
    assert_eq!(satisfies("^0.0.3", "0.0.3"), Some(true));
    assert_eq!(satisfies("^0.0.3", "0.0.4"), Some(false));
    assert_eq!(satisfies("^0.0", "0.0.7"), Some(true));
    assert_eq!(satisfies("^0.0", "0.1.0"), Some(false));
    assert_eq!(satisfies("^0", "0.9.9"), Some(true));
    assert_eq!(satisfies("^0", "1.0.0"), Some(false));
}

#[test]
fn ex2_tilde() {
    assert_eq!(satisfies("~1.2.3", "1.2.9"), Some(true));
    assert_eq!(satisfies("~1.2.3", "1.3.0"), Some(false));
    assert_eq!(satisfies("~1.2.3", "1.2.2"), Some(false));
    assert_eq!(satisfies("~1.2", "1.2.0"), Some(true));
    assert_eq!(satisfies("~1.2", "1.3.0"), Some(false));
    assert_eq!(satisfies("~1", "1.9.0"), Some(true));
    assert_eq!(satisfies("~1", "2.0.0"), Some(false));
    assert_eq!(satisfies("~0.2.3", "0.2.4"), Some(true));
}

#[test]
fn ex2_exact() {
    assert_eq!(satisfies("=1.0.0", "1.0.0"), Some(true));
    assert_eq!(satisfies("=1.0.0", "1.0.1"), Some(false));
    assert_eq!(satisfies("=1.2", "1.2.5"), Some(true));
    assert_eq!(satisfies("=1.2", "1.3.0"), Some(false));
    assert_eq!(satisfies("=1", "1.4.0"), Some(true));
    assert_eq!(satisfies("=1", "2.0.0"), Some(false));
}

#[test]
fn ex2_malformed() {
    for (req, ver) in [
        ("", "1.0.0"),
        ("^", "1.0.0"),
        ("1.2.3.4", "1.0.0"),
        ("1.x", "1.0.0"),
        ("^1..2", "1.0.0"),
        (">=1.0", "1.0.0"),
        ("1.0.0", "1.0"),
        ("1.0.0", "1.0.0.0"),
        ("1.0.0", "v1.0.0"),
        ("1.0.0", ""),
    ] {
        assert_eq!(satisfies(req, ver), None, "{req:?} {ver:?}");
    }
}

// Exercise 3
#[test]
fn ex3_absolute_and_self() {
    assert_eq!(
        resolve("crate::shop::cart", "crate::util"),
        Some("crate::util".to_string())
    );
    assert_eq!(resolve("crate::a", "crate"), Some("crate".to_string()));
    assert_eq!(
        resolve("crate::shop", "self::cart"),
        Some("crate::shop::cart".to_string())
    );
    assert_eq!(resolve("crate::a", "self"), Some("crate::a".to_string()));
    assert_eq!(resolve("crate", "x::y"), Some("crate::x::y".to_string()));
    assert_eq!(
        resolve("crate::a", "b::c"),
        Some("crate::a::b::c".to_string())
    );
}

#[test]
fn ex3_super() {
    assert_eq!(
        resolve("crate::shop::cart", "super::pricing"),
        Some("crate::shop::pricing".to_string())
    );
    assert_eq!(
        resolve("crate::a::b::c", "super::super::x"),
        Some("crate::a::x".to_string())
    );
    assert_eq!(
        resolve("crate::a::b", "self::super::z"),
        Some("crate::a::z".to_string())
    );
    assert_eq!(resolve("crate::a", "super"), Some("crate".to_string()));
}

#[test]
fn ex3_invalid() {
    for (cur, path) in [
        ("crate", "super"),
        ("crate::a", "super::super"),
        ("crate::a", "x::super"),
        ("crate::a", "x::crate"),
        ("crate::a", "x::self"),
        ("crate::a", "self::self"),
        ("crate::a", "crate::super::x"),
        ("crate::a", ""),
        ("crate::a", "x::::y"),
        ("a::b", "x"),
        ("crate::", "x"),
        ("crate::super", "x"),
    ] {
        assert_eq!(resolve(cur, path), None, "{cur:?} {path:?}");
    }
}

// Exercise 4
#[test]
fn ex4_private_and_pub_self() {
    for vis in ["", "pub(self)"] {
        assert_eq!(is_visible(vis, "crate::a", "crate::a"), Some(true));
        assert_eq!(is_visible(vis, "crate::a", "crate::a::b::c"), Some(true));
        assert_eq!(is_visible(vis, "crate::a", "crate"), Some(false));
        assert_eq!(is_visible(vis, "crate::a", "crate::b"), Some(false));
    }
    // a module whose name starts with the same letters is not inside
    assert_eq!(is_visible("", "crate::a", "crate::ab"), Some(false));
}

#[test]
fn ex4_super_crate_pub() {
    assert_eq!(
        is_visible("pub(super)", "crate::a::b", "crate::a"),
        Some(true)
    );
    assert_eq!(
        is_visible("pub(super)", "crate::a::b", "crate::a::c"),
        Some(true)
    );
    assert_eq!(
        is_visible("pub(super)", "crate::a::b", "crate"),
        Some(false)
    );
    assert_eq!(is_visible("pub(super)", "crate::a", "crate::z"), Some(true));
    assert_eq!(
        is_visible("pub(crate)", "crate::a::b", "crate::z"),
        Some(true)
    );
    assert_eq!(is_visible("pub", "crate::a::b", "crate"), Some(true));
}

#[test]
fn ex4_pub_in() {
    assert_eq!(
        is_visible("pub(in crate::a)", "crate::a::b::c", "crate::a::x"),
        Some(true)
    );
    assert_eq!(
        is_visible("pub(in crate::a)", "crate::a::b::c", "crate::x"),
        Some(false)
    );
    assert_eq!(
        is_visible("pub(in super::super)", "crate::a::b::c", "crate::a::y"),
        Some(true)
    );
    assert_eq!(
        is_visible("pub(in self)", "crate::a", "crate::b"),
        Some(false)
    );
    assert_eq!(
        is_visible("pub(in crate)", "crate::a", "crate::b"),
        Some(true)
    );
}

#[test]
fn ex4_rejected() {
    for (vis, def, from) in [
        ("pub(super)", "crate", "crate"),
        ("pub(in crate::x)", "crate::a::b", "crate::x"), // E0742: not an ancestor
        ("pub(in crate::a::b::c)", "crate::a::b", "crate"), // a descendant, not an ancestor
        ("pub(in a)", "crate::a::b", "crate"),           // must start with crate/self/super
        ("pub(in super::super)", "crate::a", "crate"),   // above the root
        ("public", "crate::a", "crate"),
        ("pub(crate", "crate::a", "crate"),
        ("", "a", "crate"),
        ("", "crate::a", "b"),
    ] {
        assert_eq!(is_visible(vis, def, from), None, "{vis:?} {def:?} {from:?}");
    }
}
