# 3142. Check if Grid Satisfies Conditions
## What I learned
* The two rules are "each cell equals the cell below it" and "each cell differs from the cell to its right". Together they mean every column is a single repeated value, and neighbouring columns have different values
* zip(*grid) transposes the grid, so each column becomes a tuple and can be checked as a unit
* If every column is constant, two neighbouring columns are equal as tuples exactly when their values are equal, so `column == columns[i + 1]` is a valid "same value" check
* all(...) returns True only if every element passes, so it checks that a column is constant
## Approach
1. Transpose the grid with zip(*grid) to get the columns
2. Return False if any column has more than one distinct value
3. Return False if a column equals the next column
4. Otherwise return True
## Complexity
Time: O(m * n) for an m x n grid  
Aux Space: O(m * n) for the transposed columns
