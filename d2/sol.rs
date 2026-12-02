use std::fs::File;
use std::io::{self, BufRead};

#[derive(Clone, Copy, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid color"),
        }
    }
}

const MAP: [[i32; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

fn part1(program: &[Color]) {
    let mut current_color = Color::Red;
    let mut result = 0;

    for &color in program {
        result += MAP[current_color as usize][color as usize];
        current_color = color;
    }

    println!("Part 1: {}", result);
}

fn part2(program: &[Color]) {
    let mut current_color = Color::Red;
    let mut result = 0;
    let mut counts = [0; 6];

    for &color in program {
        counts[color as usize] += 1;
    }

    for _ in 0..program.len() {
        let mut index = current_color as usize;

        while counts[index] == 0 {
            index = (index + 5) % 6;
        }

        counts[index] -= 1;

        result += MAP[current_color as usize][index];

        current_color = match index {
            0 => Color::Red,
            1 => Color::Orange,
            2 => Color::Yellow,
            3 => Color::Green,
            4 => Color::Blue,
            5 => Color::Violet,
            _ => panic!("Invalid color"),
        };
    }

    println!("Part 2: {}", result);
}

fn main() -> io::Result<()> {
    let input = "./d2/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let program: Vec<Color> = reader
        .lines()
        .next()
        .transpose()?
        .unwrap()
        .chars()
        .map(Color::from_char)
        .collect();

    part1(&program);
    part2(&program);

    Ok(())
}
