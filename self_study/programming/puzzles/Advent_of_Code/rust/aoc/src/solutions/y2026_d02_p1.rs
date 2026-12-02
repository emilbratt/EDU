const INPUT: &str = "y2026_d02.in";

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn main() {
    let input = std::fs::read_to_string(INPUT).unwrap();
    let instruction = input.lines().next().unwrap();

    let mut pos: usize = 0;
    let mut ans: u32 = 0;
    for c in instruction.chars() {
        loop {
            ans += 1;
            pos += 1;
            if pos == WAYPOINTS.len() {
                pos = 0;
            }
            if c == WAYPOINTS[pos] {
                break
            }
        }
    }

    print!("{ans}");
}
