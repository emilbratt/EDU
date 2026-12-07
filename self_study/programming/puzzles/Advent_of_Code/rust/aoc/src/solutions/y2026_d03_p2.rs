const INPUT: &str = "y2026_d03.in";

pub fn main() {
    let input = std::fs::read(INPUT).unwrap();
    let grid = gridify(input);

    // Handle only square grids..
    assert_eq!(grid.len(), grid[0].len());

    let mut ans = 0;
    for size in 1..grid[0].len() {
        for tilt in 0..size {
            ans += count_squares(size,  tilt, &grid);
            println!("size: {size} - tilt: {tilt}");
        }
        println!();
    }

    print!("{ans}");
}

fn gridify(input: Vec<u8>) -> Vec<Vec<char>> {
    input.split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| line.iter().map(|b| *b as char).collect())
        .collect()
}

fn count_squares(size: usize, tilt: usize, grid: &[Vec<char>]) -> u32 {
    let mut topleft = (0, 0+tilt); // Tilts to the right
    let mut topright = (0+tilt, size); // Tilts downwards
    let mut botleft = (size-tilt, 0); // Tilts upwards
    let mut botright = (size, size-tilt); // Tilts to the left

    let mut squares: u32 = 0;
    while botleft.0 < grid.len() && botright.0 < grid.len() {
        while topright.1 < grid[0].len() && botright.1 < grid[0].len() {
            if grid[topleft.0][topleft.1] == '#'
            && grid[topright.0][topright.1] == '#'
            && grid[botleft.0][botleft.1] == '#'
            && grid[botright.0][botright.1] == '#' {
                squares += 1;
            }

            topleft.1 += 1;
            topright.1 += 1;
            botleft.1 += 1;
            botright.1 += 1;
        }
        topleft.0 += 1;
        topleft.1 = 0+tilt;

        topright.0 += 1;
        topright.1 = size;

        botleft.0 += 1;
        botleft.1 = 0;

        botright.0 += 1;
        botright.1 = size-tilt;
    }

    squares
}
