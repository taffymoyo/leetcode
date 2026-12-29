# 1356. Sort Integers by The Number of 1 Bits
## What I learned
* sorted(arr, key=...) returns a new sorted list. arr.sort(key=...) sorts in place and returns None, so `return arr.sort(...)` returns nothing
* key= is a function that sorted calls once on each element to get its sort value. It doesn't change what's in the list, so the output is still the original integers
* A tuple key sorts by the first item and uses the second only to break ties, so (bin(n).count("1"), n) means fewest 1 bits first, then the smaller number
* lambda parameters: expression is a one-expression anonymous function with an implicit return. Each function that takes a callable decides how to call it: sorted, max, map and filter call it on each element, and reduce calls it on pairs
* bin(n).count("1") counts the 1 bits, and the "0b" prefix contains no 1, so slicing it off isn't needed. On Python 3.10+, n.bit_count() does the same
* Python's sort is stable, but that isn't enough here. Without the number in the key, ties would keep their original order instead of ascending order
## Approach
1. Sort arr with a key of (number of 1 bits, the number itself)
2. Numbers with fewer 1 bits come first, and numbers with the same count are in ascending order
## Complexity
Time: O(n log n), plus O(log m) per key for the bit count, where m is the largest value  
Aux Space: O(n) for the new sorted list
