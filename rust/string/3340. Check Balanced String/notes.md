# 3340. Check Balanced String

## What I learned
- `String::bytes()` returns an iterator over the string's UTF-8 bytes as `u8` values.
- `b'0'` is a byte literal representing the ASCII value 48.
- Subtracting `b'0'` from a digit byte converts it into its numeric value.
- `% 2` can determine whether an index is even or odd.
- `as i32` converts a `u8` into an `i32`.

## Approach
- Convert each byte into its corresponding numeric digit and collect the values into a `Vec<u8>`.
- Initialise two accumulators, `even` and `odd`.
- Iterate through the vector using its indices.
- Add each digit to `even` if its index is even, otherwise add it to `odd`.
- Return whether both sums are equal.

## Complexity
- Time: O(n) — each digit is processed once.  
- Space: O(n) — the `bytes` vector stores every digit.
