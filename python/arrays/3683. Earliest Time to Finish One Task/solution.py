class Solution:
    def earliestTime(self, tasks: List[List[int]]) -> int:
        return min(sum(arr) for arr in tasks)
        
