impl Solution {
    pub fn max_sum(nums: Vec<i32>) -> i32 {

        use std::collections::HashSet;
        
        let mut res: i32 = 0;
        let mut count : i32 = 0;
        let mut seen: HashSet<i32> = HashSet::new();
        
        for &num in &nums {
            if num > 0 && !seen.contains(&num) {
                res += num;
                seen.insert(num);
            }
        }

        if res == 0 {
            return *nums.iter().max().unwrap();
        }

        res
    }
}
