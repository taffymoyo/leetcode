# 3083. Existence of a Substring in a String

## What I learned
- `.chars().rev().collect()` can reverse a string by iterating through its characters backwards and collecting them into a new `String`.
- `HashMap<&str, i32>` stores string slices as keys.
- String slicing with `&s[start..end]` extracts a substring using a range of byte indices.
- `.contains_key()` checks whether a key exists in a HashMap.
- String slicing requires valid UTF-8 boundaries. Lowercase English letters are ASCII, so each character occupies one byte.
- A HashMap can be used to track whether substrings have already been encountered.

## Approach
1. Reverse the input string.
2. Initialise a HashMap to store all unique two-character substrings from the original string.
3. Iterate through the original string, extracting every substring of length two.
4. Insert each substring into the HashMap if it doesn't already exist.
5. Iterate through the reversed string, extracting every two-character substring.
6. Check whether any reversed-string substring exists in the original HashMap.
7. Return `true` if a match is found, otherwise return `false`.

## Complexity
- **Time:** \(O(n)\) — reverse the string and iterate through both strings once, with expected \(O(1)\) HashMap lookups.  
- **Auxiliary Space:** \(O(n)\) — store the reversed string and the substrings in the HashMap.
