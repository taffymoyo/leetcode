from collections import deque
class Solution:
    def maxSlidingWindow(self, nums: list[int], k: int) -> list[int]:

        result = []
        dq = deque()

        for i, ele in enumerate(nums[:k]):
            while dq and nums[dq[-1]] <= ele:
                    dq.pop()
            dq.append(i)

        result.append(nums[dq[0]])

        for i in range(k, len(nums)):

            if dq and dq[0] <= i - k:
                dq.popleft()

            ele = nums[i]
            while dq and nums[dq[-1]] <= ele:
                    dq.pop()

            dq.append(i)
            result.append(nums[dq[0]])

        return result

