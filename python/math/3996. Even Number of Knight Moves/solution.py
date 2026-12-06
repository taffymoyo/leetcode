class Solution:
    def canReach(self, start: list[int], target: list[int]) -> bool:
        total = abs(target[0] - start[0]) + abs(target[1] - start[1])
        return total % 2 == 0
        
