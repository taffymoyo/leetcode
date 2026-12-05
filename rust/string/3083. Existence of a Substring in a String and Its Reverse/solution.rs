impl Solution {
    pub fn is_substring_present(s: String) -> bool {

        use std::collections::HashMap;

        let reversed: String = s.chars().rev().collect();
        let mut hash: HashMap<&str, i32> = HashMap::new();

        for i in 2..=s.len() {
            let window: &str = &s[i - 2..i];

            if !hash.contains_key(window) {
                hash.insert(window, 1);
            }
        }

        for i in 2..=reversed.len() {
            let window: &str = &reversed[i - 2..i];
            if hash.contains_key(window) {
                return true;
            }
        }

        return false;

    }
}
