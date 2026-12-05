# 2309. Greatest English Letter in Upper and Lower Case

## What I learned
- `HashSet<char>` stores unique characters and supports efficient membership checks.
- `.is_lowercase()` checks whether a character is lowercase.
- `.to_ascii_uppercase()` converts an ASCII character to uppercase.
- `.to_ascii_lowercase()` converts an ASCII character to lowercase.
- `.to_uppercase()` returns a `ToUppercase` iterator because Unicode conversions can produce multiple characters.
- `.to_string()` converts a value into an owned `String`.
- Strings can be compared lexicographically using `>`.

## Approach
1. Initialise two `HashSet<char>` collections to store uppercase and lowercase characters separately.
2. Iterate through every character in the input string.
3. Insert each character into the appropriate set.
4. Check whether the current character has a matching uppercase and lowercase counterpart.
5. Convert the character to uppercase and compare it against the current result.
6. Keep the greatest uppercase character found.
7. Return the result.

## Complexity
- **Time:** \(O(n)\) — iterate through the string once, with expected \(O(1)\) HashSet operations.  
- **Auxiliary Space:** \(O(1)\) — both sets can contain at most 26 English letters each.
