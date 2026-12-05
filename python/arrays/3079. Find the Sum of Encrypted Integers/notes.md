# 3079. Find the Sum of Encrypted Integers

## What I learned
- `str()` converts an integer into a string.
- `max()` can find the largest character in a string.
- Numeric characters are compared lexicographically, so `"9"` is greater than `"1"`.
- `.append()` adds elements to a list.
- `"".join()` combines a list of strings into one string.
- `int()` converts the resulting string back into an integer.

## Approach
- Initialise a running total to zero.
- Iterate through each number in `nums`.
- Convert the number into a string.
- Find its maximum digit using `max()`.
- Create a list containing that digit repeated for the original number's length.
- Join the list into a string and convert it back into an integer.
- Add the encrypted number to the running total.
- Return the total.

## Complexity
- **Time:** \(O(n \cdot d)\) — each of the \(n\) numbers is processed according to its number of digits \(d\).
- **Space:** \(O(d)\) — temporary strings and lists store the encrypted digits.
