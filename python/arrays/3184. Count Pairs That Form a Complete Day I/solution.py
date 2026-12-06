class Solution:
    def countCompleteDayPairs(self, hours: List[int]) -> int:

        count = 0
        for i in range(len(hours)):
            for j in range(i + 1, len(hours)):
                if (hours[i] + hours[j]) % 24 == 0:
                    count += 1
        
        return count
        
class Solution:
    def countCompleteDayPairs(self, hours: List[int]) -> int:

        freq, count = {}, 0
        
        for hour in hours:
            rem = hour % 24
            needed = (24 - rem) % 24
            if needed in freq:
                count += freq[needed]
            freq[rem] = freq.get(rem, 0) + 1
        return count
