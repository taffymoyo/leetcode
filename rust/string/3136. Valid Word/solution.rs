impl Solution {
    pub fn is_valid(word: String) -> bool {
        
        let mut vowel: bool = false;
        let mut consonant: bool = false;

        if word.len() < 3 {
            return false;
        }
        
        for c in word.chars() {
            if c == '@' || c == '#' || c == '$' {
                return false;
            }

            if !c.is_digit(10) {
                match c.to_ascii_lowercase() {
                    'a' | 'e' | 'i' | 'o' | 'u' => vowel = true,
                    _ => consonant = true,
                }
            }
        }

        if vowel && consonant {
            true
        } else {
            false
        }
    }
}
