class Solution:
    def finalValueAfterOperations(self, operations: list[str]) -> int:

        x = 0

        for op in operations:
            if op.startswith("-"):
                x -= 1
            elif op.startswith("+"):
                x += 1
            elif op.endswith("+"):
                x += 1
            elif op.endswith("-"):
                x -= 1
        return x
        
