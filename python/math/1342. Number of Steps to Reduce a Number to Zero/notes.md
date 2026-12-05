# 1342. Number of Steps to Reduce a Number to Zero

## What I learned
- The modulo operator (`%`) checks whether a number is divisible by another number.
- `num % 2 == 0` identifies even numbers.
- `//=` performs floor division and updates the variable in place.
- A `while` loop is useful when the number of iterations depends on a changing condition.

## Approach
- Initialise a counter to zero.
- Continue looping while `num` is greater than zero.
- If `num` is even, divide it by two.
- Otherwise, subtract one.
- Increment the counter after each operation.
- Return the total number of steps.

## Complexity
- **Time:** \(O(\log n)\) — the number is repeatedly reduced through division and subtraction.
- **Space:** \(O(1)\) — only two integer variables are used.
