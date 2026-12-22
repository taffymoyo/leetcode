class Solution:
    def getLongestSubsequence(self, words: List[str], groups: List[int]) -> List[str]:
        
        result = []

        for i, num in enumerate(groups):
            if i == 0:
                result.append(words[i])
            else:
                if num != groups[i - 1]:
                    result.append(words[i])
        
        return result
