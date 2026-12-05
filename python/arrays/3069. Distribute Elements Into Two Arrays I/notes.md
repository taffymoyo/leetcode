# 3069. Distribute Elements Into Two Arrays I

## What I learned
- Negative indexing (`arr[-1]`) accesses the last element of a list.
- `.append()` adds an element to the end of a list.
- List concatenation (`arr1 + arr2`) combines two lists into a new list.
- `range(2, len(nums))` starts iteration from the third element.

## Approach
- Initialise two empty arrays.
- Add the first element of `nums` to `arr1` and the second to `arr2`.
- Iterate through the remaining elements.
- Compare the last elements of both arrays.
- If the last element of `arr1` is greater, append the current number to `arr1`.
- Otherwise, append it to `arr2`.
- Concatenate both arrays and return the result.

## Complexity
- **Time:** \(O(n)\) — each element is processed once.
- **Space:** \(O(n)\) — the two arrays store all elements.
