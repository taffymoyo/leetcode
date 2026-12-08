impl Solution {
    pub fn is_palindromic(s: String) -> bool {
        
        // apply the format function to each digit in s
        let mut bin_string: String = s.bytes().map(|b| format!("{b:08b}")).collect();
        let mut chars = bin_string.chars();
        println!("{:?}", bin_string);
        
        // String type has double ended iterator, meaning we can pull from the back with next_back()
        // bin_string must also be mut because changing the internal s
        while let (Some(left), Some(right)) = (chars.next(), chars.next_back()) {
            if left != right {
                return false;
            }
        }

        true
    }
}
