impl Solution {
    pub fn transform_array(nums: Vec<i32>) -> Vec<i32> {

        // iter() and filter() create references to the object, hence &&i32 points to the &i32
        // filter returns true or false on elements that meet the condition, &&x is unpacked into the regular number due to left side unpacking.
        let even_count: usize = nums.iter().filter(|&&x| x % 2 == 0).count(); 
        let odd = vec![1; nums.len() - even_count];
        
        let mut res: Vec<i32> = vec![0; even_count];
        res.extend(odd);

        res
        
    }
}
