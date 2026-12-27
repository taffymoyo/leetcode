# Alice and Bob Stone Game

## What I learned
- Simulating alternating turns using a Boolean variable.
- Decreasing the number taken after each turn.
- A single Boolean is sufficient to track two alternating players.

## Approach
1. Alice starts by taking 10 stones.
2. Subtract the current amount from `n`.
3. Decrease the amount taken by 1 after each turn.
4. Alternate between Alice and Bob.
5. When the current player cannot take the required number of stones, the other player wins.

## Complexity
- **Time:** O(1) — at most 10 iterations  
- **Space:** O(1) — constant extra variables
