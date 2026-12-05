use std::fs::File;
use std::io::{self, BufRead};

fn solve(lines: &[Vec<char>]) -> usize {
    let mut total = 0;

    for line in lines {
        for prefix_len in 1..line.len() + 1 {
            let mut is_matching = true;

            for offset in 0..prefix_len {
                let mut pos = offset;
                let mut needed_char: Option<char> = None;

                while pos < line.len() {
                    if line[pos] == '?' {
                        pos += prefix_len;
                        continue;
                    }

                    if needed_char == None {
                        needed_char = Some(line[pos]);
                    } else if line[pos] != needed_char.unwrap() {
                        is_matching = false;
                        break;
                    }

                    pos += prefix_len;
                }

                if !is_matching {
                    break;
                }
            }

            if is_matching {
                total += prefix_len;
                break;
            }
        }
    }

    return total;
}

fn main() -> io::Result<()> {
    let input = "./d4/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let lines: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();

    println!("Part 1: {}", solve(&lines));

    let merged_line = lines.iter().flatten().cloned().collect::<Vec<char>>();
    println!("Part 2: {}", solve(&[merged_line]));

    Ok(())
}
