const INPUT: &str = "y2026_d02.in";

use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn main() {
    let input = std::fs::read_to_string(INPUT).unwrap();
    let instruction = input.lines().next().unwrap();

    let mut map: HashMap<char, u32> = HashMap::new();

    for c in instruction.chars() {
        map.entry(c)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    let total = WAYPOINTS.len() as isize;
    let mut ans: u32 = 0;
    let mut _pos: usize = 0;
    for i in 0..total {
        // Makes it so that we itreate 0, 5, 4, 3, 2, 1.. this is crucial.
        let i = ( (0 - i + total) % total ) as usize;
        let c = &WAYPOINTS[i];
        if let Some(n) = map.get(c) {
            // FAST
            ans += 5 + ((n-1) * 6);

            // // SLOWER
            // for j in 0..*n as usize {
            //     if j == 0 {
            //         ans += 5;
            //     } else {
            //         ans += 6;
            //     }
            // }

            // // SLOWEST
            // for _ in 0..*n as usize {
            //     loop {
            //         ans += 1;
            //         _pos += 1;
            //         if _pos == WAYPOINTS.len() {
            //             _pos = 0;
            //         }
            //         if *c == WAYPOINTS[_pos] {
            //             break
            //         }
            //     }
            // }
        }
    }

    print!("{ans}");
}
