# 3330. Find the Original Typed String I

## What I learned
- `chars()` iterates through a string character by character.
- Comparing each character with the previous character allows us to detect consecutive duplicates.
- A long-pressed character adds one possible original string for each extra consecutive occurrence.

## Approach
- Initialise `res` to `1`, representing the possibility that the original string is identical to the typed string.
- Track the previous character using `curr`.
- Iterate through each character:
  - If it differs from `curr`, update `curr`.
  - If it matches `curr`, increment `res`.
- Return the total count.

## Complexity
- Time: O(n) — each character is visited once.
- Space: O(1) — only a fixed number of variables are used.
