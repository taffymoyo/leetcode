# 3074. Apple Redistribution into Boxes

## What I learned
- `sum()` calculates the total of elements in a list.
- `max()` finds the largest element in an iterable.
- `.index()` returns the index of the first occurrence of a value.
- `.pop(index)` removes and returns an element at a specific index.
- Modifying a list during iteration or processing can be useful when elements need to be removed.

## Approach
- Calculate the total number of apples.
- Initialise a counter and a running total of box capacity.
- Repeatedly find the largest remaining box capacity.
- Remove that capacity from the list and add it to the running total.
- Increment the counter after each box is selected.
- Return the counter once the total capacity is sufficient.

## Complexity
- **Time:** \(O(n^2)\) — repeatedly finding and removing the largest capacity requires linear work per iteration.
- **Space:** \(O(1)\) auxiliary space — the input list is modified directly.
