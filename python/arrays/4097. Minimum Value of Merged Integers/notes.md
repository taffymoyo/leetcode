# 4097. Minimum Value of Merged Integers

## What I learned
- `range()` can increment by 2 to process consecutive pairs.
- `str()` converts integers into strings for concatenation.
- `int()` converts the concatenated result back into an integer.
- `min()` finds the smallest value in a list.

## Approach
1. Initialise an empty list to store merged integers.
2. Iterate through `nums` in steps of 2.
3. Concatenate each pair by converting both values into strings.
4. Convert the merged string back into an integer and append it.
5. Return the smallest merged integer.

## Complexity
- **Time:** O(n × d), where d is the number of digits per input number  
- **Space:** O(n × d) for storing the merged integers
