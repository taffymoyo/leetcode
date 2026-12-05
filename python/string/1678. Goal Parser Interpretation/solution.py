class Solution:
    def interpret(self, command: str) -> str:

        result = []

        for i, char in enumerate(command):
            if char == "G":
                result.append(char)

            elif char == "(":
                if command[i + 1] == ")":
                    result.append("o")
                else:
                    result.append("al")

        return "".join(result)
        
