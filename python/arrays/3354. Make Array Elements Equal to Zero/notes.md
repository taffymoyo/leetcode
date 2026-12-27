# 3354. Make Array Elements Equal to Zero

## What I learned
- Prefix and suffix sums can efficiently represent the values on either side of an index.
- `abs()` calculates the absolute difference between two values.
- A difference of 0 allows two valid starting directions, while a difference of 1 allows one.

## Approach
- Initialise the suffix sum with the total array sum.
- Iterate through the array while maintaining prefix and suffix sums.
- For positive numbers, update both sums.
- At each zero:
  - Equal sums: add 2.
  - Absolute difference of 1: add 1.
- Return the total valid selections.

## Complexity
- Time: O(n).  
- Space: O(1).
