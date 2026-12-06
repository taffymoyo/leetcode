class Solution:
    def getEncryptedString(self, s: str, k: int) -> str:

        result = []

        for i, char in enumerate(s):
            result.append(s[(i + k) % len(s)])

        return "".join(result)
