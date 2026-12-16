impl Solution {
    pub fn average_value(nums: Vec<i32>) -> i32 {

        let mut count: i32 = 0;
        let mut val: i32 = 0;

        for &num in &nums {
            if num % 2 == 0 && num % 3 == 0 {
                count += 1;
                val += num;
            }
        }
        
        if count > 0 {
            return val / count;
        }

        0    
    }
}
