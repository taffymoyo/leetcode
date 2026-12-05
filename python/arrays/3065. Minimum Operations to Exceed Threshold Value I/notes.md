# 3065. Minimum Operations to Exceed Threshold Value I

## What I learned
- A simple counter can track how many elements satisfy a condition.
- A `for` loop can iterate directly over list elements without needing their indices.
- Strict inequality (`<`) excludes values equal to the threshold.

## Approach
- Initialise a counter to zero.
- Iterate through every number in `nums`.
- If a number is less than `k`, increment the counter.
- Return the counter.

## Complexity
- **Time:** \(O(n)\) — every element is visited once.
- **Space:** \(O(1)\) — only a counter is used.
