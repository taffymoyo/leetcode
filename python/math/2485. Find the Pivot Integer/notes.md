# 2485. Find the Pivot Integer

## What I learned
- `sum(range(start, end))` calculates the sum of numbers within a range.
- `range()` excludes its ending value, so `n + 1` is needed to include `n`.
- A cumulative sum can be maintained using a variable rather than recalculating the entire left-side sum.

## Approach
- Initialise a cumulative sum counter to zero.
- Iterate from `1` to `n`.
- Add the current number to the cumulative sum.
- Calculate the sum from the current number to `n`.
- If both sums are equal, return the current number.
- If no pivot integer is found, return `-1`.

## Complexity
- **Time:** \(O(n^2)\) — the right-side sum is recalculated during each iteration.
- **Space:** \(O(1)\) — only a fixed number of variables are used.
