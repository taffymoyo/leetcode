class Solution:
    def calculateScore(self, word: str, chars: str, limits: list[int]) -> int:

        counter = Counter(word)
        score = 0

        for k, v in counter.items():
            if k in chars:
                index = chars.index(k)
                score += min(limits[index], v)
            
        return score
