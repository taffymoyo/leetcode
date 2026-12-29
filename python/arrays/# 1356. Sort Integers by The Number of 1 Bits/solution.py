class Solution:
    def sortByBits(self, arr: list[int]) -> list[int]:
        return sorted(arr, key = lambda n: (bin(n).count("1"), n)) # go through each element in the array, sort with the key being the count of 1s, and the number itself if theres a tie break
        
