# Peak Valley Difference

## What I learned
- Iterating from `1` to `len(nums) - 1` excludes the first and last elements.
- Strict peaks are greater than both neighbours.
- Strict valleys are smaller than both neighbours.
- `elif` ensures an element is only classified once.

## Approach
- Initialise peak and valley sums.
- Iterate through interior elements.
- Add strict peaks to `peaks` and strict valleys to `valleys`.
- Return the difference between both sums.

## Complexity
- Time: O(n)  
- Space: O(1) 
