class Solution:
    def numberOfChild(self, n: int, k: int) -> int:

        arr = [i for i in range(n)]
        i = 0

        reverse = False

        while k > 0:
            if not reverse:
                if i < len(arr) - 1:
                    i += 1
                else:
                    reverse = True
                    i -= 1
                k -= 1
            else:
                if i > 0:
                    i -= 1
                else:
                    reverse = False
                    i += 1
                k -= 1
        return i
        
