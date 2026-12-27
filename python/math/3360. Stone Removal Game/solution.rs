class Solution:
    def canAliceWin(self, n: int) -> bool:

        take = 10
        alice = True
        bob = False

        if n < 10:
            return bob
        
        while n >= take:
            n -= take
            take -= 1
            if alice:
                alice = False
                bob = True
            else:
                bob = False
                alice = True

        return False if alice else True
