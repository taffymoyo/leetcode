# 3090. Maximum Length Substring With Two Occurrences

## What I learned
- `Counter()` from `collections` counts the frequency of elements in an iterable.
- `.values()` returns the frequency values from a dictionary or Counter.
- Python supports `for...else`, where the `else` block executes only if the loop finishes without encountering `break`.
- `max()` can compare values to maintain a running maximum.

## Approach
- Initialise `maximum` to zero.
- Use nested loops to generate every possible non-empty substring.
- Create a `Counter` for each substring to count character frequencies.
- Iterate through the frequency values.
- If any frequency exceeds two, break out of the loop.
- If the loop completes without breaking, update the maximum substring length.
- Return the longest valid substring length.

## Complexity
- **Time:** \(O(n^3)\) — there are \(O(n^2)\) substrings, and counting each substring takes up to \(O(n)\).  
- **Space:** \(O(n)\) — the Counter stores character frequencies for the current substring.

trash solution 🥹
