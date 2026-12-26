impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {

        use std::collections::HashSet;

        let mut seen: HashSet<i32> = HashSet::new();

        for &bulb in &bulbs {
            if !seen.contains(&bulb) {
                seen.insert(bulb);
            } else {
                seen.remove(&bulb); // remove() to remove the bulb if its already on
            }
        }
        
        let mut res: Vec<i32> = seen.into_iter().collect();
        res.sort();
        res
    }
}
