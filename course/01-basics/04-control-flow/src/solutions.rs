//! Reference solutions for the "Control flow, properly" lesson.

/// Exercise 1: the whole `if` chain is the tail expression.
pub fn sign(n: i32) -> i32 {
    if n > 0 {
        1
    } else if n < 0 {
        -1
    } else {
        0
    }
}

/// Exercise 1: guards do not count for exhaustiveness, so `_` is still needed.
pub fn sign_match(n: i32) -> i32 {
    match n {
        0 => 0,
        x if x > 0 => 1,
        _ => -1,
    }
}

/// Exercise 2: inside a `for` loop, the `else` of a `let`-`else` diverges with `continue`.
pub fn parse_scores(lines: &[&str]) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for line in lines {
        let Some((name, score)) = line.split_once(':') else {
            continue;
        };
        let Ok(score) = score.trim().parse::<u32>() else {
            continue;
        };
        out.push((name.trim().to_string(), score));
    }
    out
}

/// Exercise 3: the function body is a labelled block that evaluates to the answer.
#[allow(clippy::needless_range_loop)] // the exercise is about nested index loops
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    'search: {
        for i in 0..nums.len() {
            for j in (i + 1)..nums.len() {
                if nums[i] + nums[j] == target {
                    break 'search Some((i, j));
                }
            }
        }
        None
    }
}

/// Exercise 4: a stack of open brackets.
pub fn balanced(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let Some(open) = stack.pop() else {
                    return false; // closer with nothing open
                };
                let ok = matches!((open, c), ('(', ')') | ('[', ']') | ('{', '}'));
                if !ok {
                    return false; // wrong kind of closer
                }
            }
            _ => {} // ignore everything else
        }
    }
    stack.is_empty() // leftover openers mean unbalanced
}
