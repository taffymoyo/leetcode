class Solution:
    def minAbsoluteDifference(self, nums: list[int]) -> int:
        
        one_index = -1
        two_index = -1
        minimum = 101
        for i, num in enumerate(nums):
            if num == 1:
                one_index = i
                if two_index != -1:
                    minimum = min(minimum, abs(one_index - two_index))
            elif num == 2:
                two_index = i
                if one_index != -1:
                    minimum = min(minimum, abs(one_index - two_index))
        
        return minimum if minimum < 101 else -1
            
