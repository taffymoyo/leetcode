impl Solution {
    pub fn possible_string_count(word: String) -> i32 {

        let mut res: i32 = 1;

        let mut curr: char = '`';
        for l in word.chars() {
            if l != curr {
                curr = l;
            } else {
                res += 1;
            }
        }
        
        res
    }
}
