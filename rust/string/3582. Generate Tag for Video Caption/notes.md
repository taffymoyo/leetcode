# 3834. Generate Tag for Video Caption

## What I learned
- `String::from()` initialises an owned string.
- `.push()` appends a character to a string.
- `to_ascii_lowercase()` and `to_ascii_uppercase()` change ASCII character casing.
- Boolean flags can track state across iterations.
- `.len()` returns the string's byte length.

## Approach
- Initialise the result with `#`.
- Use flags to track whether the first word has started and whether a new word has begun.
- Iterate through the caption:
  - Ignore spaces while marking the next word.
  - Lowercase the first word.
  - Capitalise the first letter of subsequent words.
  - Lowercase all remaining letters.
- Stop when the result reaches 100 characters.

## Complexity
- Time: O(n)  
- Space: O(n)
