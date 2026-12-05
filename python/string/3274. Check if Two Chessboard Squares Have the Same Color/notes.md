# 3274. Check if Two Chessboard Squares Have the Same Color

## What I learned
- Chessboard colours alternate horizontally and vertically.
- Membership checks using `in` and `not in` can identify specific characters in a string.
- Comparing two variables with `==` checks whether they contain the same value.

## Approach
- Define the columns that have black squares on odd-numbered rows.
- Determine the colour of the first coordinate using its column and row.
- Repeat the process for the second coordinate.
- Return whether both squares have the same colour.

## Complexity
- **Time:** \(O(1)\) — only two coordinates are checked.
- **Space:** \(O(1)\) — only a fixed number of variables are used.

(terrible solution I know)
