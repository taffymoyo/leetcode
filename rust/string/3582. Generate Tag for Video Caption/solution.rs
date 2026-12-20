impl Solution {
    pub fn generate_tag(caption: String) -> String {
        let mut res = String::from("#");
        let mut first_word = true;
        let mut new_word = false;

        for c in caption.chars() {
            if c == ' ' {
                new_word = true;
            } else if c.is_ascii_alphabetic() {
                if first_word {
                    res.push(c.to_ascii_lowercase());
                    first_word = false;
                } else if new_word {
                    res.push(c.to_ascii_uppercase());
                } else {
                    res.push(c.to_ascii_lowercase());
                }
                new_word = false;

                if res.len() == 100 {
                    break;
                }
            }
        }

        res
    }
}
