class Solution:
    def minMergedInteger(self, nums: list[int]) -> int:
        
        merged = []
        for i in range(0, len(nums), 2):
            num = int(str(nums[i]) + str(nums[i + 1]))
            merged.append(num)
        
        return min(merged)
