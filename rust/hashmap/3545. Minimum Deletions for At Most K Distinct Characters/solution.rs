impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {

        use std::collections::HashMap;

        let mut hash: HashMap<char, i32> = HashMap::new();
        let mut count: i32 = 0;

        for c in s.chars() {
            let freq: &mut i32 = hash.entry(c).or_insert(0); // entry checks if the key exists and gets its value (similar to python get), and if it doesn't insert the specified value
            *freq += 1; // cuz its a reference we must dereference
        }

        if hash.len() <= k as usize {
            return 0;
        }

        let mut freqs: Vec<i32> = hash.into_values().collect(); // collect the values and dispose of them from the map after

        freqs.sort_unstable(); // sort still works but we dont care if the sort is stable so unstable sort is faster.

        let to_remove = freqs.len() - k as usize; 
        freqs.iter().take(to_remove).sum() // iterate through, take removes the first x elements, (the smallest frequencies) and leaves the remaining k
    }
}
