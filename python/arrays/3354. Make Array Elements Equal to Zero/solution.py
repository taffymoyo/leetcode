class Solution:
    def countValidSelections(self, nums: List[int]) -> int:
        
        prefix_sum = 0
        suffix_sum = sum(nums)
        count = 0

        for num in nums:
            if num > 0:
                prefix_sum += num
                suffix_sum -= num
            elif num == 0:
                if prefix_sum == suffix_sum:
                    count += 2
                elif abs(prefix_sum - suffix_sum) == 1:
                    count += 1
        
        return count
