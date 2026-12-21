# Calculate Score

## What I learned
- `Counter()` counts the frequency of elements.
- `.items()` iterates over dictionary key-value pairs.
- `.index()` finds the position of an element in a string.
- `min()` limits a value to the smaller of two quantities.

## Approach
- Count character frequencies in `word`.
- Iterate through each character and its frequency.
- If the character exists in `chars`, find its corresponding limit.
- Add the smaller of its frequency and limit to the score.

## Complexity
- Time: O(n + u × m), where n is the length of `word`, u is the number of unique characters, and m is the length of `chars`.
- Space: O(u) for the counter.
