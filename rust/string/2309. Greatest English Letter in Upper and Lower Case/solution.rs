impl Solution {
    pub fn greatest_letter(s: String) -> String {

        use std::collections::HashSet;
        
        let mut result: String = String::new();
        let mut upper: HashSet<char> = HashSet::new();
        let mut lower: HashSet<char> = HashSet::new();

        for c in s.chars() {
            if c.is_lowercase() {
                lower.insert(c);
            } else {
                upper.insert(c);
            }

            if ((lower.contains(&c) && upper.contains(&c.to_ascii_uppercase())) || (lower.contains(&c.to_ascii_lowercase()) && upper.contains(&c))) && c.to_uppercase().to_string() > result { 
                // lowercase letters have higher ascii value than uppercase, so must compare uppercase to result.
                // to_uppercase() returns the ToUppercase iterator struct (for text with non ascii unicode chars), for this problem to_ascii makes more sense.
                result = c.to_ascii_uppercase().to_string()
            }
        }

       result
        
    }
}
