impl Solution {
    pub fn min_subsequence(mut nums: Vec<i32>) -> Vec<i32> { // found out im allowed to chnage nums to mut up here loll
        
        let total: i32 = nums.iter().sum();
    
        nums.sort();

        for i in (0..nums.len()).rev() {
            if nums[i..nums.len()].iter().sum::<i32>() > nums[0..i].iter().sum::<i32>() { // subarray is [i32], a dynamically sized type, turbofish operator again
                let mut res = nums[i..].to_vec(); // i.. is short for i..x.len()
                res.reverse(); // reverse() for collections, rev() for iterators
                return res; 
            }
        }

        vec![]
        // note i could have done a running total i guess but wanted to learn some more functions and stuff
    }
}
