class Solution:
    def closestTarget(self, words: list[str], target: str, startIndex: int) -> int:
        
        n = len(words)
        i = startIndex
        left, right = 0, 0
        count = 0

        # left
        while words[i] != target:
            i = (i - 1) % n
            count += 1

            if i == startIndex and count != 0:
                return -1

        left = count

        count = 0
        i = startIndex
        while words[i] != target:
            i = (i + 1) % n
            count += 1
        
        right = count

        return min(left, right)

        
