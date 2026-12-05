class Solution:
    def checkTwoChessboards(self, coordinate1: str, coordinate2: str) -> bool:

        black_letters = "aceg"
        black_numbers = "1357"

        first_square, second_square = 0, 0

        if coordinate1[0] in black_letters:
            if coordinate1[1] in black_numbers:
                first_square = "black"
            else:
                first_square = "white"
        else:
            if coordinate1[1] not in black_numbers:
                first_square = "black"
            else:
                first_square = "white"

        if coordinate2[0] in black_letters:
                if coordinate2[1] in black_numbers:
                    second_square = "black"
                else:
                    second_square = "white"
        else:
            if coordinate2[1] in black_numbers:
                second_square = "white"
            else:
                second_square = "black"
        
        return first_square == second_square
