class Solution:
    def minCosts(self, cost: List[int]) -> List[int]:

        result = []
        lowest = float('inf')

        for i in range(len(cost)):
            if cost[i] < lowest:
                lowest = cost[i]
            result.append(lowest)
        return result

        
