use std::fs::File;
use std::io::{self, BufRead};

fn part1(grid: &[Vec<char>]) {
    let y_max = grid.len();
    let x_max = grid[0].len();

    let mut total = 0;

    for y in 0..y_max {
        for x in 0..x_max {
            if grid[y][x] == '#' {
                let max_len = std::cmp::min(x_max - x, y_max - y);

                for len in 1..max_len {
                    let new_x = x + len;
                    let new_y = y + len;

                    if grid[new_y][new_x] == '#' && grid[y][new_x] == '#' && grid[new_y][x] == '#' {
                        total += 1;
                    }
                }
            }
        }
    }

    println!("Part 1: Total squares: {}", total);
}

fn part2(grid: &[Vec<char>]) {
    let y_max = grid.len();
    let x_max = grid[0].len();

    let mut total = 0;

    for y in 0..y_max {
        for x in 0..x_max {
            if grid[y][x] == '#' {
                let max_width = x_max - x;
                let max_height = y_max - y;

                for dx in 1..max_width {
                    for dy in 0..max_height {
                        if y + dy + dx >= y_max || x < dy {
                            break;
                        }

                        if grid[y + dy][x + dx] == '#'
                            && grid[y + dy + dx][x + dx - dy] == '#'
                            && grid[y + dx][x - dy] == '#'
                        {
                            total += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Part 2: Total squares: {}", total);
}

fn main() -> io::Result<()> {
    let input = "./d3/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let grid: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    part1(&grid);
    part2(&grid);

    Ok(())
}
