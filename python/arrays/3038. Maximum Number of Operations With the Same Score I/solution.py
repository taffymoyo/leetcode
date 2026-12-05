class Solution:
    def maxOperations(self, nums: List[int]) -> int:

        count = 1
        score = sum(nums[:2])

        for i in range(4, len(nums) + 1, 2):
            window = nums[i - 2: i]
            new_score = sum(window)
            if score == new_score:
                count += 1
            else:
                return count
        
        return count



