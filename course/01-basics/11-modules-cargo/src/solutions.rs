//! Reference solutions for lesson 11, Modules, crates and Cargo.
//!
//! Same API as `src/exercises.rs`. Run the tests against these with
//! `cargo test -p basics-11-modules-cargo --features solutions`.

/// Exercise 1: a bank account whose balance only changes through methods.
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
        /// Opens an account with a balance of 0.
        pub fn open(owner: &str) -> Account {
            Account {
                owner: owner.to_string(),
                balance: 0,
            }
        }

        /// The owner's name.
        pub fn owner(&self) -> &str {
            &self.owner
        }

        /// The current balance.
        pub fn balance(&self) -> u64 {
            self.balance
        }

        /// Adds `amount` and returns the new balance.
        pub fn deposit(&mut self, amount: u64) -> Result<u64, BankError> {
            if amount == 0 {
                return Err(BankError::ZeroAmount);
            }
            self.balance += amount;
            Ok(self.balance)
        }

        /// Takes `amount` out and returns the new balance.
        pub fn withdraw(&mut self, amount: u64) -> Result<u64, BankError> {
            if amount == 0 {
                return Err(BankError::ZeroAmount);
            }
            if amount > self.balance {
                return Err(BankError::InsufficientFunds {
                    balance: self.balance,
                    requested: amount,
                });
            }
            self.balance -= amount;
            Ok(self.balance)
        }
    }
}

pub use bank::{Account, BankError};

/// Exercise 2: does `version` satisfy the Cargo requirement `req`?
pub fn satisfies(req: &str, version: &str) -> Option<bool> {
    let v = parse_version(version)?;
    let req = req.trim();
    let (op, rest) = match req.chars().next()? {
        c @ ('^' | '~' | '=') => (c, req[1..].trim_start()),
        _ => ('^', req),
    };
    let parts: Vec<u64> = rest
        .split('.')
        .map(|p| p.parse::<u64>().ok())
        .collect::<Option<_>>()?;
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    let major = parts[0];
    let minor = parts.get(1).copied();
    let patch = parts.get(2).copied();
    let low = (major, minor.unwrap_or(0), patch.unwrap_or(0));
    let next_major = (major.saturating_add(1), 0, 0);
    let high = match (op, minor, patch) {
        // =1.2.3 is the one exact form
        ('=', Some(_), Some(_)) => return Some(v == low),
        // ~1.2 and =1.2 (with or without a patch for ~): next minor
        ('~' | '=', Some(m), _) => (major, m.saturating_add(1), 0),
        // ~1, =1, ^1, ^0: next major
        (_, None, _) => next_major,
        // caret with a minor: the leftmost non-zero part may not change
        (_, Some(m), p) => {
            if major > 0 {
                next_major
            } else if m > 0 || p.is_none() {
                (0, m.saturating_add(1), 0)
            } else {
                (0, 0, p.unwrap_or(0).saturating_add(1))
            }
        }
    };
    Some(low <= v && v < high)
}

/// Parses `MAJOR.MINOR.PATCH` with exactly three numeric parts.
fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let mut it = s.trim().split('.').map(|p| p.parse::<u64>().ok());
    let v = (it.next()??, it.next()??, it.next()??);
    if it.next().is_some() {
        return None;
    }
    Some(v)
}

/// Exercise 3: resolve a module path, relative to the module `current`,
/// into an absolute path that starts with `crate`.
pub fn resolve(current: &str, path: &str) -> Option<String> {
    let mut out = split_absolute(current)?;
    let mut segments = path.split("::").peekable();
    // `super` may only appear at the start, or right after `self`
    let mut leading = true;
    match segments.peek().copied()? {
        "crate" => {
            out.truncate(1);
            segments.next();
            leading = false;
        }
        "self" => {
            segments.next();
        }
        _ => {}
    }
    for seg in segments {
        match seg {
            "super" if leading => {
                if out.len() == 1 {
                    return None; // above the crate root
                }
                out.pop();
            }
            "" | "crate" | "self" | "super" => return None,
            name => {
                leading = false;
                out.push(name);
            }
        }
    }
    Some(out.join("::"))
}

/// Splits an absolute path such as `crate::a::b` into its segments.
fn split_absolute(path: &str) -> Option<Vec<&str>> {
    let segments: Vec<&str> = path.split("::").collect();
    let names_ok = segments[1..]
        .iter()
        .all(|s| !s.is_empty() && !matches!(*s, "crate" | "self" | "super"));
    if segments[0] == "crate" && names_ok {
        Some(segments)
    } else {
        None
    }
}

/// Exercise 4: can code in module `from` see an item declared in module
/// `defined_in` with visibility `vis`?
pub fn is_visible(vis: &str, defined_in: &str, from: &str) -> Option<bool> {
    split_absolute(defined_in)?;
    split_absolute(from)?;
    let scope = match vis.trim() {
        "" | "pub(self)" => defined_in.to_string(),
        "pub" | "pub(crate)" => "crate".to_string(),
        "pub(super)" => resolve(defined_in, "super")?,
        other => {
            let path = other.strip_prefix("pub(in ")?.strip_suffix(')')?.trim();
            let first = path.split("::").next()?;
            if !matches!(first, "crate" | "self" | "super") {
                return None;
            }
            let scope = resolve(defined_in, path)?;
            // E0742: the scope must be the defining module or an ancestor of it
            if !is_within(defined_in, &scope) {
                return None;
            }
            scope
        }
    };
    Some(is_within(from, &scope))
}

/// True if module `path` is `scope` itself or a descendant of it.
fn is_within(path: &str, scope: &str) -> bool {
    path == scope
        || path
            .strip_prefix(scope)
            .is_some_and(|rest| rest.starts_with("::"))
}
