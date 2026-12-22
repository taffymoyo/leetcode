# 2900. Longest Unequal Adjacent Groups Subsequence I

## What I learned
- `enumerate()` provides both the index and value when iterating.
- A greedy approach can build a valid subsequence by selecting elements whenever they satisfy the condition.
- Removing elements from a sequence does not change the relative order of the remaining elements.

## Approach
- Iterate through `groups` using `enumerate()`.
- Always append the first word.
- Append subsequent words only when their group differs from the previous group's value.
- Return the resulting subsequence.

## Complexity
- Time: O(n)  
- Space: O(n)
