# 3210. Find the Encrypted String

## What I learned
- `enumerate()` provides both the index and character when iterating over a string.
- Modulo (`%`) allows indices to wrap around when they exceed the string length.
- Python evaluates `%` and `-` from left to right when they have equal precedence.
- Negative indexing allows accessing characters from the end of a string (`-1` is the last character).
- `"".join()` combines a list of characters into a string.

## Approach
- Iterate through the input string using `enumerate()`.
- Calculate the new character's index using `(i + k) % len(s)`.
- Append the character at that index to the result list.
- Join the list into a string and return it.

## Complexity
- Time: O(n)
- Space: O(n)
