# 4030. Check ASCII Palindromic

## What I learned
- `String::bytes()` iterates over the UTF-8 bytes of a string.
- `format!("{b:08b}")` converts a byte into an 8-bit binary representation.
- `collect()` can collect iterator items into a collection, but collecting `String` values directly into a `String` is not supported.
- `DoubleEndedIterator` allows iteration from both ends using `next()` and `next_back()`.
- `chars()` returns an iterator over characters.

## Approach
- Convert each byte of the input string into an 8-bit binary string.
- Collect the formatted binary strings into a `Vec<String>` and join them into one string.
- Create a mutable character iterator.
- Compare characters from both ends using `next()` and `next_back()`.
- Return `false` if any pair differs; otherwise return `true`.

## Complexity
- Time: O(n), where n is the input string length.
- Space: O(n) for the binary string and temporary collection.
