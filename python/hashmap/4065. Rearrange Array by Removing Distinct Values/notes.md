# 4065. Rearrange Array by Removing Distinct Values

## What I learned
- `Counter()` counts the frequency of elements.
- `sorted()` can sort dictionary items by key.
- `any()` checks whether at least one element satisfies a condition.
- Dictionary values can be updated directly using `dict[key] -= 1`.

## Approach
- Create a frequency counter for the input numbers.
- Sort the dictionary by keys in ascending order.
- While any frequency remains positive:
  - Iterate through the sorted dictionary.
  - Append each number with a positive frequency to the result.
  - Decrease its frequency by one.
- Return the rearranged array.

## Complexity
- Time: O(n × d), where n is the number of elements and d is the number of distinct values.
- Space: O(n) for the frequency dictionary and result array.
