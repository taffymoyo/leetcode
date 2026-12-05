# 3038. Maximum Number of Operations With the Same Score I

## What I learned
- List slicing (`nums[start:end]`) extracts a section of a list.
- `range(start, end, step)` allows iteration with a custom increment.
- `sum()` calculates the total of elements in an iterable.
- Returning early avoids unnecessary iterations once a condition fails.

## Approach
- Initialise the score using the sum of the first two elements.
- Initialise the operation count to 1.
- Iterate through the remaining elements in pairs.
- Calculate the sum of each pair.
- If the new sum matches the original score, increment the count.
- Otherwise, return the current count immediately.
- Return the count if all pairs match.

## Complexity
- **Time:** \(O(n)\) — each pair is processed once.  
- **Space:** \(O(1)\) — only a fixed number of variables are used (the pair slice has a constant size of two).
