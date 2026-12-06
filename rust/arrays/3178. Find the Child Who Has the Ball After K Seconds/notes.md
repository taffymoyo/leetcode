# 3178. Find the Child Who Has the Ball After K Seconds

## What I learned
- A Boolean variable can track the current direction of movement.
- `reverse` can switch between `True` and `False` whenever an endpoint is reached.
- The index can represent the current position without needing an actual array.

## Approach
- Start at index `0`, initially moving forwards.
- While there are seconds remaining:
  - If moving forwards, increment the index.
  - If moving backwards, decrement the index.
  - When reaching either endpoint, reverse the direction.
- Decrease `k` after every movement.
- Return the final index.

## Complexity
- Time: O(n + k) for the submitted implementation, including array construction.
- Space: O(n) for the unnecessary array.

With the array removed:
- Time: O(k)  
- Space: O(1)
