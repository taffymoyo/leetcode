class Solution:
    def isCircularSentence(self, sentence: str) -> bool:

        sentence = sentence.split()
        
        for i, word in enumerate(sentence):
            if i < len(sentence) - 1:
                if word[-1] != sentence[i + 1][0]:
                    return False
        
        if sentence[i][-1] == sentence[0][0]:
            return True
        return False

        
