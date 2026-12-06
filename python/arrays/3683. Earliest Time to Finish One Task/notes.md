# 3668. Earliest Time to Finish One Task

## What I learned
- `sum()` calculates the total of elements in an iterable.
- Generator expressions can be passed directly into functions like `min()` without creating an intermediate list.

## Approach
- Iterate through each task.
- Calculate the total time for each task using `sum()`.
- Use `min()` to return the smallest total.

## Complexity
- Time: O(n × m), where n is the number of tasks and m is the number of elements per task.
- Space: O(1) auxiliary space.
