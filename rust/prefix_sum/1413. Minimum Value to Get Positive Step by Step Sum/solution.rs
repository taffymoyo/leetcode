impl Solution {
    pub fn min_start_value(nums: Vec<i32>) -> i32 {

        let mut sum: i32 = 0;
        let mut min: i32 = 0;

        for num in &nums {
            sum += *num; // i32 is copy type 
            if sum < min {
                min = sum; // copy type, sum is not lost after this allocation
            }a
        }

        -min + 1
    }
}
