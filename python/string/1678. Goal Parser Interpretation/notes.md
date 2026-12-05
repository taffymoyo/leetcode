# 1678. Goal Parser Interpretation

## What I learned
- `enumerate()` provides both the index and value when iterating through a string.
- `command[i + 1]` accesses the next character.
- Lists can efficiently accumulate characters or strings before using `"".join()` to combine them.

## Approach
- Iterate through the command using `enumerate()`.
- If the current character is `"G"`, append `"G"` to the result.
- If the current character is `"("`, check the next character:
  - If it is `")"`, append `"o"`.
  - Otherwise, append `"al"`.
- Join the result list into a single string and return it.

## Complexity
- **Time:** \(O(n)\) — each character is visited once.
- **Space:** \(O(n)\) — the result list stores the interpreted output.
