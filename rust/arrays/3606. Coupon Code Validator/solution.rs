impl Solution {
    pub fn validate_coupons(code: Vec<String>, business_line: Vec<String>, is_active: Vec<bool>) -> Vec<String> {

        use std::collections::HashSet;

        let valid_businesses: HashSet<&str> = HashSet::from(["electronics", "grocery", "pharmacy", "restaurant"]);

        let mut res: Vec<(u8, String)> = Vec::new();
        let mut valid_code: bool = true;
        
        for i in 0..code.len() {
            valid_code = true;
            let word: &String = &code[i];

            if word.is_empty() || is_active[i] == false {
                valid_code = false;
            }

            for c in word.chars() {
                if !c.is_ascii_alphanumeric() && c != '_' {
                    valid_code = false;
                    break;
                }    
            }

            if valid_code {
                let rank = match business_line[i].as_str() {
                "electronics" => 0,
                "grocery" => 1,
                "pharmacy" => 2,
                "restaurant" => 3,
                _ => continue, // Not a valid business line
                };

            res.push((rank, word.clone()));

            }
        }

        res.sort();
        res.into_iter().map(|(_, word)| word).collect()
    }
}
