# 3502. Minimum Cost to Reach Every Position

## What I learned
- `float('inf')` represents positive infinity and is useful for initializing minimum values.
- A running minimum tracks the smallest value encountered so far.

## Approach
- Initialize `lowest` to infinity.
- Iterate through the cost array.
- Update `lowest` whenever a smaller cost is found.
- Append the running minimum to the result.
- Return the result.

## Complexity
- Time: O(n)
- Space: O(n)
