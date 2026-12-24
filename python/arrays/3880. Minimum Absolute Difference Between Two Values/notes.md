# Minimum Absolute Difference Between 1 and 2

## What I learned
- `enumerate()` provides both the index and value while iterating.
- Remembering the most recent index of each value avoids nested loops.
- Only the closest previous opposite value needs to be checked.
- `min()` maintains the smallest distance found so far.

## Approach
1. Initialise `one_index` and `two_index` to `-1`.
2. Traverse the array using `enumerate()`.
3. When encountering `1`, update `one_index` and compare it with `two_index` if available.
4. When encountering `2`, update `two_index` and compare it with `one_index` if available.
5. Return the minimum distance, or `-1` if no valid pair exists.

## Complexity
- **Time:** O(n) — one traversal  
- **Space:** O(1) — only a fixed number of variables
