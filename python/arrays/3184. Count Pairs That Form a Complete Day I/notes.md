# 3184. Count Pairs That Form a Complete Day

## What I learned
- The modulo operator (`%`) calculates the remainder after division.
- Numbers with complementary remainders add up to a multiple of 24.
- Dictionaries can store the frequency of previously encountered remainders.
- `dict.get(key, 0)` returns the key's value or 0 if it doesn't exist.
- Adding `freq[needed]` counts all previously seen numbers that form valid pairs with the current number.

## Approach
- Initialise a dictionary to track remainder frequencies and a counter.
- Iterate through each hour and calculate its remainder using `hour % 24`.
- Calculate the complementary remainder using `(24 - rem) % 24`.
- Add the frequency of the complementary remainder to the pair count.
- Increment the frequency of the current remainder.
- Return the total pair count.

## Complexity
- Time: O(n), one pass through the input.
- Space: O(1), at most 24 different remainders can be stored.
