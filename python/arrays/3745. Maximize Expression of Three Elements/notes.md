# 3745. Maximize Expression of Three Elements

## What I learned
- Nested loops can enumerate every combination of three distinct indices.
- `sort()` orders a list in ascending order.
- `max()` maintains the largest result encountered.

## Approach
- Use three nested loops to select every possible combination of three elements.
- Store the selected elements in a temporary list.
- Sort the three elements to identify the smallest and two largest.
- Calculate `largest + second_largest - smallest`.
- Update the maximum result and return it.

## Complexity
- Time: O(n³), since all combinations of three elements are examined. Sorting three elements takes O(1).
- Space: O(1), since the temporary list always contains exactly three elements.
