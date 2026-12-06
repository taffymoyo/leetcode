class Solution:
    def rearrangeArray(self, nums: list[int]) -> list[int]:
        
        ans = []
        counter = Counter(nums)
        sorted_counter = dict(sorted(counter.items()))

        while any(v > 0 for v in sorted_counter.values()):
            for k, v in sorted_counter.items():
                if v > 0:
                    ans.append(k)
                    sorted_counter[k] -= 1
        return ans
