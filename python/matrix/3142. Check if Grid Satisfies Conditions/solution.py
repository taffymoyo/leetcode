class Solution:
    def satisfiesConditions(self, grid: List[List[int]]) -> bool:
        columns = list(zip(*grid))

        print(columns)

        for i, column in enumerate(columns):
            if not all(val == column[0] for val in column):
                return False
            if i < len(columns) - 1 and column == columns[i + 1]:
                return False
        
        return True
              
