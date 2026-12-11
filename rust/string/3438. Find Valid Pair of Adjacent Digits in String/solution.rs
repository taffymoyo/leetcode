impl Solution {
    pub fn find_valid_pair(s: String) -> String {

        use std::collections::HashMap;

        let mut map: HashMap<u8, u8> = HashMap::new();

        let bytes: Vec<u8> = s.bytes().map(|b| b - b'0').collect();
        
        for &c in &bytes {
            if let Some(count) = map.get_mut(&c) { // get mut returns a reference &i32 to the value of the key provided
                *count += 1; // dereference to add to the actual count not the address
            } else {
                map.insert(c, 1);
            }
        }

        for pair in bytes.windows(2) { // function for sliding windows where the argument is the window size
            let first = pair[0];
            let second = pair[1];

            if first != second && map[&first] == first && map[&second] == second {
                return format!("{}{}", first, second); // format returns a string
            }
        }

        "".to_string()

    }
}
