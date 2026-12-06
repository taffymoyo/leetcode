class Solution:
    def largestInteger(self, nums: List[int], k: int) -> int:

        freq = {}

        for i in range(k, len(nums) + 1):
            window = set(nums[i - k:i])
            for num in window:
                freq[num] = freq.get(num, 0) + 1
        
        maximum = -1
        for k, v in freq.items():
            if v == 1 and k > maximum:
                maximum = k
        return maximum
        
