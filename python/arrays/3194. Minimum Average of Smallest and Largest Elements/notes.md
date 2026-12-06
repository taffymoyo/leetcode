# 3194. Minimum Average of Smallest and Largest Elements

## What I learned
- `max()` and `min()` find the largest and smallest elements in a list.
- `.index()` returns the index of a specified value.
- `.pop(index)` removes an element at a given index.
- The average of two numbers is calculated by adding them and dividing by 2.
- Repeatedly removing elements allows us to process a list until it is empty.

## Approach
- Create an empty list to store the calculated averages.
- While the input list is not empty:
  - Find and remove the maximum element.
  - Find and remove the minimum element.
  - Calculate their average and append it to the averages list.
- Return the smallest average.

## Complexity
- Time: O(n²), due to repeatedly searching and removing elements.
- Space: O(n), for storing the averages.
