class Solution:
    def maximizeExpressionOfThree(self, nums: List[int]) -> int:

        result = float('-inf')
        for i in range(len(nums)):
            for j in range(i + 1, len(nums)):
                for k in range(j + 1, len(nums)):
                    ordered = [nums[i]] + [nums[j]] + [nums[k]]
                    ordered.sort()
                    result = max(result, ordered[2] + ordered[1] - ordered[0])
        return result
