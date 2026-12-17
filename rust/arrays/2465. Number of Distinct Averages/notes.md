# 2465. Number of Distinct Averages
## What I learned
* The average of a pair is sum / 2, so two pairs have the same average exactly when they have the same sum. Storing the integer sums in the set gives the same count and avoids floats
* f64 can't be a HashSet or HashMap key because it implements PartialEq but not Eq or Hash. NaN != NaN, so equality isn't reflexive, and hashing needs equality to be consistent. Also, 0.0 == -0.0 but their bit patterns differ, so a bit-based hash would break the rule that equal values hash equally
* After sorting, the smallest and largest remaining numbers are the pair to remove each round, so two pointers walk inward from both ends
* `mut nums` in the function signature makes the parameter mutable, so it can be sorted in place without a `let mut nums = nums;` line
## Approach
1. Sort nums
2. Use a pointer at each end. Insert the sum of nums[l] + nums[r] into a HashSet
3. Move the pointers inward until they meet
4. Return the size of the set
## Complexity
Time: O(n log n), dominated by the sort  
Aux Space: O(n) for the set
