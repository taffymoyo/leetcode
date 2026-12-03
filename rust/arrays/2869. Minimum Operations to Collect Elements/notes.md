# 2869. Minimum Operations to Collect Elements (Rust)

## What I learned
- `HashSet` stores unique elements and automatically handles duplicates.
- `.insert()` adds an element to a set.
- `.contains()` checks whether an element exists.
- `.iter().rev()` iterates through a collection in reverse.
- `.enumerate()` provides an index alongside each element.
- `for (i, &ele)` uses destructuring to unpack a tuple and dereference a reference.
- Applying `.enumerate()` after `.rev()` means the index starts at zero while iterating backwards.

## Approach
1. Initialise an empty `HashSet` to track collected elements.
2. Iterate through `nums` backwards using `.iter().rev().enumerate()`.
3. If an element is less than or equal to `k`, insert it into the set.
4. Check whether the set contains `k` distinct elements.
5. If it does, return `i + 1`, representing the number of operations required.
6. Otherwise, continue iterating.

## Complexity
- **Time:** \(O(n)\) — iterate through the array once, with expected \(O(1)\) HashSet operations.  
- **Auxiliary Space:** \(O(k)\) — store up to `k` unique elements.
