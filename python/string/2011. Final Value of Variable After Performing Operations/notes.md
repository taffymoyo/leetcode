# 2011. Final Value of Variable After Performing Operations

## What I learned
- `.startswith()` checks whether a string begins with a particular character or substring.
- `.endswith()` checks whether a string finishes with a particular character or substring.
- Conditional statements can identify patterns in strings to determine what operation to perform.

## Approach
- Initialise `x` to `0`.
- Iterate through each operation.
- If the operation starts with `-` or ends with `-`, decrement `x`.
- If the operation starts with `+` or ends with `+`, increment `x`.
- Return the final value of `x`.

## Complexity
- **Time:** \(O(n)\) — each operation is checked once.
- **Space:** \(O(1)\) — only a single integer variable is used.
