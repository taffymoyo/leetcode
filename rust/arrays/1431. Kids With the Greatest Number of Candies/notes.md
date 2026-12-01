# 1431. Kids With the Greatest Number of Candies
## What I learned
* `candies.iter().max()` returns an Option<&i32>. max is an Iterator method, and iter() yields references because it borrows the Vec instead of consuming it
* `let Some(&maximum) = ... else { return vec![] };` is let-else. The pattern on the left destructures the Option, and the `&` inside strips the reference so maximum is a plain i32
* The else block must exit (return, break, panic), and it only runs when the pattern doesn't match, here when the Vec is empty
* `*candy + extra_candies >= maximum` is the whole test. A kid can have the most candies if their count plus the extras reaches the current maximum, and a tie counts
## Approach
1. Find the maximum number of candies any kid has
2. For each kid, check whether candies + extra_candies >= maximum
3. Push true or false in the same order as the input
## Complexity
Time: O(n)  
Aux Space: O(n) for the result
