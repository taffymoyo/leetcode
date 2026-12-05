class Solution:
    def minimumBoxes(self, apple: List[int], capacity: List[int]) -> int:
        
        total = 0
        count = 0

        total_apps = sum(apple)
        while True:
            maximum = max(capacity)
            max_index = capacity.index(maximum)
            capacity.pop(max_index)
            total += maximum
            capacity
            count += 1
            if total >= total_apps:
                return count
