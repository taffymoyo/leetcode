class Solution:
    def categorizeBox(self, length: int, width: int, height: int, mass: int) -> str:

        heavy, bulky = False, False

        if (length >= 10000 or width >= 10000 or height >= 10000 or mass >= 10000) or (length * width * height >= 10**9):
            bulky = True
        
        if mass >= 100:
            heavy = True

        if bulky and heavy:
            return "Both"
        elif not bulky and not heavy:
            return "Neither"
        elif not bulky and heavy:
            return "Heavy"
        return "Bulky"
        
