# 2490. Circular Sentence

## What I learned
- `.split()` separates a string into a list of words.
- `enumerate()` provides both the index and element when iterating.
- Negative indexing (`sentence[-1]`) accesses the last element of a list.
- String indexing can compare the first and last characters of words.

## Approach
- Split the sentence into individual words.
- Iterate through the words using `enumerate()`.
- Compare the last character of each word with the first character of the next word.
- If any pair does not match, return `False`.
- Finally, compare the last character of the final word with the first character of the first word.
- Return the result.

## Complexity
- **Time:** \(O(n)\) — each character is processed a constant number of times.
- **Space:** \(O(n)\) — splitting the sentence creates a list of words.
