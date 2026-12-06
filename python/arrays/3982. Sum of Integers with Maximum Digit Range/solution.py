class Solution:
    def maxDigitRange(self, nums: list[int]) -> int:
        
        max_range = 0
        result = 0

        for num in nums:
            str_num = str(num)
            max_digit = int(max(str_num))
            min_digit = int(min(str_num))

            digit_range = max_digit - min_digit
            if digit_range > max_range:
                max_range = digit_range
            
        for num in nums:
            str_num = str(num)
            max_digit = int(max(str_num))
            min_digit = int(min(str_num))
            digit_range = max_digit - min_digit   
            if digit_range == max_range:
                result += num
        return result
