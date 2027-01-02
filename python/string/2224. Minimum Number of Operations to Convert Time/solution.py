class Solution:
    def convertTime(self, current: str, correct: str) -> int:

        def to_minutes(time: str) -> int:
            hours, mins = map(int, time.split(":")) 
            # split according to the hours and mins
            # map() applies a function to every element in the iterable, in the form map(function, iterable) and sometimes more iterables
            return hours * 60 + mins
        
        count = 0
        current = to_minutes(current)
        correct = to_minutes(correct)

        diff = correct - current

        for step in [60, 15, 5, 1]: # greedy approach
            count += diff // step # doing the floor divide method prevents the need for a while loop
            diff %= step # get the remaining minutes after we calculate the number of clean fits.
        
        return count


        
