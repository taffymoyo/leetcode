class Solution:
    def pivotInteger(self, n: int) -> int:

        count = 0

        for i in range(1, n + 1):
            count += i
            if count == sum(range(i, n + 1)):
                return i
        
        return -1 
            
