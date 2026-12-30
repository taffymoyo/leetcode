# Number of Students Doing Homework at a Given Time

## What I learned
- Array indices can be used to access corresponding elements across multiple vectors.
- Inclusive range checks use `<=` and `>=`.
- A counter can track how many elements satisfy a condition.

## Approach
1. Initialise a counter to zero.
2. Iterate through the indices of `start_time`.
3. Check whether `query_time` is greater than or equal to the student's start time and less than or equal to their end time.
4. Increment the counter whenever both conditions are satisfied.
5. Return the total count.

## Complexity
- **Time:** O(n) — one traversal through the arrays  
- **Space:** O(1) — only a counter is used
