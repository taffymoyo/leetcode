class Solution:
    def maximumLengthSubstring(self, s: str) -> int:

        maximum = 0
        for i in range(len(s)):
            for j in range(i + 1, len(s) + 1):
                counter = Counter(s[i:j])
                for val in counter.values():
                    if val > 2:
                        break
                else:
                    maximum = max(len(s[i:j]), maximum)
        return maximum
