impl Solution {
    pub fn distinct_averages(mut nums: Vec<i32>) -> i32 {

        use std::collections::HashSet;

        let mut seen: HashSet<i32> = HashSet::new();
        let (mut l, mut r) = (0, nums.len() - 1); // finally learnt how to assign multiple variables on one line

        nums.sort();

        while l < r {
            seen.insert(nums[l] + nums[r]);
            l += 1;
            r -= 1;
        }

        seen.len() as i32

    }
}
