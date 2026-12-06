# 3174. Clear Digits

## What I learned
- `as_bytes()` converts a string into a byte slice (`&[u8]`), allowing iteration over its bytes.
- Rust strings use UTF-8 encoding, so direct integer indexing is not supported.
- `is_ascii_digit()` checks whether a byte represents an ASCII digit.
- `String::pop()` removes and returns the last character.
- `c as char` converts a byte into a character.

## Approach
- Iterate through the byte slice of the input string.
- If the current byte is a digit, remove the last character from the result using `pop()`.
- Otherwise, convert the byte into a character and append it to the result.
- Return the resulting string.

## Complexity
- Time: O(n)
- Space: O(n)
