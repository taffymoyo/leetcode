# 3222. Find the Winning Player in Coin Game

## What I learned
- `min()` returns the smaller of two values.
- Integer division (`//`) calculates how many complete groups can be formed.
- Modulo (`% 2`) checks whether a number is odd or even.
- A conditional expression can return different values in one line.

## Approach
- Each turn requires 1 unit of `x` and 4 units of `y`.
- Calculate the maximum possible turns using `min(x, y // 4)`.
- If the number of turns is odd, Alice wins.
- Otherwise, Bob wins.

## Complexity
- Time: O(1)
- Space: O(1)
