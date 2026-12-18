impl Solution {
    pub fn find_closest(x: i32, y: i32, z: i32) -> i32 {

        if (x - z).abs() < (y - z).abs() {
            1
        } else if (x - z).abs() > (y - z).abs() { 
            2
        } else {
            0
        }
        
    }
}
