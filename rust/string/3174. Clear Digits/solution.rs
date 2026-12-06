impl Solution {
    pub fn clear_digits(s: String) -> String {

        let mut i: usize = 0;
        let mut res: String = String::new();

        let s = s.as_bytes();
        // cant index strings due to UTF-8 encoding, so convert to bytes instead
        // this returns a &[u8] slice (i didnt even need to do this lol)

        for (i, &c) in s.iter().enumerate() {
            if c.is_ascii_digit() {
                res.pop();
            } else {
                res.push(c as char);
            }
        }

        res
        
    }
}
