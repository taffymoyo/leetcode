class Solution:
    def minimumSumSubarray(self, nums: List[int], l: int, r: int) -> int:
        
        minimum = float('inf')
        while l <= r:
            for i in range(l, len(nums) + 1):
                window = nums[i - l:i]
                window_sum = sum(window)

                if window_sum > 0 and window_sum < minimum:
                    minimum = window_sum
            
            l += 1
        return minimum if minimum != float('inf') else -1
