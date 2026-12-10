use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{self, BufRead};

const DIRECTIONS: [(isize, isize); 4] = [
    (-1, 0), // Up
    (1, 0),  // Down
    (0, -1), // Left
    (0, 1),  // Right
];

fn part1(grids: &[Vec<Vec<char>>]) -> usize {
    let mut total = 1;
    for grid in grids {
        let mut sum = 0;
        let robots = find(grid, '@');
        let shelters = find(grid, 'S');

        for robot in robots {
            let shortest_path = bfs(grid, robot, &shelters);
            sum += shortest_path;
        }
        total *= sum;
    }

    total
}

fn part2(grids: &[Vec<Vec<char>>]) -> usize {
    let mut total = 1;
    for grid in grids {
        let robots = find(grid, '@');
        let shelters = find(grid, 'S');

        let mut distance_map: Vec<Vec<usize>> = Vec::new();
        for i in 0..grid.len() {
            let mut row = Vec::new();
            for j in 0..grid[0].len() {
                let distance = bfs(grid, (i, j), &shelters);
                row.push(distance);
            }
            distance_map.push(row);
        }

        let shortest_distance = astar(grid, &robots, &shelters, &distance_map);
        total *= shortest_distance;
    }

    total
}

fn astar(
    grid: &[Vec<char>],
    robots: &[(usize, usize)],
    shelters: &[(usize, usize)],
    distance_map: &[Vec<usize>],
) -> usize {
    let mut queue = BinaryHeap::new();
    let mut visited: HashMap<Vec<(usize, usize)>, usize> = HashMap::new();

    queue.push(Reverse((0, 0, robots.to_vec())));
    visited.insert(robots.to_vec(), 0);

    while let Some(Reverse((_cost, distance, current_robots))) = queue.pop() {
        if current_robots.iter().all(|r| shelters.contains(r)) {
            return distance;
        }

        if visited.get(&current_robots).is_some_and(|&d| d < distance) {
            continue;
        }

        for &(dx, dy) in &DIRECTIONS {
            let mut new_robots = Vec::new();
            for &robot in &current_robots {
                let new_x = robot.0 as isize + dx;
                let new_y = robot.1 as isize + dy;

                if new_x >= 0
                    && new_x < grid.len() as isize
                    && new_y >= 0
                    && new_y < grid[0].len() as isize
                    && grid[new_x as usize][new_y as usize] != '#'
                {
                    new_robots.push((new_x as usize, new_y as usize));
                } else {
                    new_robots.push(robot);
                }
            }

            let new_distance = distance + 1;
            if visited.get(&new_robots).is_some_and(|&d| d <= new_distance) {
                continue;
            }

            visited.insert(new_robots.clone(), new_distance);

            let heuristic: usize = new_robots
                .iter()
                .map(|&robot| distance_map[robot.0][robot.1])
                .max()
                .unwrap_or(0);

            queue.push(Reverse((
                (distance + 1 + heuristic),
                distance + 1,
                new_robots,
            )));
        }
    }

    usize::MAX
}

fn bfs(grid: &[Vec<char>], start: (usize, usize), shelters: &[(usize, usize)]) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back((start, 0));
    visited.insert(start);

    while let Some((current, distance)) = queue.pop_front() {
        if shelters.contains(&current) {
            return distance;
        }

        for &(dx, dy) in &DIRECTIONS {
            let new_x = current.0 as isize + dx;
            let new_y = current.1 as isize + dy;

            if new_x >= 0
                && new_x < grid.len() as isize
                && new_y >= 0
                && new_y < grid[0].len() as isize
            {
                let new_pos = (new_x as usize, new_y as usize);
                if !visited.contains(&new_pos) && grid[new_pos.0][new_pos.1] != '#' {
                    visited.insert(new_pos);
                    queue.push_back((new_pos, distance + 1));
                }
            }
        }
    }

    usize::MAX
}

fn find(grid: &[Vec<char>], target: char) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();
    for (i, row) in grid.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            if c == target {
                positions.push((i, j));
            }
        }
    }
    positions
}

fn main() -> io::Result<()> {
    let input = "./d10/input.txt";
    let file = File::open(input)?;
    let reader = io::BufReader::new(file);

    let lines = reader
        .lines()
        .map(|line| line.unwrap().chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    let mut grids: Vec<Vec<Vec<char>>> = Vec::new();
    let mut current_grid: Vec<Vec<char>> = Vec::new();

    for line in lines {
        if line.is_empty() {
            if !current_grid.is_empty() {
                grids.push(current_grid);
                current_grid = Vec::new();
            }
        } else {
            current_grid.push(line);
        }
    }

    if !current_grid.is_empty() {
        grids.push(current_grid);
    }

    println!("Part 1: {}", part1(&grids));
    println!("Part 2: {}", part2(&grids));

    Ok(())
}
