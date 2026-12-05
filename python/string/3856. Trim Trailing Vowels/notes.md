# Trim Trailing Vowels

## What I learned
- `range(start, stop, step)` supports reverse iteration using a negative step.
- `s[i]` accesses an individual character in a string.
- `s[:i + 1]` uses slicing to return everything up to and including index `i`.
- The `in` and `not in` operators check membership in a sequence.

## Approach
1. Iterate through the string backwards, starting from the final character.
2. Check whether each character is a vowel.
3. Continue while the characters are vowels.
4. Once a non-vowel is found, return the substring up to and including that character.
5. If every character is a vowel, return an empty string.

## Complexity
- **Time:** \(O(n)\) — worst case, iterate through the entire string.  
- **Auxiliary Space:** \(O(n)\) — the returned substring may require a new string.
