class Solution:
    def getLeastFrequentDigit(self, n: int) -> int:
        counter = Counter(str(n))
        return int(min(counter, key = lambda k: (counter[k], int(k))))
        
