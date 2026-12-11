# 3438. Find Valid Pair of Adjacent Digits in String

## What I learned
- `HashMap<K, V>` stores key-value pairs and allows efficient lookups.
- `get_mut(&key)` returns an `Option` containing a mutable reference to the value.
- Dereferencing with `*` allows us to modify the value through a mutable reference.
- `windows(2)` creates overlapping slices of a specified size.
- `map[&key]` accesses a value using its key.
- `format!()` creates a formatted `String`.

## Approach
- Convert the string's ASCII digit bytes into their numeric values.
- Build a `HashMap` storing each digit and its frequency.
- Iterate through the digits using `windows(2)` to examine adjacent pairs.
- Check that:
  - The two digits are different.
  - The frequency of each digit equals its numeric value.
- Return the first valid pair as a formatted string.
- Return an empty string if no valid pair exists.

## Complexity
- Time: O(n) — building the frequency map and checking adjacent pairs each take linear time.  
- Space: O(1) — the map can contain at most 10 distinct digit keys.
