impl Solution {
    pub fn is_balanced(num: String) -> bool {
        
        let bytes: Vec<u8> = num.bytes().map(|b| b - b'0').collect();  
        // as_bytes() returns a &[u8], bytes() returns an iterator that yields u8 ascii values
        // map() applies to every element in the iterable and tranforms it, the 0 u8 (b'0') is 48 in ascii, so 48 offset is subtracted to each num
        // b'0' is a byte type, needed to distinguish between '0' which is char type, which are always 4 bytes so more overhead

        let mut even: i32 = 0;
        let mut odd: i32 = 0;

        for i in 0..bytes.len() {
            if i % 2 == 0 {
                even += bytes[i] as i32;
            } else {
                odd += bytes[i] as i32;
            }
        }
        
        even == odd
    }
}
