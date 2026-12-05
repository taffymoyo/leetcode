# 2520. Categorize Box According to Criteria

## What I learned
- Boolean variables (`True` / `False`) can track whether multiple conditions are satisfied.
- `or` allows a condition to be satisfied by any one of several expressions.
- `and` checks whether multiple conditions are simultaneously true.
- `10**9` uses exponentiation to calculate one billion.

## Approach
- Initialise `bulky` and `heavy` as `False`.
- Check whether any dimension is at least 10000 or the volume is at least \(10^9\). If so, mark the box as bulky.
- Check whether the mass is at least 100. If so, mark the box as heavy.
- Use conditional statements to return the appropriate category based on the two Boolean variables.

## Complexity
- **Time:** \(O(1)\) — a fixed number of arithmetic and conditional operations.
- **Space:** \(O(1)\) — only two Boolean variables are used.
