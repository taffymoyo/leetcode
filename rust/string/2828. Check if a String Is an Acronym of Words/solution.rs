impl Solution {
    pub fn is_acronym(words: Vec<String>, s: String) -> bool {

        if s.len() != words.len() {
            return false;
        }

        for (i, word) in words.iter().enumerate() { // each word is a String type, words is not burrowed in the loops
        let word = word.as_bytes(); // strings are UTF-8 encoded, so indexing doesnt work as directly
        let s = s.as_bytes(); // note, the indexes can still be misaligned by ascii chars such as 🦀 which are 4 bytes, but this problem has a restriction only allowing for lowercase english letters which are 1 byte.

            if word[0] != s[i] {
                return false;
            }
        }

        true
        
    }
}
