impl Solution {
    pub fn kids_with_candies(candies: Vec<i32>, extra_candies: i32) -> Vec<bool> {

        let mut result: Vec<bool> = vec![];
        let Some(&maximum): Option<&i32> = candies.iter().max() else {return vec![]}; 
        // max returns Option<&T> on arrays / vecs, where T is a generic type parameter
        // returns a reference because copies are expensive
        // puting Some() on the left hand side extracts the variable from the Some() wrapper automically if found.
        // else condition handles the no maximum case, as Some only works when the vec isn't empty

        for candy in &candies {
            if *candy + extra_candies >= maximum {
                result.push(true);
            } else {
                result.push(false);
            }
        }

        result
    }
}
