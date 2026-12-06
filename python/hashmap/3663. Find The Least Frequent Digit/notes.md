# 3541. Find Most Frequent Vowel and Consonant

## What I learned
- `Counter()` counts the frequency of elements in an iterable.
- `min()` and `max()` accept a `key` argument to customise comparisons.
- `lambda` creates a small anonymous function.
- Python compares tuples lexicographically (left to right).
- `int()` converts numeric strings into integers.

## Approach
- Convert the integer to a string and use `Counter` to count each digit's frequency.
- Use `min()` with a lambda key to find the digit with the lowest frequency.
- Compare tuples `(frequency, digit)` so ties are resolved by choosing the smallest digit.
- Convert the resulting string key back into an integer.

## Complexity
- Time: O(d)
- Space: O(d)

Where d is the number of digits in n.
