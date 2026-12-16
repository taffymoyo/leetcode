# 2455. Average Value of Even Numbers That Are Divisible by Three

## What I learned
- `%` checks divisibility by determining the remainder.
- A number divisible by both 2 and 3 is divisible by 6.
- Integer division (`/`) truncates the decimal portion.
- Checking `count > 0` prevents division by zero.

## Approach
- Iterate through the numbers.
- If a number is divisible by both 2 and 3, add it to the sum and increment the count.
- Return the integer average if at least one qualifying number exists; otherwise return 0.

## Complexity
- Time: O(n)  
- Space: O(1)
