//! Exercises for lesson 11, Modules, crates and Cargo.
//!
//! Replace each `todo!()` and run `cargo test -p basics-11-modules-cargo`.
//! The reference solutions are in `src/solutions.rs`.

/// Exercise 1 (warm-up): a bank account whose balance only changes through methods.
///
/// The module layout is given: `bank` is private, and the two types are
/// re-exported below, so users write `exercises::Account`. The fields of
/// `Account` are private. Write the method bodies.
mod bank {
    /// Why a deposit or withdrawal was refused.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum BankError {
        /// Deposits and withdrawals of 0 are refused.
        ZeroAmount,
        /// The account holds less than was requested.
        InsufficientFunds { balance: u64, requested: u64 },
    }

    /// A bank account. Both fields are private.
    ///
    /// ```compile_fail
    /// let mut a = basics_11_modules_cargo::exercises::Account::open("ada");
    /// a.balance = 1_000_000; // error[E0616]: field `balance` of struct `Account` is private
    /// ```
    #[derive(Debug)]
    pub struct Account {
        owner: String,
        balance: u64,
    }

    impl Account {
        /// Opens an account for `owner` with a balance of 0.
        pub fn open(owner: &str) -> Account {
            let _ = owner;
            todo!("exercise 1")
        }

        /// The owner's name.
        pub fn owner(&self) -> &str {
            let _ = &self.owner;
            todo!("exercise 1")
        }

        /// The current balance.
        pub fn balance(&self) -> u64 {
            let _ = self.balance;
            todo!("exercise 1")
        }

        /// Adds `amount` and returns the new balance.
        /// A deposit of 0 returns `Err(BankError::ZeroAmount)`.
        pub fn deposit(&mut self, amount: u64) -> Result<u64, BankError> {
            let _ = amount;
            todo!("exercise 1")
        }

        /// Takes `amount` out and returns the new balance.
        /// A withdrawal of 0 returns `Err(BankError::ZeroAmount)`; more than the
        /// balance returns `Err(BankError::InsufficientFunds { balance, requested })`
        /// and leaves the balance unchanged.
        pub fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
            let _ = amount;
            todo!("exercise 1")
        }
    }
}

pub use bank::{Account, BankError};

/// Exercise 2 (easy-medium): does `version` satisfy the Cargo requirement `req`?
///
/// `version` is `MAJOR.MINOR.PATCH` (three numbers, nothing else).
/// `req` is an optional operator (`^`, `~` or `=`; none means `^`) followed by
/// one to three numbers: `"1.2.3"`, `"^0.2"`, `"~1"`, `"=1.0.0"`.
/// Follow Cargo's rules:
///
/// - `^1.2.3` is `>=1.2.3, <2.0.0`; `^0.2.3` is `>=0.2.3, <0.3.0`;
///   `^0.0.3` is `>=0.0.3, <0.0.4`; `^1.2` is `>=1.2.0, <2.0.0`;
///   `^0.0` is `>=0.0.0, <0.1.0`; `^0` is `>=0.0.0, <1.0.0`.
/// - `~1.2.3` is `>=1.2.3, <1.3.0`; `~1.2` is `>=1.2.0, <1.3.0`; `~1` is `>=1.0.0, <2.0.0`.
/// - `=1.2.3` is exactly `1.2.3`; `=1.2` is `>=1.2.0, <1.3.0`; `=1` is `>=1.0.0, <2.0.0`.
///
/// Return `None` if either string is malformed.
pub fn satisfies(req: &str, version: &str) -> Option<bool> {
    let _ = (req, version);
    todo!("exercise 2")
}

/// Exercise 3 (medium): resolve a module path into an absolute one.
///
/// `current` is the absolute path of the module the path is written in, such
/// as `"crate::shop::cart"`. Return the absolute path that `path` names:
///
/// - `"crate::x"` is absolute: `"crate::x"`.
/// - `"self::x"` and plain `"x"` start at `current`: `"crate::shop::cart::x"`.
/// - each leading `"super"` (also allowed right after `self`) goes up one
///   module: `"super::pricing"` gives `"crate::shop::pricing"`.
///
/// Return `None` when `super` would go above `crate`, when `crate` or `self`
/// is not the first segment, when `super` follows a name, when a segment is
/// empty, or when `current` is not an absolute path made of names.
pub fn resolve(current: &str, path: &str) -> Option<String> {
    let _ = (current, path);
    todo!("exercise 3")
}

/// Exercise 4 (hard): can code in module `from` see an item that is declared
/// in module `defined_in` with visibility `vis`?
///
/// `vis` is one of `""` (private), `"pub(self)"`, `"pub(super)"`,
/// `"pub(crate)"`, `"pub"` or `"pub(in PATH)"`, where `PATH` starts with
/// `crate`, `self` or `super`. Each visibility names a scope module (for a
/// private item, `defined_in` itself); the item is visible from that module
/// and every module inside it. Ignore whether the modules on the way are
/// public: only the item's own visibility counts.
///
/// Return `None` for what rustc rejects: `pub(super)` at the crate root
/// (E0433), a `pub(in PATH)` whose scope is not `defined_in` or one of its
/// ancestors (E0742), an unknown `vis`, or module paths that are not absolute.
/// You may call `resolve` from exercise 3.
pub fn is_visible(vis: &str, defined_in: &str, from: &str) -> Option<bool> {
    let _ = (vis, defined_in, from);
    todo!("exercise 4")
}
