# 1413. Minimum Value to Get Positive Step by Step Sum
## What I learned
* The step by step sum is startValue plus a running total of nums, so only the lowest point of the running total can break the "never below 1" rule
* One pass tracking the minimum prefix sum replaces trying every startValue. Same running-total idea as the very first problem, Find Middle Index
* Starting min at 0 covers the case where the total never goes negative, since the answer must still be at least 1
* The answer is 1 - min. Brute force (try 1, 2, 3, ...) is O(n * answer), and this is O(n)
## Approach
1. Keep a running sum of nums and the lowest value it reaches (starting at 0)
2. After the loop, the smallest valid startValue is 1 - min
## Complexity
Time: O(n)  
Aux Space: O(1)
