# Minimum Sum Subarray

## What I learned
- List slicing can extract subarrays using start and end indices.
- `sum()` calculates the total of a subarray.
- `float('inf')` is useful for initialising a minimum value.
- Checking multiple window lengths allows finding the smallest valid subarray sum.

## Approach
1. Initialise `minimum` to infinity.
2. Iterate through every allowed subarray length from `l` to `r`.
3. For each length, slide through the array using slicing.
4. Calculate each window's sum.
5. If the sum is positive and smaller than the current minimum, update it.
6. Return the minimum, or `-1` if no valid subarray exists.

## Complexity
- **Time:** O(n × r²) — each window is sliced and summed  
- **Space:** O(r) — temporary subarray storage
