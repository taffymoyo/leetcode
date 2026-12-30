# Check If All 1's Are at Least K Places Away

## What I learned
- `break` exits the entire loop, whereas `continue` skips the current iteration.
- A Boolean can track whether the first occurrence has been encountered.
- Counting zeros between consecutive ones helps verify the required separation.
- Resetting a counter allows tracking the distance between each consecutive pair.

## Approach
1. Initialise a counter and a Boolean to track the first `1`.
2. Iterate through the array.
3. When the first `1` is encountered, mark it and reset the counter.
4. For subsequent `1`s, check whether the number of zeros since the previous `1` is at least `k`.
5. Return `false` if the distance requirement is violated.
6. Otherwise, return `true`.

## Complexity
- **Time:** O(n) — one traversal  
- **Space:** O(1) — constant extra variables
