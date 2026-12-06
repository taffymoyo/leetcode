# 3996. Even Number of Knight Moves

## What I learned
- Manhattan distance is the sum of the absolute horizontal and vertical differences.
- Parity checking with `% 2` determines whether a number is even or odd.
- Every knight move changes the colour of the chessboard square.

## Approach
- Calculate the Manhattan distance between the starting and target coordinates.
- Check whether the distance is even using `total % 2 == 0`.
- Return the result.
- On a standard 8×8 chessboard, this determines whether an even number of knight moves is possible.

## Complexity
- Time: O(1)
- Space: O(1)
