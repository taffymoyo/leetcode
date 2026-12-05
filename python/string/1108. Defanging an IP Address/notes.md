# 1108. Defanging an IP Address

## What I learned
- `.replace(old, new)` replaces all occurrences of a substring with another substring.
- Strings in Python are immutable, so `.replace()` returns a new string rather than modifying the original.

## Approach
- Use `.replace()` to replace every period (`"."`) with `"[.]"`.
- Return the modified string.

## Complexity
- **Time:** \(O(n)\) — the string is traversed to perform replacements.
- **Space:** \(O(n)\) — a new string is created.
