class Solution:
    def sumOfTheDigitsOfHarshadNumber(self, x: int) -> int:

        digit_sum = sum(int(d) for d in str(x))
        if str(x / digit_sum)[-1] == "0":
            return digit_sum
        return -1
        
