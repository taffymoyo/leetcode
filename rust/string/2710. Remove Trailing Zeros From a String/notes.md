# 2710. Remove Trailing Zeros From a String (Rust)

## What I learned
- `.clone()` creates an owned copy of a `String`.
- `.chars().rev()` iterates through characters in reverse order.
- `.to_digit(10)` converts a numeric character into an `Option<u32>`.
- `.unwrap()` extracts the value from an `Option`, panicking if it is `None`.
- Rust allows variable shadowing: declaring `let c` again creates a new binding with a potentially different type.
- `.pop()` removes the last character from a `String`.
- Variables do not need to be declared `mut` to be shadowed.

## Approach
1. Clone the input string into a mutable `result`.
2. Iterate through the original string backwards using `.chars().rev()`.
3. Convert each character into a digit using `.to_digit(10).unwrap()`.
4. If the digit is non-zero, return the current result.
5. Otherwise, remove the last character from `result` using `.pop()`.
6. Return the result once iteration finishes.

## Complexity
- **Time:** \(O(n)\) — iterate through the string once, with each `.pop()` taking constant time.  
- **Auxiliary Space:** \(O(n)\) — clone the original string.
