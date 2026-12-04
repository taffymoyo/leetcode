# 2828. Check if a String Is an Acronym of Words

## What I learned
- `.iter()` borrows elements from a collection rather than taking ownership.
- `.enumerate()` provides an index alongside each element.
- `.as_bytes()` converts a string reference into a byte slice (`&[u8]`).
- Rust strings use UTF-8 encoding, meaning characters can occupy different numbers of bytes.
- Byte indexing is safe for this problem because it only uses lowercase English letters, which occupy one byte each.
- Variable shadowing allows a variable to be redeclared with a different type.

## Approach
1. Check whether the length of `s` matches the number of words. If not, return `false`.
2. Iterate through the words using `.iter().enumerate()`.
3. Convert each word and `s` into byte slices using `.as_bytes()`.
4. Compare the first byte of each word against the corresponding byte in `s`.
5. Return `false` if any characters don't match.
6. If all characters match, return `true`.

## Complexity
- **Time:** \(O(n)\) — iterate through each word once, accessing only its first byte.  
- **Auxiliary Space:** \(O(1)\) — only use references and a loop index.
