# 2506. Count Pairs Of Similar Strings

## What I learned
- `set()` removes duplicate characters from a string.
- Sets can be compared directly using `==`.
- Set equality checks whether two sets contain exactly the same elements, regardless of order.
- Nested loops with `j = i + 1` avoid comparing an element with itself or counting pairs twice.

## Approach
- Initialise a counter to zero.
- Use nested loops to generate every unique pair of words.
- Convert each word into a set of unique characters.
- If the two sets are equal, increment the counter.
- Return the total number of similar pairs.

## Complexity
- **Time:** \(O(n^2 \cdot k)\) — compare every pair of words, with each set conversion and comparison taking up to \(O(k)\), where \(k\) is the maximum word length.
- **Space:** \(O(k)\) — temporary sets store the unique characters of each word.
