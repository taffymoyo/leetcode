# 3487. Maximum Unique Subarray Sum After Deletion

## What I learned
- `HashSet` stores unique values and prevents duplicates.
- `contains(&num)` checks whether a value is already in the set.
- `insert(num)` adds a value to the set.
- `iter().max()` returns an `Option<&i32>`, so `unwrap()` retrieves the maximum value when the vector is non-empty.

## Approach
- Initialise a result sum and an empty `HashSet`.
- Iterate through the numbers:
  - If a number is positive and has not been seen before, add it to the sum and insert it into the set.
  - Ignore duplicates and non-positive numbers.
- If the sum is zero, return the maximum element.
- Otherwise, return the sum.

## Complexity
- Time: O(n) — each number is processed once on average.  
- Space: O(n) — the HashSet stores distinct positive values.
