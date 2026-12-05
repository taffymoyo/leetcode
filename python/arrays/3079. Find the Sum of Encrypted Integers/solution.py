class Solution:
    def sumOfEncryptedInt(self, nums: List[int]) -> int:
        
        total = 0
        for num in nums:
            str_num = str(num)
            max_digit = max(str_num)

            new_num = []
            for digit in str_num:
                new_num.append(max_digit)
            
            total += int("".join(new_num))
        
        return total
