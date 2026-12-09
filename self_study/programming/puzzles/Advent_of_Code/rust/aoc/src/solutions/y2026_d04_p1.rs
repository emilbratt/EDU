const INPUT: &str = "y2026_d04.in";

pub fn main() {
    let mut ans: usize = 0;

    // // Slower
    // let input = std::fs::read_to_string(INPUT).unwrap();
    // for l in input.lines() {
    //     ans += solve(l.as_bytes());
    // }

    // Faster
    let input = std::fs::read(INPUT).unwrap();
    let mut start: usize = 0;
    let mut end: usize = 0;
    while start < input.len() {
        while input[end] != b'\n' {
            end += 1;
        }
        ans += solve(&input[start..end]);
        end += 1;
        start = end;
    }

    print!("{ans}");
}

fn solve(slice: &[u8]) -> usize {
    let mut score = 1;
    for size in 1..slice.len() {
        let mut iter = slice.chunks(size);
        let mut curr = iter.next().unwrap().to_vec();

        let mut check = true;
        for chunk in iter {
            if !check {
                break;
            }
            for (i, &byte) in chunk.iter().enumerate() {
                // First non-? will be the assigned character
                if curr[i] == b'?' {
                    curr[i] = byte;
                } else if byte != b'?' && curr[i] != byte {
                    check = false;
                    break;
                }
            }

        }
        if check {
            break;
        }
        score += 1;
    }

    score
}
