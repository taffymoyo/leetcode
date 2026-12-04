impl Solution {
    pub fn remove_trailing_zeros(num: String) -> String {

        let mut result: String = num.clone();

        for c in num.chars().rev() { // mut c doesnt work, cannot change a variables type (from char to something else)
            let c = c.to_digit(10).unwrap(); // create new variable to change the type, make a new c var in memory, the old one is not deleted however, to digit is also only for char types
            if c != 0 {
                return result;
            } else {
                result.pop();
            }
        }
        
        result
    }
}
