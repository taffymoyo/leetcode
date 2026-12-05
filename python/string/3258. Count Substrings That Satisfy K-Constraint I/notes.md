# 3258. Count Substrings That Satisfy K-Constraint I

## What I learned
- `s[i:j]` creates a substring from index `i` up to, but not including, index `j`.
- `.count("1")` and `.count("0")` count occurrences of a character in a string.
- `or` allows either condition to be satisfied.

## Approach
- Use nested loops to generate every non-empty substring.
- For each substring, count the number of `0`s and `1`s.
- If either count is less than or equal to `k`, increment the result.
- Return the total number of valid substrings.

## Complexity
- **Time:** \(O(n^3)\) — there are \(O(n^2)\) substrings, and processing each substring takes up to \(O(n)\).
- **Space:** \(O(n)\) — substring slicing creates a temporary string.
