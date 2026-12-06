# 3471. Find the Largest Almost Missing Integer

## What I learned
- `set()` removes duplicate elements from an iterable.
- Sets can ensure each number is counted only once per subarray.
- `dict.get(key, default)` retrieves a value or supplies a default.

## Approach
- Iterate through every contiguous subarray of length `k`.
- Convert each window into a set to remove duplicates within that window.
- Track how many windows contain each number using a frequency dictionary.
- Find the largest number whose frequency is exactly 1.
- Return `-1` if no such number exists.

## Complexity
- Time: O(n × k)
- Space: O(n)
