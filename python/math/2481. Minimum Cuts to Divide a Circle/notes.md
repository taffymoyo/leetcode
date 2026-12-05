# 2481. Minimum Cuts to Divide a Circle

## What I learned
- The modulo operator (`%`) checks the remainder after division.
- `not n % 2` checks whether a number is even.
- Integer division (`//`) returns a whole-number result.
- Edge cases such as `n == 1` may require separate handling.

## Approach
- If `n` equals 1, return 0 because no cuts are required.
- Check whether `n` is even.
- If even, return `n // 2` because each cut can create two equal slices.
- If odd, return `n` because each cut creates one additional equal slice.

## Complexity
- **Time:** \(O(1)\) — only conditional checks and arithmetic operations.
- **Space:** \(O(1)\) — no additional data structures are used.
