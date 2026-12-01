const INPUT: &str = "y2026_d01.in";

use std::collections::HashMap;

pub fn main() {
    let input = std::fs::read_to_string(INPUT).unwrap();
    let mut a: HashMap<u32, u32> = HashMap::new();

    for l in input.lines() {
        let n = l.parse::<u32>().unwrap();
        a.entry(n)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    let mut tuples: Vec<(u32, u32)> = a.into_iter().collect();

    tuples.sort_by(|a, b| b.1.cmp(&a.1));

    let ans = tuples[0].0 * tuples[1].0 * tuples[2].0;

    print!("{ans}");
}
