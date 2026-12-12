# 3606. Coupon Code Validator

## What I learned
- Tuples can store related values, such as a rank and a string.
- `match` maps business categories to numeric ranks.
- `sort()` sorts tuples by rank, then alphabetically.
- `into_iter()` consumes a collection and yields owned values.
- `collect()` gathers iterator values into a new collection.
- `clone()` creates an owned copy of a borrowed `String`.

## Approach
- Validate each coupon's code and active status.
- Use `match` to assign business category ranks.
- Store valid coupons as `(rank, code)` tuples.
- Sort the tuples and extract the codes using `into_iter()` and `collect()`.

## Complexity
- Time: O(n × m + n log n × m).
- Space: O(n × m).
