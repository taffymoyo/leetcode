impl Solution {
    pub fn min_operations(nums: Vec<i32>, k: i32) -> i32 {

        use std::collections::HashSet;

        let mut seen: HashSet<i32> = HashSet::new();

        for (i, &ele) in nums.iter().rev().enumerate(){ 
            // unpacking pattern for references, since .iter() returns a reference
            // put enumerate() after rev(), so enumerate (which still counts up) is paired with elements from right to left

            println!("{}", i);

            if ele <= k && !seen.contains(&ele) {
                seen.insert(ele);
            }

            if seen.len() as i32 == k {
                return (i + 1) as i32;
            }
        }

        k
    }
}
