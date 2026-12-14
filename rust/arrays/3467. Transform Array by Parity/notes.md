# 3467. Transform Array by Parity

## What I learned
- `.iter()` produces references to elements (`&i32`).
- `.filter()` receives a reference to each iterator item, resulting in `&&i32`.
- `|&&x|` destructures both reference layers to access the value.
- `.count()` returns a `usize`.
- `vec![value; n]` initialises a vector with `n` copies of a value.
- `extend()` appends elements from another iterator.

## Approach
- Count the even numbers using `iter()`, `filter()` and `count()`.
- Create a vector containing the required zeroes and ones.
- Extend the result with the ones and return it.

## Complexity
- Time: O(n)  
- Space: O(n)
