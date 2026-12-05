class Solution:
    def deleteGreatestValue(self, grid: list[list[int]]) -> int:

        result = 0
        row_maxes = []

        while len(grid[0]) > 0:
            for i, row in enumerate(grid):
                row_max = (0, 0)
                for j, ele in enumerate(row):
                    if ele > row_max[1]:
                        row_max = (j, ele)

                row_maxes.append(row_max[1])
                grid[i].pop(row_max[0])
            
            result += max(row_maxes)
            row_maxes.clear()

        return result
