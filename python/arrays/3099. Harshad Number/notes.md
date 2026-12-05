# 3099. Harshad Number

## What I learned
- `str()` converts an integer into a string so individual digits can be accessed.
- `int()` converts each digit back into an integer.
- Generator expressions allow values to be generated and summed without creating an intermediate list.
- The modulo operator (`%`) checks the remainder after division.
- `x % digit_sum == 0` checks whether a number is perfectly divisible by its digit sum.

## Approach
- Convert the number into a string and calculate the sum of its digits using a generator expression.
- Check whether the original number is divisible by its digit sum using `%`.
- If divisible, return the digit sum.
- Otherwise, return `-1`.

## Complexity
- **Time:** \(O(d)\) — each digit is processed once, where \(d\) is the number of digits.
- **Space:** \(O(d)\) — converting the number to a string requires space proportional to its number of digits.
