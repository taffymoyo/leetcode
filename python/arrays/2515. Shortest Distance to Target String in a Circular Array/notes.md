# 2515. Shortest Distance to Target String in a Circular Array

## What I learned
- Modulo (`%`) allows circular indexing through a list.
- `(i - 1) % n` moves backwards while wrapping around.
- `(i + 1) % n` moves forwards while wrapping around.
- Tracking the original index allows detection of a complete circular traversal.

## Approach
- Initialise the left and right search distances.
- Search left from `startIndex`, using modulo to wrap around.
- If the search returns to the starting index without finding the target, return `-1`.
- Otherwise, record the left distance.
- Reset the index and search right until the target is found.
- Return the minimum of the two distances.

## Complexity
- **Time:** \(O(n)\) — each search visits at most `n` positions.
- **Space:** \(O(1)\) — only a fixed number of variables are used.
