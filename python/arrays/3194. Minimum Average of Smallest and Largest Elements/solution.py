class Solution:
    def minimumAverage(self, nums: List[int]) -> float:

        averages = []

        while nums:
            maximum = max(nums)
            max_index = nums.index(maximum)
            nums.pop(max_index)

            minimum = min(nums)
            min_index = nums.index(minimum)
            nums.pop(min_index)

            averages.append((minimum + maximum) / 2)

        return min(averages)
        
        
