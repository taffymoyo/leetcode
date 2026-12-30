impl Solution {
    pub fn k_length_apart(nums: Vec<i32>, k: i32) -> bool {
        
        let mut count: i32 = 0;
        let mut first_one: bool = false;

        for (i, &num) in nums.iter().enumerate() {
            
            if num == 1 {

                if !first_one {
                    first_one = true;
                    count = 0;
                    continue;
                } 

                if count < k {
                    return false;
                }

                count = 0;

            } else {
                count += 1;
            }
        }

        true
    }
}
