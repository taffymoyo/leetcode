class Solution:
    def earliestTime(self, tasks: Lis[List[int]]) -> int:
        return min(sum(arr) for arr in tasks)
        
