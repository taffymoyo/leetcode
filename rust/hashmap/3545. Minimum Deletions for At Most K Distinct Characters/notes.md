# 3545. Minimum Deletions to Make String K-Special

## What I learned
- `.entry().or_insert(0)` gets or inserts a HashMap value.
- Dereferencing (`*`) allows modification through a mutable reference.
- `.into_values()` consumes a HashMap and extracts its values.
- `.sort_unstable()` sorts without preserving the relative order of equal elements.
- `.take(n)` limits an iterator to its first `n` elements.
- `.sum()` calculates the sum of iterator values.

## Approach
- Count each character's frequency using a HashMap.
- If there are at most `k` distinct characters, return 0.
- Extract and sort the frequencies in ascending order.
- Calculate how many distinct characters must be removed.
- Sum the smallest frequencies to get the minimum deletions.

## Complexity
- Time: O(n + d log d), where d is the number of distinct characters  
- Space: O(d)
