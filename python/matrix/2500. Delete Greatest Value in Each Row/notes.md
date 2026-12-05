# 2500. Delete Greatest Value in Each Row

## What I learned
- `.pop(index)` removes and returns an element at a specific index.
- Tuples can store multiple related values, such as an element's index and value.
- `.clear()` empties a list without creating a new one.
- `max()` can find the largest value in a collection.
- Lists can be modified while processing them.

## Approach
- Continue looping while the first row contains elements.
- For each row, find its maximum element and record its index and value.
- Append the maximum value to `row_maxes`.
- Remove the maximum element from the row using `.pop()`.
- Find the largest value among the row maximums and add it to the result.
- Clear `row_maxes` and repeat.
- Return the accumulated result.

## Complexity
- **Time:** \(O(mn^2)\) — for each of the \(n\) rounds, every row is scanned to find its maximum.
- **Space:** \(O(m)\) — stores the maximum value from each of the \(m\) rows.
