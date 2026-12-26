# Toggle Light Bulbs

## What I learned
- `HashSet` stores unique elements.
- `contains()` checks whether an element exists.
- `insert()` adds an element.
- `remove()` deletes an existing element.
- `into_iter()` consumes the set and produces an iterator over its elements.
- `sort()` ensures deterministic ascending output because HashSet iteration order is arbitrary.

## Approach
1. Create an empty `HashSet`.
2. Iterate through each bulb.
3. If the bulb isn't in the set, insert it (turn it on).
4. If it's already in the set, remove it (turn it off).
5. Convert the set into a vector and sort it before returning.

## Complexity
- **Time:** O(n + k log k), where n is the number of bulbs and k is the number of unique bulbs remaining  
- **Space:** O(k) for the HashSet and result vector
