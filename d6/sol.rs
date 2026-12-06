use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead};

fn parse(lines: &[String]) -> HashMap<usize, Vec<usize>> {
    let mut connections: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in lines {
        let (from_str, to_str) = line.split_once("-").unwrap();
        let from = from_str.parse::<usize>().unwrap();

        for to_str in to_str.split(",") {
            let to = to_str.parse::<usize>().unwrap();
            connections.entry(from).or_insert(Vec::new()).push(to);
            connections.entry(to).or_insert(Vec::new()).push(from);
        }
    }

    connections
}

fn put_into_grid(connections: &HashMap<usize, Vec<usize>>) -> Vec<Vec<usize>> {
    let square_len = connections.len().isqrt();
    let mut grid: Vec<Vec<usize>> = vec![vec![0; square_len]; square_len];

    let (&first_corner, _) = connections.iter().find(|(_, v)| v.len() == 2).unwrap();
    grid[0][0] = first_corner;
    let mut used: HashSet<usize> = HashSet::new();
    used.insert(first_corner);

    for i in 1..connections.len() {
        let x = i % square_len;
        let y = i / square_len;

        let left = if x > 0 { Some(grid[y][x - 1]) } else { None };
        let top = if y > 0 { Some(grid[y - 1][x]) } else { None };

        let is_x_edge = x == 0 || x == square_len - 1;
        let is_y_edge = y == 0 || y == square_len - 1;
        let required_connections = 4 - is_x_edge as usize - is_y_edge as usize;

        let options = &connections[&left.or(top).unwrap()];

        let &option = options
            .iter()
            .find(|&&option| {
                !used.contains(&option)
                    && connections[&option].len() == required_connections
                    && left.map_or(true, |left_id| connections[&left_id].contains(&option))
                    && top.map_or(true, |top_id| connections[&top_id].contains(&option))
            })
            .expect("No valid option found for grid position");

        grid[y][x] = option;
        used.insert(option);
    }

    grid
}

fn part2(grid: &[Vec<usize>]) -> (usize, usize) {
    let mut raw_pos1 = (0, 0);
    let mut raw_pos2 = (0, 0);
    let mut raw_pos2026 = (0, 0);

    let orientated_pos1 = (47 as usize, 30 as usize);
    let orientated_pos2 = (29, 59);
    let mut orientated_pos2026 = (0, 0);

    for (y, row) in grid.iter().enumerate() {
        for (x, &item) in row.iter().enumerate() {
            match item {
                1 => raw_pos1 = (x, y),
                2 => raw_pos2 = (x, y),
                2026 => raw_pos2026 = (x, y),
                _ => {}
            }
        }
    }

    // handle axes swap
    if raw_pos1.0.abs_diff(raw_pos2.0) != orientated_pos1.0.abs_diff(orientated_pos2.0) {
        raw_pos1 = (raw_pos1.1, raw_pos1.0);
        raw_pos2 = (raw_pos2.1, raw_pos2.0);
        raw_pos2026 = (raw_pos2026.1, raw_pos2026.0);
    }

    // handle axes reflection
    if (raw_pos1.0 > raw_pos2.0 && orientated_pos1.0 < orientated_pos2.0)
        || (raw_pos1.0 < raw_pos2.0 && orientated_pos1.0 > orientated_pos2.0)
    {
        orientated_pos2026.0 = (orientated_pos1.0 + raw_pos1.0) - raw_pos2026.0;
    } else {
        orientated_pos2026.0 = (orientated_pos1.0 - raw_pos1.0) + raw_pos2026.0;
    }

    // second axis
    if (raw_pos1.1 > raw_pos2.1 && orientated_pos1.1 < orientated_pos2.1)
        || (raw_pos1.1 < raw_pos2.1 && orientated_pos1.1 > orientated_pos2.1)
    {
        orientated_pos2026.1 = (orientated_pos1.1 + raw_pos1.1) - raw_pos2026.1;
    } else {
        orientated_pos2026.1 = (orientated_pos1.1 - raw_pos1.1) + raw_pos2026.1;
    }

    orientated_pos2026
}

fn main() -> io::Result<()> {
    let input = "./d6/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let connections = parse(&reader.lines().map(|l| l.unwrap()).collect::<Vec<String>>());

    let grid = put_into_grid(&connections);

    // print middle item
    let middle = grid.len() / 2;
    println!("Part 1: {}", grid[middle][middle]);

    let final_pos = part2(&grid);
    println!("Part 2: {:?}", final_pos);

    Ok(())
}
