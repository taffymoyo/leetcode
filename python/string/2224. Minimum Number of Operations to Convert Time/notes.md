# 2224. Minimum Number of Operations to Convert Time

## What I learned
- `split(":")` separates a time string into hours and minutes.
- `map(int, iterable)` applies integer conversion to each element.
- Converting times into total minutes simplifies time arithmetic.
- Floor division (`//`) calculates how many operations fit.
- Modulo (`%`) retrieves the remaining amount after division.
- Greedy algorithms use the largest available operation first.

## Approach
1. Create a helper function to convert a time string into total minutes.
2. Convert both the current and correct times.
3. Calculate the difference in minutes.
4. Iterate through the available operations: 60, 15, 5 and 1.
5. Use floor division to calculate how many times each operation fits.
6. Use modulo to update the remaining difference.
7. Return the total number of operations.

## Complexity
- **Time:** O(1) — a fixed number of conversion and greedy operations  
- **Space:** O(1) — constant extra variables
