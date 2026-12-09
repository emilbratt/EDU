const INPUT: &str = "y2026_d04.in";

pub fn main() {
    let mut barcode = std::fs::read(INPUT).unwrap();

    // Remove all '\n' chars..
    barcode.retain(|&b| b != b'\n');

    let ans: usize = solve(&barcode);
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
