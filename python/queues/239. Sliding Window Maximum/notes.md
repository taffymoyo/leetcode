# 239. Sliding Window Maximum

## What I learned
- A `deque` (double-ended queue) allows efficient insertion and removal from both ends.
- A monotonic deque maintains elements in decreasing order.
- Storing indices instead of values allows us to identify elements that have left the sliding window.
- Each element is added and removed at most once.

## Approach
- Initialise an empty deque to store indices.
- Process the first `k` elements, removing indices from the back while their corresponding values are smaller than or equal to the incoming value.
- Append each new index to the deque.
- The front of the deque always represents the maximum element.
- For each subsequent element:
  - Remove the front index if it has fallen outside the window.
  - Remove smaller elements from the back.
  - Append the incoming element's index.
  - Append the value at the front of the deque to the result.

## Complexity
- Time: O(n) — each index is added and removed at most once.
- Space: O(k) — the deque stores at most k indices, excluding the result array.
