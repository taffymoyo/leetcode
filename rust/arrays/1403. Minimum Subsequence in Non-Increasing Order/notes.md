# 1403. Minimum Subsequence in Non-Increasing Order (Rust)

## What I learned
- Function parameters can be declared mutable using `mut`, allowing direct modification.
- `.sort()` sorts a vector in ascending order.
- Slicing with `i..` selects elements from index `i` to the end.
- `.to_vec()` creates an owned vector from a slice.
- `.reverse()` reverses a collection in place, while `.rev()` reverses an iterator.
- The turbofish operator (`::<i32>`) explicitly specifies a generic type.
- `.iter().sum()` calculates the sum of an iterator's elements.

## Approach
1. Sort the input vector in ascending order.
2. Iterate backwards through the vector using `(0..nums.len()).rev()`.
3. At each index, calculate the sum of the suffix and the remaining prefix.
4. Check whether the suffix sum is greater than the prefix sum.
5. Once the condition is satisfied, copy the suffix into a new vector, reverse it and return it.
6. Return an empty vector if no valid subsequence is found.

## Complexity
- **Time:** \(O(n^2)\) — sorting takes \(O(n \log n)\), but repeatedly calculating the prefix and suffix sums takes \(O(n^2)\).  
- **Auxiliary Space:** \(O(n)\) — sorting and copying the resulting subsequence.
