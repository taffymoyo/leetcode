# 3982. Sum of Integers with Maximum Digit Range

## What I learned
- `str()` converts an integer into a string, allowing iteration over its digits.
- `max()` and `min()` can find the largest and smallest digit characters.
- A two-pass approach can first find a maximum value, then aggregate all elements matching it.

## Approach
- First pass: convert each number to a string and calculate its digit range.
- Track the largest digit range encountered.
- Second pass: recalculate each number's digit range.
- Add the number to the result if its range equals the maximum range.
- Return the sum.

## Complexity
- Time: O(n × d), where n is the number of integers and d is the maximum number of digits.
- Space: O(d) for the temporary string representation.
